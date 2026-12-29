//// baked_number
/* Writes a value down in words, for the tool to make it part of a program: each counted
   value in it as an item of its own, and then the value. A baked one keeps its item's
   number where the function that ends it was.
   @spec LANG-054 */
static int64_t baked_number;
//// is_baked
static bool is_baked(void *value) {
  head *it = value;
  return it->count == 0 && it->end;
}
//// bake_it
/* Tells an item: its number, its type and what it holds. */
static void bake_it(void *value, const char *of, text *holds) {
  head *it = value;
  printf("%lld %s %.*s\n", (long long)++baked_number, of, (int)holds->size, holds->at);
  drop(holds);
  it->count = 0;
  it->end = (void (*)(head *))(intptr_t)baked_number;
}
//// bake_const
/* Tells what a const holds. */
static void bake_const(const char *name, text *value) {
  printf("= %s %.*s\n", name, (int)value->size, value->at);
  drop(value);
}
//// bake_end
static void bake_end(void) { _Exit(finish()); }
//// say_baked
static text *say_baked(text *to, void *value) { return bake_int(to, (int64_t)(intptr_t)((head *)value)->end); }
//// bake_int
static text *bake_int(text *to, int64_t it) { return text_say(text_add_int(to, it), " "); }
//// bake_uint
static text *bake_uint(text *to, uint64_t it) { return text_say(text_add_uint(to, it), " "); }
//// bake_letters
static text *bake_letters(text *to, text *it) {
  if (!is_baked(it)) {
    text *holds = text_room(it->size * 2);
    for (int64_t i = 0; i < it->size; i++) {
      char code[3];
      snprintf(code, sizeof code, "%02x", (unsigned char)it->at[i]);
      holds = text_say(holds, code);
    }
    bake_it(it, "Text", holds);
  }
  return say_baked(to, it);
}
//// bake_decimal
static text *bake_decimal(text *to, decimal it) { return bake_int(bake_int(bake_uint(bake_uint(to, it.digits >> 64), it.digits), it.power), it.minus); }
//// bake_double
static text *bake_double(text *to, double it) {
  uint64_t bits;
  memcpy(&bits, &it, sizeof bits);
  return bake_uint(to, bits);
}
