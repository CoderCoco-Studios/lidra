/* Written by Lidra: calls one C library with messages. A message has numbers of 8
   bytes, and texts and bytes as their size, themselves and zeros up to a multiple
   of 8. An answer starts with 0, or with 1 and what went wrong. */
#include <limits.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct { char *at; int64_t size, room; } lidra_answer;

static void lidra_add(lidra_answer *to, const void *from, int64_t size) {
  int64_t whole = (size + 7) & ~(int64_t)7;
  if (to->size + whole > to->room) {
    to->room = (to->size + whole) * 2 + 64;
    to->at = realloc(to->at, to->room);
    if (!to->at) abort();
  }
  if (size) memcpy(to->at + to->size, from, size);
  memset(to->at + to->size + size, 0, whole - size);
  to->size += whole;
}
static void lidra_put(lidra_answer *to, int64_t value) { lidra_add(to, &value, 8); }
static void lidra_put_real(lidra_answer *to, double value) { lidra_add(to, &value, 8); }
static void lidra_put_bytes(lidra_answer *to, const void *from, int64_t size) { lidra_put(to, size), lidra_add(to, from, size); }

static int64_t lidra_next(const char **from) {
  int64_t made;
  memcpy(&made, *from, 8);
  *from += 8;
  return made;
}
static double lidra_next_real(const char **from) {
  double made;
  memcpy(&made, *from, 8);
  *from += 8;
  return made;
}
/* Gives 0 for one that is missing. */
static const char *lidra_next_bytes(const char **from, int64_t *size) {
  *size = lidra_next(from);
  if (*size < 0) return 0;
  const char *made = *from;
  *from += ((*size + 7) & ~(int64_t)7) + 8;
  return made;
}

/* What went wrong takes the place of the answer so far. */
static void lidra_fail(lidra_answer *to, const char *name, const char *code, const char *said) {
  to->size = 0;
  lidra_put(to, 1);
  lidra_put_bytes(to, name, strlen(name));
  lidra_put_bytes(to, code, strlen(code));
  lidra_put_bytes(to, said, strlen(said));
}
static void lidra_misfit(lidra_answer *to, const char *what, const char *why) {
  char said[400];
  snprintf(said, sizeof said, "%s %s", what, why);
  lidra_fail(to, "", "", said);
}
static void lidra_drop(char **it) { free(*it); }
static bool lidra_is_text(const char *at, int64_t size) {
  const unsigned char *it = (const unsigned char *)at, *end = it + size;
  while (it < end) {
    int more = *it < 0x80 ? 0 : *it >= 0xc2 && *it < 0xe0 ? 1 : (*it & 0xf0) == 0xe0 ? 2 : *it >= 0xf0 && *it < 0xf5 ? 3 : -1;
    if (more < 0 || end - it <= more) return false;
    if ((*it == 0xe0 && it[1] < 0xa0) || (*it == 0xed && it[1] > 0x9f) || (*it == 0xf0 && it[1] < 0x90) || (*it == 0xf4 && it[1] > 0x8f)) return false;
    for (int i = 1; i <= more; i++)
      if ((it[i] & 0xc0) != 0x80) return false;
    it += more + 1;
  }
  return true;
}
static bool lidra_put_text(lidra_answer *to, const char *from, int64_t size, bool maybe, const char *what) {
  if (!from && maybe) return lidra_put(to, -1), true;
  if (!from) return lidra_misfit(to, what, "gave nothing, not a Text"), false;
  if (!lidra_is_text(from, size)) return lidra_misfit(to, what, "gave bytes that are not a text"), false;
  return lidra_put_bytes(to, from, size), true;
}

/* A number from a message as C's own type, if it fits. */
#define LIDRA_WHOLE(wide, type, place, what, shown) \
  { \
    wide whole = (wide)lidra_next(&in); \
    place = (type)whole; \
    if ((wide)place != whole || (place > 0) != (whole > 0)) { \
      char why[120]; \
      snprintf(why, sizeof why, (wide)-1 > 0 ? "%llu does not fit %s" : "%lld does not fit %s", (long long)whole, shown); \
      lidra_misfit(out, what, why); \
      return; \
    } \
  }
/* A number of C's as one of Lidra's, if it fits. */
#define LIDRA_GIVE(value, least, most, what, shown) \
  if ((value) > 0 ? (uint64_t)(value) > (uint64_t)(most) : (int64_t)(value) < (least)) { \
    lidra_misfit(out, what, "gave a number too big for " shown); \
    return; \
  } \
  lidra_put(out, (int64_t)(value));
