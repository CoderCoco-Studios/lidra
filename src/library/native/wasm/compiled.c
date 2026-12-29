/* The C between a Lidra program and its compiled JavaScript libraries. It follows what
   Porffor makes of them, whose names are those that begin with `porf_` and `p_`.
   `../runtime/compiled.c` has the program's half. docs/intent/webjs/webjs-design.md */

typedef void lidra_js_lender(void *call, int64_t number, const char *given, int64_t size, char **back, int64_t *backed);
static lidra_js_lender *lidra_js_lends;
static void *lidra_js_call;
static char *lidra_js_answer;
static int64_t lidra_js_size;
static bool lidra_js_over, lidra_js_ran;
static int lidra_js_how;

/* The next letter of some UTF-8, which the program always has right. */
static uint32_t lidra_js_letter(const unsigned char **at) {
  uint32_t first = *(*at)++;
  if (first < 0x80) return first;
  int more = first >= 0xf0 ? 3 : first >= 0xe0 ? 2 : 1;
  first &= 0x3f >> more;
  while (more--) first = first << 6 | (*(*at)++ & 0x3f);
  return first;
}

static jsval lidra_js_text(const char *from, int64_t size) {
  const unsigned char *at = (const unsigned char *)from, *end = at + size;
  uint32_t units = 0;
  while (at < end) units += lidra_js_letter(&at) > 0xffff ? 2 : 1;
  if (units == size) return porf_bstr_of(from, size);
  uint32_t made = porf_alloc(4 + units * 2, 67);
  *(uint32_t *)(MEM + made) = units;
  uint16_t *to = (uint16_t *)(MEM + made + 4);
  for (at = (const unsigned char *)from; at < end;) {
    uint32_t letter = lidra_js_letter(&at);
    if (letter > 0xffff) *to++ = 0xd800 | (letter - 0x10000) >> 10, letter = 0xdc00 | (letter & 0x3ff);
    *to++ = letter;
  }
  return porf_box((double)made, 67);
}

/* What a text of JavaScript's is as UTF-8, to be freed. */
static char *lidra_js_utf8(double value, uint64_t type, int64_t *size) {
  jsval text = porf_str_seal(porf_to_str((jsval){value, type}));
  uint32_t from = (uint32_t)text.val, units = *(uint32_t *)(MEM + from);
  const uint8_t *narrow = text.type == 195 ? MEM + from + 4 : 0;
  const uint16_t *wide = (const uint16_t *)(MEM + from + 4);
  char *made = malloc((size_t)units * 3 + 1), *to = made;
  if (!made) abort();
  for (uint32_t at = 0; at < units; at++) {
    uint32_t letter = narrow ? narrow[at] : wide[at];
    if (letter >= 0xd800 && letter < 0xe000) {
      bool both = letter < 0xdc00 && at + 1 < units && (wide[at + 1] & 0xfc00) == 0xdc00;
      letter = both ? 0x10000 + ((letter - 0xd800) << 10) + (wide[++at] - 0xdc00) : 0xfffd;
    }
    if (letter < 0x80) *to++ = letter;
    else if (letter < 0x800) *to++ = 0xc0 | letter >> 6, *to++ = 0x80 | (letter & 0x3f);
    else if (letter < 0x10000) *to++ = 0xe0 | letter >> 12, *to++ = 0x80 | (letter >> 6 & 0x3f), *to++ = 0x80 | (letter & 0x3f);
    else *to++ = 0xf0 | letter >> 18, *to++ = 0x80 | (letter >> 12 & 0x3f), *to++ = 0x80 | (letter >> 6 & 0x3f), *to++ = 0x80 | (letter & 0x3f);
  }
  *size = to - made;
  return made;
}

static struct lidra_js_value lidra_js_lend(double number, double value, uint64_t type) {
  int64_t size, backed;
  char *given = lidra_js_utf8(value, type, &size), *back;
  lidra_js_lends(lidra_js_call, (int64_t)number, given, size, &back, &backed);
  free(given);
  jsval made = lidra_js_text(back, backed);
  free(back);
  return (struct lidra_js_value){made.val, made.type};
}

static void lidra_js_said(double how, double value, uint64_t type) {
  free(lidra_js_answer);
  lidra_js_answer = lidra_js_utf8(value, type, &lidra_js_size);
  lidra_js_how = how;
  lidra_js_over = true;
}

/* Lets promises and timers go on until something was said, or nothing is left to do. */
static void lidra_js_wait(void) {
  while (!lidra_js_over) {
    (void)p_builtins___Porffor_promise_runJobs();
    if (lidra_js_over) return;
    lidra_js_turn();
    if (lidra_js_number < 0) return;
    if (lidra_js_number > 0) {
      struct timespec left = {lidra_js_number / 1000, (long)(fmod(lidra_js_number, 1000) * 1000000)};
      nanosleep(&left, 0);
    }
  }
}

/* Gives memory back, where no code of a library runs that could still need it: Porffor
   looks for what is in use on C's stack, and WebAssembly keeps some of that elsewhere.
   @spec WEBJS-042 */
static void lidra_js_tidy(void) {
  if (!lidra_js_full) return;
  volatile int here = 0;
  porf_c_stack_top = (void *)&here;
  lidra_js_full = false, lidra_js_between = true;
  porf_gc_collect(0);
  lidra_js_between = false;
}

/* Starts the libraries, and gives what each says of that as JSON. */
const char *lidra_js_start(int64_t *size) {
  if (!lidra_js_ran) {
    static char *none[] = {0};
    lidra_js_ran = true;
    porf_init(0, none);
    porf_start();
    lidra_js_wait();
  }
  *size = lidra_js_size;
  return lidra_js_over ? lidra_js_answer : 0;
}

/* Has a library do what a line asks for. `inside` says that a library runs already, which
   had the program run a function.
   @spec WEBJS-013 */
int lidra_js_ask(void *call, bool inside, const char *line, int64_t size, lidra_js_lender *lends, char **answer, int64_t *answered) {
  int64_t none;
  lidra_js_start(&none);
  void *outer = lidra_js_call;
  int depth = porf_try_depth;
  lidra_js_call = call, lidra_js_lends = lends, lidra_js_over = false;
  if (!inside) porf_try_depth = 0;
  lidra_js_take(lidra_js_text(line, size));
  lidra_js_wait();
  static const char never[] = "{\"name\":\"\",\"code\":\"\",\"trace\":\"\",\"about\":\"\",\"kinds\":\"\",\"said\":\"it never gives its answer\"}";
  int how = lidra_js_over ? lidra_js_how : 3;
  *answered = lidra_js_over ? lidra_js_size : (int64_t)sizeof never - 1;
  *answer = lidra_js_over ? lidra_js_answer : strdup(never);
  if (lidra_js_over) lidra_js_answer = 0;
  lidra_js_call = outer, porf_try_depth = inside ? depth : 0;
  if (!inside) lidra_js_tidy();
  return how;
}

void lidra_js_let_go(int64_t number, const char *with, int64_t size) { lidra_js_drop(porf_box_num((double)number), lidra_js_text(with, size)); }

/* The number of a function that no library has any more, or 0. */
int64_t lidra_js_gone(void) {
  lidra_js_gone_one();
  return lidra_js_number;
}
