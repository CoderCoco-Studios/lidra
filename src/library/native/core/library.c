//// int_div
static inline int64_t int_div(int64_t a, int64_t by) { return by == -1 ? (int64_t)-(uint64_t)a : a / by; }
//// int_rem
static inline int64_t int_rem(int64_t a, int64_t by) { return by == -1 ? 0 : a % by; }
//// int_power
static int64_t int_power(int64_t n, int64_t by, const site *at) {
  int64_t made = 1;
  if (by < 0) bug(at, at->code, " has no whole answer, because its power is below zero");
  for (; by; by >>= 1) {
    if (by & 1) made = int_multiply(made, n, at);
    if (by > 1) n = int_multiply(n, n, at);
  }
  return made;
}
//// int_and
static inline int64_t int_and(int64_t a, int64_t b) { return a & b; }
//// int_or
static inline int64_t int_or(int64_t a, int64_t b) { return a | b; }
//// int_xor
static inline int64_t int_xor(int64_t a, int64_t b) { return a ^ b; }
//// int_not
static inline int64_t int_not(int64_t a) { return ~a; }
//// int_shifts
static inline void int_shifts(int64_t by, const site *at) {
  if (by < 0 || by > 63) bug(at, at->code, " moves the bits of an Int by less than 0 or more than 63 places");
}
//// int_left
static inline int64_t int_left(int64_t n, int64_t by, const site *at) { return int_shifts(by, at), (int64_t)((uint64_t)n << by); }
//// int_right
static inline int64_t int_right(int64_t n, int64_t by, const site *at) { return int_shifts(by, at), n >> by; }
//// int_plus
static T_Option_Int int_plus(int64_t a, int64_t b) {
  T_Option_Int made = {0};
  made.has = !__builtin_add_overflow(a, b, &made.value);
  return made;
}
//// int_minus
static T_Option_Int int_minus(int64_t a, int64_t b) {
  T_Option_Int made = {0};
  made.has = !__builtin_sub_overflow(a, b, &made.value);
  return made;
}
//// int_times
static T_Option_Int int_times(int64_t a, int64_t b) {
  T_Option_Int made = {0};
  made.has = !__builtin_mul_overflow(a, b, &made.value);
  return made;
}
//// decimal_checked
static T_Option_Decimal decimal_checked(decimal made) {
  bool too_big = overflowed;
  overflowed = false;
  return (T_Option_Decimal){!too_big, made};
}
//// decimal_plus
static T_Option_Decimal decimal_plus(decimal a, decimal b) { return decimal_checked(add(a, b, 0)); }
//// decimal_minus
static T_Option_Decimal decimal_minus(decimal a, decimal b) { return decimal_checked(subtract(a, b, 0)); }
//// decimal_times
static T_Option_Decimal decimal_times(decimal a, decimal b) { return decimal_checked(multiply(a, b, 0)); }
//// decimal_div
/* How many whole times one number goes into another. */
static decimal decimal_div(decimal a, decimal by, const site *at) {
  decimal n = divide(a, by, at);
  if (n.power >= 0) return n;
  return tidy(n.power <= -DIGITS ? 0 : n.digits / ten(-n.power), 0, n.minus);
}
//// decimal_rem
static decimal decimal_rem(decimal a, decimal by, const site *at) {
  if (!a.digits) return a;
  /* Takes away as many of the largest pieces as fit, the way long division does. */
  wide left = a.digits, whole = by.digits;
  int power = a.power;
  if (power < by.power) {
    int apart = by.power - power;
    if (apart + length(whole) > 38) return a;
    whole *= ten(apart);
    return tidy(left % whole, power, a.minus);
  }
  left %= whole;
  while (power > by.power && left) {
    int step = 38 - length(left);
    if (step > power - by.power) step = power - by.power;
    left = left * ten(step) % whole;
    power -= step;
  }
  return tidy(left, by.power, a.minus);
}
//// decimal_round
static decimal decimal_round(decimal n, int64_t places) {
  return places > -SMALLEST ? n : rounded(n, places < -LARGEST ? -LARGEST - 1 : (int)places);
}
//// decimal_to_text
/* @spec TYPE-004 */
static text *decimal_to_text(decimal n, int64_t places) {
  n = decimal_round(n, places);
  text *made = text_add_decimal(text_room(0), n);
  int64_t shown = n.power < 0 ? -n.power : 0;
  if (places > shown && !shown) made = text_say(made, ".");
  for (; shown < places; shown++) made = text_say(made, "0");
  return made;
}
//// float_near
static bool float_near(double a, double other, double within) { return fabs(a - other) <= within; }
//// text_to_int
static T_Option_Int text_to_int(text *what) {
  T_Option_Int made = {0};
  int64_t from = 0, end = what->size, n = 0;
  while (from < end && is_space(what->at[from]) && what->at[from] != '\n') from++;
  while (from < end && is_space(what->at[end - 1]) && what->at[end - 1] != '\n') end--;
  bool minus = from < end && what->at[from] == '-';
  if (minus) from++;
  if (from == end) return made;
  for (; from < end; from++) {
    char letter = what->at[from];
    if (letter < '0' || letter > '9') return made;
    if (__builtin_mul_overflow(n, 10, &n) || __builtin_sub_overflow(n, letter - '0', &n)) return made;
  }
  if (!minus && n == INT64_MIN) return made;
  return (T_Option_Int){true, minus ? n : -n};
}
//// text_to_decimal
static T_Option_Decimal text_to_decimal(text *what) {
  T_Option_Decimal made = {0};
  made.has = read_decimal(what->at, what->size, &made.value);
  return made;
}
//// letter_at
/* The Unicode number of the letter here, and how many bytes it takes. */
static int letter_at(text *what, int64_t at, int *size) {
  const unsigned char *from = (const unsigned char *)what->at + at;
  if (from[0] < 0x80) return *size = 1, from[0];
  if (from[0] < 0xe0) return *size = 2, (from[0] & 0x1f) << 6 | (from[1] & 0x3f);
  if (from[0] < 0xf0) return *size = 3, (from[0] & 0x0f) << 12 | (from[1] & 0x3f) << 6 | (from[2] & 0x3f);
  return *size = 4, (from[0] & 0x07) << 18 | (from[1] & 0x3f) << 12 | (from[2] & 0x3f) << 6 | (from[3] & 0x3f);
}
//// text_put_letter
static text *text_put_letter(text *to, int letter) {
  char at[4];
  if (letter < 0x80) return at[0] = letter, text_put(to, at, 1);
  int size = letter < 0x800 ? 2 : letter < 0x10000 ? 3 : 4;
  for (int i = size - 1; i > 0; i--, letter >>= 6) at[i] = 0x80 | (letter & 0x3f);
  at[0] = (size == 2 ? 0xc0 : size == 3 ? 0xe0 : 0xf0) | letter;
  return text_put(to, at, size);
}
//// FIND_RANGE
#define FIND_RANGE(table, letter, found) \
  for (int low = 0, high = sizeof table / sizeof *table; low < high;) { \
    int middle = (low + high) / 2; \
    if (letter > table[middle].end) low = middle + 1; \
    else if (letter < table[middle].from) high = middle; \
    else { found = middle; break; } \
  }
//// kind_of_letter
enum { CR = 1, LF, CONTROL, EXTEND, JOINER, FLAG, PREPEND, SPACING, L, V, T, LV, LVT, PICTURE, CONSONANT };
static int kind_of_letter(int letter) {
  if (letter >= 0x20 && letter < 0x7f) return 0;
  if (letter >= 0xac00 && letter <= 0xd7a3) return (letter - 0xac00) % 28 ? LVT : LV;
  int found = -1;
  FIND_RANGE(kinds, letter, found)
  return found < 0 ? 0 : kinds[found].kind;
}
//// character_end
/* Where the character that starts here ends, as a reader sees it.
   @spec TYPE-020 */
static int64_t character_end(text *what, int64_t at) {
  int size, letter = letter_at(what, at, &size), before = kind_of_letter(letter), flags = before == FLAG;
  bool picture = before == PICTURE, indic = before == CONSONANT, linked = false;
  for (at += size; at < what->size; at += size) {
    letter = letter_at(what, at, &size);
    int kind = kind_of_letter(letter);
    if (before == CR ? kind != LF : before == LF || before == CONTROL || kind == CR || kind == LF || kind == CONTROL) return at;
    if (before != CR) {
      bool goes_on = kind == EXTEND || kind == JOINER || kind == SPACING || before == PREPEND
        || (before == L && (kind == L || kind == V || kind == LV || kind == LVT))
        || ((before == LV || before == V) && (kind == V || kind == T)) || ((before == LVT || before == T) && kind == T)
        || (before == JOINER && picture && kind == PICTURE) || (before == FLAG && kind == FLAG && flags % 2)
        || (indic && linked && kind == CONSONANT);
      if (!goes_on) return at;
    }
    /* Pictures joined by a joiner are one, with marks allowed before it. */
    if (kind == PICTURE) picture = true;
    else if (kind != EXTEND && kind != JOINER) picture = false;
    if (kind == CONSONANT) indic = true, linked = false;
    else if (indic) {
      int joiner = -1;
      FIND_RANGE(joiners, letter, joiner)
      bool links = letter == 0x94d || letter == 0x9cd || letter == 0xacd || letter == 0xb4d || letter == 0xc4d || letter == 0xd4d;
      if (links) linked = true;
      else if (joiner < 0 && kind != JOINER) indic = false;
    }
    if (kind == FLAG) flags++;
    before = kind;
  }
  return at;
}
//// text_characters
static T_List_Text text_characters(text *what) {
  T_List_Text made = list_room_Text(what->size);
  for (int64_t at = 0; at < what->size;) {
    int64_t end = character_end(what, at);
    made->items[made->count++] = text_of(what->at + at, end - at);
    at = end;
  }
  return made;
}
//// text_bytes
static text *text_bytes(text *what) { return keep(what), what; }
//// bytes_count
static int64_t bytes_count(text *what) { return what->size; }
//// text_lowercase
static text *text_lowercase(text *what) {
  text *made = text_room(what->size);
  int size;
  for (int64_t at = 0; at < what->size; at += size) {
    int letter = letter_at(what, at, &size), row = -1;
    FIND_RANGE(smaller, letter, row)
    if (row >= 0 && (letter - smaller[row].from) % smaller[row].step == 0) letter += smaller[row].by;
    made = text_put_letter(made, letter);
  }
  return made;
}
//// text_words
/* Runs of letters and digits, with the marks on them and an apostrophe between. */
static T_List_Text text_words(text *what) {
  T_List_Text made = list_room_Text(0);
  int64_t from = -1, end = 0;
  int size;
  for (int64_t at = 0; at < what->size; at += size) {
    int letter = letter_at(what, at, &size), row = -1;
    FIND_RANGE(word_letters, letter, row)
    bool part = row >= 0 || (from >= 0 && kind_of_letter(letter) == EXTEND);
    if (part) {
      if (from < 0) from = at;
      end = at + size;
    } else if (from >= 0 && !((letter == '\'' || letter == 0x2019) && end == at)) {
      made = list_add_Text(made, text_of(what->at + from, end - from));
      from = -1;
    }
  }
  return from < 0 ? made : list_add_Text(made, text_of(what->at + from, end - from));
}
//// text_lines
static T_List_Text text_lines(text *what) {
  T_List_Text made = list_room_Text(0);
  for (int64_t at = 0; at < what->size;) {
    int64_t end = found(what, at, "\n", 1), next = end + 1;
    if (end < 0) end = next = what->size;
    if (end > at && what->at[end - 1] == '\r' && next > end) end--;
    made = list_add_Text(made, text_of(what->at + at, end - at));
    at = next;
  }
  return made;
}
//// text_split
static T_List_Text text_split(text *what, text *by) {
  if (!by->size) return text_characters(what);
  T_List_Text made = list_room_Text(0);
  for (int64_t at = 0;;) {
    int64_t end = found(what, at, by->at, by->size);
    if (end < 0) return list_add_Text(made, text_of(what->at + at, what->size - at));
    made = list_add_Text(made, text_of(what->at + at, end - at));
    at = end + by->size;
  }
}
//// text_contains
static bool text_contains(text *what, text *part) { return found(what, 0, part->at, part->size) >= 0; }
//// text_is_digit
static bool text_is_digit(text *what) {
  for (int64_t i = 0; i < what->size; i++)
    if (what->at[i] < '0' || what->at[i] > '9') return false;
  return what->size > 0;
}
//// text_is_empty
static inline bool text_is_empty(text *what) { return what->size == 0; }
//// text_trimmed
static text *text_trimmed(text *what) {
  int64_t from = 0, end = what->size;
  while (from < end && is_space(what->at[from])) from++;
  while (from < end && is_space(what->at[end - 1])) end--;
  if (end - from < what->size) return text_of(what->at + from, end - from);
  keep(what);
  return what;
}
//// list_join
static text *list_join(T_List_Text list, text *between) {
  text *made = text_room(0);
  for (int64_t i = 0; i < list->count; i++) {
    if (i) made = text_add(made, between);
    made = text_add(made, list->items[i]);
  }
  return made;
}
