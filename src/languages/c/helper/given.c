/* Functions of the program that the library has. Each input that is one has 64 C
   functions of its own, so that C need not say which it calls.
   @spec CLIB-032, CLIB-034, CLIB-038 */

/* The program's number for the function that is in a place, or 0. The call it is lent for
   has it until something else keeps it: a value of the library's, or 0 for the library. */
typedef struct { int64_t number; intptr_t keeper; const void *of; } lidra_place;
static struct { lidra_place at[64]; int last; } lidra_all[LIDRA_GIVEN];
/* A call that is under way in a thread, and what is to be its answer in place of its own. */
typedef struct lidra_running { lidra_answer lost; bool lends; struct lidra_running *below; } lidra_running;
static _Thread_local lidra_running *lidra_here;
/* The same from a thread of the library's own, and the functions that nothing has any
   more. The next answer tells the program. */
static lidra_answer lidra_stray, lidra_gone;

static char lidra_locked;
static void lidra_lock(void) { while (__atomic_test_and_set(&lidra_locked, __ATOMIC_ACQUIRE)); }
static void lidra_unlock(void) { __atomic_clear(&lidra_locked, __ATOMIC_RELEASE); }

/* Gives a function a place, or -1. The one after the last is used first, so that a call to
   one that has ended is noticed for as long as can be. */
static int lidra_lend(int which, int64_t number) {
  int found = -1;
  lidra_lock();
  for (int i = 1; i <= 64 && found < 0; i++)
    if (!lidra_all[which].at[(lidra_all[which].last + i) % 64].number) found = (lidra_all[which].last + i) % 64;
  if (found < 0) lidra_put(&lidra_gone, number);
  else lidra_all[which].at[found] = (lidra_place){number, 0, lidra_here}, lidra_all[which].last = found;
  lidra_unlock();
  lidra_here->lends = true;
  return found;
}
static void lidra_keep(int which, int at, intptr_t keeper) {
  lidra_lock();
  lidra_all[which].at[at].of = 0, lidra_all[which].at[at].keeper = keeper;
  lidra_unlock();
}
/* Lets go of what a call was lent, or of what a value kept. */
static void lidra_let_go(const void *of, intptr_t keeper) {
  if (!of && !keeper) return;
  lidra_lock();
  for (int which = 0; which < LIDRA_GIVEN; which++)
    for (int i = 0; i < 64; i++) {
      lidra_place *it = &lidra_all[which].at[i];
      if (it->number && it->of == of && (of || it->keeper == keeper)) lidra_put(&lidra_gone, it->number), it->number = 0;
    }
  lidra_unlock();
}

#ifdef LIDRA_SEALED
__attribute__((import_module("lidra"), import_name("call"))) uint32_t lidra_call(const char *message, uint32_t size);
__attribute__((import_module("lidra"), import_name("reply"))) void lidra_reply(char *to);
static char *lidra_send(const char *message, int64_t size) {
  char *back = malloc(lidra_call(message, size) + 8);
  if (!back) abort();
  lidra_reply(back);
  return back;
}
#else
void lidra_ask(const char *message, int64_t size, char **answer, int64_t *answered);
static char *lidra_send(const char *message, int64_t size) {
  char *back = 0;
  int64_t answered = 0;
  lidra_ask(message, size, &back, &answered);
  return back;
}
#endif

/* What went wrong around a function ends the running call: once the library gives
   control back, if it can be told (`how` is 3), and else at once.
   @spec CLIB-035, CLIB-036, CLIB-039 */
static void lidra_lose(lidra_answer *said, int how) {
  if (how == 3) {
    lidra_lock();
    lidra_answer *lost = lidra_here ? &lidra_here->lost : &lidra_stray;
    lost->size = 0;
    lidra_add(lost, said->at, said->size);
    lidra_unlock();
    return;
  }
  lidra_answer told = {0};
  lidra_put(&told, -1), lidra_put(&told, how);
  lidra_add(&told, said->at, said->size);
  free(lidra_send(told.at, told.size));
  free(told.at);
}
/* Whether the running call is to fail for that. */
static bool lidra_failed(lidra_answer *out) {
  lidra_lock();
  lidra_answer *lost = lidra_here->lost.size ? &lidra_here->lost : &lidra_stray;
  bool any = lost->size;
  if (any) out->size = 0, lidra_add(out, lost->at, lost->size), lost->size = 0;
  lidra_unlock();
  return any;
}

/* Starts what a function is given: a 0, its number and whether C can be told that it failed. */
static void lidra_starts(lidra_answer *its, int which, int at, int how, const char *what) {
  lidra_lock();
  int64_t number = lidra_all[which].at[at].number;
  lidra_unlock();
  lidra_put(its, 0), lidra_put(its, number), lidra_put(its, how);
  if (!number) {
    char said[400];
    snprintf(said, sizeof said, "%s was called after the program had let go of it", what);
    lidra_fail(its, "Ended", "", said);
  }
}
/* Has the program run a function, and gives its answer, or nothing if that failed. */
static char *lidra_asked(lidra_answer *its, int how) {
  if (*(int64_t *)its->at) return lidra_lose(its, how), (char *)0;
  char *back = lidra_send(its->at + 8, its->size - 8);
  int64_t *head = (int64_t *)back;
  if (!*head) return back;
  if (*head == 1) {
    /* Its number stands for the error, and its words for one that the program lost. */
    lidra_answer said = {0};
    lidra_put(&said, -head[1]), lidra_put(&said, 0), lidra_put(&said, 0);
    lidra_add(&said, back + 16, 8 + ((head[2] + 7) & ~(int64_t)7));
    lidra_lose(&said, how);
    free(said.at);
  }
  free(back);
  return 0;
}

/* Ends a call: its answer goes on with the functions that were let go of, and their count. */
static void lidra_over(lidra_running *own, lidra_answer *out) {
  lidra_failed(out);
  if (own->lends) lidra_let_go(own, 0);
  lidra_here = own->below;
  lidra_lock();
  int64_t count = lidra_gone.size / 8;
  if (count) lidra_add(out, lidra_gone.at, lidra_gone.size);
  lidra_put(out, count);
  free(lidra_gone.at);
  lidra_gone = (lidra_answer){0};
  lidra_unlock();
  free(own->lost.at);
}

#define LIDRA_64(of) \
  of(0) of(1) of(2) of(3) of(4) of(5) of(6) of(7) of(8) of(9) of(10) of(11) of(12) of(13) of(14) of(15) \
  of(16) of(17) of(18) of(19) of(20) of(21) of(22) of(23) of(24) of(25) of(26) of(27) of(28) of(29) of(30) of(31) \
  of(32) of(33) of(34) of(35) of(36) of(37) of(38) of(39) of(40) of(41) of(42) of(43) of(44) of(45) of(46) of(47) \
  of(48) of(49) of(50) of(51) of(52) of(53) of(54) of(55) of(56) of(57) of(58) of(59) of(60) of(61) of(62) of(63)
