//// shape_of_Clock
/* The machine's clock, or a mock one, which moves when every task waits.
   @spec STR-069, TOG-041 */
/* `base.c` says what it looks like, since every task may wait for one. */
//// real_clock
static struct Clock real_clock;
//// machine_time
static int64_t machine_time(void) {
  struct timespec now;
  clock_gettime(CLOCK_MONOTONIC, &now);
  return now.tv_sec * 1000000000ll + now.tv_nsec;
}
//// after_now
/* The time on a clock once this many seconds have passed. */
static int64_t after_now(struct Clock *clock, decimal seconds) {
  double more = decimal_to_float(seconds) * 1e9;
  int64_t now = clock->mocked ? mock_now : machine_time(), end;
  if (more <= 0) return now;
  if (more >= 9e18 || __builtin_add_overflow(now, (int64_t)more, &end)) return INT64_MAX;
  return end;
}
//// find_task
/* The first task in the order of the code that fits, from this one on. */
static task *find_task(task *from, bool (*fits)(task *)) {
  if (fits(from)) return from;
  task *best = 0;
  int64_t at = 0;
  for (int64_t i = 0; from->runs && i < from->runs->count; i++) {
    task *slot = from->runs->slots[i];
    if (!slot->busy || (best && slot->at > at)) continue;
    task *found = find_task(slot, fits);
    if (found) best = found, at = slot->at;
  }
  for (int64_t i = 0; from == ROOT && !best && i < test_programs.count; i++)
    if (test_programs.slots[i]->busy) best = find_task(test_programs.slots[i], fits);
  return best;
}
//// test_programs
/* The programs that a test runs. They come after the test itself. */
static block test_programs;
//// live
/* A terminal or screen that a test uses while the program runs: whether it is one,
   whether the test has closed it, how much has come that nobody took yet, and the
   task that waits for more. */
typedef struct live { bool on, closed; int64_t more; void *by; } live;
//// wake_live
/* Something has come, so whoever waits for it goes on. */
static void wake_live(live *it, bool more) {
  pthread_mutex_lock(&turns);
  it->more += more;
  if (it->by) wake_task(it->by), it->by = 0;
  pthread_mutex_unlock(&turns);
}
//// wait_live
/* Waits for what a test does next, or for something else that wakes whoever waits
   for `what`. The lock is held. */
static void wait_live(live *it, const void *what) {
  it->by = me;
  me->waits = what, me->where = &nowhere;
  awake--;
  settle_tasks();
  sleep_on();
  it->by = 0;
  if (me->stop && !held) {
    pthread_mutex_unlock(&turns);
    stop_here();
  }
}
//// can_run
static bool can_run(task *it) { return !it->waits; }
//// waits_for_time
static bool waits_for_time(task *it) { return it->waits && it->clock; }
//// waits_for_queue
static bool waits_for_queue(task *it) { return it->waits && !it->clock && it->waits != it->runs; }
//// soonest
/* The least time that a task still waits for on a mock clock. */
static int64_t soonest;
//// is_sooner
static bool is_sooner(task *it) {
  if (waits_for_time(it) && it->clock->mocked && it->until < soonest) soonest = it->until;
  return false;
}
//// wake_task
static void wake_task(task *it) {
  if (!it->waits) return;
  it->waits = 0;
  it->clock = 0;
  awake++;
  if (!testing) pthread_cond_signal(&it->wake);
}
//// stop_task
/* Asks a task, and all that it started, to stop.
   @spec TOG-010, TOG-011, TOG-020, TOG-026 */
static void stop_task(task *it, int how) {
  if (it->stop < how) __atomic_store_n(&it->stop, how, __ATOMIC_RELAXED);
  for (int64_t i = 0; it->runs && !it->runs->shielded && i < it->runs->count; i++)
    if (it->runs->slots[i]->busy) stop_task(it->runs->slots[i], how);
  if (it->waits != it->runs || (it->runs && !it->runs->work)) wake_task(it);
}
//// time_is_up
/* What a task waited for on a clock has come.
   @spec TOG-025 */
static void time_is_up(task *it) {
  if (it->waits != it->runs) {
    wake_task(it);
    return;
  }
  it->clock = 0;
  it->runs->late = true;
  for (int64_t i = 0; i < it->runs->count; i++)
    if (it->runs->slots[i]->busy) stop_task(it->runs->slots[i], 2);
}
//// is_due
static bool is_due(task *it) { return waits_for_time(it) && it->clock->mocked && it->until <= mock_now; }
//// said_waiting
static char *said_waiting;
//// say_waiting
/* Adds a line for each task that waits on a queue. */
static bool say_waiting(task *it) {
  if (!waits_for_queue(it) || it->where == &nowhere) return false;
  char *more;
  if (asprintf(&more, "%s\n  waiting at %s%s", said_waiting ? said_waiting : "", it->where->where, it->where->code) < 0) return false;
  free(said_waiting);
  said_waiting = more;
  return false;
}
//// idle_until
/* The task that goes on in a test once no other can before this time.
   @spec VIEW-074 */
static task *idle;
static int64_t idle_until;
//// ready
/* The tasks that can go on, in the order of the code. */
static task *ready[64];
static int ready_count;
static void find_ready(task *from) {
  if (ready_count < 64 && can_run(from)) ready[ready_count++] = from;
  for (int64_t last = -1; from->runs;) {
    task *next = 0;
    for (int64_t i = 0; i < from->runs->count; i++) {
      task *slot = from->runs->slots[i];
      if (slot->busy && slot->at > last && (!next || slot->at < next->at)) next = slot;
    }
    if (!next) break;
    find_ready(next);
    last = next->at;
  }
  for (int64_t i = 0; from == ROOT && i < test_programs.count; i++)
    if (test_programs.slots[i]->busy) find_ready(test_programs.slots[i]);
}
//// next_turn
/* Who goes on in a test: the first in the order of the code, unless another order is
   being tried.
   @spec TOG-040, RACE-001 */
static task *next_turn(void) {
  ready_count = 0;
  find_ready(ROOT);
  return ready_count ? ready[choose(ready_count)] : 0;
}
//// choose
/* Which of some tasks goes first, where 0 is the one that goes in the usual order. */
static int (*choose_order)(int);
static int choose(int count) { return count > 1 && choose_order ? choose_order(count) : 0; }
//// settle_tasks
/* Finds out who goes on, once a task has begun to wait or has ended.
   @spec TOG-033, TOG-040, TOG-041 */
static void settle_tasks(void) {
  if (!awake && !(calls_out && calls_out())) {
    soonest = INT64_MAX;
    find_task(ROOT, is_sooner);
    if (idle && soonest > idle_until) {
      task *rests = idle;
      idle = 0;
      wake_task(rests);
    } else if (soonest < INT64_MAX) {
      if (soonest > mock_now) mock_now = soonest;
      task *due;
      while ((due = find_task(ROOT, is_due))) time_is_up(due);
    } else if (!find_task(ROOT, waits_for_time)) {
      task *first = find_task(ROOT, waits_for_queue);
      if (first) {
        said_waiting = 0;
        find_task(ROOT, say_waiting);
        first->why = said_waiting;
        first->stuck = true;
        wake_task(first);
      }
    }
  }
  if (testing && (turn = next_turn())) pthread_cond_signal(&turn->wake);
}
//// sleep_on
/* Waits until something else lets this task go on. The lock is held. */
static void sleep_on(void) {
  while (me->waits || (testing && turn != me)) {
    if (!me->clock || me->clock->mocked) {
      pthread_cond_wait(&me->wake, &turns);
      continue;
    }
    int64_t left = me->until - machine_time();
    if (left <= 0) {
      time_is_up(me);
      continue;
    }
#ifdef LIDRA_ALONE
    struct timespec nap = {0, left < 10000000 ? left : 10000000};
    nanosleep(&nap, 0);
    if (look_at_limits) look_at_limits();
#elif defined __APPLE__ || defined _WIN32
    struct timespec more = {left / 1000000000, left % 1000000000};
    pthread_cond_timedwait_relative_np(&me->wake, &turns, &more);
#else
    struct timespec end = {me->until / 1000000000, me->until % 1000000000};
#ifdef __wasm__
    pthread_cond_clockwait(&me->wake, &turns, CLOCK_MONOTONIC, &end);
#else
    /* Older systems tell only a new one which clock it goes by. Nobody else waits for this
       one, and whoever wakes it holds the lock.
       @spec LINUX-021 */
    pthread_condattr_t steady;
    pthread_condattr_init(&steady);
    pthread_condattr_setclock(&steady, CLOCK_MONOTONIC);
    pthread_cond_destroy(&me->wake);
    pthread_cond_init(&me->wake, &steady);
    pthread_condattr_destroy(&steady);
    pthread_cond_timedwait(&me->wake, &turns, &end);
#endif
#endif
  }
}
//// wait_on
/* Waits for a queue or a clock. The lock is held, and let go if the task is to
   stop instead.
   @spec TOG-011 */
static void wait_on(const void *what, const site *where) {
#if defined __wasm__ && !defined LIDRA_ALONE
  if (lidra_inside) pthread_mutex_unlock(&turns);
  CANNOT_WAIT;
#endif
  if (!me->stop || held) {
    me->waits = what;
    me->where = where;
    awake--;
    settle_tasks();
    sleep_on();
  }
  if (me->stop && !held) {
    pthread_mutex_unlock(&turns);
    stop_here();
  }
  if (me->stuck) {
    char *lines = me->why;
    me->stuck = false;
    me->why = 0;
    pthread_mutex_unlock(&turns);
    raised(where, "%severy task is waiting on a queue, so none can go on%s", where->where, lines ? lines : "");
  }
}
//// went_wrong
/* Notes an error or a bug, if no task before this one had any, and stops the
   others.
   @spec TOG-010, TOG-011, TOG-012, TOG-013 */
static void went_wrong(block *of, int64_t at, error *failed, char *why, const site *why_at) {
  if (at >= of->first) {
    if (failed) drop(failed);
    free(why);
    return;
  }
  if (of->failed) drop(of->failed);
  free(of->why);
  of->first = at;
  of->failed = failed;
  of->why = why;
  of->why_at = why_at;
  for (int64_t i = 0; i < of->count; i++) {
    task *slot = of->slots[i];
    if (slot->busy && slot->at != at) stop_task(slot, slot->at > at ? 2 : 1);
  }
}
//// do_tasks
/* Runs a task, and then others of its block that have not begun. */
static void do_tasks(task *it) {
  block *of = it->of;
  me = it;
#ifdef LIDRA_CALLED
  this_call = it->call, lasting = false, cross_answer = 0, file_trouble = 0;
#endif
  pthread_mutex_lock(&turns);
  for (bool more = true; more;) {
    sleep_on();
    pthread_mutex_unlock(&turns);
    volatile bool ended = false;
    if (!setjmp(it->out)) {
      STOPS;
      of->work(of, it->at);
      ended = true;
    } else {
      depth = 0;
      is_ending = false;
      ending = 0;
      close_down(0);
      if (failed) drop(failed), failed = 0;
    }
    error *gave = failed;
    failed = 0;
    if (gave) share_Error(gave);
    pthread_mutex_lock(&turns);
    if (gave || it->why_at) went_wrong(of, it->at, gave, it->why, it->why_at);
    else if (!ended) of->stopped = true;
    it->why = 0, it->why_at = 0;
    more = of->next < of->all && of->first == of->all && it->stop < 2 && !of->stopped;
    if (more) {
      it->at = of->next++;
      settle_tasks();
    }
  }
  it->busy = false;
  awake--;
  if (!--of->left) {
    if (of->next < of->all) of->stopped = true;
    wake_task(of->by);
  }
  settle_tasks();
  pthread_mutex_unlock(&turns);
}
//// idle_threads
/* The threads that have no task now. A thread is made when none is free. */
typedef struct thread {
  task *task;
  struct thread *next;
  pthread_cond_t wake;
} thread;
static thread *idle_threads;
//// thread_runs
static void *thread_runs(void *given) {
  thread *it = given;
  for (;;) {
    it->task->of->run(it->task);
    pthread_mutex_lock(&turns);
    it->task = 0;
    it->next = idle_threads;
    idle_threads = it;
    while (!it->task) pthread_cond_wait(&it->wake, &turns);
    pthread_mutex_unlock(&turns);
  }
}
//// tasks_forked
static void tasks_forked(void) {
  idle_threads = 0;
  turns = (pthread_mutex_t)PTHREAD_MUTEX_INITIALIZER;
}
//// begin_task
/* Hands a task to a thread. The lock is held.
   @spec TOG-050, MEM-031, MEM-032 */
static void begin_task(task *it) {
#ifdef LIDRA_ALONE
  /* It runs to its end right here, with nothing of the task that started it.
     @spec WASM-030 */
  task *before = me;
  openable *was_opened = opened;
  hold *was_held = held;
  head *was_ending = ending;
  bool was_in_it = is_ending;
  int deep = depth;
  opened = 0, held = 0, ending = 0, is_ending = false;
  it->of->run(it);
  me = before, opened = was_opened, held = was_held, ending = was_ending, is_ending = was_in_it, depth = deep;
#else
#ifdef __wasm__
  look_at_limits = share_time;
#endif
  thread *free = idle_threads;
  if (free) {
    idle_threads = free->next;
    free->task = it;
    pthread_cond_signal(&free->wake);
    return;
  }
  pthread_attr_t large;
  pthread_t made;
  LASTS(free = room_for(0, 1, sizeof *free, 0));
  *free = (thread){.task = it, .wake = PTHREAD_COND_INITIALIZER};
  pthread_attr_init(&large);
  pthread_attr_setstacksize(&large, stack_size());
  pthread_attr_setdetachstate(&large, PTHREAD_CREATE_DETACHED);
#ifdef LIDRA_CALLED
  /* Signals are the business of the caller's own threads, and a copy of its program that
     `fork` makes has none of these.
     @spec CALLED-072 */
  static bool told;
  if (!told) told = true, pthread_atfork(0, 0, tasks_forked);
  sigset_t all, before;
  sigfillset(&all);
  pthread_sigmask(SIG_SETMASK, &all, &before);
  int wrong = pthread_create(&made, &large, thread_runs, free);
  pthread_sigmask(SIG_SETMASK, &before, 0);
  if (wrong) {
    /* It ends before it began, with a bug. */
    char *why = strdup("this library could not start another task, because the system allows no more");
    it->busy = false;
    awake--;
    it->of->left--;
    went_wrong(it->of, it->at, 0, why, &nowhere);
  }
#else
  if (pthread_create(&made, &large, thread_runs, free)) {
    fflush(stdout);
    fprintf(stderr, "This program could not start another task, because the system allows no more.\n");
    exit(1);
  }
#endif
  pthread_attr_destroy(&large);
#endif
}
//// look_at_clock
/* Ends each block around this task whose time is up.
   @spec WASM-030 */
static void look_at_clock(void) {
#ifdef __wasm__
  for (task *it = me; it->of; it = it->of->by) {
    task *by = it->of->by;
    if (!by->clock || by->clock->mocked || machine_time() < by->until) continue;
    by->clock = 0;
    it->of->late = true;
    stop_task(it, 2);
  }
#endif
}
//// share_time
/* Lets the others go on, and the page report, once this task has worked for a while.
   @spec WASM-021, WASM-022 */
static void share_time(void) {
#if defined __wasm__ && !defined LIDRA_ALONE
  static int64_t since;
  look_at_clock();
  if (lidra_inside) return;
  int64_t now = machine_time();
  if (now - since < 10000000) return;
  lidra_wait(0, 0);
  since = machine_time();
#endif
}
//// run_block
/* Runs the tasks of a block and waits for them all. Gives whether every value is
   there. If not, the error is the one being given back.
   @spec TOG-001, TOG-012, TOG-013, TOG-014, TOG-026 */
static bool run_block(block *it, struct Clock *clock, int64_t until) {
  if (!it->all) return true;
#if defined __wasm__ && !defined LIDRA_ALONE
  CANNOT_WAIT;
#endif
  it->by = me;
  it->first = it->all;
  it->run = do_tasks;
  /* The tasks come first, because Windows needs the place to jump back to lined up. */
  task *tasks = room_for(0, sizeof(task) + sizeof(task *), it->count, 0);
  it->slots = (task **)(tasks + it->count);
  memset(tasks, 0, it->count * sizeof(task));
  it->shielded = held;
  pthread_mutex_lock(&turns);
  block *beside = me->runs;
  me->runs = it;
  for (; it->next < it->count; it->next++) {
    task *slot = it->slots[it->next] = &tasks[it->next];
    slot->of = it, slot->at = it->next, slot->busy = true, slot->stop = held ? 0 : me->stop;
#ifdef LIDRA_CALLED
    slot->call = me->call;
#endif
    pthread_cond_init(&slot->wake, 0);
  }
  it->left = it->count;
  awake += it->count;
#ifdef LIDRA_ALONE
  struct Clock *outer = me->clock;
  int64_t before = me->until;
  me->clock = clock, me->until = until;
  if (clock) look_at_limits = look_at_clock;
  for (int64_t i = 0; i < it->count; i++) begin_task(it->slots[i]);
  /* What never looked at the time may have taken too long. */
  if (me->clock && !clock->mocked && machine_time() >= until) it->late = true;
  me->clock = outer, me->until = before;
#else
  for (int64_t i = 0; i < it->count; i++) begin_task(it->slots[i]);
  if (it->left) {
    me->waits = it, me->clock = clock, me->until = until;
    awake--;
    settle_tasks();
    sleep_on();
  }
#endif
  me->runs = beside;
  pthread_mutex_unlock(&turns);
  for (int64_t i = 0; i < it->count; i++) pthread_cond_destroy(&it->slots[i]->wake);
  free(tasks);
  if (it->first == it->all && !it->stopped && !it->late) return true;
  if (it->first == it->all && !it->late) longjmp(me->out, 1);
  if (it->late) {
    if (it->failed) drop(it->failed);
    free(it->why);
    failed = it->too_late;
  } else if (it->why_at) carried(it->why_at, it->why);
  else failed = it->failed;
  return false;
}
//// how_many
/* How many tasks to run at once. A test always gets the same number.
   @spec TOG-008 */
static int64_t how_many(int64_t all, int64_t limit, const site *at) {
  if (limit < 1) raised(at, "%s%s runs no task at all, because its limit is below 1", at->where, at->code);
#ifdef LIDRA_ALONE
  limit = 1;
#endif
  if (limit == INT64_MAX) limit = testing ? 4 : sysconf(_SC_NPROCESSORS_ONLN);
  return all < limit ? all : limit < 1 ? 1 : limit;
}
//// quiet_run
static void quiet_run(closure *work, void *to) { ((void (*)(closure *))work->code)(work); }
//// quiet_undo
static void quiet_undo(void *made) {}
//// run_line
static void run_line(block *it, int64_t at) {
  task_line *one = &((task_line *)it->from)[at];
  one->run(one->work, one->to);
  if (!failed) it->done[at] = true;
}
//// run_lines
static void run_lines(task_line *lines, int64_t count) {
  bool done[count];
  memset(done, 0, sizeof done);
  for (int64_t i = 0; i < count; i++) share_Function(lines[i].work);
  block it = {.count = count, .all = count, .work = run_line, .from = lines, .done = done};
  if (run_block(&it, 0, 0)) return;
  for (int64_t i = 0; i < count; i++)
    if (done[i]) lines[i].undo(lines[i].to);
}
//// any_map_one
static void any_map_one(block *it, int64_t at) {
  if (it->maps(it->how, ITEM((any_list *)it->from, it->of, at), (char *)it->made + at * it->size)) it->done[at] = true;
}
//// any_map_together
/* Fills a list with what each item of another becomes, or lets go of it.
   @spec TOG-007 */
static any_list *any_map_together(const facts *of, any_list *list, const facts *to, any_list *made, closure *how, int64_t limit, bool (*maps)(closure *, void *, void *), const site *at) {
  int64_t count = list->count;
  block it = {.count = how_many(count, limit, at), .all = count, .work = any_map_one, .maps = maps, .of = of, .size = to->size, .from = list, .how = how, .made = made->items};
  share_Function(how);
  it.done = room_for(0, 1, count, 1);
  memset(it.done, 0, count);
  if (run_block(&it, 0, 0)) {
    made->count = count;
    free(it.done);
    return made;
  }
  for (int64_t i = 0; i < count; i++)
    if (it.done[i] && to->drop) to->drop(ITEM(made, to, i));
  free(it.done);
  drop(made);
  return 0;
}
//// any_each_one
static void any_each_one(block *it, int64_t at) { it->maps(it->how, ITEM((any_list *)it->from, it->of, at), 0); }
//// any_each_together
static void any_each_together(const facts *of, any_list *list, closure *how, int64_t limit, bool (*maps)(closure *, void *, void *), const site *at) {
  block it = {.count = how_many(list->count, limit, at), .all = list->count, .work = any_each_one, .maps = maps, .of = of, .from = list, .how = how};
  share_Function(how);
  run_block(&it, 0, 0);
}
//// any_change_stretch
static void any_change_stretch(block *it, int64_t at) {
  any_list *list = it->from;
  int64_t from = (__int128)list->count * at / it->all, end = (__int128)list->count * (at + 1) / it->all;
  for (int64_t i = from; i < end; i++) {
    STOPS;
    if (!it->changes(it->how, ITEM(list, it->of, i))) return;
  }
}
//// any_change_each_together
/* Changes every item of a list that nothing else holds, or lets go of it.
   @spec TOG-043 */
static any_list *any_change_each_together(const facts *of, any_list *list, closure *how, bool (*changes)(closure *, void *), const site *at) {
  share_Function(how);
  int64_t count = how_many(list->count, INT64_MAX, at);
  block it = {.count = count, .all = count, .work = any_change_stretch, .changes = changes, .of = of, .from = list, .how = how};
  if (run_block(&it, 0, 0)) return list;
  drop(list);
  return 0;
}
//// clock_wait
static void clock_wait(T_Clock clock, decimal seconds, const site *at) {
  pthread_mutex_lock(&turns);
  me->clock = clock;
  me->until = after_now(clock, seconds);
  wait_on(clock, at);
  pthread_mutex_unlock(&turns);
}
//// any_gives
/* Work that gives a value, as one of the tasks of a block. */
static void any_gives(block *it, int64_t at) {
  if (it->gives(it->how, it->made)) it->done[at] = true;
}
//// any_within
/* Puts what some work gives in an empty place, if it ends in time.
   @spec TOG-024, TOG-025 */
static void any_within(const facts *of, T_Clock clock, decimal seconds, closure *how, void *made, bool (*gives)(closure *, void *)) {
  bool done = false;
  block it = {.count = 1, .done = &done, .all = 1, .work = any_gives, .gives = gives, .how = how, .made = made, .too_late = (error *)&E__TooSlow_only};
  share_Function(how);
  /* Work that ended too late has made something that nobody gets. */
  if (run_block(&it, clock, after_now(clock, seconds)) || !done) return;
  if (of->drop) of->drop(made);
  memset(made, 0, of->size);
}
//// shape_of_Queue
/* Items on their way from one task to another. Those that wait stand in a ring.
   @spec TOG-030, TOG-031 */
struct Queue_T { any_queue is; };
//// any_queue
typedef struct { head head; int64_t limit, count, first, room; bool finished; char *items; } any_queue;
#define IN_RING(queue, of, at) ((void *)((queue)->items + ((queue)->first + (at)) % (queue)->room * (of)->size))
//// any_queue_end
static void any_queue_end(head *it, const facts *of) {
  any_queue *queue = (any_queue *)it;
  if (of->drop)
    for (int64_t i = 0; i < queue->count; i++) of->drop(IN_RING(queue, of, i));
  free(queue->items);
  free(queue);
}
//// any_queue_make
static any_queue *any_queue_make(void (*end)(head *), int64_t limit, const site *at) {
  if (limit < 1) raised(at, "%s%s makes a queue that holds nothing, because its limit is below 1", at->where, at->code);
  any_queue *made = make(sizeof *made, end);
  made->limit = limit, made->count = made->first = made->room = 0, made->finished = false, made->items = 0;
  return made;
}
//// looked_for
static const void *looked_for;
//// waits_on_it
static bool waits_on_it(task *it) { return it->waits == looked_for; }
//// wake_all
/* Wakes every task that waits on a queue, to look again. */
static void wake_all(const void *queue) {
  looked_for = queue;
  for (task *it; (it = find_task(ROOT, waits_on_it));) wake_task(it);
}
//// any_queue_put
/* @spec TOG-030, TOG-032 */
static void any_queue_put(const facts *of, any_queue *queue, const void *item, const site *at) {
  pthread_mutex_lock(&turns);
  while (!queue->finished && queue->count == queue->limit) wait_on(queue, at);
  if (queue->finished) {
    pthread_mutex_unlock(&turns);
    raised(at, "%s%s comes after this queue was finished", at->where, at->code);
  }
  if (queue->count == queue->room) {
    int64_t room = roomy(queue->room);
    char *items = room_for(0, of->size, room, 0);
    for (int64_t i = 0; i < queue->count; i++) memcpy(items + i * of->size, IN_RING(queue, of, i), of->size);
    free(queue->items);
    queue->items = items, queue->room = room, queue->first = 0;
  }
  memcpy(IN_RING(queue, of, queue->count), item, of->size);
  queue->count++;
  wake_all(queue);
  pthread_mutex_unlock(&turns);
}
//// any_queue_next
/* Whether there was one, which is put in a place.
   @spec TOG-031 */
static bool any_queue_next(const facts *of, any_queue *queue, void *to, const site *at) {
  pthread_mutex_lock(&turns);
  while (!queue->finished && !queue->count) wait_on(queue, at);
  bool there = queue->count > 0;
  if (there) {
    memcpy(to, IN_RING(queue, of, 0), of->size);
    queue->first = (queue->first + 1) % queue->room;
    queue->count--;
    wake_all(queue);
  }
  pthread_mutex_unlock(&turns);
  return there;
}
//// any_queue_finish
static void any_queue_finish(any_queue *queue) {
  pthread_mutex_lock(&turns);
  queue->finished = true;
  wake_all(queue);
  pthread_mutex_unlock(&turns);
}
//// any_queue_waiting
static int64_t any_queue_waiting(any_queue *queue) {
  pthread_mutex_lock(&turns);
  int64_t count = queue->count;
  pthread_mutex_unlock(&turns);
  return count;
}
//// shape_of_Locked
struct Locked_T { any_locked is; };
//// any_locked
/* One large value that several tasks change. `whole` is held to change it all,
   and shared by those who each hold one of the `parts`. `marked` says whether all
   in the value is marked as held by several idle_threads, which it need not be while
   only one at a time can reach it.
   @spec TOG-036, TOG-037 */
typedef struct { head head; pthread_rwlock_t whole; pthread_mutex_t parts[64]; bool broken, marked; _Alignas(16) char value[]; } any_locked;
//// any_locked_end
static void any_locked_end(head *it, const facts *of) {
  any_locked *shared = (any_locked *)it;
  if (of->drop) of->drop(shared->value);
  pthread_rwlock_destroy(&shared->whole);
  for (int i = 0; i < 64; i++) pthread_mutex_destroy(&shared->parts[i]);
  free(shared);
}
//// any_locked_make
static any_locked *any_locked_make(const facts *of, void (*end)(head *), const void *start) {
  any_locked *made = make(sizeof *made + of->size, end);
  pthread_rwlock_init(&made->whole, 0);
  for (int i = 0; i < 64; i++) pthread_mutex_init(&made->parts[i], 0);
  memcpy(made->value, start, of->size);
  made->broken = false;
  made->marked = true;
  return made;
}
//// hold_on
/* Notes a lock that is held, so that a bug lets go of it. */
static void hold_on(hold *it, bool *broken, const site *at) {
  it->below = held;
  held = it;
  if (__atomic_load_n(broken, __ATOMIC_RELAXED)) raised(at, "%sa bug ended an earlier change of this Locked, so its data cannot be used", at->where);
}
//// hold_no_more
/* @spec TOG-039 */
static void hold_no_more(void) {
  held->broken = 0;
  let_go_held();
}
//// any_locked_value
/* @spec TOG-044 */
static void any_locked_value(const facts *of, any_locked *shared, void *to, void (*share)(void *), const site *at) {
  hold mine = {.whole = &shared->whole};
  pthread_rwlock_wrlock(&shared->whole);
  hold_on(&mine, &shared->broken, at);
  if (!shared->marked) share(shared->value), shared->marked = true;
  memcpy(to, shared->value, of->size);
  if (of->keep) of->keep(to);
  hold_no_more();
}
//// any_locked_change
/* @spec TOG-036 */
static void any_locked_change(any_locked *shared, closure *by, bool (*changes)(closure *, void *), const site *at) {
  hold mine = {.whole = &shared->whole};
  share_Function(by);
  pthread_rwlock_wrlock(&shared->whole);
  hold_on(&mine, &shared->broken, at);
  mine.broken = &shared->broken;
  changes(by, shared->value);
  shared->marked = false;
  hold_no_more();
}
//// any_locked_put
/* Gives a shared value a new one. */
static void any_locked_put(const facts *of, any_locked *shared, const void *value, const site *at) {
  hold mine = {.whole = &shared->whole};
  pthread_rwlock_wrlock(&shared->whole);
  hold_on(&mine, &shared->broken, at);
  void *old = room_for(0, 1, of->size, 0);
  memcpy(old, shared->value, of->size);
  memcpy(shared->value, value, of->size), shared->marked = true;
  hold_no_more();
  if (of->drop) of->drop(old);
  free(old);
}
//// any_locked_look
/* A small value that has no count, as the bits of a whole number. */
static int64_t any_locked_look(any_locked *shared, int64_t size) {
  switch (size) {
    case 1: return __atomic_load_n((int8_t *)shared->value, __ATOMIC_ACQUIRE);
    case 2: return __atomic_load_n((int16_t *)shared->value, __ATOMIC_ACQUIRE);
    case 4: return __atomic_load_n((int32_t *)shared->value, __ATOMIC_ACQUIRE);
    default: return __atomic_load_n((int64_t *)shared->value, __ATOMIC_ACQUIRE);
  }
}
//// any_locked_step
/* Changes a small value that has no count by trying until no other change came
   between.
   @spec TOG-036 */
static void any_locked_step(any_locked *shared, closure *by, bool (*changes)(closure *, void *), int64_t size) {
  hold mine = {.below = held};
  held = &mine;
  for (bool done = false; !done;) {
    int64_t now = any_locked_look(shared, size), next = now;
    changes(by, &next);
    switch (size) {
#define TRY(T) done = __atomic_compare_exchange_n((T *)shared->value, &(T){now}, *(T *)&next, true, __ATOMIC_ACQ_REL, __ATOMIC_ACQUIRE)
      case 1: TRY(int8_t); break;
      case 2: TRY(int16_t); break;
      case 4: TRY(int32_t); break;
      default: TRY(int64_t);
#undef TRY
    }
  }
  held = mine.below;
}
//// held_once
/* Whether only the shared value holds this, without changing how it is counted. */
static bool held_once(void *it) {
  int64_t count = __atomic_load_n(&((head *)it)->count, __ATOMIC_ACQUIRE);
  return count == 1 || count == -1;
}
//// any_locked_part
/* Makes ready to change one part of a shared list or map: once nothing else holds the
   whole of it, which `opens` sees to. */
static void any_locked_open(any_locked *shared, void (*opens)(void *), hold *mine, const site *where) {
  void **value = (void **)shared->value;
  pthread_rwlock_rdlock(&shared->whole);
  while (!shared->broken && !(shared->marked && held_once(*value))) {
    pthread_rwlock_unlock(&shared->whole);
    pthread_rwlock_wrlock(&shared->whole);
    if (!shared->broken) opens(value), shared->marked = true;
    pthread_rwlock_unlock(&shared->whole);
    pthread_rwlock_rdlock(&shared->whole);
  }
  hold_on(mine, &shared->broken, where);
}
static void any_locked_part(any_locked *shared, int64_t at, void *place, closure *by, bool (*changes)(closure *, void *), void (*share)(void *)) {
  pthread_mutex_lock(&shared->parts[at % 64]);
  held->part = &shared->parts[at % 64];
  held->broken = &shared->broken;
  changes(by, place);
  share(place);
  hold_no_more();
}
//// any_locked_list_change
/* @spec TOG-037 */
static void any_locked_list_change(const facts *of, any_locked *shared, int64_t at, closure *by, bool (*changes)(closure *, void *), void (*share)(void *), void (*opens)(void *), const site *where) {
  hold mine = {.whole = &shared->whole};
  share_Function(by);
  any_locked_open(shared, opens, &mine, where);
  any_list *list = *(any_list **)shared->value;
  if ((uint64_t)at >= (uint64_t)list->count) nothing_there(where, "list", list->count);
  any_locked_part(shared, at, ITEM(list, of, at), by, changes, share);
}
//// any_locked_map_change
static void any_locked_map_change(const map_facts *of, any_locked *shared, const void *key, closure *by, bool (*changes)(closure *, void *), void (*share)(void *), void (*opens)(void *), const site *where) {
  hold mine = {.whole = &shared->whole};
  share_Function(by);
  any_locked_open(shared, opens, &mine, where);
  any_map *map = *(any_map **)shared->value;
  int64_t at = any_map_find(of, map, key, of->hash(key));
  if (at < 0) nothing_there(where, "map", -1);
  any_locked_part(shared, at, VALUE_IN(ENTRY(map, of, at), of), by, changes, share);
}
