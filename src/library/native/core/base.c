/* What each caller gets a copy of, made for what it gives, and what none gets a copy of,
   so that the quick way to it stays small. */
#define WITHIN __attribute__((always_inline))
#define APART __attribute__((noinline))

#ifdef __linux__
/* Newer systems read numbers with functions that older ones lack. Lidra has no use for them.
   @spec LINUX-021 */
#include <features.h>
#undef __GLIBC_USE_C2X_STRTOL
#define __GLIBC_USE_C2X_STRTOL 0
#undef __GLIBC_USE_C23_STRTOL
#define __GLIBC_USE_C23_STRTOL 0
#endif
#include <errno.h>
#include <fcntl.h>
#include <math.h>
#include <signal.h>
#include <stdarg.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>
#ifdef __wasm__
#include <dirent.h>
#include "host.h"
#elif defined _WIN32
#include <setjmp.h>
/* A jump back only puts the stack back, as elsewhere. The system's own way visits every
   function in between, and does not know all of them. */
#undef setjmp
#define setjmp(room) _setjmp(room, 0)
#else
#include <dirent.h>
#include <dlfcn.h>
#include <netinet/in.h>
#include <netinet/tcp.h>
#include <poll.h>
#include <pthread.h>
#include <setjmp.h>
#include <spawn.h>
#include <strings.h>
#include <sys/socket.h>
#include <sys/wait.h>
#endif

#ifdef LIDRA_CALLED
/* A library in another program. All that a call changes hangs on the call, whichever
   thread works for it. Its memory is on a list, so that its end can give back all of
   it, also where a bug cut the call short. What lasts longer is on no list.
   @spec CALLED-044 */
typedef struct owned { struct owned *next, **at; } owned;
struct call;
static _Thread_local struct call *this_call;
static _Thread_local bool lasting;
/* What a function of the caller's gave last, for the task that asked it. */
static _Thread_local void *cross_answer;
/* `clang.c` says what these are: the call of a C library that this thread is in, and the
   error that ended the last one. */
static _Thread_local struct cc_run *cc_here;
static _Thread_local struct { struct error *why; struct closure *from; } cc_lost;
/* The same of the libraries that an engine runs, as `far.c` has them. */
static _Thread_local struct { struct error *why; struct closure *from; } far_lost;
static _Thread_local struct text *far_failure;
/* The folder where the helpers of its libraries are, or nothing and why not. */
static const char *call_files(char why[80]);
/* `files.c` says what it is. A call that a bug ended must leave none for the next. */
static _Thread_local struct text *file_trouble;
static owned **call_owned(void);
static void call_locks(void), call_unlocks(void);
#define LASTS(what) do { lasting = true; what; lasting = false; } while (0)
static void own_link(owned *it) {
  if (lasting) {
    it->at = 0;
    return;
  }
  call_locks();
  owned **all = call_owned();
  it->next = *all, it->at = all;
  if (*all) (*all)->at = &it->next;
  *all = it;
  call_unlocks();
}
static void own_unlink(owned *it) {
  call_locks();
  if (it->at) {
    *it->at = it->next;
    if (it->next) it->next->at = it->at;
  }
  call_unlocks();
}
static void *own_realloc(void *old, size_t size) {
  owned *it = old ? (owned *)old - 1 : 0;
  if (size > PTRDIFF_MAX - sizeof *it) return 0;
  if (it) own_unlink(it);
  owned *made = realloc(it, size + sizeof *it);
  if (made || it) own_link(made ? made : it);
  return made ? made + 1 : 0;
}
static void own_free(void *old) {
  if (!old) return;
  own_unlink((owned *)old - 1);
  free((owned *)old - 1);
}
static void own_end(owned *all) {
  while (all) {
    owned *it = all;
    all = it->next;
    free(it);
  }
}
/* Memory goes to a sealed library, which is built by itself, and comes from one. */
static char *given_away(char *it, int64_t size) {
  char *made = malloc(size + 1);
  if (!made) abort();
  memcpy(made, it, size);
  own_free(it);
  return made;
}
static char *taken_over(char *it, int64_t size) {
  if (!it) return 0;
  char *made = own_realloc(0, size + 1);
  if (!made) abort();
  memcpy(made, it, size);
  free(it);
  return made;
}
static char *own_strndup(const char *from, size_t most) {
  size_t size = strnlen(from, most);
  char *made = own_realloc(0, size + 1);
  if (made) memcpy(made, from, size), made[size] = 0;
  return made;
}
static char *own_strdup(const char *from) { return own_strndup(from, strlen(from)); }
#ifndef __wasm__
static char *own_realpath(const char *path, char *to) {
  char *found = realpath(path, 0), *made = found ? own_strdup(found) : 0;
  int why = errno;
  free(found);
  errno = why;
  return made;
}
#define realpath own_realpath
#endif
static int own_asprintf(char **to, const char *format, ...) {
  va_list values, again;
  va_start(values, format);
  va_copy(again, values);
  int size = vsnprintf(0, 0, format, values);
  *to = own_realloc(0, size + 1);
  if (*to) vsnprintf(*to, size + 1, format, again);
  va_end(values), va_end(again);
  return *to ? size : -1;
}
#undef strdup
#define strdup own_strdup
#undef strndup
#define strndup own_strndup
#define asprintf own_asprintf
#define realloc own_realloc
#define malloc(size) own_realloc(0, size)
#define free own_free
#else
#define LASTS(what) what
#define given_away(it, size) (it)
#define taken_over(it, size) (it)
#endif

#if defined __APPLE__ || defined _WIN32
/* The last place of a byte, which these systems have no function for.
   @spec SYS-001 */
static void *memrchr(const void *all, int byte, size_t size) {
  for (const unsigned char *at = (const unsigned char *)all + size; size--;)
    if (*--at == (unsigned char)byte) return (void *)at;
  return 0;
}
#endif

/* Every counted value starts with this. A count above 0 is how many places hold
   it, in one thread. Below 0 it is the same for all threads together. A value
   with a count of 0 is part of the program and lasts.
   @spec MEM-001, MEM-020 */
typedef struct head { int64_t count; void (*end)(struct head *); } head;

/* What a list or map has to know of a type to hold its values: how many bytes one takes,
   what keeps and drops one where it stands, if it has a count, and whether it is a number. */
typedef struct { int64_t size; void (*keep)(void *), (*drop)(void *); bool number; } facts;

/* A piece of Lidra code that a bug can stop: where it is, what it says, and
   what it is for. */
typedef struct { const char *where, *code, *purpose; } site;

typedef struct text { head head; int64_t size, room; char at[]; } text;

typedef struct error error;
typedef struct {
  const char *name;
  text *(*words)(error *);
  text *(*show)(text *, error *);
  void (*share)(head *);
} error_kind;
struct error { head head; const error_kind *kind; };

/* A function value. `share` marks what it holds for more than one thread, and
   `same` compares what two with the same code hold, in a program with views. */
typedef struct closure { head head; void (*code)(void); void (*share)(head *); bool (*same)(struct closure *, struct closure *); } closure;

/* Whether this program is made of tests. */
static bool testing;

/* The error being given back, if any. */
static _Thread_local error *failed;

/* How deep the calls of recursive functions are. */
static _Thread_local int depth;
enum { DEEPEST = 10000 };
/* What a recursive function has whoever called it call in its place, and what for. */
static _Thread_local void *turn_code, *turn_holds;

/* Where to carry on when an action meets a bug. */
static _Thread_local bool acting, bugged;
/* Whether a bug goes no further than the action it is in, even in a test. */
static _Thread_local bool catching;
/* The last bug that a step of a test met. */
static char *caught;
static _Thread_local jmp_buf after_bug;

/* Where to carry on when a value that a test tries meets a bug. */
static bool trying;
static jmp_buf after_try;
static void next_try(void);
/* What to do before each try, and with other orders of a test's tasks for the values
   it tries. Where a pass is noted, if the test has not ended with it. */
static void (*before_try)(void);
static int (*other_orders)(bool (*probe)(void));
static bool *pass_quietly;
/* In a test whose libraries are watched, what stands around a call, so that several run
   at one moment. The first gives whether this one does. */
static bool (*calls_out)(void), (*call_begins)(void);
static void (*call_ends)(void);

/* Something that must be closed, such as a file, on the list of what this thread
   has open. Closing gives the system's number for what went wrong, or 0.
   @spec FLOW-050, FLOW-051 */
typedef struct openable {
  head head;
  int (*close)(struct openable *);
  struct openable *below;
  bool closed;
} openable;
static _Thread_local openable *opened;
static void close_down(openable *to);

/* What a test still has to do for the programs it runs, its mocks and its swaps, in
   that order: before it passes, once it is over, and when it fails. */
static void (*before_pass)(void), (*after_test[3])(void), (*tell_story[4])(void);
static void end_test(void) {
  for (int i = 0; i < 3; i++)
    if (after_test[i]) after_test[i]();
}
static void tell_stories(void) {
  for (int i = 0; i < 4; i++)
    if (tell_story[i]) tell_story[i]();
}

/* The line of the program that is using part of Lidra's library. */
static _Thread_local const site *caller;

/* What a bug belongs to when no line of its own is known. */
static const site nowhere = {"", "", ""};
static const site *running = &nowhere;

/* What stands in place of where a bug is when the program itself wants to end: one for each
   exit code. So an exit goes the way of a bug through the tasks that are running.
   @spec ACCESS-007, ACCESS-015 */
enum { EXITS = 126, EXIT_OF_BUG = 101 };
static const site exits[EXITS];
static bool is_exit(const site *at) { return at >= exits && at < exits + EXITS; }

/* In a test: the exit code that it wants, or -1, and where to carry on with it. */
static int wanted_exit = -1;
static jmp_buf after_exit;
static void (*exit_of_test)(int code, char *words);

/* The machine's clock, or a mock one, which moves when every task waits.
   @spec STR-069, TOG-041 */
/* A mock clock also has where it starts, a Decimal in parts, and what it shows. */
static int64_t mock_now;
struct Zone;
struct Clock { head head; bool mocked; int64_t made_at; uint64_t start[4]; struct Zone *zone; };

#ifdef TASKS
typedef struct block block;

/* Work that runs beside other work. The program itself is one too, with no block.
   @spec TOG-020 */
typedef struct task {
  /* 1 to stop at the next wait, 2 to stop at the next step. */
  int stop;
  /* The block that started it, and its place there. */
  block *of;
  int64_t at;
  /* How many functions it is running for libraries that wait for them, by engine. */
  int lends[4];
  /* The block it has started, if any. */
  block *runs;
  /* What it waits for, where, and until when by which clock. */
  const void *waits;
  const site *where;
  struct Clock *clock;
  int64_t until;
  /* What a bug says, and where it was. */
  char *why;
  const site *why_at;
  /* Whether it runs at all, and whether nothing can ever wake it. */
  bool busy, stuck;
  /* The work of a job, its number, and whether it waits for an answer. */
  closure *job;
  int64_t number;
  bool told;
  pthread_cond_t wake;
  jmp_buf out;
#ifdef LIDRA_CALLED
  struct call *call;
#endif
} task;

/* Tasks that one task started and waits for.
   @spec TOG-001, TOG-007, TOG-008 */
struct block {
  task *by, **slots;
  void (*run)(task *);
  /* How many run at once, how many there are, which starts next, and how many run now. */
  int64_t count, all, next, left;
  void (*work)(block *, int64_t);
  /* The first in order that met an error or a bug, or `all`, and what it met. */
  int64_t first;
  error *failed;
  char *why;
  const site *why_at;
  /* Whether some were stopped, whether the time limit has passed, and whether
     whoever started it cannot be stopped now. */
  bool stopped, late, shielded;
  /* What a time limit gives back. */
  error *too_late;
  /* What the tasks work with, where their values go, and which of them are there. */
  void *from, *made;
  closure *how;
  bool *done;
  /* For work on values of any type: what the items are, how many bytes each that is made
     takes, and what runs `how` with values where they stand. Each gives whether it ended well. */
  const facts *of;
  int64_t size;
  bool (*gives)(closure *, void *), (*maps)(closure *, void *, void *), (*changes)(closure *, void *);
};

/* One line of a `together`: its work, and what to do with its value. */
typedef struct {
  closure *work;
  void (*run)(closure *, void *);
  void (*undo)(void *);
  void *to;
  /* The line itself, as written. */
  const char *says;
} task_line;

#ifndef LIDRA_CALLED
static task whole = {.busy = true, .wake = PTHREAD_COND_INITIALIZER};
static _Thread_local task *me = &whole;
#define ROOT (&whole)
#else
/* Each call is a program of its own. */
static _Thread_local task *me;
#define ROOT call_root()
static task *call_root(void);
#endif

/* Guards everything about tasks and what they wait for: how many can go on, the
   one whose turn it is in a test, and the time there. */
static pthread_mutex_t turns = PTHREAD_MUTEX_INITIALIZER;
#ifndef LIDRA_CALLED
static int64_t awake = 1;
static task *turn = &whole;
#else
#define awake (*call_awake())
static int64_t *call_awake(void);
static task *turn;
#endif

/* Guards what lies behind access that several tasks may use. */
static pthread_mutex_t things = PTHREAD_MUTEX_INITIALIZER;
#define HOLD pthread_mutex_lock(&things)
#define LET_GO pthread_mutex_unlock(&things)

/* The locks of the `Locked` values that this thread is changing, the last first,
   and what to mark if a bug ends the change halfway. */
typedef struct hold {
  pthread_rwlock_t *whole;
  pthread_mutex_t *part;
  bool *broken;
  struct hold *below;
} hold;
static _Thread_local hold *held;
static void let_go_held(void) {
  if (held->broken) __atomic_store_n(held->broken, true, __ATOMIC_RELAXED);
  if (held->part) pthread_mutex_unlock(held->part);
  if (held->whole) pthread_rwlock_unlock(held->whole);
  held = held->below;
}

/* @spec TOG-021, TOG-039 */
static void stop_here(void) {
  if (!held) longjmp(me->out, 1);
}
#ifdef __wasm__
/* Nothing runs beside whoever works, so that one looks now and then whether a time
   limit has passed and, in a page, lets others have a turn.
   @spec WASM-022, WASM-030 */
static void (*look_at_limits)(void);
static uint32_t looks;
#define STOPS do { if (look_at_limits && !(++looks & 1023)) look_at_limits(); if (__builtin_expect(me->stop == 2, 0)) stop_here(); } while (0)
#else
#define STOPS if (__builtin_expect(__atomic_load_n(&me->stop, __ATOMIC_RELAXED) == 2, 0)) stop_here()
#endif
#else
#define HOLD (void)0
#define LET_GO (void)0
#define STOPS (void)0
#endif

static void next_try(void) {
  if (!trying) return;
#ifdef TASKS
  while (held) let_go_held();
  if (me->of) {
    /* Only the test itself can go back to where it tries values. */
    me->why_at = &nowhere;
    longjmp(me->out, 1);
  }
#endif
  longjmp(after_try, 1);
}

#ifdef LIDRA_CALLED
struct cross_work;
struct deep;
enum { FORGET_HELD, FORGET_FAR_HELD, FORGET_LENT, FORGET_FAR, FORGET_WIDE, FORGETS };
typedef struct call {
  owned *owned;
  struct cross_work *work;
  /* The thread with room that it runs on, if any. */
  struct deep *deep;
  /* Whether a function of the caller's threw, and what a bug says and where it was. */
  bool thrown;
  char *why;
  const site *why_at;
  /* The call, and the task in it, that asked for the function which made this one. */
  struct call *by;
  struct task *by_task;
  /* What it has in libraries, and what takes that back once it is over, in this order. */
  struct CHeld *held;
  struct Held *far_held;
  void (*forgets[FORGETS])(void);
  /* How many functions it runs for the libraries of each engine. */
  int lends[3];
#ifdef TASKS
  pthread_mutex_t lock;
  task root;
  int64_t can_go;
#endif
} call;
static owned **call_owned(void) { return &this_call->owned; }
#ifdef TASKS
static void call_locks(void) { pthread_mutex_lock(&this_call->lock); }
static void call_unlocks(void) { pthread_mutex_unlock(&this_call->lock); }
static task *call_root(void) { return &this_call->root; }
static int64_t *call_awake(void) { return &this_call->can_go; }
#else
static void call_locks(void) {}
static void call_unlocks(void) {}
#endif
#endif

/* Notes that a test came to a place of the program.
   @spec COVER-010, COVER-014 */
#ifdef TESTS
#define SEEN(of, at) of[at] = 1
#else
#define SEEN(of, at) (void)0
#endif

/* Another task may go first here, in a test.
   @spec RACE-002 */
#if defined TASKS && defined TESTS
static void chance(const site *at, const char *what);
#define CHANCE(at, what) chance(at, what)
#else
#define CHANCE(at, what) (void)0
#endif

/* Shows the words of the bug that ends the program, where a page is open. */
static void (*last_words)(const char *, const char *);

/* Ends the program with an exit code, once everything is closed and written out.
   @spec ACCESS-007, ACCESS-016 */
static _Noreturn void exited(int code, char *words) {
  if (testing) {
    if (code == wanted_exit) longjmp(after_exit, 1);
    if (exit_of_test) exit_of_test(code, words);
  }
  close_down(0);
  fflush(stdout);
  if (words) fprintf(stderr, "%s\n", words);
  free(words);
  exit(code);
}

/* Ends the action, task or program that met a bug. `why` is made with `malloc`.
   @spec LANG-036, ERR-022, ERR-023, TOG-013 */
static _Noreturn void carried(const site *at, char *why) {
#ifdef TASKS
  while (held) let_go_held();
  if (me->of) {
    me->why = why, me->why_at = at;
    longjmp(me->out, 1);
  }
#endif
#ifdef LIDRA_CALLED
  /* @spec CALLED-042 */
  this_call->why = why, this_call->why_at = at;
  bugged = true;
  longjmp(after_bug, 1);
#endif
  next_try();
  if (is_exit(at)) exited(at - exits, why);
  if (testing && !catching) tell_stories();
  fflush(stdout);
  if (testing && catching) {
    free(caught);
    caught = why;
  } else {
    fprintf(stderr, "%s\n", why ? why : "this program ran out of memory");
    if (!testing) fprintf(stderr, "%s", at->purpose);
    if (last_words && !acting) last_words(why ? why : "this program ran out of memory", at->purpose);
    free(why);
  }
  if ((testing && !catching) || !acting) {
    close_down(0);
    exit(EXIT_OF_BUG);
  }
  bugged = true;
  longjmp(after_bug, 1);
}

__attribute__((format(printf, 2, 3))) static _Noreturn void raised(const site *at, const char *format, ...) {
  va_list values, again;
  va_start(values, format);
  va_copy(again, values);
  int size = vsnprintf(0, 0, format, values);
  char *why = malloc(size + 1);
  if (why) vsnprintf(why, size + 1, format, again);
  carried(at, why);
}

static _Noreturn void bug(const site *at, const char *before, const char *after) { raised(at, "%s%s%s", at->where, before, after); }

/* @spec TYPE-004, TYPE-014 */
static _Noreturn void too_big(const site *at, const char *what) { raised(at, "%s%s is too big for %s", at->where, at->code, what); }

/* @spec DATA-022 */
static _Noreturn void nothing_there(const site *at, const char *what, int64_t count) {
  if (count < 0) raised(at, "%s%s has nothing to change, because the %s has no such key", at->where, at->code, what);
  raised(at, "%s%s has nothing to change, because the %s has %lld item%s", at->where, at->code, what, (long long)count, count == 1 ? "" : "s");
}

/* @spec FLOW-060 */
static _Noreturn void bug_text(text *why, const site *at) { raised(at, "%s%.*s", at->where, (int)why->size, why->at); }

/* `system.exit`. The codes it may have are in two numbers, 63 bits in each.
   @spec ACCESS-007, ACCESS-013 */
static _Noreturn void leave(int64_t code, text *words, int64_t low, int64_t high, const site *at) {
  bool listed = code >= 0 && code < EXITS && ((code < 63 ? low >> code : high >> (code - 63)) & 1);
  if (!listed) raised(at, "%s%s got %lld, which is not in the range after exits", at->where, at->code, (long long)code);
  char *why = 0;
  if (words && (why = malloc(words->size + 1))) {
    memcpy(why, words->at, words->size);
    why[words->size] = 0;
  }
  carried(exits + code, why);
}

/* Every turn of a loop and every call is a step. Only a const being worked out
   has its steps counted.
   @spec STR-030 */
#ifdef TESTS
static bool counting;
static int64_t steps_taken;
static _Noreturn void too_long(void) { bug(&nowhere, ": ", "it takes more than ten million turns and calls"); }
#define TURN do { if (counting && ++steps_taken > 10000000) too_long(); STOPS; } while (0)
#else
#define TURN STOPS
#endif
static inline void one_turn(void) { TURN; }

/* @spec PTR-022 */
static _Noreturn void removed_there(const site *at) { raised(at, "%s%s has nothing to change, because what this Ref points at was removed", at->where, at->code); }

/* @spec MEM-030 */
static inline void deeper(const site *at) {
#if defined __wasm__ && !defined LIDRA_ALONE
  if ((char *)__builtin_frame_address(0) < lidra_room_end() + (64 << 10) && lidra_room_end()) bug(at, at->code, " calls itself deeper than a task in a page has room for. Use a loop");
#endif
  if (++depth > DEEPEST) bug(at, at->code, " calls itself more than 10,000 calls deep. Use a loop");
}

/* Counts change plainly while one thread has the value, and in steps that no
   other thread can come between once several do. */
#define COUNT(it) __atomic_load_n(&(it)->count, __ATOMIC_RELAXED)

static inline void keep(void *value) {
  head *it = value;
  int64_t count = COUNT(it);
  if (count > 0) it->count = count + 1;
  else if (count < 0) __atomic_fetch_sub(&it->count, 1, __ATOMIC_RELAXED);
}

/* Values with nothing holding them, linked through their counts. Ending one may
   add more here, so that a long chain takes no call space.
   @spec MEM-003 */
static _Thread_local head *ending;
static _Thread_local bool is_ending;

static void drop_last(head *it) {
  int64_t count = COUNT(it);
  if (count == 0) return;
  if (count < 0 && __atomic_fetch_add(&it->count, 1, __ATOMIC_ACQ_REL) != -1) return;
  it->count = (int64_t)(intptr_t)ending;
  ending = it;
  if (is_ending) return;
  is_ending = true;
  while (ending) {
    head *next = ending;
    ending = (head *)(intptr_t)next->count;
    next->end(next);
  }
  is_ending = false;
}

static inline void drop(void *value) {
  head *it = value;
  if (!it) return;
  int64_t count = COUNT(it);
  if (count > 1) it->count = count - 1;
  else drop_last(it);
}

/* Closes everything opened since `to` was the last. */
static void close_down(openable *to) {
  while (opened && opened != to) {
    openable *it = opened;
    opened = it->below;
    if (!it->closed) it->closed = true, it->close(it);
    drop(it);
  }
}

/* Whether nothing else holds this, so that it can be changed where it is.
   @spec MEM-010, MEM-021 */
static inline bool alone(void *value) {
  head *it = value;
  int64_t count = __atomic_load_n(&it->count, __ATOMIC_ACQUIRE);
  if (count == 1) return true;
  if (count != -1) return false;
  it->count = 1;
  return true;
}

/* Marks a value and everything in it as held by more than one thread. What is
   marked holds only what is marked, so this stops where it has been before. What
   still has to be looked into waits in a row, so that a long chain takes no call
   space.
   @spec MEM-020 */
#ifdef TASKS
typedef struct mark { head *it; void (*inside)(head *); } mark;
enum { FIRST_MARKS = 64 };
static _Thread_local struct { mark *at, *first; int64_t count, room; } marking;
static void *room_for(void *old, int64_t each, int64_t count, int64_t more);

static void share(void *value, void (*inside)(head *)) {
  head *it = value;
  if (!it || COUNT(it) <= 0) return;
  it->count = -it->count;
  if (!inside) return;
  if (!marking.first) {
    mark first[FIRST_MARKS];
    marking.at = marking.first = first, marking.room = FIRST_MARKS, marking.count = 0;
    inside(it);
    while (marking.count) {
      mark next = marking.at[--marking.count];
      next.inside(next.it);
    }
    if (marking.at != marking.first) free(marking.at);
    marking.first = 0;
    return;
  }
  if (marking.count == marking.room) {
    bool grown = marking.at != marking.first;
    marking.room *= 2;
    marking.at = room_for(grown ? marking.at : 0, sizeof(mark), marking.room, 0);
    if (!grown) memcpy(marking.at, marking.first, FIRST_MARKS * sizeof(mark));
  }
  marking.at[marking.count++] = (mark){it, inside};
}
#else
static inline void share(void *value, void (*inside)(head *)) {}
#endif

/* @spec MEM-033 */
static void *room_for(void *old, int64_t each, int64_t count, int64_t more) {
  int64_t size;
  if (__builtin_mul_overflow(each, count, &size) || __builtin_add_overflow(size, more, &size)) size = INT64_MAX;
  void *made = size > PTRDIFF_MAX ? 0 : realloc(old, size);
  if (!made) bug(running, "this program ran out of memory", "");
  return made;
}

/* ---- Big lists of numbers ---- */

/* Whether a type is one of numbers that the languages all lay out alike. */
#define IS_NUMBER(T) _Generic((T *)0, double *: 1, float *: 1, int64_t *: 1, int32_t *: 1, int16_t *: 1, int8_t *: 1, uint64_t *: 1, uint32_t *: 1, uint16_t *: 1, uint8_t *: 1, default: 0)
enum { WIDE = 65536, WIDE_HEAD = 32 };
#define WIDE_FILE (INT64_C(1) << 62)
#define WIDE_THEIRS (WIDE_FILE / 2)
#define WIDE_EACH (INT64_C(1) << 45)

#if defined SHARES && defined __linux__ && !defined __ANDROID__
#define WIDE_LISTS
/* Whether this program uses Python, which a runtime that is built ahead cannot know. */
#ifdef LIDRA_CALLED
enum { lists_are_shared = true };
#else
static bool lists_are_shared;
static void share_lists(void) { lists_are_shared = true; }
#endif
#include <sys/mman.h>
#include <sys/resource.h>

/* A program that uses Python keeps its big lists of numbers in one file that is only in
   memory, and Python opens the same. Each has a part of the file to itself, which no
   other gets after it, and which goes back to the system with the list. The program
   gives out the first half of it, and each Python that starts a part of the other.
   @spec PY-016, PY-020 */
typedef struct wide_part {
  char *at;
  int64_t place, size, slot;
  struct wide_part *next;
#ifdef LIDRA_CALLED
  /* The call that has it, or none and how often Python still keeps it. */
  struct call *of;
  int64_t kept;
#endif
} wide_part;
static struct { pthread_once_t once; pthread_mutex_t lock; int file; int64_t next; wide_part *all[1024]; } wides = {PTHREAD_ONCE_INIT, PTHREAD_MUTEX_INITIALIZER, -1, 0, {0}};

#ifdef LIDRA_CALLED
static void wide_forget(void), wide_forked(void);
#endif

static void wide_open(void) {
#ifdef LIDRA_CALLED
  static bool told;
  if (!told) told = true, pthread_atfork(0, 0, wide_forked);
#endif
  struct rlimit most;
  /* Making a file longer than is allowed would end the program. */
  if (getrlimit(RLIMIT_FSIZE, &most) || most.rlim_cur != RLIM_INFINITY) return;
  /* Older systems have no function for it.
     @spec LINUX-021 */
  extern long syscall(long, ...);
#ifdef __x86_64__
  enum { MEMFD_CREATE = 319, CLOSES = 1 };
#else
  enum { MEMFD_CREATE = 279, CLOSES = 1 };
#endif
  int file = (int)syscall(MEMFD_CREATE, "lidra-lists", CLOSES);
  if (file >= 0 && ftruncate(file, WIDE_FILE)) close(file), file = -1;
  wides.file = file;
}

/* The file, or -1 where there is none, so that lists are as anywhere else. */
static int wide_file(void) {
  if (!lists_are_shared) return -1;
  return pthread_once(&wides.once, wide_open), wides.file;
}

static int64_t wide_pages(int64_t size) { return (size + 4095) & ~INT64_C(4095); }

static wide_part **wide_row(void *at) { return &wides.all[(uintptr_t)at >> 12 & 1023]; }

/* Takes what is known of a part of the file off the list, or gives nothing for other memory. */
static wide_part *wide_known(void *at, bool take) {
  if ((uintptr_t)at & 4095) return 0;
  pthread_mutex_lock(&wides.lock);
  wide_part **it = wide_row(at), *found;
  while (*it && (*it)->at != at) it = &(*it)->next;
  found = *it;
  if (found && take) *it = found->next;
  pthread_mutex_unlock(&wides.lock);
  return found;
}

static void *wide_note(wide_part *it) {
#ifdef LIDRA_CALLED
  it->of = this_call, this_call->forgets[FORGET_WIDE] = wide_forget;
#endif
  pthread_mutex_lock(&wides.lock);
  wide_part **row = wide_row(it->at);
  it->next = *row, *row = it;
  pthread_mutex_unlock(&wides.lock);
  return it->at;
}

/* Memory that is this part of the file. */
static void *wide_at(int64_t place, int64_t size, int64_t slot) {
  wide_part *it;
  LASTS(it = malloc(sizeof *it));
  void *at = it ? mmap(0, size, PROT_READ | PROT_WRITE, MAP_SHARED, wides.file, place) : MAP_FAILED;
  if (at == MAP_FAILED) return free(it), (void *)0;
  *it = (wide_part){.at = at, .place = place, .size = size, .slot = slot};
  return wide_note(it);
}

/* New memory in the file, with room to grow where it is. */
static void *wide_new(int64_t size) {
  if (size > WIDE_THEIRS / 1024 || wide_file() < 0) return 0;
  int64_t pages = wide_pages(size), place = __atomic_fetch_add(&wides.next, pages * 8, __ATOMIC_RELAXED);
  return place > WIDE_THEIRS - pages * 8 ? 0 : wide_at(place, pages, pages * 8);
}

static void wide_end(wide_part *it) {
  munmap(it->at, it->size);
  if (it->place >= 0) fallocate(wides.file, FALLOC_FL_PUNCH_HOLE | FALLOC_FL_KEEP_SIZE, it->place, it->size);
  free(it);
}

static void wide_free(void *at) {
  wide_part *it = wide_known(at, true);
  if (!it) return free(at);
  wide_end(it);
}

#ifdef LIDRA_CALLED
/* Gives back the big lists of a call that is over. What Python keeps stays until it lets
   go of it.
   @spec CALLED-044, CARRIED-008 */
static void wide_forget(void) {
  pthread_mutex_lock(&wides.lock);
  for (int i = 0; i < 1024; i++)
    for (wide_part *one, **it = &wides.all[i]; (one = *it);) {
      bool mine = one->of == this_call;
      if (mine) one->of = 0;
      if (mine && !one->kept) *it = one->next, wide_end(one);
      else it = &one->next;
    }
  pthread_mutex_unlock(&wides.lock);
}

/* Notes that Python keeps a list whose call ends, or no longer does. */
static void wide_keep(void *at, int more) {
  wide_part *it = wide_known(at, false);
  pthread_mutex_lock(&wides.lock);
  bool over = !(it->kept += more) && !it->of;
  pthread_mutex_unlock(&wides.lock);
  if (over) wide_end(wide_known(at, true));
}

/* A copy of the program that `fork` made has a file of its own, and its lists are no
   longer in the one that both see.
   @spec CARRIED-007 */
static void wide_forked(void) {
  pthread_mutex_init(&wides.lock, 0);
  for (int i = 0; i < 1024; i++)
    for (wide_part *it = wides.all[i]; it; it = it->next) {
      void *own = mmap(0, it->size, PROT_READ | PROT_WRITE, MAP_ANONYMOUS | MAP_PRIVATE, -1, 0);
      if (own == MAP_FAILED) _exit(1);
      memcpy(own, it->at, it->size);
      if (mremap(own, it->size, it->size, MREMAP_MAYMOVE | MREMAP_FIXED, it->at) == MAP_FAILED) _exit(1);
      it->place = -1, it->slot = 0;
    }
  if (wides.file >= 0) close(wides.file);
  wides.file = -1, wides.next = 0;
  wides.once = (pthread_once_t)PTHREAD_ONCE_INIT;
}
#endif

/* Room for more than there is in `old`, of which this much is used. */
static void *wide_room(void *old, int64_t used, int64_t size) {
  wide_part *it = old ? wide_known(old, true) : 0;
  if (it) {
    int64_t pages = wide_pages(size);
    void *moved = pages <= it->slot ? mremap(old, it->size, pages, MREMAP_MAYMOVE) : MAP_FAILED;
    if (moved != MAP_FAILED) return it->at = moved, it->size = pages, wide_note(it);
    wide_note(it);
  }
  void *made = wide_new(size);
  if (!made && !it) return realloc(old, size);
  if (!made) made = malloc(size);
  if (!made || !old) return made;
  memcpy(made, old, used);
  wide_free(old);
  return made;
}

/* Where in the file this is, or -1. */
static int64_t wide_place(void *at) {
  wide_part *it = wide_known(at, false);
  return it ? it->place : -1;
}
#else
enum { lists_are_shared = false };
static inline void share_lists(void) {}
static inline int wide_file(void) { return -1; }
static inline int64_t wide_place(void *at) { return (void)at, -1; }
static inline void *wide_new(int64_t size) { return (void)size, (void *)0; }
static inline void *wide_at(int64_t place, int64_t size, int64_t slot) { return (void)place, (void)size, (void)slot, (void *)0; }
static inline void wide_free(void *at) { free(at); }
#endif

/* Room for a list, which holds this many now. */
static inline void *list_space(void *old, int64_t used, int64_t each, int64_t count, bool numbers) {
#ifdef WIDE_LISTS
  int64_t size;
  if (numbers && lists_are_shared && !__builtin_mul_overflow(each, count, &size) && size >= WIDE - WIDE_HEAD && size < WIDE_THEIRS) {
    void *made = wide_room(old, WIDE_HEAD + each * used, size + WIDE_HEAD);
    if (!made) bug(running, "this program ran out of memory", "");
    return made;
  }
#endif
  (void)used, (void)numbers;
  return room_for(old, each, count, WIDE_HEAD);
}
static inline void list_let_go(void *list, bool numbers) { numbers && lists_are_shared ? wide_free(list) : free(list); }

typedef struct { head head; int64_t count, room; _Alignas(16) char items[]; } any_list;
#define ITEM(list, of, at) ((void *)((list)->items + (at) * (of)->size))

/* The same for a key and its value, where they stand in an entry, and what ends the map. */
typedef struct {
  const facts *key, *value;
  int64_t each, key_at, value_at;
  bool (*same)(void *, void *);
  uint64_t (*hash)(void *);
  void (*end)(head *);
} map_facts;
typedef struct { uint64_t hash; bool live; } entry;
typedef struct { head head; int64_t count, used, room, slots, *index; char *entries; } any_map;
#define ENTRY(map, of, at) ((entry *)((map)->entries + (at) * (of)->each))
#define KEY_IN(it, of) ((void *)((char *)(it) + (of)->key_at))
#define VALUE_IN(it, of) ((void *)((char *)(it) + (of)->value_at))

static void *make(size_t size, void (*end)(head *)) {
  head *made = room_for(0, 1, size, 0);
  *made = (head){1, end};
  return made;
}

static void end_plain(head *it) { free(it); }

/* How much room to make for this many, so that adding one by one stays quick. */
static inline int64_t roomy(int64_t count) { return count < 4 ? 4 : count + count / 2; }

/* ---- Texts ---- */

static text *text_room(int64_t room) {
  text *made = room_for(0, 1, room, sizeof(text));
  made->head = (head){1, end_plain};
  made->size = 0;
  made->room = room;
  return made;
}

/* The room for a text that grows, up to where the memory it is given ends anyway. */
static inline int64_t text_space(int64_t size) { return ((roomy(size) + 7) & ~(int64_t)15) + 8; }

/* The text itself if nothing else holds it, or a copy, with room for more. */
static text *text_open(text *to, int64_t more) {
  int64_t size = to->size + more;
  if (alone(to)) {
    if (size <= to->room) return to;
    int64_t room = text_space(size);
    to = room_for(to, 1, room, sizeof(text));
    to->room = room;
    return to;
  }
  text *copy = text_room(text_space(size));
  copy->size = to->size;
  memcpy(copy->at, to->at, to->size);
  drop(to);
  return copy;
}

static text *text_put(text *to, const char *at, int64_t size) {
  to = text_open(to, size);
  memcpy(to->at + to->size, at, size);
  to->size += size;
  return to;
}

static inline text *text_add(text *to, text *more) {
  /* A text added to itself moves while it is read, unless it is copied first. */
  if (to != more) return text_put(to, more->at, more->size);
  int64_t size = to->size;
  to = text_open(to, size);
  memcpy(to->at + size, to->at, size);
  to->size += size;
  return to;
}

static text *text_say(text *to, const char *letters) { return text_put(to, letters, strlen(letters)); }

static text *text_of(const char *at, int64_t size) {
  text *made = text_room(size);
  memcpy(made->at, at, size);
  made->size = size;
  return made;
}

/* The digits are written where they stay, since a copy of what was only just written
   waits for it. */
static text *text_digits(text *to, uint64_t n, bool minus) {
  int64_t size = 1 + minus;
  for (uint64_t left = n; left >= 10; left /= 10) size++;
  to = text_open(to, size);
  to->size += size;
  char *at = to->at + to->size;
  do *--at = '0' + n % 10; while (n /= 10);
  if (minus) *--at = '-';
  return to;
}

static text *text_add_int(text *to, int64_t n) {
  return text_digits(to, n < 0 ? 0 - (uint64_t)n : (uint64_t)n, n < 0);
}

static text *text_add_uint(text *to, uint64_t n) { return text_digits(to, n, false); }

/* The fewest digits that read back as the same number, written out in full
   unless that would be long.
   @spec TYPE-009 */
static text *text_add_float(text *to, double n, bool small) {
  if (isnan(n)) return text_say(to, "NaN");
  if (isinf(n)) return text_say(to, n < 0 ? "-Infinity" : "Infinity");
  if (n == 0) return text_say(to, "0");
  char digits[40];
  int most = small ? 9 : 17;
  for (int count = 1; count <= most; count++) {
    snprintf(digits, sizeof digits, "%.*e", count - 1, n);
    if (small ? strtof(digits, 0) == (float)n : strtod(digits, 0) == n) break;
  }
  char *e = strchr(digits, 'e');
  int power = atoi(e + 1);
  *e = 0;
  if (power < -7 || power > 20) {
    to = text_say(to, digits);
    snprintf(digits, sizeof digits, "e%d", power);
    return text_say(to, digits);
  }
  char *from = digits;
  if (*from == '-') to = text_put(to, from++, 1);
  if (from[1] == '.') memmove(from + 1, from + 2, strlen(from + 2) + 1);
  int count = strlen(from);
  if (power < 0) {
    to = text_say(to, "0.");
    for (int i = -1; i > power; i--) to = text_say(to, "0");
    return text_say(to, from);
  }
  for (int i = 0; i <= power; i++) to = i < count ? text_put(to, from + i, 1) : text_say(to, "0");
  if (count > power + 1) to = text_say(text_say(to, "."), from + power + 1);
  return to;
}

static inline bool text_same(text *a, text *b) {
  return a == b || (a->size == b->size && memcmp(a->at, b->at, a->size) == 0);
}

/* The order of the letters' Unicode numbers, which is also that of their bytes.
   @spec EXPR-051 */
static int text_order(text *a, text *b) {
  int order = memcmp(a->at, b->at, a->size < b->size ? a->size : b->size);
  return order ? order : (a->size > b->size) - (a->size < b->size);
}

static uint64_t mixed(uint64_t n) {
  n ^= n >> 32;
  n *= 0xd6e8feb86659fd93;
  n ^= n >> 32;
  n *= 0xd6e8feb86659fd93;
  return n ^ n >> 32;
}

static uint64_t text_hash(text *what) {
  uint64_t hash = 0xcbf29ce484222325;
  for (int64_t i = 0; i < what->size; i++) hash = (hash ^ (unsigned char)what->at[i]) * 0x100000001b3;
  return mixed(hash);
}

static inline bool starts(text *whole, const char *at, int64_t size) {
  return whole->size >= size && memcmp(whole->at, at, size) == 0;
}

static inline bool finishes(text *whole, int64_t from, const char *at, int64_t size) {
  return whole->size - from >= size && memcmp(whole->at + whole->size - size, at, size) == 0;
}

/* Where some letters come next, or -1. */
static int64_t found(text *whole, int64_t from, const char *at, int64_t size) {
  for (int64_t i = from; i + size <= whole->size; i++)
    if (memcmp(whole->at + i, at, size) == 0) return i;
  return -1;
}

static inline bool is_space(char letter) { return letter == ' ' || letter == '\t' || letter == '\r' || letter == '\n'; }

/* A text as Lidra code would write it. */
static text *text_quote(text *to, text *what) {
  to = text_say(to, "\"");
  for (int64_t i = 0; i < what->size; i++) {
    unsigned char letter = what->at[i];
    char code[16];
    if (letter == '\n') to = text_say(to, "\\n");
    else if (letter < 0x20 || letter == 0x7f) {
      snprintf(code, sizeof code, "\\u{%x}", letter);
      to = text_say(to, code);
    } else {
      if (strchr("\"\\{}", letter)) to = text_say(to, "\\");
      to = text_put(to, what->at + i, 1);
    }
  }
  return text_say(to, "\"");
}

/* ---- Whole numbers ---- */

/* @spec TYPE-004 */
#define WHOLE(name, type, how, called) \
  static inline type name(type a, type b, const site *at) { \
    type made; \
    if (__builtin_expect(how(a, b, &made), 0)) too_big(at, called); \
    return made; \
  }
WHOLE(int_add, int64_t, __builtin_add_overflow, "an Int")
WHOLE(int_subtract, int64_t, __builtin_sub_overflow, "an Int")
WHOLE(int_multiply, int64_t, __builtin_mul_overflow, "an Int")
WHOLE(uint_add, uint64_t, __builtin_add_overflow, "a UInt64, or below zero")
WHOLE(uint_subtract, uint64_t, __builtin_sub_overflow, "a UInt64, or below zero")
WHOLE(uint_multiply, uint64_t, __builtin_mul_overflow, "a UInt64, or below zero")

/* ---- Where a program starts and ends ---- */

static int finish(void) {
  if (fflush(stdout) || ferror(stdout)) {
    fprintf(stderr, "This program could not print.\n");
    return 1;
  }
  return 0;
}

/* Tells of the error that the program ended with, if one is left, and gives its exit code.
   @spec ERR-007 */
static int end_program(void) {
  if (!failed) return finish();
  text *words = failed->kind->words(failed);
  fflush(stdout);
  fprintf(stderr, "%.*s\n", (int)words->size, words->at);
  drop(words);
  drop(failed);
  return 1;
}

/* One that may be stopped shows each line as it comes. Windows has no such buffer of its own.
   @spec AGENT-006 */
static bool by_line;
static void show_by_line(void) {
  by_line = getenv("LIDRA_BY_LINE");
}

/* Runs the program with room for its deepest calls.
   @spec MEM-031 */
#ifdef LIDRA_APART
int whole_program(void) __asm__(LIDRA_APART "whole_program");
#else
static int whole_program(void);
#endif
static char **given_words;

/* How much stack a task may use. A library that runs directly in the program may bear less,
   and has the program linked with that size on Windows. */
static size_t stack_size(void) {
  size_t most = (size_t)512 << 20;
#ifdef _WIN32
  size_t linked = linked_stack();
  if (linked > (size_t)16 << 20 && linked < most) return linked;
#endif
  return most;
}

#ifndef LIDRA_CALLED
static int program_code;
static void *on_a_large_stack(void *unused) {
  program_code = whole_program();
  return 0;
}

int main(int count, char **words) {
  given_words = words;
#ifdef _WIN32
  given_words = words_given();
  _setmode(0, _O_BINARY), _setmode(1, _O_BINARY), _setmode(2, _O_BINARY);
  console_shows_all();
#endif
#ifdef __wasm__
  on_a_large_stack(0);
#else
  pthread_attr_t large;
  pthread_t thread;
  pthread_attr_init(&large);
  pthread_attr_setstacksize(&large, stack_size());
  if (pthread_create(&thread, &large, on_a_large_stack, 0)) on_a_large_stack(0);
  else pthread_join(thread, 0);
#endif
  return program_code;
}
#endif
