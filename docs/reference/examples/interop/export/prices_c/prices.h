/* Prices 0.1.0. Work out what an order costs.

   A call gives NULL when it worked, and otherwise an error, whose kind says which.
   A result that is a pointer, and an error, last until prices_free. What a call is given is
   copied, so it can change or go as soon as the call is over. */
#ifndef PRICES_H
#define PRICES_H

#include <stdbool.h>
#include <stdint.h>
#include <string.h>

#if defined _WIN32 && defined PRICES_LOADED
#define PRICES_API __declspec(dllimport)
#elif defined __GNUC__
#define PRICES_API __attribute__((visibility("default")))
#else
#define PRICES_API
#endif

#ifdef __cplusplus
extern "C" {
#endif

/* UTF-8 letters, and how many bytes they are. What a call gives has a zero after them. */
typedef struct prices_text { const char *at; int64_t size; } prices_text;
static inline prices_text prices_text_of(const char *letters) {
  prices_text it = {letters, (int64_t)strlen(letters)};
  return it;
}

typedef struct prices_bytes { const uint8_t *at; int64_t count; } prices_bytes;

typedef struct prices_line prices_line;
typedef struct prices_line_list prices_line_list;
typedef struct prices_order prices_order;

struct prices_line {
  prices_text name;
  prices_text price; /* a Decimal such as 2.50 */
  int64_t count;
};

struct prices_line_list { const prices_line *at; int64_t count; };

struct prices_order {
  prices_line_list lines;
  const prices_text *code;
};

typedef enum prices_error_kind {
  /* A fault in the library, or a value that it cannot be given. */
  PRICES_BUG,
  /* No offer has the code {code}. */
  PRICES_NO_SUCH_CODE
} prices_error_kind;

typedef struct prices_error {
  prices_error_kind kind;
  const char *message;
  /* The values of an error, under its name. */
  union {
    struct {
      prices_text code;
    } no_such_code;
  };
} prices_error;

/* Lets go of what a call gave: a result that is a pointer, or an error. */
PRICES_API void prices_free(const void *it);

/* Work out what an order costs.
   rule never_negative: A total is never below zero.
   result: a Decimal such as 2.50
   PRICES_NO_SUCH_CODE: No offer has the code {code}. */
PRICES_API prices_error *prices_total(prices_order order, prices_text **result);

/* Work out what an order costs. */
PRICES_API prices_error *prices_in_cents(int64_t amount, int64_t rate, int64_t *result);

/* Work out what an order costs. */
PRICES_API prices_error *prices_keep_those(prices_line_list lines, bool (*pick)(void *with, prices_line line), void *pick_with, prices_line_list **result);

#ifdef __cplusplus
}
#endif

#endif
