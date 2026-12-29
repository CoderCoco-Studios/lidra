//// cross_in
/* What a call is given, as bytes. */
typedef struct { const uint8_t *at, *end; } cross_in;
/* Asks a function of the caller's to do its work with these values, and gives how that went: 0 with its result,
   or 1 with an error. `called.c` does it. */
static int cross_ask(closure *it, text *given, cross_in *in);
//// cross_wanted
/* What a value should have been, where one that was given is none of its type. */
static _Thread_local const char *cross_wanted;
//// cross_wrong
static bool cross_wrong(const char *wanted) {
  cross_wanted = wanted;
  return false;
}
//// cross_part
static bool cross_part(cross_in *in, void *to, size_t size) {
  if ((size_t)(in->end - in->at) < size) return cross_wrong("whole");
  memcpy(to, in->at, size);
  in->at += size;
  return true;
}
//// cross_count
static bool cross_count(cross_in *in, uint32_t *to) { return cross_part(in, to, 4); }
//// cross_has
static bool cross_has(cross_in *in) {
  uint8_t has = 0;
  return cross_part(in, &has, 1) && has;
}
//// cross_add_byte
static text *cross_add_byte(text *to, bool it) {
  char one = it;
  return text_put(to, &one, 1);
}
//// cross_add_int
static text *cross_add_int(text *to, int64_t it) { return text_put(to, (char *)&it, 8); }
//// cross_add_float
static text *cross_add_float(text *to, double it) { return text_put(to, (char *)&it, 8); }
//// cross_add_count
static text *cross_add_count(text *to, int64_t count) {
  if (count > UINT32_MAX) raised(&nowhere, "a text or list of %lld is too large for another language", (long long)count);
  uint32_t it = count;
  return text_put(to, (char *)&it, 4);
}
//// cross_text
static text *cross_text(text *to, text *it) { return text_put(cross_add_count(to, it->size), it->at, it->size); }
//// cross_say
static text *cross_say(text *to, text *made) {
  to = cross_text(to, made);
  drop(made);
  return to;
}
//// cross_take_bytes
static bool cross_take_bytes(cross_in *in, text **to) {
  uint32_t size;
  if (!cross_count(in, &size)) return false;
  if (in->end - in->at < size) return cross_wrong("whole");
  *to = text_of((const char *)in->at, size);
  in->at += size;
  return true;
}
//// cross_deeper
/* Values inside each other are written and read by functions that call themselves. */
static void cross_deeper(void) {
  if (++depth > DEEPEST) raised(&nowhere, "a value holds others more than 10,000 deep, which is too deep for another language");
}
//// cross_given
/* A function of the caller's, by its place among those that this call is given. */
typedef struct { closure base; uint32_t which; } cross_given;
//// cross_take_given
static bool cross_take_given(cross_in *in, void (*code)(void), closure **to) {
  uint32_t which;
  if (!cross_count(in, &which)) return false;
  cross_given *made = make(sizeof *made, end_plain);
  made->base.code = code, made->base.share = 0, made->base.same = 0, made->which = which;
  *to = &made->base;
  return true;
}
//// cross_unfit
static _Noreturn void cross_unfit(void) { raised(&nowhere, "a function that this library was given gave %s", cross_wanted ? "what is not its result" : "a result that breaks a rule of its type"); }
//// cross_print
/* Tells the tool what a const that is offered holds. */
static void cross_print(text *it) {
  for (int64_t i = 0; i < it->size; i++) printf("%02x", (unsigned char)it->at[i]);
  printf("\n");
}
