//// lidra_js_ask
/* In a program for the command line that is WebAssembly, JavaScript libraries are compiled
   beside it. `../wasm/compiled.c` has their half. docs/intent/webjs/webjs-design.md */
int lidra_js_ask(void *call, bool inside, const char *line, int64_t size, void (*lends)(void *, int64_t, const char *, int64_t, char **, int64_t *), char **answer, int64_t *answered);
//// lidra_js_let_go
void lidra_js_let_go(int64_t number, const char *with, int64_t size);
//// lidra_js_gone
int64_t lidra_js_gone(void);
//// lend_compiled
/* Runs a function of the program for a library.
   @spec WEBJS-010 */
static void lend_compiled(void *for_call, int64_t number, const char *with, int64_t size, char **back, int64_t *backed) {
  far_engine *at = far_at(0);
  text *given = text_of(with, size), *made = 0;
  closure *run = far_lent_for(at, number);
  far_inside(at, 1);
  if (run) made = ((text *(*)(closure *, text *))run->code)(run, given);
  far_inside(at, -1);
  text *line = far_gave(for_call, run, given, made);
  *back = malloc(line->size + 1), *backed = line->size;
  if (!*back) abort();
  memcpy(*back, line->at, line->size);
  drop(line);
}
//// far_ask
/* @spec WEBJS-013 */
static T_Option_Text far_ask(text *runs, text *library, text *name, text *rest) {
  far_engine *at = far_engine_for(runs);
  if (!strcmp(at->is->key, "browser")) return far_beyond(at, library, name, rest);
  if (strcmp(at->is->key, "js")) not_inside(at->is->title);
  at->born = 1;
  far_waiting call = {0};
  text *line = far_asking(at, library, name, rest);
  char *said;
  int64_t size;
  fflush(stdout);
  int how = lidra_js_ask(&call, far_inside(at, 0), line->at, line->size, lend_compiled, &said, &size);
  drop(line);
  if (how == 2) not_inside(at->is->title);
  text *answer = text_of(said, size);
  free(said);
  for (int64_t number; (number = lidra_js_gone());) far_dropped(at, number);
  return far_outcome(&call, how, answer);
}
//// far_drop
static void far_drop(far_engine *at, T_Held held) {
  if (!strcmp(at->is->key, "browser")) return far_beyond_drop(at, held);
  if (at->born && at->born == held->born) lidra_js_let_go(held->number, held->freed->at, held->freed->size);
}
