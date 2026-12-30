/* Shapes 0.1.0. Show how each kind of value looks in another language.

   A call gives NULL when it worked, and otherwise an error, whose kind says which.
   A result that is a pointer, and an error, last until shapes_free. What a call is given is
   copied, so it can change or go as soon as the call is over. */
#ifndef SHAPES_H
#define SHAPES_H

#include <stdbool.h>
#include <stdint.h>
#include <string.h>

#if defined _WIN32 && defined SHAPES_LOADED
#define SHAPES_API __declspec(dllimport)
#elif defined __GNUC__
#define SHAPES_API __attribute__((visibility("default")))
#else
#define SHAPES_API
#endif

#ifdef __cplusplus
extern "C" {
#endif

/* UTF-8 letters, and how many bytes they are. What a call gives has a zero after them. */
typedef struct shapes_text { const char *at; int64_t size; } shapes_text;
static inline shapes_text shapes_text_of(const char *letters) {
  shapes_text it = {letters, (int64_t)strlen(letters)};
  return it;
}

typedef struct shapes_bytes { const uint8_t *at; int64_t count; } shapes_bytes;

typedef struct shapes_point shapes_point;
typedef struct shapes_point_list shapes_point_list;
typedef struct shapes_shape shapes_shape;
typedef struct shapes_span shapes_span;
typedef struct shapes_json_list shapes_json_list;
typedef struct shapes_text_json_entry shapes_text_json_entry;
typedef struct shapes_text_json_map shapes_text_json_map;
typedef struct shapes_json shapes_json;
typedef struct shapes_text_list shapes_text_list;
typedef struct shapes_text_int_entry shapes_text_int_entry;
typedef struct shapes_text_int_map shapes_text_int_map;
typedef struct shapes_color_set shapes_color_set;
typedef struct shapes_sample shapes_sample;

typedef enum { SHAPES_COLOR_RED, SHAPES_COLOR_GREEN, SHAPES_COLOR_BLUE } shapes_color;

struct shapes_point {
  double x;
  double y;
};

struct shapes_point_list { const shapes_point *at; int64_t count; };

struct shapes_shape {
  enum { SHAPES_SHAPE_NOWHERE, SHAPES_SHAPE_CIRCLE, SHAPES_SHAPE_PATH } kind;
  union {
    struct {
      shapes_point at;
      double size;
    } circle;
    struct {
      shapes_point_list points;
      shapes_color kind;
    } path;
  };
};

/* rule in_order: A span ends after it starts. */
struct shapes_span {
  int64_t first;
  int64_t last;
};

typedef enum { SHAPES_WEEKDAY_MONDAY, SHAPES_WEEKDAY_TUESDAY, SHAPES_WEEKDAY_WEDNESDAY, SHAPES_WEEKDAY_THURSDAY, SHAPES_WEEKDAY_FRIDAY, SHAPES_WEEKDAY_SATURDAY, SHAPES_WEEKDAY_SUNDAY } shapes_weekday;

struct shapes_json_list { const shapes_json *at; int64_t count; };

struct shapes_text_json_map { const shapes_text_json_entry *at; int64_t count; };

struct shapes_json {
  enum { SHAPES_JSON_NULL, SHAPES_JSON_FLAG, SHAPES_JSON_NUMBER, SHAPES_JSON_WORDS, SHAPES_JSON_ITEMS, SHAPES_JSON_FIELDS } kind;
  union {
    struct {
      bool on;
    } flag;
    struct {
      shapes_text value; /* a Decimal such as 2.50 */
    } number;
    struct {
      shapes_text text;
    } words;
    struct {
      shapes_json_list items;
    } items;
    struct {
      shapes_text_json_map fields;
    } fields;
  };
};

struct shapes_text_json_entry { shapes_text key; shapes_json value; };

/* An address, so that no other text is taken for one.
   rule has_at: An address has an @ in it. */
typedef shapes_text shapes_email;

struct shapes_text_list { const shapes_text *at; int64_t count; };

struct shapes_text_int_entry { shapes_text key; int64_t value; };

struct shapes_text_int_map { const shapes_text_int_entry *at; int64_t count; };

struct shapes_color_set { const shapes_color *at; int64_t count; };

struct shapes_sample {
  bool yes;
  int64_t whole;
  int32_t small;
  uint8_t byte;
  uint64_t large;
  double near;
  float single;
  shapes_text exact; /* a Decimal such as 2.50 */
  shapes_text words;
  shapes_bytes raw;
  shapes_email email;
  shapes_color color;
  shapes_shape shape;
  const shapes_span *span;
  shapes_text_list names;
  shapes_text_int_map ages;
  shapes_color_set colors;
  shapes_text day; /* a date such as 2027-01-05 */
  shapes_text at; /* a time such as 2027-01-05T09:30:00Z */
  shapes_text noon; /* a time such as 09:30:00 */
  shapes_text long_; /* a Duration in seconds, such as 90 or 0.5 */
  shapes_weekday weekday;
  shapes_json data;
};

typedef enum shapes_error_kind {
  /* A fault in the library, or a value that it cannot be given. */
  SHAPES_BUG,
  /* The point is {by} too far out. */
  SHAPES_TOO_FAR,
  /* An address has an @ in it. */
  SHAPES_EMAIL_HAS_AT,
  /* A span ends after it starts. */
  SHAPES_SPAN_IN_ORDER
} shapes_error_kind;

typedef struct shapes_error {
  shapes_error_kind kind;
  const char *message;
  /* The values of an error, under its name. */
  union {
    struct {
      shapes_point point;
      double by;
    } too_far;
  };
} shapes_error;

/* Lets go of what a call gave: a result that is a pointer, or an error. */
SHAPES_API void shapes_free(const void *it);

/* Show how each kind of value looks in another language.
   SHAPES_EMAIL_HAS_AT: An address has an @ in it.
   SHAPES_SPAN_IN_ORDER: A span ends after it starts. */
SHAPES_API shapes_error *shapes_same(shapes_sample sample, shapes_sample **result);

/* Show how each kind of value looks in another language.
   SHAPES_EMAIL_HAS_AT: An address has an @ in it. */
SHAPES_API shapes_error *shapes_mail(shapes_email address, shapes_text **result);

/* Show how each kind of value looks in another language.
   SHAPES_TOO_FAR: The point is {by} too far out. */
SHAPES_API shapes_error *shapes_farthest(shapes_point_list points, shapes_point from__, shapes_point **result);

extern SHAPES_API const shapes_point shapes_origin;

extern SHAPES_API const int64_t shapes_most;

#ifdef __cplusplus
}
#endif

#endif
