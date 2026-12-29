/* Between the C of a program and the bytes that a Lidra library works with. */
#include <stdlib.h>
#include <string.h>

typedef struct { uint8_t *at; size_t size, room; bool lost; } lidra_bytes;

static void lidra_put(lidra_bytes *to, const void *at, size_t size) {
  if (to->lost || !size) return;
  if (to->size + size > to->room) {
    size_t room = (to->size + size) * 2 + 64;
    uint8_t *more = realloc(to->at, room);
    if (!more) {
      to->lost = true;
      return;
    }
    to->at = more, to->room = room;
  }
  memcpy(to->at + to->size, at, size);
  to->size += size;
}
static void lidra_put_byte_of(lidra_bytes *to, uint8_t it) { lidra_put(to, &it, 1); }
static void lidra_put_byte(lidra_bytes *to, bool it) { lidra_put_byte_of(to, it); }
static void lidra_put_count(lidra_bytes *to, int64_t count) {
  uint32_t it = count;
  if (count < 0 || count > UINT32_MAX) to->lost = true;
  else lidra_put(to, &it, 4);
}
static void lidra_put_int(lidra_bytes *to, int64_t it) { lidra_put(to, &it, 8); }
static void lidra_put_float(lidra_bytes *to, double it) { lidra_put(to, &it, 8); }
static void lidra_put_text(lidra_bytes *to, const void *at, int64_t size) {
  lidra_put_count(to, size);
  if (!to->lost) lidra_put(to, at, size);
}

/* What a call gives lies in blocks behind its first, which `free` lets go together. */
typedef union lidra_block { union lidra_block *next; long double as; } lidra_block;
typedef struct { const uint8_t *at; lidra_block *first; char *room, *end; bool lost; } lidra_from;

static void *lidra_room(lidra_from *from, size_t count, size_t size) {
  if (from->lost || (size && count > (PTRDIFF_MAX - 4096) / size)) {
    from->lost = true;
    return 0;
  }
  size = (count * size + sizeof(lidra_block) - 1) / sizeof(lidra_block) * sizeof(lidra_block);
  if (!from->first || (size_t)(from->end - from->room) < size) {
    size_t all = size < 256 ? 256 : size;
    lidra_block *made = calloc(1, sizeof *made + all);
    if (!made) {
      from->lost = true;
      return 0;
    }
    if (from->first) made->next = from->first->next, from->first->next = made;
    else from->first = made;
    from->room = (char *)(made + 1), from->end = from->room + all;
  }
  void *it = from->room;
  from->room += size;
  return it;
}
static void lidra_free(void *it) {
  if (!it) return;
  for (lidra_block *next, *block = (lidra_block *)it - 1; block; block = next) next = block->next, free(block);
}

static void lidra_take(lidra_from *from, void *to, size_t size) {
  if (from->lost) return;
  memcpy(to, from->at, size);
  from->at += size;
}
static bool lidra_take_byte(lidra_from *from) {
  uint8_t it = 0;
  lidra_take(from, &it, 1);
  return it;
}
static uint32_t lidra_take_count(lidra_from *from) {
  uint32_t it = 0;
  lidra_take(from, &it, 4);
  return it;
}
static int64_t lidra_take_int(lidra_from *from) {
  int64_t it = 0;
  lidra_take(from, &it, 8);
  return it;
}
static double lidra_take_float(lidra_from *from) {
  double it = 0;
  lidra_take(from, &it, 8);
  return it;
}
/* Letters with a zero after them, which is not counted. */
static char *lidra_take_letters(lidra_from *from, int64_t *size) {
  uint32_t count = lidra_take_count(from);
  char *made = lidra_room(from, (size_t)count + 1, 1);
  if (!made) return 0;
  lidra_take(from, made, count);
  made[count] = 0;
  *size = count;
  return made;
}
