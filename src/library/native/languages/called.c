/* What stands around a library in another program: each call on its own, whatever ends it. */
#ifdef LIDRA_FILES
#include <ftw.h>
#endif
#undef realloc
#undef malloc
#undef free
#undef strdup
#undef strndup
#undef realpath
#undef asprintf

#ifdef LIDRA_FILES
/* The helpers of its libraries, one after the other: how long its path is, whether it is a
   program, its size, its path, and what it holds. A path of no length ends them. */
extern __attribute__((visibility("hidden"))) const unsigned char LIDRA_NAMED(files)[];

static int files_gone(const char *path, const struct stat *about, int kind, struct FTW *place) {
  (void)about, (void)kind, (void)place;
  return remove(path);
}
/* Makes the folders that a path goes through. */
static bool files_room(char *path, size_t from) {
  for (char *at = path + from; (at = strchr(at, '/')); at++) {
    *at = 0;
    bool made = !*path || !mkdir(path, 0755) || errno == EEXIST;
    *at = '/';
    if (!made) return false;
  }
  return true;
}
static bool files_put(const char *folder) {
  char path[4096];
  int start = snprintf(path, sizeof path, "%s/", folder);
  if (mkdir(folder, 0755)) return false;
  for (const unsigned char *at = LIDRA_NAMED(files);;) {
    int64_t head[3];
    memcpy(head, at, sizeof head), at += sizeof head;
    if (!head[0]) return true;
    if (start + head[0] >= (int64_t)sizeof path) return errno = ENAMETOOLONG, false;
    memcpy(path + start, at, head[0]), path[start + head[0]] = 0, at += head[0];
    if (!files_room(path, start)) return false;
    int to = open(path, O_WRONLY | O_CREAT | O_EXCL | O_CLOEXEC, head[1] ? 0755 : 0644);
    if (to < 0) return false;
    for (int64_t left = head[2]; left;) {
      ssize_t wrote = write(to, at, left);
      if (wrote < 0 && errno == EINTR) continue;
      if (wrote <= 0) return close(to), false;
      at += wrote, left -= wrote;
    }
    if (close(to)) return false;
  }
}
/* Nobody else may have put something there. */
static bool files_are_ours(const char *folder) {
  struct stat about;
  if (lstat(folder, &about)) return false;
  if (S_ISDIR(about.st_mode) && about.st_uid == geteuid() && !(about.st_mode & 022)) return true;
  return errno = EPERM, false;
}

/* Puts the helpers where this user keeps what can be made again, the first time that a
   version of the package needs one there.
   @spec CARRIED-004 */
static const char *call_files(char why[80]) {
  static char folder[3000];
  static _Atomic bool there;
  static pthread_mutex_t one_at_a_time = PTHREAD_MUTEX_INITIALIZER;
  if (there) return folder;
  pthread_mutex_lock(&one_at_a_time);
  char half[3100];
  const char *own = getenv("LIDRA_CACHE"), *cache = getenv("XDG_CACHE_HOME"), *home = getenv("HOME");
  if (own && *own == '/') snprintf(folder, 2900, "%s/called/", own);
  else if (cache && *cache == '/') snprintf(folder, 2900, "%s/lidra/called/", cache);
#ifdef __APPLE__
  else if (home && *home == '/') snprintf(folder, 2900, "%s/Library/Caches/lidra/called/", home);
#else
  else if (home && *home == '/') snprintf(folder, 2900, "%s/.cache/lidra/called/", home);
#endif
  else *folder = 0;
  if (!*folder || !files_room(folder, 0) || access(folder, W_OK)) {
    snprintf(folder, 2900, "/tmp/lidra-%d/", (int)geteuid());
    files_room(folder, 0);
    if (!files_are_ours(folder)) {
      snprintf(why, 80, "%.40s is not its own: %s", folder, strerror(errno));
      return pthread_mutex_unlock(&one_at_a_time), (const char *)0;
    }
  }
  size_t size = strlen(folder);
  snprintf(folder + size, sizeof folder - size, "%s", LIDRA_FILES);
  snprintf(half, sizeof half, "%s.%d", folder, (int)getpid());
  if (!there && access(folder, F_OK)) {
    /* Whoever is first to be done has it. */
    if (!files_put(half) || (rename(half, folder) && access(folder, F_OK))) snprintf(why, 80, "its files could not be written: %s", strerror(errno));
    else there = files_are_ours(folder);
    int is = errno;
    if (!access(half, F_OK)) nftw(half, files_gone, 16, FTW_DEPTH | FTW_PHYS);
    errno = is;
  } else if (!(there = files_are_ours(folder))) snprintf(why, 80, "its files are not its own: %s", strerror(errno));
  pthread_mutex_unlock(&one_at_a_time);
  return there ? folder : 0;
}
#else
static const char *call_files(char why[80]) { return strcpy(why, "this package has no helpers"), (const char *)0; }
#endif

/* How a call ended: with its result, with an error that the function lists, with a bug,
   with what a function of the caller's threw, or before it began, since it was given a
   value of the wrong kind. */
enum { CROSS_WORKED, CROSS_FAILED, CROSS_BUG, CROSS_THROWN, CROSS_UNFIT };

typedef struct cross_work {
  int what, status;
  const uint8_t *in;
  int64_t size;
  uint8_t *out;
  int64_t out_size;
  int (*ask)(void *with, int which, const uint8_t *in, int64_t size, uint8_t **out, int64_t *out_size);
  void *with;
  /* The call, and the task in it, that waits for what made this call. */
  struct call *by;
  struct task *by_task;
} cross_work;

/* The same for a call that a function of the caller's makes now. */
static _Thread_local struct { struct call *by; struct task *task; } cross_asker;
static int cross_ask_for(cross_work *work, struct call *by, struct task *task, int which, const uint8_t *in, int64_t size, uint8_t **out, int64_t *out_size) {
  struct call *before = cross_asker.by;
  struct task *before_task = cross_asker.task;
  cross_asker.by = by, cross_asker.task = task;
  int how = work->ask(work->with, which, in, size, out, out_size);
  cross_asker.by = before, cross_asker.task = before_task;
  return how;
}
#ifdef TASKS
#define CROSS_ME me
#else
#define CROSS_ME 0
#endif

/* What a call changes in its thread. A function that the caller gave may call again in
   the middle of one.
   @spec CALLED-062 */
typedef struct {
  call *call;
  void *answer;
  text *trouble;
  bool acting, bugged, is_ending, lasting;
  int depth;
  error *failed;
  openable *opened;
  head *ending;
  struct cc_run *here;
  error *lost, *far_lost;
  text *far_failure;
#ifdef TASKS
  void *marks;
  task *me;
  hold *held;
#endif
  jmp_buf after_bug;
} cross_state;

static void cross_keep(cross_state *it) {
  *it = (cross_state){this_call, cross_answer, file_trouble, acting, bugged, is_ending, lasting, depth, failed, opened, ending, cc_here, cc_lost.why, far_lost.why, far_failure};
#ifdef TASKS
  it->marks = marking.first, it->me = me, it->held = held;
#endif
  memcpy(it->after_bug, after_bug, sizeof after_bug);
}
static void cross_restore(cross_state *it) {
  this_call = it->call, cross_answer = it->answer, file_trouble = it->trouble;
  acting = it->acting, bugged = it->bugged, is_ending = it->is_ending, lasting = it->lasting, depth = it->depth;
  failed = it->failed, opened = it->opened, ending = it->ending;
  cc_here = it->here, cc_lost.why = it->lost, far_lost.why = it->far_lost, far_failure = it->far_failure;
#ifdef TASKS
  marking.first = it->marks, me = it->me, held = it->held;
#endif
  memcpy(after_bug, it->after_bug, sizeof after_bug);
}

/* What outlasts the call. */
static void cross_give(cross_work *it, int status, const char *at, int64_t size) {
  it->out = malloc(size + 1);
  it->out_size = it->out ? size : 0;
  it->status = it->out ? status : CROSS_BUG;
  if (it->out) memcpy(it->out, at, size), it->out[size] = 0;
}

/* @spec CALLED-040, CALLED-042, CALLED-043, CALLED-044 */
static void cross_run_on(cross_work *it, struct deep *deep) {
  cross_state before;
  cross_keep(&before);
  call mine = {.work = it, .deep = deep, .by = it->by, .by_task = it->by_task};
  this_call = &mine, cross_answer = 0, file_trouble = 0, lasting = false;
#ifdef TASKS
  marking.first = 0;
  mine.lock = (pthread_mutex_t)PTHREAD_MUTEX_INITIALIZER;
  mine.root = (task){.busy = true, .wake = PTHREAD_COND_INITIALIZER, .call = &mine};
  mine.can_go = 1;
  me = &mine.root, held = 0;
#endif
  acting = true, bugged = is_ending = false, depth = 0, failed = 0, opened = 0, ending = 0, cc_lost.why = far_lost.why = 0, far_failure = 0;
  if (!setjmp(after_bug)) {
    cross_in in = {it->in, it->in + it->size};
    cross_wanted = 0;
    text *made = cross_call(it->what, &in);
    if (made) cross_give(it, CROSS_WORKED, made->at, made->size);
    else if (failed) made = cross_failed(text_room(64), failed), cross_give(it, CROSS_FAILED, made->at, made->size);
    else cross_give(it, CROSS_UNFIT, cross_wanted ? cross_wanted : "", cross_wanted ? strlen(cross_wanted) : 0);
  } else if (mine.thrown) {
    it->status = CROSS_THROWN;
  } else {
    const char *why = mine.why ? mine.why : "this library ran out of memory", *purpose = mine.why_at->purpose;
    size_t size = strlen(why), more = strlen(purpose);
    char *all = malloc(size + more + 2);
    if (all) memcpy(all, why, size), all[size] = '\n', memcpy(all + size + 1, purpose, more + 1);
    size += more ? more + 1 : 0;
    if (more && purpose[more - 1] == '\n') size--;
    cross_give(it, CROSS_BUG, all ? all : why, all ? size : strlen(why));
    free(all);
  }
  is_ending = false, ending = 0;
  close_down(0);
  for (int i = 0; i < FORGETS; i++)
    if (mine.forgets[i]) mine.forgets[i]();
  if (cross_prints) fflush(stdout);
  own_end(mine.owned);
#ifdef TASKS
  pthread_cond_destroy(&mine.root.wake);
  pthread_mutex_destroy(&mine.lock);
#endif
  cross_restore(&before);
}
static void cross_run(cross_work *it) { cross_run_on(it, 0); }

#if !defined __wasm__ && !defined _WIN32
/* A thread with room for the deepest calls, which the library keeps for the next one.
   What the caller gave to be asked runs on the caller's own thread all the same.
   @spec CALLED-060, CALLED-071 */
typedef struct deep {
  /* One task asks at a time. */
  pthread_mutex_t asks, lock;
  pthread_cond_t turned, answered;
  enum { RESTS, WORKS, ASKS, ANSWERED, DONE } state;
  cross_work *work;
  struct deep *next;
  int which, answer;
  const uint8_t *in;
  int64_t size, *out_size;
  uint8_t **out;
  struct call *by;
  struct task *by_task;
} deep;
static deep *free_deeps;
static pthread_mutex_t deeps = PTHREAD_MUTEX_INITIALIZER;

static void deep_turn(deep *it, int state) {
  it->state = state;
  pthread_cond_signal(&it->turned);
}
static void *deep_main(void *given) {
  deep *it = given;
  pthread_mutex_lock(&it->lock);
  for (;;) {
    while (it->state != WORKS) pthread_cond_wait(&it->turned, &it->lock);
    pthread_mutex_unlock(&it->lock);
    cross_run_on(it->work, it);
    pthread_mutex_lock(&it->lock);
    deep_turn(it, DONE);
    while (it->state == DONE) pthread_cond_wait(&it->turned, &it->lock);
  }
}

/* In a copy of the program that `fork` made, the kept threads are not there. */
/* Where the thread that makes a copy of the program notes the innermost call around it
   that runs on a thread of these. The copy has no such thread, and a new one may have its
   memory, so there the call is around nothing. */
static _Thread_local struct call **deep_around;
static void deep_before(void) {
  pthread_mutex_lock(&deeps);
  deep_around = &cross_asker.by;
  while (*deep_around && !(*deep_around)->deep) deep_around = &(*deep_around)->by;
}
static void deep_after(void) { pthread_mutex_unlock(&deeps); }
static void deep_forked(void) {
  free_deeps = 0;
  *deep_around = 0;
  pthread_mutex_unlock(&deeps);
}

static deep *deep_made(void) {
  static bool told;
  pthread_mutex_lock(&deeps);
  deep *it = free_deeps;
  if (it) free_deeps = it->next;
  bool tell = !told;
  told = true;
  pthread_mutex_unlock(&deeps);
  if (tell) pthread_atfork(deep_before, deep_after, deep_forked);
  if (it) return it;
  if (!(it = calloc(1, sizeof *it))) return 0;
  pthread_mutex_init(&it->asks, 0);
  pthread_mutex_init(&it->lock, 0);
  pthread_cond_init(&it->turned, 0);
  pthread_cond_init(&it->answered, 0);
  pthread_attr_t how;
  pthread_attr_init(&how);
  pthread_attr_setstacksize(&how, stack_size());
  pthread_attr_setdetachstate(&how, PTHREAD_CREATE_DETACHED);
  /* Signals are the business of the program's own threads.
     @spec CALLED-072 */
  sigset_t all, before;
  sigfillset(&all);
  pthread_sigmask(SIG_SETMASK, &all, &before);
  pthread_t made;
  int wrong = pthread_create(&made, &how, deep_main, it);
  pthread_sigmask(SIG_SETMASK, &before, 0);
  pthread_attr_destroy(&how);
  if (wrong) free(it), it = 0;
  return it;
}

static void cross_run_deep(cross_work *work) {
  deep *it = deep_made();
  if (!it) {
    static const char why[] = "this library could not start a thread for deep calls, because the system allows no more";
    cross_give(work, CROSS_BUG, why, sizeof why - 1);
    return;
  }
  pthread_mutex_lock(&it->lock);
  it->work = work;
  deep_turn(it, WORKS);
  while (it->state != DONE) {
    if (it->state != ASKS) {
      pthread_cond_wait(&it->turned, &it->lock);
      continue;
    }
    pthread_mutex_unlock(&it->lock);
    int answer = cross_ask_for(work, it->by, it->by_task, it->which, it->in, it->size, it->out, it->out_size);
    pthread_mutex_lock(&it->lock);
    it->answer = answer;
    it->state = ANSWERED;
    pthread_cond_signal(&it->answered);
  }
  deep_turn(it, RESTS);
  pthread_mutex_unlock(&it->lock);
  pthread_mutex_lock(&deeps);
  it->next = free_deeps, free_deeps = it;
  pthread_mutex_unlock(&deeps);
}

static int cross_ask_there(cross_work *work, int which, const uint8_t *in, int64_t size, uint8_t **out, int64_t *out_size) {
  deep *it = this_call->deep;
  if (!it) return cross_ask_for(work, this_call, CROSS_ME, which, in, size, out, out_size);
  pthread_mutex_lock(&it->asks);
  pthread_mutex_lock(&it->lock);
  it->which = which, it->in = in, it->size = size, it->out = out, it->out_size = out_size, it->by = this_call, it->by_task = CROSS_ME;
  deep_turn(it, ASKS);
  while (it->state != ANSWERED) pthread_cond_wait(&it->answered, &it->lock);
  it->state = WORKS;
  int answer = it->answer;
  pthread_mutex_unlock(&it->lock);
  pthread_mutex_unlock(&it->asks);
  return answer;
}
#else
#define cross_run_deep cross_run
static int cross_ask_there(cross_work *work, int which, const uint8_t *in, int64_t size, uint8_t **out, int64_t *out_size) { return cross_ask_for(work, this_call, CROSS_ME, which, in, size, out, out_size); }
#endif

/* @spec CALLED-060, CALLED-061 */
static int cross_ask(closure *it, text *given, cross_in *in) {
  uint8_t *out = 0;
  int64_t size = 0;
  int how = this_call->thrown ? CROSS_THROWN : cross_ask_there(this_call->work, ((cross_given *)it)->which, (uint8_t *)given->at, given->size, &out, &size);
  drop(given);
  if (how == CROSS_THROWN) {
    free(out);
    this_call->thrown = true;
    /* It ends the task that asked as a bug does, and then the call. */
    raised(&nowhere, "a function that this library was given threw");
  }
  if (cross_answer) drop(cross_answer);
  text *said = cross_answer = text_of(out ? (char *)out : "", size);
  free(out);
  if (how == CROSS_BUG) raised(&nowhere, "%.*s", (int)said->size, said->at);
  *in = (cross_in){(uint8_t *)said->at, (uint8_t *)said->at + said->size};
  cross_wanted = 0;
  return how;
}

/* All that the package's own part uses, under names that no other library has.
   @spec CALLED-073 */
__attribute__((visibility("hidden"))) int LIDRA_NAMED(call)(int what, const uint8_t *in, int64_t size, uint8_t **out, int64_t *out_size, int (*ask)(void *, int, const uint8_t *, int64_t, uint8_t **, int64_t *), void *with) {
  cross_work work = {.what = what, .in = in, .size = size, .ask = ask, .with = with, .by = cross_asker.by, .by_task = cross_asker.task};
#ifdef TASKS
  enum { LEAST = 0 };
#else
  enum { LEAST = 1 };
#endif
  if (cross_deep[what] > LEAST) cross_run_deep(&work);
  else cross_run(&work);
  *out = work.out, *out_size = work.out_size;
  return work.status;
}
