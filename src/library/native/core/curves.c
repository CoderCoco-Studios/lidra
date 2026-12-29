//// twin
/* One number held as two Floats, which gives about 32 digits. The curves below
   are worked out with these and rounded once at the end, from nothing but + - * /
   on Floats, so every system gives the same answer.
   @spec VAL-025 */
typedef struct { double high, low; } twin;
//// twin_of
/* a + b, with nothing lost. */
static inline twin twin_of(double a, double b) {
  double sum = a + b, back = sum - a;
  return (twin){sum, (a - (sum - back)) + (b - back)};
}
//// twin_add
static twin twin_add(twin a, twin b) {
  twin high = twin_of(a.high, b.high), low = twin_of(a.low, b.low);
  high = twin_of(high.high, high.low + low.high);
  return twin_of(high.high, high.low + low.low);
}
//// twin_times
static twin twin_times(twin a, twin b) {
  /* Each half has few enough digits that the products of halves are exact. */
  double split = 134217729, x = a.high * split, y = b.high * split;
  double a1 = x - (x - a.high), a2 = a.high - a1, b1 = y - (y - b.high), b2 = b.high - b1;
  double whole = a.high * b.high, rest = ((a1 * b1 - whole) + a1 * b2 + a2 * b1) + a2 * b2;
  return twin_of(whole, rest + (a.high * b.low + a.low * b.high));
}
//// twin_minus
static inline twin twin_minus(twin n) { return (twin){-n.high, -n.low}; }
//// twin_over
static twin twin_over(twin a, twin by) {
  double first = a.high / by.high;
  twin left = twin_add(a, twin_minus(twin_times(by, (twin){first, 0})));
  double second = left.high / by.high;
  left = twin_add(left, twin_minus(twin_times(by, (twin){second, 0})));
  return twin_add(twin_of(first, second), (twin){left.high / by.high, 0});
}
//// two_over_pi
/* The first 1280 bits of 2 / π, enough for the largest Float. */
static const uint64_t two_over_pi[] = {
  0xa2f9836e4e441529, 0xfc2757d1f534ddc0, 0xdb6295993c439041, 0xfe5163abdebbc561,
  0xb7246e3a424dd2e0, 0x06492eea09d1921c, 0xfe1deb1cb129a73e, 0xe88235f52ebb4484,
  0xe99c7026b45f7e41, 0x3991d639835339f4, 0x9c845f8bbdf9283b, 0x1ff897ffde05980f,
  0xef2f118b5a0a6d1f, 0x6d367ecf27cb09b7, 0x4f463f669e5fea2d, 0x7527bac7ebe5f17b,
  0x3d0739f78a5292ea, 0x6bfb5fb11f8d5d08, 0x56033046fc7b6bab, 0xf0cfbc209af4361d,
};
//// half_pi
static const twin half_pi = {0x1.921fb54442d18p+0, 0x1.1a62633145c07p-54};
//// log_of_two
static const twin log_of_two = {0x1.62e42fefa39efp-1, 0x1.abc9e3b39803fp-56};
//// over_factorial
/* 1 / n!, for n from 0. */
static const twin over_factorial[] = {
  {0x1.0000000000000p+0, 0x0.0p+0}, {0x1.0000000000000p+0, 0x0.0p+0},
  {0x1.0000000000000p-1, 0x0.0p+0}, {0x1.5555555555555p-3, 0x1.5555555555555p-57},
  {0x1.5555555555555p-5, 0x1.5555555555555p-59}, {0x1.1111111111111p-7, 0x1.1111111111111p-63},
  {0x1.6c16c16c16c17p-10, -0x1.f49f49f49f49fp-65}, {0x1.a01a01a01a01ap-13, 0x1.a01a01a01a01ap-73},
  {0x1.a01a01a01a01ap-16, 0x1.a01a01a01a01ap-76}, {0x1.71de3a556c734p-19, -0x1.c154f8ddc6c00p-73},
  {0x1.27e4fb7789f5cp-22, 0x1.cbbc05b4fa99ap-76}, {0x1.ae64567f544e4p-26, -0x1.c062e06d1f209p-80},
  {0x1.1eed8eff8d898p-29, -0x1.2aec959e14c06p-83}, {0x1.6124613a86d09p-33, 0x1.f28e0cc748ebep-87},
  {0x1.93974a8c07c9dp-37, 0x1.05d6f8a2efd1fp-92}, {0x1.ae7f3e733b81fp-41, 0x1.1d8656b0ee8cbp-97},
  {0x1.ae7f3e733b81fp-45, 0x1.1d8656b0ee8cbp-101}, {0x1.952c77030ad4ap-49, 0x1.ac981465ddc6cp-103},
  {0x1.6827863b97d97p-53, 0x1.eec01221a8b0bp-107}, {0x1.2f49b46814157p-57, 0x1.2650f61dbdcb4p-112},
  {0x1.e542ba4020225p-62, 0x1.ea72b4afe3c2fp-120}, {0x1.71b8ef6dcf572p-66, -0x1.d043ae40c4647p-120},
  {0x1.0ce396db7f853p-70, -0x1.aebcdbd20331cp-124}, {0x1.761b41316381ap-75, -0x1.3423c7d91404fp-130},
  {0x1.f2cf01972f578p-80, -0x1.9ada5fcc1ab14p-135}, {0x1.3f3ccdd165fa9p-84, -0x1.58ddadf344487p-139},
  {0x1.88e85fc6a4e5ap-89, -0x1.71c37ebd16540p-143}, {0x1.d1ab1c2dccea3p-94, 0x1.054d0c78aea14p-149},
};
//// over_odd
/* 1 / (2n + 1), for n from 0. */
static const twin over_odd[] = {
  {0x1.0000000000000p+0, 0x0.0p+0}, {0x1.5555555555555p-2, 0x1.5555555555555p-56},
  {0x1.999999999999ap-3, -0x1.999999999999ap-57}, {0x1.2492492492492p-3, 0x1.2492492492492p-57},
  {0x1.c71c71c71c71cp-4, 0x1.c71c71c71c71cp-58}, {0x1.745d1745d1746p-4, -0x1.745d1745d1746p-59},
  {0x1.3b13b13b13b14p-4, -0x1.3b13b13b13b14p-58}, {0x1.1111111111111p-4, 0x1.1111111111111p-60},
  {0x1.e1e1e1e1e1e1ep-5, 0x1.e1e1e1e1e1e1ep-61}, {0x1.af286bca1af28p-5, 0x1.af286bca1af28p-59},
  {0x1.8618618618618p-5, 0x1.8618618618618p-59}, {0x1.642c8590b2164p-5, 0x1.642c8590b2164p-60},
  {0x1.47ae147ae147bp-5, -0x1.eb851eb851eb8p-61}, {0x1.2f684bda12f68p-5, 0x1.2f684bda12f68p-59},
  {0x1.1a7b9611a7b96p-5, 0x1.1a7b9611a7b96p-61}, {0x1.0842108421084p-5, 0x1.0842108421084p-60},
  {0x1.f07c1f07c1f08p-6, -0x1.f07c1f07c1f08p-61}, {0x1.d41d41d41d41dp-6, 0x1.0750750750750p-60},
  {0x1.bacf914c1bad0p-6, -0x1.bacf914c1bad0p-60}, {0x1.a41a41a41a41ap-6, 0x1.0690690690690p-60},
  {0x1.8f9c18f9c18fap-6, -0x1.f3831f3831f38p-61}, {0x1.7d05f417d05f4p-6, 0x1.7d05f417d05f4p-62},
  {0x1.6c16c16c16c17p-6, -0x1.f49f49f49f49fp-61}, {0x1.5c9882b931057p-6, 0x1.310572620ae4cp-61},
};
//// eighth_angles
/* The angle whose tangent is n / 8, for n from 0. */
static const twin eighth_angles[] = {
  {0x0.0p+0, 0x0.0p+0}, {0x1.fd5ba9aac2f6ep-4, -0x1.cd37686760c17p-59},
  {0x1.f5b75f92c80ddp-3, 0x1.8ab6e3cf7afbdp-57}, {0x1.6f61941e4def1p-2, -0x1.c63aae6f6e918p-56},
  {0x1.dac670561bb4fp-2, 0x1.a2b7f222f65e2p-56}, {0x1.1e00babdefeb4p-1, -0x1.928df287a668fp-58},
  {0x1.4978fa3269ee1p-1, 0x1.2419a87f2a458p-56}, {0x1.700a7c5784634p-1, -0x1.8c34d25aadef6p-56},
  {0x1.921fb54442d18p-1, 0x1.1a62633145c07p-55},
};
//// quarter_turns
/* How many quarter turns are nearest to an angle, with what is left of it. */
static int quarter_turns(double angle, twin *left) {
  double size = fabs(angle);
  int turns = 0, power;
  *left = (twin){size, 0};
  if (size > 0.78) {
    /* size * 2 / π in whole numbers, leaving out what makes full turns. */
    uint64_t whole = (uint64_t)ldexp(frexp(size, &power), 53), made[6] = {0};
    power -= 53;
    int from = power > 2 ? power - 2 : 0, over = 2 - (power - from);
    unsigned __int128 carry = 0;
    for (int i = 4; i >= 0; i--) {
      int word = from / 64 + i, bit = from % 64;
      uint64_t bits = word < 20 ? two_over_pi[word] << bit : 0;
      if (bit && word + 1 < 20) bits |= two_over_pi[word + 1] >> (64 - bit);
      carry += (unsigned __int128)whole * bits;
      made[i + 1] = (uint64_t)carry;
      carry >>= 64;
    }
    made[0] = (uint64_t)carry;
    /* Now moves the point to after the first two bits. */
    if (over)
      for (int i = 5; i > 0; i--) made[i] = made[i] >> over | made[i - 1] << (64 - over);
    turns = (int)(made[1] >> 62);
    made[1] &= UINT64_MAX >> 2;
    bool past = made[1] >> 61;
    if (past) {
      turns++;
      uint64_t one = 1;
      for (int i = 5; i > 0; i--) made[i] = ~made[i] + one, one = one && !made[i];
      made[1] &= UINT64_MAX >> 2;
    }
    int first = 1, scale = -62;
    while (first < 3 && !made[first]) first++, scale -= 64;
    int empty = made[first] ? __builtin_clzll(made[first]) : 0;
    uint64_t high = made[first] << empty, low = made[first + 1] << empty;
    if (empty) high |= made[first + 1] >> (64 - empty), low |= made[first + 2] >> (64 - empty);
    scale -= empty;
    twin part = twin_of(ldexp((double)(high >> 11), scale + 11), ldexp((double)((high & 2047) << 42 | low >> 22), scale - 42));
    *left = twin_times(part, half_pi);
    if (past) *left = twin_minus(*left);
  }
  if (angle < 0) *left = twin_minus(*left), turns = -turns;
  return turns & 3;
}
//// wave
/* The sine of an angle of less than an eighth of a turn, or its cosine. */
static twin wave(twin angle, bool sine) {
  twin square = twin_minus(twin_times(angle, angle)), made = over_factorial[26 + sine];
  for (int n = 24 + sine; n >= 0; n -= 2) made = twin_add(twin_times(made, square), over_factorial[n]);
  return sine ? twin_times(made, angle) : made;
}
//// float_sin
static double float_sin(double n) {
  twin left;
  if (!isfinite(n)) return NAN;
  int turns = quarter_turns(n, &left);
  double made = wave(left, !(turns & 1)).high;
  return turns & 2 ? -made : made;
}
//// float_cos
static double float_cos(double n) {
  twin left;
  if (!isfinite(n)) return NAN;
  int turns = quarter_turns(n, &left);
  double made = wave(left, turns & 1).high;
  return turns == 1 || turns == 2 ? -made : made;
}
//// float_tan
static double float_tan(double n) {
  twin left;
  if (!isfinite(n)) return NAN;
  int turns = quarter_turns(n, &left);
  twin up = wave(left, true), across = wave(left, false);
  return turns & 1 ? -twin_over(across, up).high : twin_over(up, across).high;
}
//// float_exp
static double float_exp(double n) {
  if (isnan(n)) return n;
  if (n > 710) return INFINITY;
  if (n < -746) return 0;
  int doubled = (int)(n * 1.4426950408889634 + (n < 0 ? -0.5 : 0.5));
  twin left = twin_add((twin){n, 0}, twin_minus(twin_times(log_of_two, (twin){doubled, 0}))), made = over_factorial[24];
  for (int i = 23; i >= 0; i--) made = twin_add(twin_times(made, left), over_factorial[i]);
  return ldexp(made.high, doubled);
}
//// odd_series
/* n + n³/3 + n⁵/5 and on, or with every second one taken away. */
static twin odd_series(twin n, bool away) {
  twin square = twin_times(n, n), made = over_odd[23];
  if (away) square = twin_minus(square);
  for (int i = 22; i >= 0; i--) made = twin_add(twin_times(made, square), over_odd[i]);
  return twin_times(made, n);
}
//// float_log
static double float_log(double n) {
  if (n == 0) return -INFINITY;
  if (!(n > 0)) return NAN;
  if (isinf(n)) return n;
  int doubled;
  n = frexp(n, &doubled);
  if (n < 0.7071067811865476) n *= 2, doubled--;
  twin half = odd_series(twin_over((twin){n - 1, 0}, twin_of(n, 1)), false);
  return twin_add(twin_add(half, half), twin_times(log_of_two, (twin){doubled, 0})).high;
}
//// float_angle
static double float_angle(double up, double across) {
  double a = fabs(up), b = fabs(across);
  if (isnan(a) || isnan(b)) return NAN;
  if (isinf(a) || isinf(b)) a = isinf(a), b = isinf(b);
  bool steep = a > b;
  twin made = {0};
  if (a > 0 && b >= 0) {
    int power;
    frexp(steep ? a : b, &power);
    a = ldexp(a, -power), b = ldexp(b, -power);
    twin slope = steep ? twin_over((twin){b, 0}, (twin){a, 0}) : twin_over((twin){a, 0}, (twin){b, 0});
    int eighths = (int)(slope.high * 8 + 0.5);
    twin near = {eighths * 0.125, 0};
    twin rest = twin_over(twin_add(slope, twin_minus(near)), twin_add((twin){1, 0}, twin_times(slope, near)));
    made = twin_add(eighth_angles[eighths], odd_series(rest, true));
  }
  if (steep) made = twin_add(half_pi, twin_minus(made));
  if (across < 0) made = twin_add(twin_add(half_pi, half_pi), twin_minus(made));
  return up < 0 ? -made.high : made.high;
}
