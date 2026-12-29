//// int_size
static int64_t int_size(int64_t n, const site *at) { return n < 0 ? int_subtract(0, n, at) : n; }
//// int_within
static int64_t int_within(int64_t n, int64_t low, int64_t high) { return n < low ? low : n > high ? high : n; }
//// int_to_text
static text *int_to_text(int64_t n, int64_t places, bool grouped, int64_t base, const site *at) {
  if (base < 2 || base > 36) bug(at, at->code, " needs a base from 2 to 36");
  char digits[65];
  int count = 0;
  uint64_t left = n < 0 ? -(uint64_t)n : (uint64_t)n;
  do digits[sizeof digits - ++count] = "0123456789abcdefghijklmnopqrstuvwxyz"[left % base];
  while (left /= base);
  text *made = text_say(text_room(0), n < 0 ? "-" : "");
  made = text_put(made, digits + sizeof digits - count, count);
  if (places > 0) made = text_say(made, ".");
  for (; places > 0; places--) made = text_say(made, "0");
  return grouped ? text_grouped(made) : made;
}
//// text_grouped
/* A number's text with a comma between each three digits before the point. */
static text *text_grouped(text *plain) {
  int64_t from = plain->at[0] == '-', end = from;
  while (end < plain->size && plain->at[end] != '.') end++;
  text *made = text_put(text_room(plain->size + (end - from) / 3), plain->at, from);
  for (int64_t i = from; i < end; i++) {
    if (i > from && (end - i) % 3 == 0) made = text_say(made, ",");
    made = text_put(made, plain->at + i, 1);
  }
  made = text_put(made, plain->at + end, plain->size - end);
  drop(plain);
  return made;
}
//// text_to_int_of
static T_Option_Int text_to_int_of(text *what, int64_t base, const site *at) {
  if (base < 2 || base > 36) bug(at, at->code, " needs a base from 2 to 36");
  T_Option_Int made = {0};
  int64_t from = 0, end = what->size, n = 0;
  while (from < end && is_space(what->at[from])) from++;
  while (from < end && is_space(what->at[end - 1])) end--;
  bool minus = from < end && what->at[from] == '-';
  if (minus) from++;
  if (from == end) return made;
  for (; from < end; from++) {
    char letter = what->at[from];
    int digit = letter >= '0' && letter <= '9' ? letter - '0' : letter >= 'a' && letter <= 'z' ? letter - 'a' + 10 : letter >= 'A' && letter <= 'Z' ? letter - 'A' + 10 : 99;
    if (digit >= base || __builtin_mul_overflow(n, base, &n) || __builtin_sub_overflow(n, digit, &n)) return made;
  }
  if (!minus && n == INT64_MIN) return made;
  return (T_Option_Int){true, minus ? n : -n};
}
//// decimal_size
static decimal decimal_size(decimal n) { return n.minus = 0, n; }
//// decimal_within
static decimal decimal_within(decimal n, decimal low, decimal high) {
  return decimal_order(n, low) < 0 ? low : decimal_order(n, high) > 0 ? high : n;
}
//// decimal_whole
/* The nearest whole number that is not above the number, or not below it. */
static decimal decimal_whole(decimal n, bool below) {
  if (n.power >= 0) return n;
  wide whole = -n.power > DIGITS ? 0 : n.digits / ten(-n.power);
  return tidy(whole + (n.minus == below), 0, n.minus);
}
//// decimal_floor
static decimal decimal_floor(decimal n) { return decimal_whole(n, true); }
//// decimal_ceiling
static decimal decimal_ceiling(decimal n) { return decimal_whole(n, false); }
//// decimal_shown
static text *decimal_shown(decimal n, int64_t places, bool grouped) {
  text *made = decimal_to_text(n, places);
  return grouped ? text_grouped(made) : made;
}
//// decimal_sqrt
/* Long division's sister: each turn brings down two digits and finds one more of
   the root.
   @spec VAL-026 */
static decimal decimal_sqrt(decimal n, const site *at) {
  if (!n.digits) return n;
  if (n.minus) bug(at, at->code, " has no root, because it is below zero");
  if (n.power % 2) n.digits *= 10, n.power--;
  int pairs = (length(n.digits) + 1) / 2;
  wide root = 0, left = 0;
  for (int i = 1; i <= DIGITS + 1; i++) {
    left = left * 100 + (i <= pairs ? n.digits / ten(2 * (pairs - i)) % 100 : 0);
    int digit = 0;
    while ((20 * root + digit + 1) * (digit + 1) <= left) digit++;
    left -= (20 * root + digit) * digit;
    root = root * 10 + digit;
  }
  return nearest(root, left != 0, n.power / 2 + pairs - (DIGITS + 1) - 34, 0, at);
}
//// float_size
static double float_size(double n) { return fabs(n); }
//// float_within
static double float_within(double n, double low, double high) { return n < low ? low : n > high ? high : n; }
//// float_floor
static double float_floor(double n) { return floor(n); }
//// float_ceiling
static double float_ceiling(double n) { return ceil(n); }
//// float_sqrt
static double float_sqrt(double n) { return sqrt(n); }
//// float_round
static double float_round(double n, int64_t places) {
  if (!isfinite(n) || places > 1100) return n;
  if (places < -308) return 0;
  if (places < 0) {
    double part = 1;
    for (; places < 0; places++) part *= 10;
    return rint(n / part) * part;
  }
  char digits[1500];
  snprintf(digits, sizeof digits, "%.*f", (int)places, n);
  return strtod(digits, 0);
}
//// float_shown
static text *float_shown(double n, int64_t places, bool grouped) {
  char digits[1500];
  if (!isfinite(n)) return text_add_float(text_room(0), n, false);
  snprintf(digits, sizeof digits, "%.*f", (int)(places < 0 ? 0 : places > 1100 ? 1100 : places), float_round(n, places));
  text *made = text_say(text_room(0), digits);
  return grouped ? text_grouped(made) : made;
}
//// int_sum
static int64_t int_sum(T_List_Int list, const site *at) {
  int64_t made = 0;
  for (int64_t i = 0; i < list->count; i++) made = int_add(made, list->items[i], at);
  return made;
}
//// uint_sum
static uint64_t uint_sum(T_List_UInt64 list, const site *at) {
  uint64_t made = 0;
  for (int64_t i = 0; i < list->count; i++) made = uint_add(made, list->items[i], at);
  return made;
}
//// decimal_sum
static decimal decimal_sum(T_List_Decimal list, const site *at) {
  decimal made = {0};
  for (int64_t i = 0; i < list->count; i++) made = add(made, list->items[i], at);
  return made;
}
//// text_uppercase
static text *text_uppercase(text *what) {
  text *made = text_room(what->size);
  int size;
  for (int64_t at = 0; at < what->size; at += size) {
    int letter = letter_at(what, at, &size), row = -1, apart = -1;
    FIND_RANGE(larger_apart, letter, apart)
    if (apart >= 0) {
      for (int i = 0; i < 3 && larger_apart[apart].letters[i]; i++) made = text_put_letter(made, larger_apart[apart].letters[i]);
      continue;
    }
    FIND_RANGE(larger, letter, row)
    if (row >= 0 && (letter - larger[row].from) % larger[row].step == 0) letter += larger[row].by;
    made = text_put_letter(made, letter);
  }
  return made;
}
//// text_starts_with
static bool text_starts_with(text *what, text *part) { return starts(what, part->at, part->size); }
//// text_ends_with
static bool text_ends_with(text *what, text *part) { return finishes(what, 0, part->at, part->size); }
//// text_is_letter
static bool text_is_letter(text *what) {
  int size;
  for (int64_t at = 0; at < what->size; at += size) {
    int letter = letter_at(what, at, &size), row = -1, number = -1;
    FIND_RANGE(word_letters, letter, row)
    FIND_RANGE(number_letters, letter, number)
    if ((row < 0 || number >= 0) && !(at && kind_of_letter(letter) == EXTEND)) return false;
  }
  return what->size > 0;
}
//// text_is_space
static bool text_is_space(text *what) {
  int size;
  for (int64_t at = 0; at < what->size; at += size) {
    int letter = letter_at(what, at, &size);
    if (!(letter == ' ' || (letter >= 9 && letter <= 13) || letter == 0x85 || letter == 0xa0 || letter == 0x1680 || (letter >= 0x2000 && letter <= 0x200a)
      || letter == 0x2028 || letter == 0x2029 || letter == 0x202f || letter == 0x205f || letter == 0x3000)) return false;
  }
  return what->size > 0;
}
//// text_replace
static text *text_replace(text *what, text *each, text *with) {
  text *made = text_room(what->size);
  for (int64_t at = 0;;) {
    int64_t end = each->size ? found(what, at, each->at, each->size) : -1;
    if (end < 0) return text_put(made, what->at + at, what->size - at);
    made = text_add(text_put(made, what->at + at, end - at), with);
    at = end + each->size;
  }
}
//// text_after
static T_Option_Text text_after(text *what, text *part) {
  int64_t at = found(what, 0, part->at, part->size);
  if (at < 0) return (T_Option_Text){0};
  return (T_Option_Text){true, text_of(what->at + at + part->size, what->size - at - part->size)};
}
//// text_before
static T_Option_Text text_before(text *what, text *part) {
  int64_t at = found(what, 0, part->at, part->size);
  if (at < 0) return (T_Option_Text){0};
  return (T_Option_Text){true, text_of(what->at, at)};
}
//// character_count
static int64_t character_count(text *what) {
  int64_t count = 0;
  for (int64_t at = 0; at < what->size; at = character_end(what, at)) count++;
  return count;
}
//// text_padding
/* As many characters as a text is short of, from another one over and over. */
static text *text_padding(text *made, text *what, int64_t to, text *with) {
  int64_t missing = with->size ? to - character_count(what) : 0;
  for (int64_t at = 0; missing > 0; missing--) {
    int64_t end = character_end(with, at);
    made = text_put(made, with->at + at, end - at);
    at = end < with->size ? end : 0;
  }
  return made;
}
//// text_padded
static text *text_padded(text *what, int64_t to, text *with) { return text_add(text_padding(text_room(what->size), what, to, with), what); }
//// text_padded_end
static text *text_padded_end(text *what, int64_t to, text *with) { return text_padding(text_add(text_room(what->size), what), what, to, with); }
//// bytes_get
static T_Option_UInt8 bytes_get(text *what, int64_t at) {
  if (at < 0 || at >= what->size) return (T_Option_UInt8){0};
  return (T_Option_UInt8){true, (uint8_t)what->at[at]};
}
//// bytes_take
static text *bytes_take(text *what, int64_t most) { return text_of(what->at, most < 0 ? 0 : most > what->size ? what->size : most); }
//// bytes_drop
static text *bytes_drop(text *what, int64_t few) {
  if (few < 0) few = 0;
  if (few > what->size) few = what->size;
  return text_of(what->at + few, what->size - few);
}
//// bytes_joined
static text *bytes_joined(text *what, text *other) { return text_add(text_add(text_room(what->size + other->size), what), other); }
//// bytes_from_list
/* @spec VAL-047 */
static text *bytes_from_list(T_List_Int list, const site *at) {
  text *made = text_room(list->count);
  for (int64_t i = 0; i < list->count; i++) {
    int64_t byte = list->items[i];
    if (byte < 0 || byte > 255) raised(at, "%s%s is given %lld, and a byte is a number from 0 to 255", at->where, at->code, (long long)byte);
    made->at[made->size++] = (char)byte;
  }
  return made;
}
//// number_size
static void number_size(int64_t size, const site *at) {
  if (size < 1 || size > 8) raised(at, "%s%s is given size %lld, and a number takes 1 to 8 bytes", at->where, at->code, (long long)size);
}
//// bytes_from_number
/* The first case of the order is Big.
   @spec VAL-048 */
static text *bytes_from_number(int64_t number, int64_t size, T_ByteOrder order, const site *by) {
  number_size(size, by);
  if (size < 8 && (number < -(1ll << (size * 8 - 1)) || number >= 1ll << size * 8))
    raised(by, "%s%s is given %lld, which does not fit in %lld byte%s", by->where, by->code, (long long)number, (long long)size, size == 1 ? "" : "s");
  text *made = text_room(size);
  made->size = size;
  for (int64_t i = 0; i < size; i++) made->at[order == 0 ? size - 1 - i : i] = (char)((uint64_t)number >> i * 8);
  return made;
}
//// bytes_number
/* @spec VAL-049 */
static T_Option_Int bytes_number(text *what, int64_t at, int64_t size, T_ByteOrder order, bool is_signed, const site *by) {
  number_size(size, by);
  if (at < 0 || at > what->size - size) return (T_Option_Int){0};
  uint64_t number = 0;
  for (int64_t i = 0; i < size; i++) number = number << 8 | (unsigned char)what->at[order == 0 ? at + i : at + size - 1 - i];
  int unused = 64 - (int)size * 8;
  if (is_signed) return (T_Option_Int){true, (int64_t)(number << unused) >> unused};
  if (number > INT64_MAX) return (T_Option_Int){0};
  return (T_Option_Int){true, (int64_t)number};
}
//// bytes_text
static T_Option_Text bytes_text(text *what) {
  if (!is_text(what)) return (T_Option_Text){0};
  keep(what);
  return (T_Option_Text){true, what};
}
//// bytes_to_hex
static text *bytes_to_hex(text *what) {
  text *made = text_room(what->size * 2);
  for (int64_t i = 0; i < what->size; i++) {
    unsigned char byte = what->at[i];
    made = text_put(made, (char[]){"0123456789abcdef"[byte >> 4], "0123456789abcdef"[byte & 15]}, 2);
  }
  return made;
}
//// hex_digit
static int hex_digit(char letter) {
  if (letter >= '0' && letter <= '9') return letter - '0';
  letter |= 32;
  return letter >= 'a' && letter <= 'f' ? letter - 'a' + 10 : -1;
}
//// hex_to_bytes
static T_Option_Bytes hex_to_bytes(text *what) {
  text *made = text_room(what->size / 2);
  bool whole = what->size % 2 == 0;
  for (int64_t i = 0; whole && i < what->size; i += 2) {
    int high = hex_digit(what->at[i]), low = hex_digit(what->at[i + 1]);
    whole = high >= 0 && low >= 0;
    if (whole) made = text_put(made, (char[]){(char)(high << 4 | low)}, 1);
  }
  if (whole) return (T_Option_Bytes){true, made};
  drop(made);
  return (T_Option_Bytes){0};
}
//// base64_letters
static const char base64_letters[] = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
//// bytes_to_base64
static text *bytes_to_base64(text *what) {
  text *made = text_room((what->size + 2) / 3 * 4);
  for (int64_t i = 0; i < what->size; i += 3) {
    int64_t count = what->size - i > 3 ? 3 : what->size - i;
    uint32_t bits = 0;
    for (int64_t k = 0; k < 3; k++) bits = bits << 8 | (k < count ? (unsigned char)what->at[i + k] : 0);
    char four[4];
    for (int k = 0; k < 4; k++) four[k] = k <= count ? base64_letters[bits >> (18 - 6 * k) & 63] : '=';
    made = text_put(made, four, 4);
  }
  return made;
}
//// base64_to_bytes
/* Each group of bytes has one way to be written, so any other is refused. */
static T_Option_Bytes base64_to_bytes(text *what) {
  text *made = text_room(what->size / 4 * 3);
  bool whole = what->size % 4 == 0;
  for (int64_t i = 0; whole && i < what->size; i += 4) {
    uint32_t bits = 0;
    int count = 4;
    if (i + 4 == what->size) while (count > 2 && what->at[i + count - 1] == '=') count--;
    for (int k = 0; k < 4; k++) {
      const char *found = k < count && what->at[i + k] ? strchr(base64_letters, what->at[i + k]) : 0;
      if (k < count && !found) whole = false;
      bits = bits << 6 | (found ? (uint32_t)(found - base64_letters) : 0);
    }
    if (count < 4 && bits & (count == 3 ? 0xff : 0xffff)) whole = false;
    if (whole) made = text_put(made, (char[]){(char)(bits >> 16), (char)(bits >> 8), (char)bits}, count - 1);
  }
  if (whole) return (T_Option_Bytes){true, made};
  drop(made);
  return (T_Option_Bytes){0};
}
//// sha_words
/* The first 32 bits after the point of the cube roots of the first 64 primes. */
static const uint32_t sha_words[64] = {
  0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
  0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
  0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
  0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
  0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
  0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
  0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
  0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
};
//// sha
typedef struct { uint32_t held[8]; unsigned char part[64]; uint64_t size; } sha;
//// sha_block
static void sha_block(sha *to, const unsigned char *at) {
#define TURNED(n, by) ((n) >> (by) | (n) << (32 - (by)))
  uint32_t words[64], h[8];
  for (int i = 0; i < 16; i++) words[i] = (uint32_t)at[i * 4] << 24 | at[i * 4 + 1] << 16 | at[i * 4 + 2] << 8 | at[i * 4 + 3];
  for (int i = 16; i < 64; i++) {
    uint32_t a = words[i - 15], b = words[i - 2];
    words[i] = words[i - 16] + (TURNED(a, 7) ^ TURNED(a, 18) ^ a >> 3) + words[i - 7] + (TURNED(b, 17) ^ TURNED(b, 19) ^ b >> 10);
  }
  memcpy(h, to->held, sizeof h);
  for (int i = 0; i < 64; i++) {
    uint32_t one = h[7] + (TURNED(h[4], 6) ^ TURNED(h[4], 11) ^ TURNED(h[4], 25)) + ((h[4] & h[5]) ^ (~h[4] & h[6])) + sha_words[i] + words[i];
    uint32_t two = (TURNED(h[0], 2) ^ TURNED(h[0], 13) ^ TURNED(h[0], 22)) + ((h[0] & h[1]) ^ (h[0] & h[2]) ^ (h[1] & h[2]));
    memmove(h + 1, h, 7 * sizeof *h);
    h[4] += one;
    h[0] = one + two;
  }
  for (int i = 0; i < 8; i++) to->held[i] += h[i];
#undef TURNED
}
//// sha_start
static sha sha_start(void) { return (sha){{0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19}}; }
//// sha_add
static void sha_add(sha *to, const void *from, int64_t size) {
  const unsigned char *at = from;
  while (size > 0) {
    int held = to->size % 64, more = size < 64 - held ? (int)size : 64 - held;
    memcpy(to->part + held, at, more);
    to->size += more, at += more, size -= more;
    if (held + more == 64) sha_block(to, to->part);
  }
}
//// sha_end
static void sha_end(sha *of, unsigned char made[32]) {
  uint64_t bits = of->size * 8;
  unsigned char size[8];
  for (int i = 0; i < 8; i++) size[i] = (unsigned char)(bits >> (56 - 8 * i));
  sha_add(of, "\x80", 1);
  while (of->size % 64 != 56) sha_add(of, "", 1);
  sha_add(of, size, 8);
  for (int i = 0; i < 32; i++) made[i] = (unsigned char)(of->held[i / 4] >> (24 - i % 4 * 8));
}
//// bytes_sha256
/* @spec VAL-043 */
static text *bytes_sha256(text *what) {
  sha all = sha_start();
  unsigned char made[32];
  sha_add(&all, what->at, what->size);
  sha_end(&all, made);
  return text_of((char *)made, 32);
}
//// bytes_sealed
/* HMAC, from RFC 2104. */
static text *bytes_sealed(text *what, text *key) {
  unsigned char inner[64] = {0}, outer[64], made[32];
  if (key->size > 64) {
    sha all = sha_start();
    sha_add(&all, key->at, key->size);
    sha_end(&all, inner);
  } else memcpy(inner, key->at, key->size);
  for (int i = 0; i < 64; i++) outer[i] = inner[i] ^ 0x5c, inner[i] ^= 0x36;
  sha first = sha_start(), last = sha_start();
  sha_add(&first, inner, 64);
  sha_add(&first, what->at, what->size);
  sha_end(&first, made);
  sha_add(&last, outer, 64);
  sha_add(&last, made, 32);
  sha_end(&last, made);
  return text_of((char *)made, 32);
}
//// decimal_to_int
static T_Option_Int decimal_to_int(decimal n) {
  if (n.power < 0) n.digits = -n.power > DIGITS ? 0 : n.digits / ten(-n.power), n.power = 0;
  if (n.power + length(n.digits) > 19) return (T_Option_Int){0};
  wide whole = n.digits * ten(n.power);
  if (whole > (wide)INT64_MAX + n.minus) return (T_Option_Int){0};
  return (T_Option_Int){true, (int64_t)(n.minus ? -(uint64_t)whole : (uint64_t)whole)};
}
//// float_to_int
static T_Option_Int float_to_int(double n) {
  if (!(n >= -9223372036854775808.0 && n < 9223372036854775808.0)) return (T_Option_Int){0};
  return (T_Option_Int){true, (int64_t)n};
}
