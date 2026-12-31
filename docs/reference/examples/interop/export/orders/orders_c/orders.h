/* Orders 1.2.0. Keep the orders of a shop.

   A call gives NULL when it worked, and otherwise an error, whose kind says which.
   A result that is a pointer, and an error, last until orders_free. What a call is given is
   copied, so it can change or go as soon as the call is over. */
#ifndef ORDERS_H
#define ORDERS_H

#include <stdbool.h>
#include <stdint.h>
#include <string.h>

#if defined _WIN32 && defined ORDERS_LOADED
#define ORDERS_API __declspec(dllimport)
#elif defined __GNUC__
#define ORDERS_API __attribute__((visibility("default")))
#else
#define ORDERS_API
#endif

#ifdef __cplusplus
extern "C" {
#endif

/* UTF-8 letters, and how many bytes they are. What a call gives has a zero after them. */
typedef struct orders_text { const char *at; int64_t size; } orders_text;
static inline orders_text orders_text_of(const char *letters) {
  orders_text it = {letters, (int64_t)strlen(letters)};
  return it;
}

typedef struct orders_bytes { const uint8_t *at; int64_t count; } orders_bytes;

/* Files for a call to use: orders_files_all(), orders_files_inside(folder) or orders_files_of_app(name). */
typedef struct orders_files { int how; orders_text name; } orders_files;
static inline orders_files orders_files_all(void) {
  orders_files it = {1, {"", 0}};
  return it;
}
static inline orders_files orders_files_inside(const char *folder) {
  orders_files it = {2, orders_text_of(folder)};
  return it;
}
static inline orders_files orders_files_of_app(const char *name) {
  orders_files it = {3, orders_text_of(name)};
  return it;
}

typedef struct orders_text_list orders_text_list;

struct orders_text_list { const orders_text *at; int64_t count; };

typedef enum orders_error_kind {
  /* A fault in the library, or a value that it cannot be given. */
  ORDERS_BUG,
  /* {name} could not be used: {why}. */
  ORDERS_FILE_ERROR,
  /* There is no order {name}. */
  ORDERS_MISSING
} orders_error_kind;

typedef struct orders_error {
  orders_error_kind kind;
  const char *message;
  /* The values of an error, under its name. */
  union {
    struct {
      orders_text name;
      orders_text why;
    } file_error;
    struct {
      orders_text name;
    } missing;
  };
} orders_error;

/* Lets go of what a call gave: a result that is a pointer, or an error. */
ORDERS_API void orders_free(const void *it);

/* Keep the orders of a shop.
   ORDERS_FILE_ERROR: {name} could not be used: {why}. */
ORDERS_API orders_error *orders_save(orders_text name, orders_text_list lines, orders_files files);

/* Keep the orders of a shop.
   ORDERS_FILE_ERROR: {name} could not be used: {why}.
   ORDERS_MISSING: There is no order {name}. */
ORDERS_API orders_error *orders_load(orders_text name, orders_files files, orders_text_list **result);

/* Keep the orders of a shop. */
ORDERS_API orders_error *orders_count(orders_text_list lines, int64_t *result);

#ifdef __cplusplus
}
#endif

#endif
