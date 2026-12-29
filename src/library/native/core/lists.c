/* Lists and maps of every type, written once. What differs from one type to another is in
   its facts, which the functions that a program has for each type give. */
//// any_list_end
static void any_list_end(head *it, const facts *of) {
  any_list *list = (any_list *)it;
  if (of->drop)
    for (int64_t i = 0; i < list->count; i++) of->drop(ITEM(list, of, i));
  list_let_go(list, of->number);
}
//// any_list_room
static any_list *any_list_room(const facts *of, void (*end)(head *), int64_t room) {
  any_list *list = list_space(0, 0, of->size, room, of->number);
  *list = (any_list){{1, end}, 0, room};
  return list;
}
//// any_list_open
/* The list itself if nothing else holds it, or a copy, with room for more.
   @spec MEM-010, MEM-011 */
static any_list *any_list_open(const facts *of, void (*end)(head *), any_list *list, int64_t more) {
  int64_t count = list->count + more;
  if (alone(list)) {
    if (count <= list->room) return list;
    int64_t room = roomy(count);
    list = list_space(list, list->count, of->size, room, of->number);
    list->room = room;
    return list;
  }
  any_list *copy = any_list_room(of, end, more ? roomy(count) : count);
  any_list_copy(of, copy, list, 0, list->count);
  drop(list);
  return copy;
}
//// any_list_copy
/* Puts some items of a list after those of one that has room for them. */
static void any_list_copy(const facts *of, any_list *to, any_list *from, int64_t at, int64_t count) {
  char *items = ITEM(to, of, to->count);
  memcpy(items, ITEM(from, of, at), count * of->size);
  if (of->keep)
    for (int64_t i = 0; i < count; i++) of->keep(items + i * of->size);
  to->count += count;
}
//// any_list_take
static any_list *any_list_take(const facts *of, void (*end)(head *), any_list *list, int64_t most) {
  if (most >= list->count) return list;
  if (most < 0) most = 0;
  if (alone(list)) {
    while (list->count > most) {
      list->count--;
      if (of->drop) of->drop(ITEM(list, of, list->count));
    }
    return list;
  }
  any_list *made = any_list_room(of, end, most);
  any_list_copy(of, made, list, 0, most);
  drop(list);
  return made;
}
//// any_list_from
/* The items after the first few. */
static any_list *any_list_from(const facts *of, void (*end)(head *), any_list *list, int64_t from) {
  any_list *made = any_list_room(of, end, list->count - from);
  any_list_copy(of, made, list, from, list->count - from);
  return made;
}
//// any_list_drop
static any_list *any_list_drop(const facts *of, void (*end)(head *), any_list *list, int64_t few) {
  return any_list_from(of, end, list, few < 0 ? 0 : few > list->count ? list->count : few);
}
//// any_list_joined
static any_list *any_list_joined(const facts *of, void (*end)(head *), any_list *list, any_list *other) {
  if (!other->count) return list;
  if (!list->count) return drop(list), keep(other), other;
  list = any_list_open(of, end, list, other->count);
  any_list_copy(of, list, other, 0, other->count);
  return list;
}
//// any_list_reversed
static any_list *any_list_reversed(const facts *of, void (*end)(head *), any_list *list) {
  any_list *made = any_list_room(of, end, list->count);
  for (int64_t i = list->count; i-- > 0;) any_list_copy(of, made, list, i, 1);
  return made;
}
//// any_list_order
/* Sorting items that stand beside their positions, so that comparing two of them does not
   look elsewhere. `sorted` keeps the order of equal ones, also when the largest come first,
   and leaves its result in the first or the second half of its room. `quick` leaves equal
   ones in any order, which only the list decides. Numbers of the machine's own and texts
   have a copy of the code to themselves.
   @spec VAL-044 */
#define SORTS(name, T, BEFORE) \
  typedef struct { T key; int64_t at; } name; \
  static inline bool before_##name(name a, name b, bool largest_first, int (*by)(void *, void *)) { \
    return BEFORE; \
  } \
  static name *sorted_##name(name *both, int64_t count, bool largest_first, int (*by)(void *, void *)) { \
    name *now = both, *next = both + count; \
    for (int64_t width = 1; width < count; width *= 2) { \
      for (int64_t from = 0; from < count; from += 2 * width) { \
        int64_t middle = from + width < count ? from + width : count, end = middle + width < count ? middle + width : count; \
        for (int64_t a = from, b = middle, to = from; to < end; to++) { \
          bool second = a == middle || (b < end && before_##name(now[b], now[a], largest_first, by)); \
          next[to] = now[second ? b++ : a++]; \
        } \
      } \
      name *swap = now; \
      now = next; \
      next = swap; \
    } \
    return now; \
  } \
  static void sink_##name(name *at, int64_t from, int64_t count, bool largest_first, int (*by)(void *, void *)) { \
    name it = at[from]; \
    for (int64_t under; (under = 2 * from + 1) < count; from = under) { \
      if (under + 1 < count && before_##name(at[under], at[under + 1], largest_first, by)) under++; \
      if (!before_##name(it, at[under], largest_first, by)) break; \
      at[from] = at[under]; \
    } \
    at[from] = it; \
  } \
  static void quick_##name(name *at, int64_t count, bool largest_first, int deep, int (*by)(void *, void *)) { \
    name swap; \
    while (count > 16) { \
      /* A list that splits badly is sorted as a heap, which is never slow. */ \
      if (!deep--) { \
        for (int64_t i = count / 2; i-- > 0;) sink_##name(at, i, count, largest_first, by); \
        while (--count > 0) { \
          swap = at[0], at[0] = at[count], at[count] = swap; \
          sink_##name(at, 0, count, largest_first, by); \
        } \
        return; \
      } \
      name a = at[0], middle = at[count / 2], b = at[count - 1]; \
      if (before_##name(b, a, largest_first, by)) swap = a, a = b, b = swap; \
      if (before_##name(middle, a, largest_first, by)) middle = a; \
      else if (before_##name(b, middle, largest_first, by)) middle = b; \
      int64_t low = 0, high = count - 1; \
      while (low <= high) { \
        while (low < count && before_##name(at[low], middle, largest_first, by)) low++; \
        while (high >= 0 && before_##name(middle, at[high], largest_first, by)) high--; \
        if (low <= high) swap = at[low], at[low++] = at[high], at[high--] = swap; \
      } \
      quick_##name(at, high + 1, largest_first, deep, by); \
      at += low, count -= low; \
    } \
    for (int64_t i = 1; i < count; i++) { \
      name it = at[i]; \
      int64_t to = i; \
      for (; to > 0 && before_##name(it, at[to - 1], largest_first, by); to--) at[to] = at[to - 1]; \
      at[to] = it; \
    } \
  } \
  static void order_##name(void *room, T_List_Int made, bool largest_first, bool quick, int (*by)(void *, void *)) { \
    int64_t count = made->count; \
    name *at = room; \
    if (quick) { \
      int deep = 2; \
      for (int64_t left = count; left > 1; left /= 2) deep += 2; \
      quick_##name(at, count, largest_first, deep, by); \
    } else at = sorted_##name(at, count, largest_first, by); \
    for (int64_t i = 0; i < count; i++) made->items[i] = at[i].at; \
  }
/* A number is turned around beforehand where the largest comes first. */
SORTS(placed_int, int64_t, a.key < b.key)
SORTS(placed_float, double, a.key < b.key)
SORTS(placed_text, text *, largest_first ? text_order(a.key, b.key) > 0 : text_order(a.key, b.key) < 0)
/* Anything else is compared where it stands. */
SORTS(placed_item, void *, largest_first ? by(a.key, b.key) > 0 : by(a.key, b.key) < 0)
/* The positions of the items from smallest to largest, or back. `whole` or `real` reads an
   item that is a number of the machine's own. */
static T_List_Int any_list_order(const facts *of, any_list *list, bool largest_first, bool quick, int (*by)(void *, void *), int64_t (*whole)(void *), double (*real)(void *)) {
  int64_t count = list->count;
  T_List_Int made = list_room_Int(count);
  made->count = count;
  /* Each of the four has the same size: a key of 8 bytes, or an address, and a position. */
  _Static_assert(sizeof(placed_int) >= sizeof(placed_float) && sizeof(placed_int) >= sizeof(placed_item) && sizeof(placed_int) >= sizeof(placed_text), "");
  placed_int *room = room_for(0, (quick ? 1 : 2) * sizeof *room, count, 1);
  void (*sorts)(void *, T_List_Int, bool, bool, int (*)(void *, void *)) = order_placed_item;
  if (whole) {
    for (int64_t i = 0; i < count; i++) {
      int64_t key = whole(ITEM(list, of, i));
      room[i] = (placed_int){largest_first ? ~key : key, i};
    }
    sorts = order_placed_int;
  } else if (real) {
    for (int64_t i = 0; i < count; i++) {
      double key = real(ITEM(list, of, i));
      ((placed_float *)room)[i] = (placed_float){largest_first ? -key : key, i};
    }
    sorts = order_placed_float;
  } else if (by == order_at_Text) {
    for (int64_t i = 0; i < count; i++) ((placed_text *)room)[i] = (placed_text){*(text **)ITEM(list, of, i), i};
    sorts = order_placed_text;
  } else {
    for (int64_t i = 0; i < count; i++) ((placed_item *)room)[i] = (placed_item){ITEM(list, of, i), i};
  }
  sorts(room, made, largest_first, quick, by);
  free(room);
  return made;
}
//// any_list_wide
/* A big list that Python gave, which is the program's from here on where it holds the
   same kind of number. Others become the program's kind where that loses nothing. Gives
   the list written out where it does not fit, and nothing where it is no such list.
   @spec PY-019 */
static bool any_list_wide(const facts *of, void (*end)(head *), json_from *from, any_list **to, text **written, bool is_float, bool is_signed) {
  int64_t count, each = of->size;
  char kind[3];
  head *whole = far_take_wide(from, &count, kind);
  *written = 0;
  if (!whole) return false;
  const char *items = (char *)whole + WIDE_HEAD;
  if (kind[1] - '0' == each && *kind == (is_float ? 'f' : is_signed ? 'i' : 'u')) {
    any_list *made = (any_list *)whole;
    *made = (any_list){{1, end}, count, count};
    return *to = made, true;
  }
  bool fits = *kind == 'b' ? false : *kind != 'f' ? kind[1] != '8' || *kind == 'i' : is_float && each == 8;
  any_list *made = any_list_room(of, end, fits ? count : 0);
  for (int64_t i = 0; fits && i < count; i++) {
    void *item = ITEM(made, of, i);
    if (*kind == 'f') *(double *)item = ((float *)items)[i];
    else {
      int64_t n = far_wide_whole(items, kind, i);
      if (is_float) {
        if (each == 8) *(double *)item = n;
        else *(float *)item = n;
        fits = n < INT64_C(1) << 53 && n > -(INT64_C(1) << 53) && (each == 8 || (int64_t)*(float *)item == n);
      } else {
        int bits = each * 8 - is_signed;
        memcpy(item, &n, each);
        fits = is_signed ? bits == 63 || (n >= -(INT64_C(1) << bits) && n < INT64_C(1) << bits) : n >= 0 && (bits == 64 || n < INT64_C(1) << bits);
      }
    }
  }
  if (fits) return drop(whole), made->count = count, *to = made, true;
  drop(made);
  *written = far_wide_text(whole, count, kind);
  return false;
}
//// any_map_end
static void any_map_end(head *it, const map_facts *of) {
  any_map *map = (any_map *)it;
  for (int64_t i = 0; i < map->used; i++) {
    entry *at = ENTRY(map, of, i);
    if (!at->live) continue;
    if (of->key->drop) of->key->drop(KEY_IN(at, of));
    if (of->value->drop) of->value->drop(VALUE_IN(at, of));
  }
  free(map->entries);
  free(map->index);
  free(map);
}
//// any_map_room
/* A map keeps its entries in the order they were added. The index holds, for the
   hash of each key, the entry's number and 1.
   @spec DATA-024 */
static any_map *any_map_room(const map_facts *of, int64_t room) {
  any_map *map = make(sizeof *map, of->end);
  map->count = map->used = 0;
  map->room = room;
  map->slots = 8;
  while (map->slots * 3 / 4 < room) map->slots *= 2;
  map->entries = room ? room_for(0, of->each, room, 0) : 0;
  map->index = room_for(0, sizeof(int64_t), map->slots, 0);
  memset(map->index, 0, map->slots * sizeof(int64_t));
  return map;
}
//// any_map_copy
/* A copy with room for more, without what was removed. */
static any_map *any_map_copy(const map_facts *of, any_map *map, int64_t more) {
  any_map *copy = any_map_room(of, more ? roomy(map->count + more) : map->count);
  bool own = alone(map);
  for (int64_t i = 0; i < map->used; i++) {
    entry *from = ENTRY(map, of, i), *to = ENTRY(copy, of, copy->used);
    if (!from->live) continue;
    int64_t slot = from->hash & (copy->slots - 1);
    while (copy->index[slot]) slot = (slot + 1) & (copy->slots - 1);
    memcpy(to, from, of->each);
    copy->index[slot] = ++copy->used;
    if (own) continue;
    if (of->key->keep) of->key->keep(KEY_IN(to, of));
    if (of->value->keep) of->value->keep(VALUE_IN(to, of));
  }
  copy->count = copy->used;
  if (own) map->used = 0;
  drop(map);
  return copy;
}
//// any_map_find
/* The number of a key's entry, or -1. */
static inline WITHIN int64_t any_map_find(const map_facts *of, any_map *map, const void *key, uint64_t hash) {
  for (int64_t slot = hash & (map->slots - 1); map->index[slot]; slot = (slot + 1) & (map->slots - 1)) {
    int64_t at = map->index[slot] - 1;
    entry *it = ENTRY(map, of, at);
    if (it->live && it->hash == hash && of->same(KEY_IN(it, of), key)) return at;
  }
  return -1;
}
//// any_map_put
static inline WITHIN any_map *any_map_put(const map_facts *of, any_map *map, const void *key, uint64_t hash, const void *value) {
  int64_t at = any_map_find(of, map, key, hash);
  if (!alone(map) || (at < 0 && map->used == map->room)) {
    map = any_map_copy(of, map, at < 0);
    if (at >= 0) at = any_map_find(of, map, key, hash);
  }
  if (at >= 0) {
    void *place = VALUE_IN(ENTRY(map, of, at), of);
    if (of->value->drop) of->value->drop(place);
    if (of->key->drop) of->key->drop(key);
    memcpy(place, value, of->value->size);
    return map;
  }
  int64_t slot = hash & (map->slots - 1);
  while (map->index[slot]) slot = (slot + 1) & (map->slots - 1);
  entry *it = ENTRY(map, of, map->used);
  it->hash = hash;
  it->live = true;
  memcpy(KEY_IN(it, of), key, of->key->size);
  memcpy(VALUE_IN(it, of), value, of->value->size);
  map->index[slot] = ++map->used;
  map->count++;
  return map;
}
//// any_map_own
/* The number of a key's entry in a map that nothing else holds from here on, or -1. */
static int64_t any_map_own(const map_facts *of, any_map **from, const void *key, uint64_t hash) {
  int64_t at = any_map_find(of, *from, key, hash);
  if (at < 0 || alone(*from)) return at;
  *from = any_map_copy(of, *from, 0);
  return any_map_find(of, *from, key, hash);
}
//// any_map_remove
static any_map *any_map_remove(const map_facts *of, any_map *map, const void *key, uint64_t hash) {
  int64_t at = any_map_own(of, &map, key, hash);
  if (at < 0) return map;
  entry *it = ENTRY(map, of, at);
  it->live = false;
  map->count--;
  if (of->key->drop) of->key->drop(KEY_IN(it, of));
  if (of->value->drop) of->value->drop(VALUE_IN(it, of));
  return map;
}
