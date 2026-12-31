#include "text.h"
#include <ctype.h>
#include <stdarg.h>
#include <stdlib.h>
#include <string.h>

char *shout(const char *text) {
  size_t size = strlen(text);
  char *made = malloc(size + 1);
  for (size_t i = 0; i <= size; i++) made[i] = (char)toupper((unsigned char)text[i]);
  return made;
}

unsigned int checksum(const unsigned char *data, size_t size) {
  unsigned int sum = 0;
  for (size_t i = 0; i < size; i++) sum += data[i];
  return sum;
}

size_t greeting(unsigned char *into, size_t room) {
  const char *all = "hello from C";
  size_t size = strlen(all) < room ? strlen(all) : room;
  memcpy(into, all, size);
  return size;
}

struct point mirrored(struct point at) { struct point made = { at.y, at.x }; return made; }
enum level raised(enum level from) { return from == LOW ? HIGH : from; }

int total(int count, ...) {
  va_list all; va_start(all, count);
  int sum = 0;
  for (int i = 0; i < count; i++) sum += va_arg(all, int);
  va_end(all);
  return sum;
}
