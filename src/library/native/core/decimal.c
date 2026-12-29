/* Decimal numbers of up to 34 digits, with the limits of IEEE decimal128. Clang
   has no such type on every machine, so this uses whole numbers.
   @spec TYPE-004, TYPE-006, TYPE-007 */

typedef unsigned __int128 wide;

/* Whether a number came out too big, where nobody asked to stop for that. */
static _Thread_local bool overflowed;

/* digits * 10^power. Zero is always {0, 0, 0}, and digits never end in 0, so
   equal numbers are held the same way. */
typedef struct { wide digits; int power, minus; } decimal;

enum { DIGITS = 34, LARGEST = 6144, SMALLEST = -6176 };

/* 10^n, for n up to 38. */
static const wide tens[39] = {
  (wide)1ull,
  (wide)10ull,
  (wide)100ull,
  (wide)1000ull,
  (wide)10000ull,
  (wide)100000ull,
  (wide)1000000ull,
  (wide)10000000ull,
  (wide)100000000ull,
  (wide)1000000000ull,
  (wide)10000000000ull,
  (wide)100000000000ull,
  (wide)1000000000000ull,
  (wide)10000000000000ull,
  (wide)100000000000000ull,
  (wide)1000000000000000ull,
  (wide)10000000000000000ull,
  (wide)100000000000000000ull,
  (wide)1000000000000000000ull,
  (wide)10000000000000000000ull,
  (wide)10000000000000000000ull * 10ull,
  (wide)10000000000000000000ull * 100ull,
  (wide)10000000000000000000ull * 1000ull,
  (wide)10000000000000000000ull * 10000ull,
  (wide)10000000000000000000ull * 100000ull,
  (wide)10000000000000000000ull * 1000000ull,
  (wide)10000000000000000000ull * 10000000ull,
  (wide)10000000000000000000ull * 100000000ull,
  (wide)10000000000000000000ull * 1000000000ull,
  (wide)10000000000000000000ull * 10000000000ull,
  (wide)10000000000000000000ull * 100000000000ull,
  (wide)10000000000000000000ull * 1000000000000ull,
  (wide)10000000000000000000ull * 10000000000000ull,
  (wide)10000000000000000000ull * 100000000000000ull,
  (wide)10000000000000000000ull * 1000000000000000ull,
  (wide)10000000000000000000ull * 10000000000000000ull,
  (wide)10000000000000000000ull * 100000000000000000ull,
  (wide)10000000000000000000ull * 1000000000000000000ull,
  (wide)10000000000000000000ull * 10000000000000000000ull,
};

static wide ten(int n) { return tens[n]; }

static int length(wide n) {
  int count = 0;
  while (count < 39 && n >= ten(count)) count++;
  return count;
}

static int is_zero(decimal n) { return n.digits == 0; }

static int equals(decimal a, decimal b) {
  return a.digits == b.digits && a.power == b.power && a.minus == b.minus;
}

static decimal minus(decimal n) {
  if (n.digits) n.minus = !n.minus;
  return n;
}

/* The same as tidy, for up to 19 digits. What ends in zeros is a multiple of as many
   twos, which is seen without dividing. */
static decimal tidy_short(uint64_t digits, int power, int minus) {
  if (!digits) return (decimal){0};
  for (int step = 16; step; step /= 2) {
    uint64_t by = ten(step);
    while (!(digits & ((1u << step) - 1)) && digits % by == 0) digits /= by, power += step;
  }
  return (decimal){digits, power, minus};
}

static decimal tidy(wide digits, int power, int minus) {
  if (digits <= UINT64_MAX) return tidy_short(digits, power, minus);
  for (int step = 16; step; step /= 2)
    while (!((uint64_t)digits & ((1u << step) - 1)) && digits % ten(step) == 0) digits /= ten(step), power += step;
  return (decimal){digits, power, minus};
}

/* Whether a number has few enough digits for one of the machine's own, and is far from the
   limits, so that what is made of two of them needs no rounding if it fits as well. */
static inline bool is_short(decimal n) { return n.digits <= UINT64_MAX && n.power > -3000 && n.power < 3000; }

/* Drops the last `count` digits, up to 38, to the nearest, ties to even. `off`
   says whether the true number is a little more (1) or less (-1) than digits. */
static wide dropped(wide digits, int count, int off) {
  if (!count) return digits;
  wide kept = digits / ten(count), gone = digits % ten(count), half = ten(count) / 2;
  return kept + (gone > half || (gone == half && (off > 0 || (!off && kept % 2))));
}

/* The nearest Decimal to (high * 10^34 + low) * 10^power, where high has up to
   36 digits and low up to 34. */
static decimal nearest(wide high, wide low, int power, int minus, const site *at) {
  int extra = length(high), off = 0;
  wide digits;
  if (extra > DIGITS) {
    int count = extra - DIGITS;
    digits = dropped(high, count, low != 0);
    wide back = digits * ten(count);
    off = back > high ? -1 : back < high || low;
  } else if (extra) {
    wide kept = high * ten(DIGITS - extra) + low / ten(extra), gone = low % ten(extra), half = ten(extra) / 2;
    int up = gone > half || (gone == half && kept % 2);
    digits = kept + up;
    off = up ? -1 : gone != 0;
  } else {
    digits = low;
  }
  power += extra;
  if (digits && length(digits) + power - 1 > LARGEST) {
    if (at) too_big(at, "a Decimal");
    overflowed = true;
    return (decimal){0};
  }
  if (power < SMALLEST) {
    /* So close to zero that it holds fewer digits. */
    int count = SMALLEST - power;
    digits = count > DIGITS + 1 ? 0 : dropped(digits, count, off);
    power = SMALLEST;
  }
  return tidy(digits, power, minus);
}

/* a * b as high * 10^34 + low, for numbers of up to 34 digits. */
static void product(wide a, wide b, wide *high, wide *low) {
  wide half = ten(17), a1 = a / half, a0 = a % half, b1 = b / half, b0 = b % half;
  wide middle = a1 * b0 + a0 * b1;
  wide sum = a0 * b0 + middle % half * half;
  *low = sum % ten(34);
  *high = a1 * b1 + middle / half + sum / ten(34);
}

static APART decimal multiply_long(decimal a, decimal b, const site *at) {
  if (!a.digits || !b.digits) return (decimal){0};
  wide high, low;
  product(a.digits, b.digits, &high, &low);
  return nearest(high, low, a.power + b.power, a.minus != b.minus, at);
}

static inline WITHIN decimal multiply(decimal a, decimal b, const site *at) {
  uint64_t digits;
  if (is_short(a) && is_short(b) && !__builtin_mul_overflow((uint64_t)a.digits, (uint64_t)b.digits, &digits))
    return tidy_short(digits, a.power + b.power, a.minus != b.minus);
  return multiply_long(a, b, at);
}

static APART decimal add_long(decimal a, decimal b, const site *at) {
  if (!a.digits) return b;
  if (!b.digits) return a;
  if (a.power < b.power) {
    decimal swap = a;
    a = b;
    b = swap;
  }
  /* Line a up with b. Past 35 places b is too small to matter. */
  int apart = a.power - b.power, room = DIGITS - length(a.digits);
  if (room > apart) room = apart;
  a.digits *= ten(room);
  apart -= room;
  if (apart > 35) return tidy(a.digits, a.power - room, a.minus);
  wide high, low;
  if (apart >= 34) high = a.digits * ten(apart - 34), low = 0;
  else product(a.digits, ten(apart), &high, &low);
  if (a.minus == b.minus) {
    low += b.digits;
    if (low >= ten(34)) low -= ten(34), high++;
    return nearest(high, low, b.power, a.minus, at);
  }
  if (!high && low < b.digits) return nearest(0, b.digits - low, b.power, b.minus, at);
  if (low < b.digits) low += ten(34), high--;
  return nearest(high, low - b.digits, b.power, a.minus, at);
}

static inline WITHIN decimal add(decimal a, decimal b, const site *at) {
  if (is_short(a) && is_short(b)) {
    decimal up = a.power < b.power ? b : a, down = a.power < b.power ? a : b;
    uint64_t left, right = down.digits, sum;
    if (up.power - down.power < 20 && !__builtin_mul_overflow((uint64_t)up.digits, (uint64_t)ten(up.power - down.power), &left)) {
      if (up.minus != down.minus) return left < right ? tidy_short(right - left, down.power, down.minus) : tidy_short(left - right, down.power, up.minus);
      if (!__builtin_add_overflow(left, right, &sum)) return tidy_short(sum, down.power, up.minus);
    }
  }
  return add_long(a, b, at);
}

static decimal subtract(decimal a, decimal b, const site *at) { return add(a, minus(b), at); }

/* b is not zero. */
static decimal divide(decimal a, decimal b, const site *at) {
  if (!a.digits) return a;
  int up_a = DIGITS - length(a.digits), up_b = DIGITS - length(b.digits);
  wide left = a.digits * ten(up_a), by = b.digits * ten(up_b), digits = 0;
  for (int i = 0; i < 36; i++) {
    digits = digits * 10 + left / by;
    left = left % by * 10;
  }
  int power = (a.power - up_a) - (b.power - up_b) - 35;
  return nearest(digits, left != 0, power - 34, a.minus != b.minus, at);
}

/* @spec APP-052 */
static decimal rounded(decimal n, int places) {
  int count = -n.power - places;
  if (count <= 0) return n;
  return tidy(count > DIGITS ? 0 : dropped(n.digits, count, 0), -places, n.minus);
}

/* @spec APP-051 */
static text *text_add_decimal(text *to, decimal n) {
  char digits[40];
  int count = 0;
  for (wide left = n.digits; left; left /= 10) digits[sizeof digits - ++count] = '0' + (int)(left % 10);
  const char *from = digits + sizeof digits - count;
  if (!count) return text_say(to, "0");
  int whole = count + n.power;
  to = text_open(to, n.minus + (n.power >= 0 ? whole : whole > 0 ? count + 1 : 2 - whole + count));
  char *at = to->at + to->size;
  if (n.minus) *at++ = '-';
  if (whole <= 0) {
    *at++ = '0';
    *at++ = '.';
    while (whole++ < 0) *at++ = '0';
    memcpy(at, from, count);
    at += count;
  } else {
    for (int i = 0; i < whole; i++) *at++ = i < count ? from[i] : '0';
    if (n.power < 0) {
      *at++ = '.';
      memcpy(at, from + whole, count - whole);
      at += count - whole;
    }
  }
  to->size = at - to->at;
  return to;
}

static int decimal_order(decimal a, decimal b) {
  if (equals(a, b)) return 0;
  if (a.minus != b.minus || !a.digits || !b.digits) return (a.digits && a.minus) || (b.digits && !b.minus) ? -1 : 1;
  int sign = a.minus ? -1 : 1, high_a = length(a.digits) + a.power, high_b = length(b.digits) + b.power;
  if (high_a != high_b) return high_a < high_b ? -sign : sign;
  if (a.power > b.power) a.digits *= ten(a.power - b.power);
  else b.digits *= ten(b.power - a.power);
  return a.digits < b.digits ? -sign : sign;
}

static decimal decimal_of(int64_t n) {
  return tidy_short(n < 0 ? 0 - (uint64_t)n : (uint64_t)n, 0, n < 0);
}

static decimal decimal_of_uint(uint64_t n) { return tidy_short(n, 0, 0); }

/* Reads a number, and gives false if these letters are not one.
   @spec APP-053 */
static bool read_decimal(const char *at, int64_t size, decimal *into) {
  wide digits = 0;
  int count = 0, seen = 0, point = 0, minus = 0;
  int64_t places = 0;
  while (size && is_space(*at) && *at != '\n') at++, size--;
  while (size && is_space(at[size - 1]) && at[size - 1] != '\n') size--;
  for (int64_t i = 0; i < size; i++) {
    char letter = at[i];
    if (letter == '-' && i == 0) minus = 1;
    else if (letter == '.' && !point) point = 1;
    else if (letter >= '0' && letter <= '9') {
      seen = 1;
      places += point;
      if (count || letter != '0') count++;
      if (count > DIGITS) return false;
      digits = digits * 10 + (letter - '0');
    } else return false;
  }
  if (!seen) return false;
  /* Closer to zero than a Decimal can be. */
  if (places > -SMALLEST + DIGITS) digits = 0;
  *into = digits ? nearest(0, digits, (int)-places, minus, 0) : (decimal){0};
  return true;
}

/* @spec TYPE-009 */
static double decimal_to_float(decimal n) {
  char digits[64];
  int count = 0;
  for (wide left = n.digits; left; left /= 10) digits[39 - ++count] = '0' + (int)(left % 10);
  if (!count) return 0;
  memmove(digits, digits + 39 - count, count);
  snprintf(digits + count, sizeof digits - count, "e%d", n.power);
  double made = strtod(digits, 0);
  return n.minus ? -made : made;
}
