//// json_step
/* One step down into a text: a field by its name, or an item by its place. */
typedef struct json_step { const struct json_step *above; const char *name; int64_t size, place; } json_step;
//// json_from
/* A text being read: what is left, the last key, and where in the value this is. */
typedef struct { const char *at, *end, *key, *key_end; const json_step *path; int names, deep; bool odd; } json_from;
//// json_to
/* How a value is written. */
typedef struct { bool tidy; int names, deep; const site *at; bool odd; } json_to;
//// JSON_DEEPEST
enum { JSON_DEEPEST = 500 };
//// json_place
/* Where the last reading went wrong, and why. */
static _Thread_local text *json_place;
//// json_reason
static _Thread_local text *json_reason;
//// json_where
static text *json_where(void) {
  text *made = json_place;
  return json_place = 0, made;
}
//// json_why
static text *json_why(void) {
  text *made = json_reason;
  return json_reason = 0, made;
}
//// json_path
static text *json_path(text *to, const json_step *step) {
  if (!step) return to;
  to = json_path(to, step->above);
  if (step->name) return text_put(to->size ? text_say(to, ".") : to, step->name, step->size);
  return text_say(text_add_int(text_say(to, "["), step->place), "]");
}
//// json_fail
/* @spec JSON-011 */
static bool json_fail(json_from *from, text *why) {
  drop(json_place);
  drop(json_reason);
  json_place = json_path(text_room(32), from->path);
  if (!json_place->size) json_place = text_say(json_place, "the top");
  json_reason = why;
  return false;
}
//// json_say
static bool json_say(json_from *from, const char *why) { return json_fail(from, text_of(why, strlen(why))); }
//// json_lost
/* Something wrong with a field that is not there, or is there twice. */
static bool json_lost(json_from *from, const char *name, int64_t size, const char *why) {
  const json_step *above = from->path;
  json_step step = {above, name, size, 0};
  from->path = &step;
  json_say(from, why);
  from->path = above;
  return false;
}
//// json_next
/* The next letter that is not a space, or -1 at the end. */
static inline int json_next(json_from *from) {
  while (from->at < from->end && is_space(*from->at)) from->at++;
  return from->at < from->end ? (unsigned char)*from->at : -1;
}
//// json_ends
/* Whether a word or number ends here. */
static inline bool json_ends(const char *at, const char *end) { return at == end || is_space(*at) || strchr(",:[]{}\"", *at); }
//// json_word
static bool json_word(json_from *from, const char *word) {
  int64_t size = strlen(word);
  json_next(from);
  if (from->end - from->at < size || memcmp(from->at, word, size) || !json_ends(from->at + size, from->end)) return false;
  from->at += size;
  return true;
}
//// json_null
static bool json_null(json_from *from) { return json_word(from, "null"); }
//// json_seen
/* Says what stands here, cut short if it is long. */
static text *json_seen(text *to, json_from *from) {
  enum { MOST = 40 };
  const char *at = from->at, *end = at;
  if (*at == '"') {
    for (end++; end < from->end && *end != '"' && *end != '\n'; end++)
      if (*end == '\\' && end + 1 < from->end) end++;
    if (end < from->end && *end == '"') end++;
  } else {
    while (!json_ends(end, from->end)) end++;
    if (end == at) end++;
  }
  if (end - at <= MOST) return text_put(to, at, end - at);
  end = at + MOST;
  while ((*end & 0xc0) == 0x80) end--;
  return text_say(text_put(to, at, end - at), "...");
}
//// json_wrong
/* What stands here is not what its type asks for. */
static bool json_wrong(json_from *from, const char *what) {
  int next = json_next(from);
  if (next < 0) return json_say(from, "the text ends too soon");
  if (json_null(from)) return json_say(from, "it is missing");
  text *why = text_room(64);
  why = next == '{' ? text_say(why, "an object") : next == '[' ? text_say(why, "a list") : json_seen(why, from);
  return json_fail(from, text_say(text_say(why, " is not "), what));
}
//// json_open
/* @spec JSON-014 */
static bool json_open(json_from *from, char letter, const char *what) {
  if (json_next(from) != letter) return json_wrong(from, what);
  from->at++;
  return ++from->deep <= JSON_DEEPEST || json_say(from, "it is more than 500 deep");
}
//// json_more
/* Whether another item or field comes: 1, 0 at the end, or -1 if neither can be. */
static int json_more(json_from *from, char close, int64_t count) {
  int next = json_next(from);
  if (next == close) return from->at++, from->deep--, 0;
  if (!count) return 1;
  if (next == ',') return from->at++, 1;
  return json_wrong(from, close == ']' ? "a , or a ]" : "a , or a }"), -1;
}
//// json_after
static bool json_after(json_from *from) {
  if (json_next(from) < 0) return true;
  return json_fail(from, json_seen(text_say(text_room(64), "more follows the end: "), from));
}
//// json_hex
static int json_hex(const char *at, const char *end) {
  int made = 0;
  if (end - at < 4) return -1;
  for (int i = 0; i < 4; i++) {
    int digit = hex_digit(at[i]);
    if (digit < 0) return -1;
    made = made << 4 | digit;
  }
  return made;
}
//// json_letters
static bool json_letters(json_from *from, text **to) {
  if (json_next(from) != '"') return json_wrong(from, "a text");
  const char *at = from->at + 1, *end = from->end;
  text *made = text_room(16);
  while (true) {
    const char *start = at;
    while (at < end && *at != '"' && *at != '\\' && (unsigned char)*at >= 0x20) at++;
    made = text_put(made, start, at - start);
    if (at == end || (*at == '\\' && at + 1 == end)) return drop(made), json_say(from, "the text ends too soon");
    if (*at == '"') break;
    if (*at != '\\') return json_say(from, *at == '\n' ? "a line ends inside quotes" : "a letter that cannot be seen is inside quotes"), drop(made), false;
    static const char short_ones[] = "\"\\/bfnrt";
    const char *known = memchr(short_ones, at[1], sizeof short_ones - 1);
    if (known) {
      made = text_put(made, &"\"\\/\b\f\n\r\t"[known - short_ones], 1);
      at += 2;
      continue;
    }
    int letter = at[1] == 'u' ? json_hex(at + 2, end) : -1, size = 6;
    if (letter < 0) {
      text *why = text_put(text_room(32), at, 1);
      int64_t more = 1;
      while (at + 1 + more < end && (at[1 + more] & 0xc0) == 0x80) more++;
      drop(made);
      return json_fail(from, text_say(text_put(why, at + 1, more), " means nothing"));
    }
    if (letter >= 0xd800 && letter < 0xe000) {
      int low = letter < 0xdc00 && end - at >= 12 && at[6] == '\\' && at[7] == 'u' ? json_hex(at + 8, end) : -1;
      if (low < 0xdc00 || low >= 0xe000) return drop(made), json_fail(from, text_say(text_of(at, 6), " is half a letter"));
      letter = 0x10000 + ((letter - 0xd800) << 10) + (low - 0xdc00);
      size = 12;
    }
    made = text_put_letter(made, letter);
    at += size;
  }
  from->at = at + 1;
  *to = made;
  return true;
}
//// json_key
static bool json_key(json_from *from, text **to) {
  if (json_next(from) != '"') return json_wrong(from, "a field's name in quotes");
  from->key = from->at;
  if (!json_letters(from, to)) return false;
  from->key_end = from->at;
  if (json_next(from) == ':') return from->at++, true;
  drop(*to);
  return json_wrong(from, "a :");
}
//// json_is
static inline bool json_is(text *key, const char *name) { return (size_t)key->size == strlen(name) && memcmp(key->at, name, key->size) == 0; }
//// json_field_at
static int json_field_at(text *key, const char *const *names, int count) {
  for (int i = 0; i < count; i++)
    if (json_is(key, names[i])) return i;
  return -1;
}
//// json_number_end
/* Where the number here ends, or nothing if it is not one. */
static const char *json_number_end(json_from *from) {
#define DIGITS_HERE(at) (at < end && *at >= '0' && *at <= '9')
  json_next(from);
  const char *at = from->at, *end = from->end;
  if (at < end && *at == '-') at++;
  if (!DIGITS_HERE(at)) return 0;
  if (*at++ != '0') while (DIGITS_HERE(at)) at++;
  if (at < end && *at == '.') {
    if (at++, !DIGITS_HERE(at)) return 0;
    while (DIGITS_HERE(at)) at++;
  }
  if (at < end && (*at == 'e' || *at == 'E')) {
    at++;
    if (at < end && (*at == '+' || *at == '-')) at++;
    if (!DIGITS_HERE(at)) return 0;
    while (DIGITS_HERE(at)) at++;
  }
  return json_ends(at, end) ? at : 0;
#undef DIGITS_HERE
}
//// json_number_is
static bool json_number_is(json_from *from, const char *what) { return json_fail(from, text_say(json_seen(text_room(64), from), what)); }
//// json_decimal
/* @spec JSON-013 */
static bool json_decimal(json_from *from, decimal *to) {
  const char *end = json_number_end(from), *at = from->at;
  if (!end) return json_wrong(from, "a number");
  bool minus = *at == '-', point = false;
  wide digits = 0;
  int64_t count = 0, zeros = 0, power = 0;
  for (at += minus; at < end && *at != 'e' && *at != 'E'; at++) {
    if (*at == '.') {
      point = true;
      continue;
    }
    power -= point;
    if (*at == '0') {
      /* Zeros count only if another digit follows. */
      zeros += count > 0;
      continue;
    }
    count += zeros + 1;
    if (count > DIGITS) return json_number_is(from, " has over 34 digits");
    digits = digits * ten((int)zeros + 1) + (*at - '0');
    zeros = 0;
  }
  power += zeros;
  if (at < end) {
    bool below = *++at == '-';
    int64_t far = 0;
    for (at += *at == '-' || *at == '+'; at < end; at++) far = far > 1000000 ? far : far * 10 + (*at - '0');
    power += below ? -far : far;
  }
  if (digits && (power < SMALLEST || power + length(digits) - 1 > LARGEST)) return json_number_is(from, " is too big or too small");
  *to = tidy(digits, digits ? (int)power : 0, digits && minus);
  from->at = end;
  return true;
}
//// json_whole
/* A whole number as its size and whether it is below zero. */
static bool json_whole(json_from *from, uint64_t least, uint64_t most, bool *minus, uint64_t *to) {
  json_from before = *from;
  decimal n;
  if (!json_decimal(from, &n)) return false;
  *minus = n.minus;
  if (n.power < 0) return json_number_is(&before, " is not a whole number");
  uint64_t limit = n.minus ? least : most;
  if (n.digits && (length(n.digits) + n.power > 20 || n.digits * ten(n.power) > limit)) return json_number_is(&before, " is too big or too small");
  *to = n.digits ? (uint64_t)(n.digits * ten(n.power)) : 0;
  return true;
}
//// json_float
static bool json_float(json_from *from, double *to, bool small) {
  if ((from->names >= 3 || from->odd) && json_next(from) == '{') {
    static const struct { const char *said; double n; } odd[] = {{"{\"$float\":\"NaN\"}", NAN}, {"{\"$float\":\"Infinity\"}", INFINITY}, {"{\"$float\":\"-Infinity\"}", -INFINITY}};
    for (int i = 0; i < 3; i++)
      if (json_word(from, odd[i].said)) return *to = odd[i].n, true;
  }
  const char *end = json_number_end(from);
  if (!end) return json_wrong(from, "a number");
  text *digits = text_put(text_of(from->at, end - from->at), "", 1);
  *to = small ? strtof(digits->at, 0) : strtod(digits->at, 0);
  drop(digits);
  if (isinf(*to)) return json_number_is(from, " is too big or too small");
  from->at = end;
  return true;
}
//// json_bool
static bool json_bool(json_from *from, bool *to) {
  if (json_word(from, "true")) return *to = true;
  if (json_word(from, "false")) return *to = false, true;
  return json_wrong(from, "true or false");
}
//// json_said
/* A text that stands for something else, such as a date, if it does. */
static bool json_said(json_from *from, const char *start, text *said, bool fits, const char *what) {
  drop(said);
  if (fits) return true;
  from->at = start;
  return json_wrong(from, what);
}
//// json_skip
/* Reads past a value that nothing asks for.
   @spec JSON-012 */
static bool json_skip(json_from *from) {
  int next = json_next(from);
  if (next == '"') {
    text *letters;
    return json_letters(from, &letters) && (drop(letters), true);
  }
  if (next == '[') {
    if (!json_open(from, '[', "a list")) return false;
    const json_step *above = from->path;
    int more;
    for (int64_t i = 0; (more = json_more(from, ']', i)) > 0; i++) {
      json_step step = {above, 0, 0, i};
      from->path = &step;
      bool fine = json_skip(from);
      from->path = above;
      if (!fine) return false;
    }
    return !more;
  }
  if (next == '{') {
    if (!json_open(from, '{', "an object")) return false;
    T_Map_Text_Unit seen = 0;
    int more;
    for (int64_t i = 0; (more = json_more(from, '}', i)) > 0; i++) {
      text *key;
      if (json_key(from, &key) && json_other(from, key, &seen)) continue;
      drop(seen);
      return false;
    }
    drop(seen);
    return !more;
  }
  if (json_word(from, "true") || json_word(from, "false") || json_null(from)) return true;
  const char *end = json_number_end(from);
  if (!end) return json_wrong(from, "a value");
  return from->at = end, true;
}
//// json_other
/* Reads past a field that nothing asks for, which may still not be there twice. */
static bool json_other(json_from *from, text *key, T_Map_Text_Unit *seen) {
  if (!*seen) *seen = map_empty_Text_Unit();
  if (map_contains_Text_Unit(*seen, key)) return json_lost(from, key->at, key->size, "it is there twice"), drop(key), false;
  keep(key);
  *seen = map_add_Text_Unit(*seen, key);
  const json_step *above = from->path;
  json_step step = {above, key->at, key->size, 0};
  from->path = &step;
  bool fine = json_skip(from);
  from->path = above;
  drop(key);
  return fine;
}
//// json_any
/* @spec JSON-030 */
static bool json_any(json_from *from, T_Json *to) {
#define MADE(case, number, value) { struct Json__##case *made = make(sizeof *made, end_Json); made->tag = number, made->f0 = value; *to = (T_Json)made; return true; }
  int next = json_next(from), more;
  const json_step *above = from->path;
  if (next == '"') {
    text *letters;
    if (!json_letters(from, &letters)) return false;
    MADE(Words, 3, letters)
  }
  if (next == '[') {
    if (!json_open(from, '[', "a list")) return false;
    T_List_Json list = list_room_Json(0);
    for (int64_t i = 0; (more = json_more(from, ']', i)) > 0; i++) {
      T_Json item;
      json_step step = {above, 0, 0, i};
      from->path = &step;
      bool fine = json_any(from, &item);
      from->path = above;
      if (!fine) return drop(list), false;
      list = list_add_Json(list, item);
    }
    if (more) return drop(list), false;
    MADE(Items, 4, list)
  }
  if (next == '{') {
    if (!json_open(from, '{', "an object")) return false;
    T_Map_Text_Json map = map_empty_Text_Json();
    for (int64_t i = 0; (more = json_more(from, '}', i)) > 0; i++) {
      text *key;
      T_Json item;
      if (!json_key(from, &key)) return drop(map), false;
      json_step step = {above, key->at, key->size, 0};
      from->path = &step;
      bool fine = map_contains_Text_Json(map, key) ? json_say(from, "it is there twice") : json_any(from, &item);
      from->path = above;
      if (!fine) return drop(key), drop(map), false;
      map = map_put_Text_Json(map, key, item);
    }
    if (more) return drop(map), false;
    MADE(Fields, 5, map)
  }
  if (json_null(from)) return *to = &Json__Null, true;
  if (json_word(from, "true")) MADE(Flag, 1, true)
  if (json_word(from, "false")) MADE(Flag, 1, false)
  if (!json_number_end(from)) return json_wrong(from, "a value");
  decimal n;
  if (!json_decimal(from, &n)) return false;
  MADE(Number, 2, n)
#undef MADE
}
//// json_line
/* @spec JSON-004 */
static text *json_line(text *to, json_to *how) {
  if (!how->tidy) return to;
  to = text_say(to, "\n");
  for (int i = 0; i < how->deep; i++) to = text_put(to, "  ", 2);
  return to;
}
//// json_begin
static text *json_begin(text *to, json_to *how, const char *open) {
  if (++how->deep > JSON_DEEPEST) bug(how->at, how->at->code, " writes a value more than 500 deep, which JSON would not read back");
  return text_say(to, open);
}
//// json_part
static text *json_part(text *to, json_to *how, bool *any) {
  if (*any) to = text_put(to, ",", 1);
  *any = true;
  return json_line(to, how);
}
//// json_field
static text *json_field(text *to, json_to *how, bool *any, const char *name) {
  to = text_say(text_say(json_part(to, how, any), "\""), name);
  return text_say(to, how->tidy ? "\": " : "\":");
}
//// json_finish
static text *json_finish(text *to, json_to *how, const char *close, bool any) {
  how->deep--;
  return text_say(any ? json_line(to, how) : to, close);
}
//// json_quote
static text *json_quote(text *to, text *what) {
  to = text_put(to, "\"", 1);
  int64_t start = 0;
  for (int64_t i = 0; i < what->size; i++) {
    unsigned char letter = what->at[i];
    if (letter >= 0x20 && letter != '"' && letter != '\\') continue;
    to = text_put(to, what->at + start, i - start);
    start = i + 1;
    char code[8] = {'\\', letter, 0};
    if (letter < 0x20) {
      const char *known = letter ? strchr("\bb\ff\nn\rr\tt", letter) : 0;
      if (known) code[1] = known[1];
      else snprintf(code, sizeof code, "\\u%04x", letter);
    }
    to = text_say(to, code);
  }
  return text_put(text_put(to, what->at + start, what->size - start), "\"", 1);
}
//// json_quoted
/* The same for a text that nothing else needs. */
static text *json_quoted(text *to, text *what) {
  to = json_quote(to, what);
  drop(what);
  return to;
}
//// json_marked
/* The same, marked as what it is where a library in another language reads it. */
static text *json_marked(text *to, json_to *how, const char *mark, text *what) {
  if (how->names < 3) return json_quoted(to, what);
  to = text_say(text_say(text_say(to, "{\""), mark), "\":");
  return text_say(json_quoted(to, what), "}");
}
//// json_rich
/* The same, where only an engine with richer values asks for the mark. */
static text *json_rich(text *to, json_to *how, const char *mark, text *what) { return how->names >= 4 && *mark ? json_marked(to, how, mark, what) : json_quoted(to, what); }
//// json_number
/* @spec TYPE-043 */
static text *json_number(text *to, double n, bool small, json_to *how) {
  if ((how->names >= 3 || how->odd) && (isnan(n) || isinf(n))) return text_say(text_say(text_say(to, "{\"$float\":\""), isnan(n) ? "NaN" : n < 0 ? "-Infinity" : "Infinity"), "\"}");
  if (isnan(n) || isinf(n)) bug(how->at, ": ", "JSON has no way to write a Float that is not a number or is infinite");
  if (how->names < 3) return text_add_float(to, n, small);
  /* Python and Go tell 2.0 from 2, and all but JSON's own readers -0.0 from 0. */
  int64_t from = to->size;
  to = text_add_float(n == 0 && signbit(n) ? text_say(to, "-") : to, n, small);
  for (int64_t i = from; i < to->size; i++)
    if (to->at[i] == '.' || to->at[i] == 'e') return to;
  return text_say(to, ".0");
}
//// json_written
static text *json_written(text *to, T_Json it, json_to *how) {
  bool any = false;
  switch (it->tag) {
  case 1: return text_say(to, ((struct Json__Flag *)it)->f0 ? "true" : "false");
  case 2: return text_add_decimal(to, ((struct Json__Number *)it)->f0);
  case 3: return json_quote(to, ((struct Json__Words *)it)->f0);
  case 4: {
    T_List_Json list = ((struct Json__Items *)it)->f0;
    to = json_begin(to, how, "[");
    for (int64_t i = 0; i < list->count; i++) to = json_written(json_part(to, how, &any), list->items[i], how);
    return json_finish(to, how, "]", any);
  }
  case 5: {
    T_Map_Text_Json map = ((struct Json__Fields *)it)->f0;
    to = json_begin(to, how, "{");
    for (int64_t i = 0; i < map->used; i++) {
      if (!map->entries[i].live) continue;
      to = json_quote(json_part(to, how, &any), map->entries[i].key);
      to = json_written(text_say(to, how->tidy ? ": " : ":"), map->entries[i].value, how);
    }
    return json_finish(to, how, "}", any);
  }
  }
  return text_say(to, "null");
}
