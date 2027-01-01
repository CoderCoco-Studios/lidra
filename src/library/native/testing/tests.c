//// seen_row
/* The marks of one function: its name, where they are, and how many. */
typedef struct { const char *name; unsigned char *at; int count; } seen_row;
//// each_test
/* Runs the tests that the tool asks for: from a first one on, in steps.
   @spec TOOL-012, TOOL-018 */
static void each_test(int64_t count, void (*one)(int64_t)) {
  testing = true;
  exit_of_test = other_exit;
  int64_t step = atoll(given_words[2]);
  for (int64_t number = atoll(given_words[1]); number < count; number += step) {
    depth = 0, test_number = number;
    one(number);
    end_test();
  }
}
//// print_drawn
/* Prints the lines of a screen that was drawn for the tool. */
static void print_drawn(T_List_Text lines) {
  for (int64_t i = 0; i < lines->count; i++) printf("%.*s\n", (int)lines->items[i]->size, lines->items[i]->at);
}
//// forget_seen
static void forget_seen(void) {
  for (int i = 0; seen_all[i].name; i++) memset(seen_all[i].at, 0, seen_all[i].count);
}
//// tell_seen
/* Tells which places of the program a test came to: the name of each function, and a
   letter for each four of its places.
   @spec COVER-010 */
static void tell_seen(int64_t number) {
#ifdef TESTS
  text *all = text_room(256);
  for (int i = 0; seen_all[i].name; i++) {
    if (!memchr(seen_all[i].at, 1, seen_all[i].count)) continue;
    all = text_say(text_say(text_say(all, " "), seen_all[i].name), ":");
    for (int at = 0; at < seen_all[i].count; at += 4) {
      int four = 0;
      for (int place = 0; place < 4; place++) four |= (at + place < seen_all[i].count && seen_all[i].at[at + place]) << place;
      all = text_say(all, (char[]){"0123456789abcdef"[four], 0});
    }
  }
  tell_of(number, "seen", all, 0, 0);
#endif
}
//// tell_of
/* The part of a test being worked out, for when it fails. */
static const char *doing = "";

/* Tells the tool, on standard output, how a test ended: its number, what
   happened, and three texts. */
static void tell_of(int64_t number, const char *what, text *a, text *b, text *c) {
  if (trying) {
    /* Only a try, so nothing is told but how it ends. */
    if (strcmp(what, "saved") && strcmp(what, "recorded")) next_try();
    drop(a), drop(b), drop(c);
    return;
  }
  if (!strcmp(what, "passed")) tell_seen(number);
  text *said[] = {a, b, c};
  printf("%lld %s", (long long)number, what);
  for (int i = 0; i < 3; i++) printf(" %lld", said[i] ? (long long)said[i]->size : 0ll);
  putchar('\n');
  for (int i = 0; i < 3; i++) {
    if (said[i]) fwrite(said[i]->at, 1, said[i]->size, stdout), drop(said[i]);
  }
  fflush(stdout);
}
//// test_number
/* The test that runs now. */
static int64_t test_number;
//// start_limit
/* Gives the test, or the values it tries next, the time that a test may take.
   @spec TESTLIB-044 */
static char stuck_said[64];
static void stuck(int unused) {
  if (write(1, stuck_said, strlen(stuck_said))) _exit(77);
  _exit(77);
}
#ifdef _WIN32
static void CALLBACK stuck_late(void *unused, BOOLEAN fired) { stuck(0); }
/* Has `stuck` run after that many seconds, or not at all with none. */
static void alarm_after(unsigned seconds) {
  static HANDLE set;
  if (set) DeleteTimerQueueTimer(0, set, INVALID_HANDLE_VALUE), set = 0;
  if (seconds) CreateTimerQueueTimer(&set, 0, stuck_late, 0, seconds > 4000000 ? INFINITE - 1 : seconds * 1000, 0, WT_EXECUTEONLYONCE);
}
#elif !defined __wasm__
static void alarm_after(unsigned seconds) {
  signal(SIGALRM, stuck);
  alarm(seconds);
}
#endif
static void start_limit(void) {
#ifndef __wasm__
  static unsigned limit;
  if (!limit) {
    const char *said = getenv("LIDRA_LIMIT");
    limit = said && atoi(said) > 0 ? atoi(said) : 10;
  }
  alarm_after(0);
  snprintf(stuck_said, sizeof stuck_said, "%lld stuck 0 0 0\n", (long long)test_number);
  alarm_after(limit);
#endif
}
//// step
/* Tells that a step of a test starts, unless this is only a try.
   @spec TEST-014 */
static void step(const char *words) {
  if (!trying) tell_of(test_number, "step", text_say(text_room(0), words), 0, 0);
}
//// test_over
/* Ends a test in the middle, and the program with it. The tool starts it again
   for the tests after this one. */
static _Noreturn void test_over(void) {
  close_down(0);
  fflush(stdout);
  exit(77);
}
//// other_exit
/* Tells of an exit that the test did not want. */
static _Noreturn void other_exit(int code, char *words) {
  char said[8];
  snprintf(said, sizeof said, "%d", code);
  tell_stories();
  tell_of(test_number, "exited", text_say(text_room(0), said), words ? text_say(text_room(0), words) : 0, 0);
  test_over();
}
//// should_exit
/* Runs what should end the program with this code. It tells by itself if it does not.
   @spec ACCESS-016 */
static void should_exit(int64_t number, int64_t code, void (*work)(int64_t)) {
  if (!setjmp(after_exit)) {
    wanted_exit = code;
    work(number);
    wanted_exit = -1;
    return;
  }
  wanted_exit = -1;
  acting = catching = false;
  depth = 0;
  is_ending = false;
  ending = 0;
  close_down(0);
  if (failed) drop(failed), failed = 0;
  passed(number);
}
//// check_failed
/* @spec TEST-010, TEST-012 */
static _Noreturn void check_failed(text *got, text *wanted, const site *at) {
  next_try();
  tell_stories();
  tell_of(test_number, "differed", got, wanted, text_say(text_say(text_say(text_room(0), at->where), "\n"), at->code));
  test_over();
}
//// test_failed
/* An error that a function only tests call did not handle. */
static _Noreturn void test_failed(void) {
  next_try();
  gave_back(test_number);
  test_over();
}
//// now_in_ns
static double now_in_ns(void) {
  struct timespec now;
#ifdef CLOCK_MONOTONIC
  clock_gettime(CLOCK_MONOTONIC, &now);
#else
  timespec_get(&now, TIME_UTC);
#endif
  return now.tv_sec * 1e9 + now.tv_nsec;
}
//// by_size
static int by_size(const void *a, const void *b) {
  double left = *(const double *)a, right = *(const double *)b;
  return (left > right) - (left < right);
}
//// speed_of
/* Times some work until its middle time settles, or for ten seconds, and tells that
   time and half the distance between its quarters, in nanoseconds.
   @spec TESTLIB-020 */
static void speed_of(void (*once)(void)) {
  enum { MOST = 1000 };
  static double took[MOST], sorted[MOST];
  double from = now_in_ns(), middle = 0, before = -1;
  int64_t turns = 1;
  /* One look at the clock takes a while itself, so short work is done many times. */
  for (;;) {
    double start = now_in_ns();
    for (int64_t turn = 0; turn < turns; turn++) {
      once();
      if (failed) return;
    }
    if (now_in_ns() - start > 2e6 || turns > INT64_MAX / 4) break;
    turns *= 2;
  }
  int count = 0;
  while (count < MOST) {
    double start = now_in_ns();
    for (int64_t turn = 0; turn < turns; turn++) {
      once();
      if (failed) return;
    }
    took[count++] = (now_in_ns() - start) / turns;
    bool late = now_in_ns() - from > 10e9;
    if (count % 50 && !late && count < MOST) continue;
    memcpy(sorted, took, count * sizeof *took);
    qsort(sorted, count, sizeof *sorted, by_size);
    middle = sorted[count / 2];
    if (late || (before >= 0 && middle - before < middle / 200 && before - middle < middle / 200)) break;
    before = middle;
  }
  char said[64];
  snprintf(said, sizeof said, "%.6g %.6g", middle, (sorted[count * 3 / 4] - sorted[count / 4]) / 2);
  tell_of(test_number, "speed", text_say(text_room(0), said), 0, 0);
}
//// passed
static void passed(int64_t number) {
  if (before_pass) before_pass();
  if (pass_quietly) {
    *pass_quietly = true;
    return;
  }
  tell_of(number, "passed", 0, 0, 0);
}
//// gave_back
/* Tells about an error that nobody expected. */
static void gave_back(int64_t number) {
  error *what = failed;
  failed = 0;
  tell_stories();
  tell_of(number, "failed", text_say(text_room(0), doing), text_say(text_room(0), what->kind->name), what->kind->words(what));
  drop(what);
}
//// converse
/* Types lines at an app, and compares what it answers.
   @spec APP-042, APP-043, STR-069 */
static void converse(int64_t number, T_List_Text lines, T_List_Text answers) {
  int64_t count = lines->count;
  keep(lines);
  T_Terminal terminal = mock_terminal(lines);
  terminal->starts = room_for(0, sizeof(int64_t), count + 1, 0);
  keep(terminal);
  main_of_test(terminal);
  if (failed) {
    gave_back(number);
    return;
  }
  for (int64_t i = terminal->next; i <= count; i++) terminal->starts[i] = terminal->printed->count;
  for (int64_t i = 0; i < count; i++) {
    text *answer = text_room(0);
    for (int64_t at = terminal->starts[i]; at < terminal->starts[i + 1]; at++) {
      if (at > terminal->starts[i]) answer = text_say(answer, "\n");
      answer = text_add(answer, terminal->printed->items[at]);
    }
    if (!text_same(answer, answers->items[i])) {
      keep(lines->items[i]);
      keep(answers->items[i]);
      tell_of(number, "answered", lines->items[i], answer, answers->items[i]);
      return;
    }
    drop(answer);
  }
  free(terminal->starts);
  drop(terminal);
  passed(number);
}
//// act_out
/* Does steps on a mock screen, and looks for lines on it.
   @spec VIEW-071 */
static void act_out(int64_t number, T_List_Step steps, T_List_Text lines) {
  keep(steps);
  T_Screen screen = mock_screen(steps, 800, 0, first_layer);
  keep(screen);
  free(caught);
  caught = 0;
  main_of_steps(screen);
  if (failed) {
    gave_back(number);
    return;
  }
  for (int64_t i = 0; i < lines->count; i++) {
    bool there = false;
    for (int64_t at = 0; at < screen->shown->count; at++) there |= text_same(lines->items[i], screen->shown->items[at]);
    if (there) continue;
    text *all = text_room(0);
    for (int64_t at = 0; at < screen->shown->count; at++) {
      if (at) all = text_say(all, ", ");
      all = show_Text(all, screen->shown->items[at]);
    }
    keep(lines->items[i]);
    tell_of(number, "missing", lines->items[i], all, caught ? text_say(text_room(0), caught) : 0);
    return;
  }
  drop(screen);
  passed(number);
}
