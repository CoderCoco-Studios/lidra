//// shape_of_Program
/* The whole program, run by a test beside it: what the test gave it to show, print
   and serve on, how it ended, and the program started before it.
   @spec TEST-020 */
struct Program {
  head head;
  T_Terminal terminal;
  T_Screen screen;
  T_Network network;
  void (*run)(void *);
  void *given;
  task task;
  bool over;
  int64_t code;
  text *words;
  struct Program *below;
};
//// end_Program
static void end_Program(head *it) {
  T_Program program = (T_Program)it;
  drop(program->terminal);
  drop(program->screen);
  drop(program->network);
  drop(program->words);
  pthread_cond_destroy(&program->task.wake);
  free(program);
}
//// all_programs
/* The programs that a test has started, the last first. */
static T_Program all_programs;
//// do_program
/* Runs `main` to its end, or until it is stopped or meets a bug. */
static void do_program(task *it) {
  T_Program program = (T_Program)((char *)it - __builtin_offsetof(struct Program, task));
  me = it;
  pthread_mutex_lock(&turns);
  sleep_on();
  pthread_mutex_unlock(&turns);
  if (!setjmp(it->out)) {
    STOPS;
    program->run(program->given);
    if (failed) {
      error *why = failed;
      failed = 0;
      program->code = 1;
      program->words = why->kind->words(why);
      drop(why);
    }
  } else {
    depth = 0;
    is_ending = false;
    ending = 0;
    close_down(0);
    if (failed) drop(failed), failed = 0;
    /* @spec ACCESS-007 */
    if (is_exit(it->why_at)) {
      program->code = it->why_at - exits;
      program->words = it->why ? text_say(text_room(0), it->why) : 0;
      free(it->why);
      it->why = 0, it->why_at = 0;
    }
  }
  pthread_mutex_lock(&turns);
  it->busy = false;
  program->over = true;
  awake--;
  if (!--it->of->left && it->of->by->waits == it->of) wake_task(it->of->by);
  settle_tasks();
  pthread_mutex_unlock(&turns);
}
//// program_met
/* Ends the test if a program it runs met a bug. */
static void program_met(void) {
  for (T_Program it = all_programs; it; it = it->below) {
    if (!it->task.why_at) continue;
    const site *at = it->task.why_at;
    char *why = it->task.why;
    it->task.why_at = 0, it->task.why = 0;
    carried(at, why);
  }
}
//// go_on
/* Lets the programs run until none can go on before this time on the mock clock.
   @spec TEST-021 */
static void go_on(int64_t until) {
  pthread_mutex_lock(&turns);
  if (idle) {
    pthread_mutex_unlock(&turns);
    raised(caller, "%s%s runs while another task waits for the program, and a test uses it from one task at a time", caller->where, caller->code);
  }
  idle = me, idle_until = until;
  me->waits = &idle_until, me->where = caller;
  awake--;
  settle_tasks();
  sleep_on();
  if (idle == me) idle = 0;
  pthread_mutex_unlock(&turns);
  if (me->stop) stop_here();
  program_met();
}
//// a_minute
static int64_t a_minute(void) { return mock_now + 60000000000ll; }
//// is_running
static void is_running(T_Program it, const char *what) {
  if (it->over) raised(caller, "%s%s %s, but the program has ended", caller->where, caller->code, what);
}
//// await_typed
/* Waits until a test types a line, or closes the program. */
static void await_typed(T_Terminal terminal) {
  pthread_mutex_lock(&turns);
  while (!terminal->live.more && !terminal->live.closed) wait_live(&terminal->live, &terminal->live);
  pthread_mutex_unlock(&turns);
}
//// program_start
/* @spec TEST-020, TEST-021 */
static T_Program program_start(void (*run)(void *), void *given, T_Terminal terminal, T_Screen screen, T_Network network) {
  T_Program made = make(sizeof *made, end_Program);
  memset((char *)made + sizeof(head), 0, sizeof *made - sizeof(head));
  made->run = run, made->given = given;
  made->terminal = terminal, made->screen = screen, made->network = network;
  T_List_Text lines = 0;
  T_List_Step steps = 0;
  if (terminal) {
    keep(terminal);
    lines = terminal->typed;
    terminal->typed = list_room_Text(0);
    int64_t from = terminal->next < lines->count ? terminal->next : lines->count;
    terminal->next = 0;
    terminal->live = (live){.on = true};
    for (int64_t i = 0; i < from; i++) drop(lines->items[i]);
    memmove(lines->items, lines->items + from, (lines->count - from) * sizeof *lines->items);
    lines->count -= from;
  }
  if (screen) {
    keep(screen);
    steps = screen->steps;
    screen->steps = list_room_Step(0);
    screen->next = 0;
    screen->live = (live){.on = true};
  }
  if (network) keep(network), network->live = true;
  task *it = &made->task;
  *it = (task){.of = &test_programs, .at = test_programs.count++, .busy = true, .stop = 0, .wake = PTHREAD_COND_INITIALIZER};
  test_programs.run = do_program, test_programs.by = me;
  test_programs.slots = room_for(test_programs.slots, sizeof(task *), test_programs.count, 0);
  test_programs.slots[test_programs.count - 1] = it;
  made->below = all_programs;
  all_programs = made;
  keep(made);
  before_pass = program_met, after_test[0] = end_programs, tell_story[0] = story_of_programs, await_line = await_typed;
  pthread_mutex_lock(&turns);
  test_programs.left++;
  awake++;
  begin_task(it);
  pthread_mutex_unlock(&turns);
  go_on(a_minute());
  /* What it was given to do or read comes one after another. */
  for (int64_t i = 0; steps && i < steps->count; i++) keep_Step(steps->items[i]), program_press(made, steps->items[i]);
  drop(steps);
  for (int64_t i = 0; lines && i < lines->count; i++) keep(lines->items[i]), program_say(made, lines->items[i]);
  drop(lines);
  return made;
}
//// end_programs
/* Stops every program that a test started, once the test is over. */
static void end_programs(void) {
  pthread_mutex_lock(&turns);
  test_programs.by = me;
  for (T_Program it = all_programs; it; it = it->below)
    if (it->task.busy) stop_task(&it->task, 2);
  while (test_programs.left) {
    me->waits = &test_programs, me->where = &nowhere;
    awake--;
    settle_tasks();
    sleep_on();
  }
  pthread_mutex_unlock(&turns);
  test_programs.count = 0;
  while (all_programs) {
    T_Program it = all_programs;
    all_programs = it->below;
    free(it->task.why);
    drop(it);
  }
}
//// program_press
/* Does one step on the screen.
   @spec TEST-021, TEST-022 */
static void program_press(T_Program it, T_Step what) {
  is_running(it, "is a step");
  if (!it->screen) raised(caller, "%s%s is a step on a screen, but main asks for no Screen", caller->where, caller->code);
  it->screen->steps = list_add_Step(it->screen->steps, what);
  asked_at = caller;
  wake_live(&it->screen->live, true);
  go_on(a_minute());
  asked_at = 0;
  if (it->screen->live.more) {
    if (it->over) is_running(it, "is a step");
    raised(caller, "%s%s is a step, but within a minute the program did not come to where its screen waits for one", caller->where, caller->code);
  }
}
//// program_say
/* Types one line in the terminal.
   @spec TEST-023 */
static void program_say(T_Program it, text *line) {
  is_running(it, "types a line");
  if (!it->terminal) raised(caller, "%s%s types a line, but main asks for no Terminal", caller->where, caller->code);
  it->terminal->typed = list_add_Text(it->terminal->typed, line);
  wake_live(&it->terminal->live, true);
  go_on(a_minute());
}
//// program_wait
/* Lets time pass on the mock clock.
   @spec TEST-023 */
static void program_wait(T_Program it, decimal seconds) {
  double more = decimal_to_float(seconds) * 1e9;
  int64_t end;
  if (more <= 0) return;
  if (more >= 9e18 || __builtin_add_overflow(mock_now, (int64_t)more, &end)) raised(caller, "%s%s waits for longer than a clock can count", caller->where, caller->code);
  go_on(end);
  if (mock_now < end) mock_now = end;
}
//// add_lines
/* Adds each line of these texts. */
static T_List_Text add_lines(T_List_Text to, T_List_Text from) {
  for (int64_t i = 0; i < from->count; i++) {
    text *whole = from->items[i];
    for (int64_t at = 0; at <= whole->size;) {
      int64_t end = found(whole, at, "\n", 1);
      if (end < 0) end = whole->size;
      to = list_add_Text(to, text_of(whole->at + at, end - at));
      at = end + 1;
    }
  }
  return to;
}
//// program_read
/* Every line on the screen, and then every line printed. */
static T_List_Text program_read(T_Program it) {
  T_List_Text all = list_room_Text(0);
  if (it->screen) all = add_lines(all, it->screen->shown);
  if (it->terminal) all = add_lines(all, it->terminal->printed);
  return all;
}
//// joined_lines
static text *joined_lines(T_List_Text from, int64_t first, const char *between) {
  text *all = text_room(0);
  for (int64_t i = first; i < from->count; i++) {
    if (i > first) all = text_say(all, between);
    all = text_put(all, from->items[i]->at, from->items[i]->size);
  }
  return all;
}
//// program_complained
/* What it wrote to standard error, the error it ended with included. */
static text *program_complained(T_Program it) {
  text *all = it->terminal ? joined_lines(it->terminal->complained, 0, "\n") : text_room(0);
  if (it->words) {
    if (all->size) all = text_say(all, "\n");
    all = text_put(all, it->words->at, it->words->size);
  }
  return all;
}
//// program_ended
/* @spec TEST-026 */
static T_Option_Ran program_ended(T_Program it) {
  if (!it->over) return (T_Option_Ran){0};
  T_Ran made = make(sizeof *made, end_Ran);
  made->f0 = it->code;
  made->f1 = it->terminal ? joined_lines(it->terminal->printed, 0, "\n") : text_room(0);
  made->f2 = program_complained(it);
  return (T_Option_Ran){true, made};
}
//// program_close
/* Closes the screen and ends what is typed, and stops a program that goes on.
   @spec TEST-025 */
static void program_close(T_Program it) {
  if (it->terminal) it->terminal->live.closed = true, wake_live(&it->terminal->live, false);
  if (it->screen) it->screen->live.closed = true, wake_live(&it->screen->live, false);
  if (!it->over) go_on(a_minute());
  if (it->over) return;
  pthread_mutex_lock(&turns);
  stop_task(&it->task, 2);
  pthread_mutex_unlock(&turns);
  go_on(mock_now);
}
//// program_ask
/* Sends a request to a program that serves, and waits for its answer.
   @spec TEST-024 */
static T_Answer program_ask(T_Program it, T_Request request) {
  is_running(it, "sends a request");
  T_Network net = it->network;
  if (!net || !net->serves) raised(caller, "%s%s sends a request, but this program serves nobody", caller->where, caller->code);
  pthread_mutex_lock(&turns);
  net->question = &request->head;
  wake_all(&net->question);
  pthread_mutex_unlock(&turns);
  for (int i = 0; i < 60 && !net->reply && !it->over; i++) {
    int64_t until = a_minute();
    go_on(until);
    if (!net->reply && mock_now < until) mock_now = until;
  }
  T_Answer answer = (T_Answer)net->reply;
  net->reply = 0;
  if (!answer) raised(caller, "%s%s got no answer from the program within an hour", caller->where, caller->code);
  return answer;
}
//// serve_test
/* Answers the requests of a test, one at a time. */
static void serve_test(T_Network net, closure *answer, const site *at) {
  net->serves = true;
  for (;;) {
    pthread_mutex_lock(&turns);
    while (!net->question) wait_on(&net->question, at);
    T_Request asked = (T_Request)net->question;
    net->question = 0;
    pthread_mutex_unlock(&turns);
    T_Answer made = ((T_Answer (*)(closure *, T_Request))answer->code)(answer, asked);
    net->reply = &made->head;
  }
}
//// story_of_programs
/* Tells what each program showed last, when a test fails.
   @spec TEST-015 */
static void story_of_programs(void) {
  text *all = text_room(0);
  for (T_Program it = all_programs; it; it = it->below) {
    /* One that ended well before another was started has nothing to tell. */
    if (it != all_programs && it->over && !it->code) continue;
    if (it->screen) {
      text *shown = joined_lines(it->screen->shown, 0, " | ");
      all = text_add(text_say(all, "the screen showed: "), shown);
      all = text_say(all, "\n");
      drop(shown);
    }
    T_List_Text lines = it->terminal ? add_lines(list_room_Text(0), it->terminal->printed) : 0;
    if (lines && lines->count) {
      text *printed = joined_lines(lines, lines->count > 10 ? lines->count - 10 : 0, " | ");
      all = text_add(text_say(all, lines->count > 10 ? "it last printed: " : "it printed: "), printed);
      all = text_say(all, "\n");
      drop(printed);
    }
    drop(lines);
    text *complained = program_complained(it);
    if (it->over && (it->code || complained->size)) all = text_say(text_add(text_say(all, "it ended with: "), complained), "\n");
    drop(complained);
  }
  if (testing && caught) all = text_say(text_say(text_say(all, "a step met a bug: "), caught), "\n");
  tell_of(test_number, "story", all, 0, 0);
}
