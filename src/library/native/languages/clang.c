//// cc_library
/* What there is to know of each C library: how a program is told of it, its files, how
   many ways lead into it, which of these is the same one, and how it is called where it
   is in the program. */
typedef void cc_direct(const char *, char **, int64_t *);
typedef void cc_sealed(const char *, const char *, int64_t, char **, int64_t *, const char *, bool (*)(void), char *);
typedef struct cc_library { const char *print, *key, *name, *beside, *helper, *watched, *access; int ways, same, glued; cc_direct *direct; cc_sealed *sealed; } cc_library;
//// cc_known
/* What is known of each C library while the program runs: which of the ones
   started so far it is, its helper, and which ways into it are taken. */
typedef struct cc_known { int64_t born, id; int ways[4]; bool taken[4], whole; char why[160]; } cc_known;
//// cc_turns
static pthread_mutex_t cc_turns = PTHREAD_MUTEX_INITIALIZER;
//// cc_turn
static pthread_cond_t cc_turn = PTHREAD_COND_INITIALIZER;
//// shape_of_CCall
/* A call to a C library: the message with what it is given, where each number and
   each start is at a multiple of 8, and then the answer.
   @spec CLIB-003 */
struct CCall { head head; int library; text *name; char *at; int64_t size, room, next, born; head **given; int64_t count; void *lent; void (*ends)(T_CCall); bool gone, ended; };
//// end_CCall
static void end_CCall(head *it) {
  T_CCall call = (T_CCall)it;
#ifdef GLUED
  cc_let_go(call->lent);
#endif
  for (int64_t i = 0; i < call->count; i++) drop(call->given[i]);
  free(call->given);
  free(call->at);
  drop(call->name);
  free(call);
}
//// cc_start
static T_CCall cc_start(text *library, text *name, int64_t place) {
  T_CCall made = make(sizeof *made, end_CCall);
  int which = 0;
  while (which < cc_count - 1 && (strlen(cc_libraries[which].key) != (size_t)library->size || memcmp(cc_libraries[which].key, library->at, library->size))) which++;
  share_Text(name);
  keep(name);
  made->library = cc_libraries[which].same, made->name = name;
  made->at = 0, made->size = made->room = made->next = 0;
  made->given = 0, made->count = 0, made->lent = 0, made->ends = 0;
  made->born = 0, made->gone = made->ended = false;
  cc_add(made, &place, 8);
  return made;
}
//// cc_add
/* Adds bytes to a message, and then as many as it takes to a multiple of 8. */
static void cc_add(T_CCall call, const void *from, int64_t size) {
  int64_t whole = (size + 7) & ~7ll;
  if (call->size + whole > call->room) {
    call->room = (call->size + whole) * 2 + 64;
    call->at = realloc(call->at, call->room);
    if (!call->at) abort();
  }
  memcpy(call->at + call->size, from, size);
  memset(call->at + call->size + size, 0, whole - size);
  call->size += whole;
}
//// cc_put_bytes
static void cc_put_bytes(T_CCall call, text *value) {
  cc_add(call, &(int64_t){value->size}, 8);
  cc_add(call, value->at, value->size);
  /* C texts end with a zero. */
  cc_add(call, &(int64_t){0}, 8);
}
//// cc_put_text
static void cc_put_text(T_CCall call, text *value) { cc_put_bytes(call, value); }
//// cc_put_maybe
static void cc_put_maybe(T_CCall call, T_Option_Text value) {
  if (value.has) cc_put_bytes(call, value.value);
  else cc_add(call, &(int64_t){-1}, 8);
}
//// cc_put_held
static void cc_put_held(T_CCall call, T_CHeld value) {
  cc_add(call, &value->place, 8);
  call->given = realloc(call->given, (call->count + 1) * sizeof *call->given);
  if (!call->given) abort();
  share_CHeld(value);
  keep(value);
  call->given[call->count++] = (head *)value;
  if (value->born == -2) call->ended = true;
  if (call->born && call->born != value->born) call->gone = true;
  call->born = value->born;
}
//// cc_begin
/* Starts the helper of a library. */
static bool cc_begin(int which) {
  if (cc_state[which].id) return true;
  cc_state[which].why[0] = 0;
  char room[4200];
  const char *path = cc_helper(which, room);
  if (!path) return false;
  static bool ends;
  if (!ends) {
    ends = true, atexit(cc_end);
#if defined LIDRA_CALLED && !defined __wasm__
    pthread_atfork(0, 0, cc_forked);
#endif
  }
  int count = cc_libraries[which].ways, theirs[4], files[7];
  for (int i = 0; i < count; i++) {
    int both[2];
    if (!new_way(both)) {
      close_ends(theirs, i), close_ends(cc_state[which].ways, i);
      return snprintf(cc_state[which].why, 160, "there is no room for %s's helper", cc_libraries[which].name), false;
    }
    cc_state[which].ways[i] = both[0], theirs[i] = both[1];
  }
  int nothing = open("/dev/null", O_RDONLY | O_CLOEXEC);
  files[0] = nothing, files[1] = files[2] = 2;
  for (int i = 0; i < count; i++) files[3 + i] = theirs[i];
  char ways[8];
  snprintf(ways, sizeof ways, "%d", count);
  fflush(stderr);
  pid_t id = 0;
  int why = far_spawn(path, (char *const[]){(char *)path, ways, 0}, files, 3 + count, &id);
  cc_state[which].id = id;
  close(nothing);
  close_ends(theirs, count);
  if (why) {
    close_ends(cc_state[which].ways, count), cc_state[which].id = 0;
    return snprintf(cc_state[which].why, 160, "%s's helper could not be started: %s", cc_libraries[which].name, strerror(why)), false;
  }
  cc_state[which].born++;
  return true;
}
//// cc_forked
/* A copy of the program that `fork` made has none of its helpers.
   @spec CARRIED-007 */
static void cc_forked(void) {
  pthread_mutex_init(&cc_turns, 0);
  for (int which = 0; which < cc_count; which++) {
    if (!cc_state[which].id) continue;
    close_ends(cc_state[which].ways, cc_libraries[which].ways);
    cc_state[which].id = 0;
    memset(cc_state[which].taken, 0, sizeof cc_state[which].taken);
  }
}
//// new_way
/* A line to another program, on which both can speak. The first end is ours. */
static bool new_way(int ends[2]) {
  if (socketpair(AF_UNIX, SOCK_STREAM, 0, ends)) return false;
  fcntl(ends[0], F_SETFD, FD_CLOEXEC), fcntl(ends[1], F_SETFD, FD_CLOEXEC);
  fcntl(ends[0], F_SETFL, O_NONBLOCK);
  return true;
}
//// cc_watched
/* Whether a library runs where its use of memory is watched, and so in a helper.
   @spec RACE-020, RACE-021 */
static bool cc_watched(int which) { return testing && cc_libraries[which].watched[0] && getenv("LIDRA_WATCHED"); }
//// cc_helper
/* Where a library's helper is: beside the program if it came with it, or where it
   was when the program was built.
   @spec CLIB-024 */
static const char *cc_helper(int which, char *room) {
#ifdef LIDRA_CALLED
  char why[80];
  const char *files = call_files(why);
  if (!files) return snprintf(cc_state[which].why, 160, "%s's helper could not be started: %s", cc_libraries[which].name, why), (const char *)0;
  return snprintf(room, 4200, "%s/%s", files, cc_libraries[which].helper), room;
#endif
  if (cc_watched(which)) return cc_libraries[which].watched;
  int size = own_path(room, 4096);
  if (size > 0) {
    snprintf(room + size, 4200 - size, ".%s", cc_libraries[which].beside);
    if (!access(room, X_OK)) return room;
  }
  return cc_libraries[which].helper;
}
//// cc_stopped
/* The helper has ended, and with it all that the library remembered.
   @spec LIB-002, LIB-004 */
static void cc_stopped(int which) {
  if (!cc_state[which].id) return;
  int status = 0;
  const char *name = cc_libraries[which].name;
  close_ends(cc_state[which].ways, cc_libraries[which].ways);
  if (waitpid(cc_state[which].id, &status, 0) == cc_state[which].id && WIFSIGNALED(status)) snprintf(cc_state[which].why, 160, "%s was stopped by signal %d", name, WTERMSIG(status));
  else snprintf(cc_state[which].why, 160, "%s stopped with exit code %d", name, WEXITSTATUS(status));
  cc_state[which].id = 0;
}
//// cc_end
/* @spec LIB-016 */
static void cc_end(void) {
  for (int which = 0; which < cc_count; which++) {
    if (!cc_state[which].id) continue;
    close_ends(cc_state[which].ways, cc_libraries[which].ways);
    for (int i = 0; i < 100 && cc_state[which].id; i++) {
      if (waitpid(cc_state[which].id, 0, WNOHANG)) cc_state[which].id = 0;
      else poll(0, 0, i < 50 ? 1 : 10);
    }
    if (cc_state[which].id) kill(cc_state[which].id, SIGKILL), waitpid(cc_state[which].id, 0, 0);
  }
}
//// cc_move
/* Moves bytes to or from a helper. Gives 1 when all have moved, 0 if the helper has
   ended, and -1 if this task is to stop first. */
static int cc_move(int way, char *at, int64_t size, bool out, bool patient) {
  while (size) {
    ssize_t moved = out ? quiet_write(way, at, size) : read(way, at, size);
    if (moved > 0) {
      at += moved, size -= moved;
      continue;
    }
    if (moved < 0 && errno == EINTR) continue;
    if (!moved || errno != EAGAIN) return 0;
    if (!patient && must_stop()) return -1;
    poll(&(struct pollfd){way, out ? POLLOUT : POLLIN}, 1, patient ? -1 : how_long());
  }
  return 1;
}
//// cc_call
/* Has a library work on a message, and gives its answer, or nothing if it stopped.
   `born` is the start of it that a handle needs, if any, and then the one that
   answered. A `patient` call cannot be stopped. `call` is what the functions that it
   gives were lent for.
   @spec CLIB-023, LIB-003, LIB-005 */
static char *cc_call(const void *call, int which, const char *message, int64_t size, int64_t *born, int64_t *answered, bool patient) {
#ifdef __wasm__
  if (!cc_libraries[which].direct && !cc_libraries[which].sealed) not_inside(cc_libraries[which].name);
#endif
  int way = -1, count = cc_libraries[which].ways;
  char *answer = 0;
  pthread_mutex_lock(&cc_turns);
#ifdef GLUED
  /* A call from inside a function that the library waits for goes the way of that. */
  cc_run *outer = cc_outer(which);
  while (outer && outer->busy) {
    if (!patient && must_stop()) return pthread_mutex_unlock(&cc_turns), (char *)0;
    cc_wait();
  }
  if (outer) outer->busy = true, way = outer->way;
#endif
  while (way < 0) {
    for (int i = 0; i < count && way < 0; i++)
      if (!cc_state[which].taken[i]) way = i;
    if (way >= 0) break;
    if (!patient && must_stop()) return pthread_mutex_unlock(&cc_turns), (char *)0;
    cc_wait();
  }
  bool watched = cc_watched(which), inside = !watched && (cc_libraries[which].direct || cc_libraries[which].sealed);
  if (*born && (cc_state[which].born != *born || (!inside && !cc_state[which].id))) {
#ifdef GLUED
    if (outer) outer->busy = false, pthread_cond_broadcast(&cc_turn);
#endif
    pthread_mutex_unlock(&cc_turns);
    *answered = -1;
    return 0;
  }
  bool there = inside || cc_begin(which);
  int file = cc_state[which].ways[way];
  if (!cc_state[which].born) cc_state[which].born = 1;
  int64_t now = *born = cc_state[which].born;
  cc_state[which].taken[way] = true;
#ifdef GLUED
  bool glued = cc_libraries[which].glued;
  cc_run run = {.which = which, .way = way, .born = now, .acting = acting, .catching = catching, .below = cc_here, .next = cc_runs};
#ifdef TASKS
  run.of = me;
#endif
#ifdef LIDRA_CALLED
  run.call = this_call;
#endif
  cc_here = cc_runs = &run;
  if (call) cc_lend_all((T_CCall)call, now);
#endif
  pthread_mutex_unlock(&cc_turns);
  if (inside && cc_libraries[which].direct) cc_libraries[which].direct(message, &answer, answered), answer = taken_over(answer, *answered);
  else if (inside) {
    char why[160];
    cc_libraries[which].sealed(cc_libraries[which].name, message, size, &answer, answered, cc_libraries[which].access, patient ? 0 : must_stop, why);
    answer = taken_over(answer, *answered);
    if (!answer || why[0] == '?') {
      pthread_mutex_lock(&cc_turns);
      cc_state[which].whole = why[0] == '!';
      if (!answer) memcpy(cc_state[which].why, why + cc_state[which].whole, 160 - cc_state[which].whole);
      cc_state[which].born++;
      pthread_mutex_unlock(&cc_turns);
    }
  } else if (there) {
    int64_t back = 0;
    int well = cc_move(file, (char *)&size, 8, true, patient);
    if (well == 1) well = cc_move(file, (char *)message, size, true, patient);
    if (well == 1) well = cc_move(file, (char *)&back, 8, false, patient);
#ifdef GLUED
    while (glued && well == 1 && back < 0) well = cc_serve(&run, file, &back, patient || run.thrown);
#endif
    if (well == 1) {
      answer = malloc(back + 1);
      if (!answer) abort();
      bool waits = patient;
#ifdef GLUED
      /* A stop that came inside a given function waits for the whole answer, as it did for
         its size: the helper is well, and gives the rest in a moment.
         @spec GLUE-025 */
      waits = waits || run.thrown;
#endif
      well = cc_move(file, answer, back, false, waits);
      *answered = back;
    }
    if (well != 1) {
      free(answer);
      answer = 0;
      pthread_mutex_lock(&cc_turns);
      if (cc_state[which].id && cc_state[which].born == now) {
        if (well < 0) kill(cc_state[which].id, SIGKILL);
        cc_stopped(which);
      }
      pthread_mutex_unlock(&cc_turns);
    }
  }
#ifdef GLUED
  answer = cc_over(&run, outer, answer, answered, glued);
  if (run.thrown) cc_throw(run.thrown);
#else
  pthread_mutex_lock(&cc_turns);
  cc_state[which].taken[way] = false;
  pthread_cond_signal(&cc_turn);
  pthread_mutex_unlock(&cc_turns);
#endif
  return answer;
}
//// cc_wait
/* Waits a little for another call to end, or for news of one. */
static void cc_wait(void) {
  struct timespec until;
  clock_gettime(CLOCK_REALTIME, &until);
  until.tv_nsec += 20000000;
  if (until.tv_nsec >= 1000000000) until.tv_nsec -= 1000000000, until.tv_sec++;
  pthread_cond_timedwait(&cc_turn, &cc_turns, &until);
}
//// cc_lent
/* A function of the program that a start of a library has. */
typedef struct cc_lent {
  int64_t number, born;
  int which;
  closure *run;
  struct cc_lent *next;
#ifdef LIDRA_CALLED
  struct call *call;
#endif
} cc_lent;
//// cc_lents
/* All of them, each in the row that its number falls in. A package of Go lets go of one
   only when it tidies up, so there may be thousands. */
static struct { cc_lent **at; int64_t room, count; } cc_lents;
//// cc_run
/* A call that is under way. The library may have `asked` for a function of the program,
   which runs now and may be `busy` with a call of its own. `lost` is the last error of
   one, `from` whose it is, and `halted` says that it ends the call whatever the library
   gives. `thrown` is where a bug or a stop in one goes on to, once the call is over.
   What the library was given back stays until then too. `over` is what a library says
   that ended the call around such a function, as an answer. */
typedef struct cc_run {
  int which, way, thrown;
  int64_t born, losses, count;
  bool asked, busy, halted, acting, catching;
  error *lost;
  closure *from;
  head **later;
  char *over;
  int64_t over_size;
  struct cc_run *below, *next;
#ifdef TASKS
  task *of;
#endif
#ifdef LIDRA_CALLED
  struct call *call;
#endif
} cc_run;
//// cc_runs
/* All of them, the last first. */
static cc_run *cc_runs;
//// cc_here
/* The innermost call of this thread. */
#ifndef LIDRA_CALLED
static _Thread_local cc_run *cc_here;
#endif
//// cc_lend
/* Lets a library run a function of the program, until it lets go of it.
   @spec GLUE-003, GLUE-004 */
static void cc_lend(T_CCall call, closure *run) {
  static _Atomic int64_t numbers;
  cc_lent *made = malloc(sizeof *made);
  if (!made) abort();
  share_Function(run);
  keep(run);
  *made = (cc_lent){.number = ++numbers, .which = call->library, .run = run, .next = call->lent};
#ifdef LIDRA_CALLED
  made->call = this_call, this_call->forgets[FORGET_LENT] = cc_forget;
#endif
  cc_add(call, &made->number, 8);
  call->lent = made;
}
//// cc_lend_all
/* Puts what a call lends on the list, as it is about to go. */
static void cc_lend_all(T_CCall call, int64_t born) {
  for (cc_lent *next, *one = call->lent; one; one = next) {
    next = one->next;
    if (cc_lents.count == cc_lents.room) {
      int64_t room = cc_lents.room ? 2 * cc_lents.room : 16;
      cc_lent **at;
      LASTS(at = malloc(room * sizeof *at));
      if (!at) abort();
      memset(at, 0, room * sizeof *at);
      for (int64_t i = 0; i < cc_lents.room; i++)
        for (cc_lent *after, *it = cc_lents.at[i]; it; it = after) {
          after = it->next, it->next = at[it->number & (room - 1)];
          at[it->number & (room - 1)] = it;
        }
      free(cc_lents.at);
      cc_lents.at = at, cc_lents.room = room;
    }
    cc_lent **row = &cc_lents.at[one->number & (cc_lents.room - 1)];
    one->born = born, one->next = *row, *row = one, cc_lents.count++;
  }
  call->lent = 0;
}
//// cc_is_mine
/* Whether this call lent a function. A program is one call. */
static inline bool cc_is_mine(const cc_lent *it) {
#ifdef LIDRA_CALLED
  return it->call == this_call;
#else
  return true;
#endif
}
//// cc_unlend
/* Takes one function off the list by its number, or all that one start of a library
   had if there is none. What another call lent goes when that is over. */
static cc_lent *cc_unlend(int which, int64_t number, int64_t born) {
  cc_lent *gone = 0;
  pthread_mutex_lock(&cc_turns);
  int64_t first = number & (cc_lents.room - 1), last = number ? first + 1 : cc_lents.room;
  for (int64_t i = first; i < last && cc_lents.room; i++)
    for (cc_lent **it = &cc_lents.at[i]; *it;) {
      cc_lent *one = *it;
      if (cc_is_mine(one) && one->which == which && (number ? one->number == number : one->born == born)) *it = one->next, one->next = gone, gone = one, cc_lents.count--;
      else it = &one->next;
    }
  pthread_mutex_unlock(&cc_turns);
  return gone;
}
//// cc_let_go
/* What a function holds may be a library's, so nobody has the lock here. */
static void cc_let_go(cc_lent *gone) {
  for (cc_lent *next; gone; gone = next) next = gone->next, drop(gone->run), free(gone);
}
//// cc_outer
/* The call of a library that waits for what this task does, if one does. */
static cc_run *cc_outer(int which) {
  for (cc_run *run = cc_runs; run; run = run->next) {
    if (run->which != which || !run->asked) continue;
#ifdef LIDRA_CALLED
    /* A function of the caller's may have made this call. */
#ifdef TASKS
    task *mine = me;
    for (struct call *call = this_call; call; mine = call->by_task, call = call->by)
      for (task *it = mine; it; it = it->of ? it->of->by : 0)
        if (it == run->of) return run;
#else
    for (struct call *call = this_call; call; call = call->by)
      if (call == run->call) return run;
#endif
#elif defined TASKS
    for (task *it = me; it; it = it->of ? it->of->by : 0)
      if (it == run->of) return run;
#else
    return run;
#endif
  }
  return 0;
}
//// cc_asked
/* What a library calls, which may have memory of its own. */
static void cc_asked(int which, const char *message, int64_t size, char **answer, int64_t *answered) {
#ifdef GLUED
  cc_ask(which, message, size, answer, answered);
  *answer = given_away(*answer, *answered);
#endif
}
//// cc_ask
/* Runs a function of the program for a library: a message has the function's number,
   whether the library can be told of an error, and what it is given. The answer has a
   0 and the result, or 1, or 2 if the library is to stop, and then the number of the
   failure and its words. Any thread of the library may ask, one at a time.
   @spec GLUE-003, GLUE-005, GLUE-006, GLUE-008 */
static void cc_ask(int which, const char *message, int64_t size, char **answer, int64_t *answered) {
  static _Atomic int64_t losses;
  int64_t head[2];
  memcpy(head, message, 16);
  cc_run *run;
  closure *code = 0;
  pthread_mutex_lock(&cc_turns);
  for (;;) {
    run = cc_here && cc_here->which == which ? cc_here : 0;
    for (cc_run *it = cc_runs; it && !run; it = it->next)
      if (it->which == which && !it->asked) run = it;
    if (run && !run->asked) break;
    cc_wait();
  }
  run->asked = true;
  for (cc_lent *it = cc_lents.room ? cc_lents.at[head[0] & (cc_lents.room - 1)] : 0; it; it = it->next)
    if (cc_is_mine(it) && it->number == head[0] && it->which == which) keep(code = it->run);
  pthread_mutex_unlock(&cc_turns);
  if (head[0] < 0 && !run->over) {
    run->over_size = size - 16, run->over = malloc(size);
    if (!run->over) abort();
    memcpy(run->over, message + 16, size - 16);
  }
  T_CCall call = make(sizeof *call, end_CCall);
  call->library = which, call->name = text_say(text_room(0), "a function"), call->next = 0, call->born = run->born;
  call->given = 0, call->count = 0, call->lent = 0, call->ends = 0, call->gone = call->ended = false;
  call->size = call->room = size - 16, call->at = malloc(size);
  if (!call->at) abort();
  memcpy(call->at, message + 16, size - 16);
  /* A bug or a stop goes on only after the library's call is over, since what is
     between here and there is the library's. */
  jmp_buf bugs, tries;
  bool acts = acting, catches = catching;
  int deep = depth, thrown = 0;
  error *why = 0;
  memcpy(&bugs, &after_bug, sizeof bugs), memcpy(&tries, &after_try, sizeof tries);
  acting = run->acting, catching = run->catching;
#ifdef TASKS
  task *mine = me;
  me = run->of;
  jmp_buf stops;
  memcpy(&stops, &me->out, sizeof stops);
  if (setjmp(me->out)) thrown = 1;
  else
#endif
  if (setjmp(after_bug)) thrown = 2;
  else if (setjmp(after_try)) thrown = 3;
  else if (code) {
    keep(call);
    ((void (*)(closure *, T_CCall))code->code)(code, call);
    why = failed, failed = 0;
  }
#ifdef TASKS
  memcpy(&me->out, &stops, sizeof stops);
  me = mine;
#endif
  memcpy(&after_bug, &bugs, sizeof bugs), memcpy(&after_try, &tries, sizeof tries);
  acting = acts, catching = catches, depth = deep;
  if (call->ends) call->ends(call);
  fflush(stdout);
  if (code && !why && !thrown && !call->gone) {
    *answer = call->at, *answered = call->size;
    call->at = 0;
  } else {
    text *said = why ? why->kind->words(why) : text_say(text_room(60), thrown ? "the program stopped" : code ? "the library has restarted since this was made, so it is gone" : "the program no longer has this function");
    T_CCall told = make(sizeof *told, end_CCall);
    *told = (struct CCall){.head = told->head, .name = text_room(0)};
    cc_add(told, &(int64_t){thrown || !(head[1] & 1) ? 2 : 1}, 8);
    if (run->lost) drop(run->lost);
    run->lost = why, run->from = code, run->losses = ++losses;
    if (thrown) run->thrown = thrown;
    if (why && !(head[1] & 1)) run->halted = true;
    cc_add(told, &run->losses, 8);
    cc_put_bytes(told, said);
    drop(said);
    *answer = told->at, *answered = told->size;
    told->at = 0;
    drop(told);
  }
  if (call->count) {
    run->later = realloc(run->later, (run->count + 1) * sizeof *run->later);
    if (!run->later) abort();
    run->later[run->count++] = (struct head *)call;
  } else drop(call);
  if (code) drop(code);
  pthread_mutex_lock(&cc_turns);
  run->asked = false;
  pthread_cond_broadcast(&cc_turn);
  pthread_mutex_unlock(&cc_turns);
}
//// cc_turned
/* A function has read what it was given, and its result comes next. */
static void cc_turned(T_CCall call) {
  free(call->at);
  call->at = 0, call->size = call->room = call->next = 0;
  cc_add(call, &(int64_t){0}, 8);
}
//// cc_serve
/* Runs what a helper asks for, whose size below zero is `back`, and then hears the
   next size. Gives what `cc_move` does. */
static int cc_serve(cc_run *run, int file, int64_t *back, bool patient) {
  int64_t size = -*back;
  char *asked = malloc(size + 8), *answer = 0;
  if (!asked) abort();
  int well = cc_move(file, asked, size, false, patient);
  if (well == 1) {
    int64_t answered = 0;
    cc_ask(run->which, asked + 8, size - 8, &answer, &answered);
    /* A call from inside may have ended the helper, and its files with it. */
    pthread_mutex_lock(&cc_turns);
    bool there = cc_state[run->which].id && cc_state[run->which].born == run->born;
    pthread_mutex_unlock(&cc_turns);
    int64_t head[2] = {-(answered + 8), *(int64_t *)asked};
    patient = patient || run->thrown;
    well = there ? cc_move(file, (char *)head, 16, true, patient) : 0;
    if (well == 1) well = cc_move(file, answer, answered, true, patient);
    if (well == 1) well = cc_move(file, (char *)back, 8, false, patient);
  }
  free(answer);
  free(asked);
  return well;
}
//// cc_lost
/* The program's own error that ended the last call of this thread, and the function
   that it came from. */
#ifndef LIDRA_CALLED
static _Thread_local struct { error *why; closure *from; } cc_lost;
#endif
//// cc_passed
/* Gives back the error of this function if that is what ended the last call.
   @spec GLUE-007, GLUE-008 */
static void cc_passed(closure *run) {
  if (cc_lost.why && cc_lost.from == run) failed = cc_lost.why, cc_lost.why = 0;
}
//// cc_own
/* Gives back the error that ended the last call if it is of this kind, whichever
   function it came from: the library may have had that since an earlier call. */
static inline void cc_own(text *kind) {
#ifdef GLUED
  if (cc_lost.why && strlen(cc_lost.why->kind->name) == (size_t)kind->size && !memcmp(cc_lost.why->kind->name, kind->at, kind->size)) failed = cc_lost.why, cc_lost.why = 0;
#endif
}
//// cc_over
/* Ends a call: takes from the answer which functions the library let go of, and tells
   whether an error of the program ended it. */
static char *cc_over(cc_run *run, cc_run *outer, char *answer, int64_t *answered, bool glued) {
  cc_lent *gone = 0;
  pthread_mutex_lock(&cc_turns);
  /* Another thread of the library may have asked for something last. */
  while (run->asked) cc_wait();
  for (cc_run **it = &cc_runs; *it; it = &(*it)->next)
    if (*it == run) {
      *it = run->next;
      break;
    }
  cc_here = run->below;
  /* What is let go of below may be the library's, which is a call too. */
  if (outer) outer->busy = false;
  else cc_state[run->which].taken[run->way] = false;
  pthread_cond_broadcast(&cc_turn);
  bool died = cc_state[run->which].born != run->born || (cc_libraries[run->which].helper[0] && !cc_state[run->which].id);
  pthread_mutex_unlock(&cc_turns);
  if (answer && glued && !died) {
    int64_t count = *(int64_t *)(answer + *answered - 8);
    *answered -= 8 * (count + 1);
    for (int64_t i = 0; i < count; i++) {
      cc_lent *one = cc_unlend(run->which, *(int64_t *)(answer + *answered + 8 * i), 0);
      if (one) one->next = gone, gone = one;
    }
  }
  if (died) cc_let_go(cc_unlend(run->which, 0, run->born));
  cc_let_go(gone);
  for (int64_t i = 0; i < run->count; i++) drop(run->later[i]);
  free(run->later);
  if (run->over) free(answer), answer = run->over, *answered = run->over_size;
  int64_t how = answer ? *(int64_t *)answer : 1;
  if (run->lost && (run->halted || !answer || -how == run->losses)) {
    text *said = run->lost->kind->words(run->lost);
    T_CCall told = make(sizeof *told, end_CCall);
    *told = (struct CCall){.head = told->head, .name = text_room(0)};
    cc_add(told, &(int64_t){1}, 8);
    text *parts[3] = {text_say(text_room(0), run->lost->kind->name), text_room(0), said};
    for (int i = 0; i < 3; i++) {
      cc_add(told, &(int64_t){parts[i]->size}, 8);
      cc_add(told, parts[i]->at, parts[i]->size);
      drop(parts[i]);
    }
    free(answer);
    answer = told->at, *answered = told->size;
    told->at = 0;
    drop(told);
    if (cc_lost.why) drop(cc_lost.why);
    cc_lost.why = run->lost, cc_lost.from = run->from;
  } else if (run->lost) drop(run->lost);
  return answer;
}
//// cc_throw
/* Goes on with a bug or a stop that happened while a library waited. */
static _Noreturn void cc_throw(int where) {
#ifdef TASKS
  if (where == 1) longjmp(me->out, 1);
#endif
  if (where == 3) longjmp(after_try, 1);
  bugged = true;
  longjmp(after_bug, 1);
}
//// cc_send
/* Has the library do what a call says. Gives whether it went well. */
static bool cc_send(T_CCall call) {
  fflush(stdout);
  int64_t size = 0;
  bool apart = call_begins && cc_libraries[call->library].ways > 1 && cc_watched(call->library) && call_begins();
#ifdef GLUED
  if (cc_lost.why) drop(cc_lost.why), cc_lost.why = 0;
#endif
  char *answer = call->gone || call->ended ? 0 : cc_call(call, call->library, call->at, call->size, &call->born, &size, false);
  if (apart) call_ends();
  free(call->at);
  call->at = answer, call->size = size, call->next = 8;
  if (size < 0) call->gone = true;
  return answer && !*(int64_t *)answer;
}
//// cc_next
static int64_t cc_next(T_CCall call) {
  int64_t made = *(int64_t *)(call->at + call->next);
  call->next += 8;
  return made;
}
//// cc_take_bytes
static text *cc_take_bytes(T_CCall call) {
  int64_t size = cc_next(call);
  text *made = text_of(call->at + call->next, size);
  call->next += (size + 7) & ~7ll;
  return made;
}
//// cc_take_text
static text *cc_take_text(T_CCall call) { return cc_take_bytes(call); }
//// cc_take_maybe
static T_Option_Text cc_take_maybe(T_CCall call) { return cc_is_missing(call) ? (T_Option_Text){0} : (T_Option_Text){true, cc_take_bytes(call)}; }
//// shape_of_CShut
struct CShut_T { any_shut is; };
//// any_shut
/* The values that a call of a generic function gives a library closed: the library has
   only the place of each, counted from 1. Equal values have one place, which `places`
   finds by their hash.
   @spec GO-019 */
typedef struct { head head; pthread_mutex_t lock; int64_t count, room, rows, *places; char *at; } any_shut;
//// any_shut_end
static void any_shut_end(head *it, const facts *of) {
  any_shut *shut = (any_shut *)it;
  if (of->drop)
    for (int64_t i = 0; i < shut->count; i++) of->drop(shut->at + i * of->size);
  pthread_mutex_destroy(&shut->lock);
  free(shut->places), free(shut->at), free(shut);
}
//// any_shut_make
static any_shut *any_shut_make(void (*end)(head *)) {
  any_shut *made = make(sizeof *made, end);
  pthread_mutex_init(&made->lock, 0);
  made->count = made->room = made->rows = 0, made->places = 0, made->at = 0;
  return made;
}
//// any_shut_add
static int64_t any_shut_add(const facts *of, any_shut *shut, const void *value) {
  if (shut->count == shut->room) {
    shut->room = shut->room ? shut->room * 2 : 8;
    shut->at = realloc(shut->at, shut->room * of->size + 1);
    if (!shut->at) abort();
  }
  if (of->keep) of->keep(value);
  memcpy(shut->at + shut->count * of->size, value, of->size);
  return ++shut->count;
}
//// any_shut_put
/* Any thread of the library may ask for a function, so the value is shared already. */
static void any_shut_put(const facts *of, T_CCall call, const void *value, any_shut *shut) {
  pthread_mutex_lock(&shut->lock);
  int64_t place = any_shut_add(of, shut, value);
  pthread_mutex_unlock(&shut->lock);
  cc_add(call, &place, 8);
}
//// any_shut_put_same
static void any_shut_put_same(const facts *of, T_CCall call, const void *value, any_shut *shut, bool (*same)(void *, void *), uint64_t (*hash)(void *)) {
  pthread_mutex_lock(&shut->lock);
  if (shut->count == shut->room) {
    /* Half of the rows at least stay empty. */
    shut->rows = shut->rows ? shut->rows * 2 : 16;
    free(shut->places);
    shut->places = calloc(shut->rows, sizeof *shut->places);
    if (!shut->places) abort();
    for (int64_t i = 0; i < shut->count; i++) {
      uint64_t row = hash(shut->at + i * of->size) & (shut->rows - 1);
      while (shut->places[row]) row = (row + 1) & (shut->rows - 1);
      shut->places[row] = i + 1;
    }
  }
  uint64_t row = hash(value) & (shut->rows - 1);
  while (shut->places[row] && !same(shut->at + (shut->places[row] - 1) * of->size, value)) row = (row + 1) & (shut->rows - 1);
  if (!shut->places[row]) shut->places[row] = any_shut_add(of, shut, value);
  int64_t place = shut->places[row];
  pthread_mutex_unlock(&shut->lock);
  cc_add(call, &place, 8);
}
//// any_shut_take
static void any_shut_take(const facts *of, T_CCall call, void *to, any_shut *shut) {
  int64_t place = cc_next(call);
  pthread_mutex_lock(&shut->lock);
  memcpy(to, shut->at + (place - 1) * of->size, of->size);
  if (of->keep) of->keep(to);
  pthread_mutex_unlock(&shut->lock);
}
//// cc_is_missing
/* Whether nothing stands next in the answer: a zero for what is held or a record,
   and -1 for a text. Steps over it, and over the mark of a record that is there. */
static bool cc_is_missing(T_CCall call) {
  int64_t next = *(int64_t *)(call->at + call->next);
  if (next == -1 || !next || next == -2) call->next += 8;
  return next == -1 || !next;
}
//// shape_of_CHeld
/* Something that stays in a C library: where it is there, which start of the
   library made it, what frees it, and the ones that its call was given.
   @spec IMP-023, CLIB-012 */
struct CHeld {
  head head;
  int library;
  int64_t place, born, freed, count;
  head **given;
#ifdef LIDRA_CALLED
  struct CHeld *next, **at;
#endif
};
//// cc_note_held
/* Has the call give back what it still has in a library when a bug ends it.
   @spec CALLED-044 */
static void cc_note_held(T_CHeld it) {
#ifdef LIDRA_CALLED
  pthread_mutex_lock(&cc_turns);
  struct CHeld **all = &this_call->held;
  it->next = *all, it->at = all;
  if (*all) (*all)->at = &it->next;
  *all = it;
  pthread_mutex_unlock(&cc_turns);
  this_call->forgets[FORGET_HELD] = cc_forget_held;
#endif
}
//// cc_forget
/* Ends what a call lent to libraries, before its memory goes.
   @spec CARRIED-006 */
static void cc_forget(void) {
#ifdef LIDRA_CALLED
#ifdef GLUED
  pthread_mutex_lock(&cc_turns);
  for (int64_t i = 0; i < cc_lents.room; i++)
    for (cc_lent **it = &cc_lents.at[i]; *it;)
      if (cc_is_mine(*it)) *it = (*it)->next, cc_lents.count--;
      else it = &(*it)->next;
  pthread_mutex_unlock(&cc_turns);
#endif
#endif
}
//// cc_forget_held
/* Lets go of what a call still holds in libraries.
   @spec CARRIED-006 */
static void cc_forget_held(void) {
#ifdef LIDRA_CALLED
  for (T_CHeld it = this_call->held; it; it = it->next) {
    if (it->freed < 0) continue;
    int64_t message[2] = {it->freed, it->place}, size = 0;
    free(cc_call(0, it->library, (char *)message, sizeof message, &it->born, &size, true));
  }
#endif
}
//// end_CHeld
/* @spec IMP-025, CLIB-012 */
static void end_CHeld(head *it) {
  T_CHeld held = (T_CHeld)it;
#ifdef LIDRA_CALLED
  pthread_mutex_lock(&cc_turns);
  *held->at = held->next;
  if (held->next) held->next->at = held->at;
  pthread_mutex_unlock(&cc_turns);
#endif
  if (held->freed >= 0) {
    int64_t message[2] = {held->freed, held->place}, size = 0;
    free(cc_call(0, held->library, (char *)message, sizeof message, &held->born, &size, true));
  }
  for (int64_t i = 0; i < held->count; i++) drop(held->given[i]);
  free(held->given);
  free(held);
}
//// cc_made_up
/* What a mock gives where the library would give something that stays in it. */
static T_CHeld cc_made_up(void) {
  T_CHeld made = make(sizeof *made, end_CHeld);
  made->library = 0, made->place = 0, made->born = -1, made->freed = -1, made->count = 0, made->given = 0;
  cc_note_held(made);
  return made;
}
//// cc_end_lent
/* What stays in the library was only lent to a function, which is over now.
   @spec CLIB-039, GLUE-011 */
static void cc_end_lent(T_CCall call) {
  for (int64_t i = 0; i < call->count; i++) {
    T_CHeld held = (T_CHeld)call->given[i];
    if (held->freed == -2) held->born = -2;
  }
}
//// cc_take_held
static T_CHeld cc_take_held(T_CCall call, int64_t freed) {
  T_CHeld made = make(sizeof *made, end_CHeld);
  made->library = call->library, made->place = cc_next(call), made->born = call->born;
  made->freed = freed, made->count = call->count, made->given = 0;
  cc_note_held(made);
  if (call->count) {
    made->given = malloc(call->count * sizeof *made->given);
    if (!made->given) abort();
    for (int64_t i = 0; i < call->count; i++) keep(made->given[i] = call->given[i]);
  }
  if (freed == -2) {
    call->given = realloc(call->given, (call->count + 1) * sizeof *call->given);
    if (!call->given) abort();
    share_CHeld(made);
    keep(made);
    call->given[call->count++] = (head *)made, call->ends = cc_end_lent;
  }
  return made;
}
//// cc_fault
/* What went wrong: the library's name for it, its code and its words. */
static text *cc_fault(T_CCall call, int part) {
  if (call->at) {
    int64_t next = 8;
    for (; part; part--) next += 8 + ((*(int64_t *)(call->at + next) + 7) & ~7ll);
    return text_of(call->at + next + 8, *(int64_t *)(call->at + next));
  }
  text *said = text_room(80);
  if (call->ended) return part == 1 ? said : text_say(said, part ? "this was only lent to a function, which is over" : "Ended");
  if (call->gone) return part == 1 ? said : text_say(said, part ? "the library has restarted since this was made, so it is gone" : "LibraryRestarted");
  if (part < 2) return said;
  pthread_mutex_lock(&cc_turns);
  said = text_say(said, cc_state[call->library].id ? "it was stopped" : cc_state[call->library].why);
  bool whole = cc_state[call->library].whole;
  pthread_mutex_unlock(&cc_turns);
  return whole ? said : text_add(text_say(said, " while it ran "), call->name);
}
//// cc_fault_name
static text *cc_fault_name(T_CCall call) { return cc_fault(call, 0); }
//// cc_fault_code
static text *cc_fault_code(T_CCall call) { return cc_fault(call, 1); }
//// cc_fault_said
static text *cc_fault_said(T_CCall call) { return cc_fault(call, 2); }
