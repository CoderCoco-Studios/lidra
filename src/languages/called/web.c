
/* The library as JavaScript calls it in WebAssembly. */
__attribute__((import_module("lidra"), import_name("ask"))) int lidra_ask(int which, const uint8_t *in, int size, uint32_t *out);
static int web_ask(void *with, int which, const uint8_t *in, int64_t size, uint8_t **out, int64_t *out_size) {
  uint32_t made[2] = {0};
  int how = lidra_ask(which, in, size, made);
  *out = (uint8_t *)made[0], *out_size = made[1];
  return how;
}
__attribute__((export_name("call"))) int lidra_web_call(int what, const uint8_t *in, int size, uint32_t *to) {
  uint8_t *out = 0;
  int64_t out_size = 0;
  int how = LIDRA_NAMED(call)(what, in, size, &out, &out_size, web_ask, 0);
  to[0] = (uint32_t)out, to[1] = out_size;
  return how;
}
