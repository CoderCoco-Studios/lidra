//// shape_of_Crew
/* Jobs that run beside the task that shows a screen or answers a terminal, and
   what they have sent it. `jobs.work` stays empty, which tells it from a block
   that is waited for.
   @spec VIEW-061 */
typedef struct sent { int64_t number; T_Action asked; text *line; bool asks, told; task *by; struct sent *next; } sent;
struct Crew { openable base; block jobs; block *beside; sent *first, *last, now; int64_t numbers, until; T_List_Int wanted; int64_t since; bool resting, listens, unheard; live *live; pthread_cond_t heard; struct page *page; void (*shut)(void *); };
//// end_Crew
static void end_Crew(head *it) { free(it); }
//// new_crew
static T_Crew new_crew(void) {
  T_Crew made = make(sizeof *made, end_Crew);
  memset(&made->jobs, 0, sizeof *made - __builtin_offsetof(struct Crew, jobs));
  made->jobs.by = me;
  made->jobs.run = do_job;
  made->beside = me->runs;
  me->runs = &made->jobs;
  return now_open(made, close_crew);
}
//// close_crew
/* Stops every job, and waits until each has closed what it opened.
   @spec VIEW-056 */
static int close_crew(openable *it) {
  T_Crew crew = (T_Crew)it;
  block *of = &crew->jobs;
  if (crew->shut) crew->shut(crew->page);
  pthread_mutex_lock(&turns);
  while (of->left) {
    for (int64_t i = 0; i < of->count; i++)
      if (of->slots[i]->busy) stop_task(of->slots[i], 2);
    me->waits = of;
    awake--;
    settle_tasks();
    sleep_on();
  }
  me->runs = crew->beside;
  while (crew->first) forget_sent(take_sent(crew));
  pthread_mutex_unlock(&turns);
  forget_sent(crew->now);
  memset(&crew->now, 0, sizeof crew->now);
  for (int64_t i = 0; i < of->count; i++) end_job(of->slots[i]);
  drop(crew->wanted);
  crew->wanted = 0;
  free(of->slots);
  of->slots = 0, of->count = 0;
  return 0;
}
//// end_job
static void end_job(task *it) {
  drop(it->job);
  pthread_cond_destroy(&it->wake);
  free(it);
}
//// take_sent
static sent take_sent(T_Crew crew) {
  sent *first = crew->first, it = *first;
  crew->first = first->next;
  if (!crew->first) crew->last = 0;
  free(first);
  return it;
}
//// forget_sent
static void forget_sent(sent it) {
  if (it.asks) drop_Action(it.asked);
  drop(it.line);
}
//// wake_crew
/* Wakes the task the jobs run beside, if it waits for them. */
static void wake_crew(block *of) {
  if (of->by->waits == of) wake_task(of->by);
}
//// do_job
/* Runs one job to its end. A bug in it is said, and ends nothing else.
   @spec VIEW-065 */
static void do_job(task *it) {
  me = it;
  pthread_mutex_lock(&turns);
  sleep_on();
  pthread_mutex_unlock(&turns);
  if (!setjmp(it->out)) {
    STOPS;
    ((void (*)(closure *, int64_t))it->job->code)(it->job, it->number);
  } else {
    depth = 0;
    is_ending = false;
    ending = 0;
    close_down(0);
    if (failed) drop(failed), failed = 0;
  }
  /* @spec ACCESS-007 */
  bool leaves = is_exit(it->why_at);
  if (it->why_at && !leaves) {
    fflush(stdout);
    fprintf(stderr, "%s\n%s", it->why ? it->why : "this program ran out of memory", testing ? "" : it->why_at->purpose);
    free(it->why);
  }
  pthread_mutex_lock(&turns);
  it->busy = false;
  awake--;
  it->of->left--;
  /* Who started the jobs ends the program, unless another job already wants that. */
  if (leaves && !it->of->why_at) it->of->why_at = it->why_at, it->of->why = it->why;
  else if (leaves) free(it->why);
  wake_crew(it->of);
  settle_tasks();
  pthread_mutex_unlock(&turns);
}
//// crew_only
/* Stops every job but these, and puts these in this order.
   @spec VIEW-061, VIEW-062, VIEW-068 */
static void crew_only(T_Crew crew, T_List_Int numbers) {
  block *of = &crew->jobs;
  share_List_Int(numbers);
  keep(numbers);
  pthread_mutex_lock(&turns);
  T_List_Int before = crew->wanted;
  crew->wanted = numbers, crew->since = crew->numbers;
  int64_t kept = 0;
  for (int64_t i = 0; i < of->count; i++) {
    task *slot = of->slots[i];
    if (!slot->busy) {
      end_job(slot);
      continue;
    }
    int64_t at = 0;
    while (at < numbers->count && numbers->items[at] != slot->number) at++;
    if (at == numbers->count && slot->number) stop_task(slot, 2);
    slot->at = at;
    of->slots[kept++] = slot;
  }
  of->count = kept;
  pthread_mutex_unlock(&turns);
  drop(before);
}
//// crew_begin
/* Starts a job at this place in the order, and gives its number. */
static int64_t crew_begin(T_Crew crew, int64_t at, closure *job) {
  share_Function(job);
  keep(job);
  pthread_mutex_lock(&turns);
  int64_t number = ++crew->numbers;
  crew_start(crew, at, job, number);
  pthread_mutex_unlock(&turns);
  return number;
}
//// crew_start
/* Has a task do something as a part of the job with this number. The lock is held. */
static void crew_start(T_Crew crew, int64_t at, closure *job, int64_t number) {
  block *of = &crew->jobs;
  task *it = room_for(0, sizeof *it, 1, 0);
  *it = (task){.of = of, .at = at, .busy = true, .job = job, .number = number, .wake = PTHREAD_COND_INITIALIZER};
  of->slots = room_for(of->slots, sizeof(task *), of->count + 1, 0);
  of->slots[of->count++] = it;
  of->left++;
  awake++;
  begin_task(it);
}
//// crew_send
/* Puts something in the row of what has been sent. The lock is held. */
static void crew_send(T_Crew crew, sent what) {
  sent *it = room_for(0, sizeof *it, 1, 0);
  *it = what;
  if (crew->last) crew->last->next = it;
  else crew->first = it;
  crew->last = it;
  wake_crew(&crew->jobs);
}
//// crew_answer
/* Sends the action that a job ends with. */
static void crew_answer(T_Crew crew, int64_t number, T_Action asked) {
  share_Action(asked);
  pthread_mutex_lock(&turns);
  crew_send(crew, (sent){.number = number, .asked = asked, .asks = true});
  pthread_mutex_unlock(&turns);
}
//// crew_tell
/* Sends an action, and goes on when it has been done.
   @spec VIEW-067 */
static void crew_tell(T_Crew crew, int64_t number, T_Action asked) {
  share_Action(asked);
  pthread_mutex_lock(&turns);
  me->told = true;
  crew_send(crew, (sent){.number = number, .asked = asked, .asks = true, .told = true, .by = me});
  while (me->told) wait_on(crew, &nowhere);
  pthread_mutex_unlock(&turns);
}
//// crew_next
/* Waits for what is sent next. Gives false when nothing more will be: in a test
   when no job can go on within a minute, and else when the input has ended.
   @spec VIEW-062, VIEW-074 */
static bool crew_next(T_Crew crew) {
  block *of = &crew->jobs;
  bool person = crew->listens && !crew->page && isatty(0);
  if (!testing) fflush(stdout);
  if (person && crew->now.asks) fputs("> ", stdout), fflush(stdout);
  pthread_mutex_lock(&turns);
  if (crew->now.told) {
    for (int64_t i = 0; i < of->count; i++) {
      task *slot = of->slots[i];
      if (slot != crew->now.by || !slot->told) continue;
      slot->told = false;
      if (slot->waits == crew) wake_task(slot);
    }
  }
  if (crew->now.line) crew->unheard = false, pthread_cond_signal(&crew->heard);
  forget_sent(crew->now);
  memset(&crew->now, 0, sizeof crew->now);
  if (!crew->resting) crew->resting = true, crew->until = mock_now + 60000000000ll;
  bool rested = false;
  while (crew->live && !crew->first && !of->why_at && !crew->live->closed && !crew->live->more) wait_live(crew->live, of);
  while (!crew->live && !crew->first && !of->why_at && !rested && (testing ? of->left > 0 : crew->listens)) {
    me->waits = of;
    awake--;
    if (testing) idle = me, idle_until = crew->until;
    settle_tasks();
    sleep_on();
    if (testing) rested = !idle, idle = 0;
    if (me->stop) {
      pthread_mutex_unlock(&turns);
      stop_here();
    }
  }
  /* A job ends the whole program. */
  if (of->why_at) {
    pthread_mutex_unlock(&turns);
    carried(of->why_at, of->why);
  }
  bool found = crew->first;
  crew->resting = found;
  if (found) crew->now = take_sent(crew);
  pthread_mutex_unlock(&turns);
  if (person && crew->now.asks) putchar('\r');
  return found;
}
//// crew_from
static int64_t crew_from(T_Crew crew) { return crew->now.number; }
//// crew_asked
static T_Option_Action crew_asked(T_Crew crew) {
  if (!crew->now.asks) return (T_Option_Action){0};
  keep_Action(crew->now.asked);
  return (T_Option_Action){true, crew->now.asked};
}
//// crew_line
/* The line a person typed. In a test, the next line when no job can go on. */
static T_Option_Text crew_line(T_Crew crew, T_Terminal terminal) {
  text *line = crew->now.line;
  if (line) keep(line);
  else if (terminal->mocked) line = next_line(terminal);
  return line ? (T_Option_Text){true, line} : (T_Option_Text){0};
}
//// crew_listen
/* Starts reading what a person types. A mock terminal is read by `crew_line`. */
static void crew_listen(T_Crew crew, T_Terminal terminal) {
#ifndef __wasm__
  if (terminal->mocked) {
    if (terminal->live.on) crew->live = &terminal->live;
    return;
  }
  pthread_t made;
  share_Crew(crew);
  keep(crew);
  crew->listens = true;
  pthread_cond_init(&crew->heard, 0);
  if (pthread_create(&made, 0, listen_on, crew)) raised(&nowhere, "this program could not start another task, because the system allows no more");
  pthread_detach(made);
#endif
}
//// crew_watch
/* Lets a test that runs the whole program say what is done on this screen. */
static void crew_watch(T_Crew crew, T_Screen screen) {
  if (screen->live.on) crew->live = &screen->live;
}
//// listen_on
/* Reads each line once what the line before asked has been done. */
static void *listen_on(void *given) {
  T_Crew crew = given;
  bool more = hears_lines = true;
  while (more) {
    text *line = next_line(&real_terminal);
    pthread_mutex_lock(&turns);
    if (line) crew->unheard = true, crew_send(crew, (sent){.line = line});
    else crew->listens = more = false, wake_crew(&crew->jobs);
    while (crew->unheard) pthread_cond_wait(&crew->heard, &turns);
    pthread_mutex_unlock(&turns);
  }
  drop(crew);
  return 0;
}
