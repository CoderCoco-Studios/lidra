//// orders
/* The orders in which a test lets its tasks go on. Wherever several can, one is
   chosen, and 0 is the one that goes in the usual order. An order is the row of
   those choices.
   @spec RACE-001, RACE-003 */
static struct {
  /* The choices to make first, and how many. After those one in `rate` is another
     task than the usual one, picked by chance, or none if `rate` is 0. */
  int *plan;
  int64_t planned, rate;
  uint64_t seed;
  /* What this run chose, from how many. */
  int *made, *ways;
  int64_t at, room;
  /* Whether some run had a choice at all, and whether each order was tried. */
  bool met, all;
  /* Whether the values that a test makes up have been tried in other orders. */
  bool valued;
  bool ended_well, showing;
  int64_t number, steps, now_before;
  text *story;
  /* The test, and how one more run of it is made. Gives whether it passes. */
  void (*test)(int64_t);
  bool (*probe)(void);
  bool (*run)(void);
} orders;
//// order_chance
static uint64_t order_chance(uint64_t below) {
  uint64_t made = (orders.seed += 0x9e3779b97f4a7c15);
  made = (made ^ made >> 30) * 0xbf58476d1ce4e5b9;
  made = (made ^ made >> 27) * 0x94d049bb133111eb;
  return (made ^ made >> 31) % below;
}
//// pick_task
static int pick_task(int count) {
  int pick = 0;
  if (orders.at < orders.planned) pick = orders.plan[orders.at] < count ? orders.plan[orders.at] : 0;
  else if (orders.rate && !order_chance(orders.rate)) pick = 1 + order_chance(count - 1);
  if (orders.at == orders.room) {
    orders.room = roomy(orders.room);
    orders.made = room_for(orders.made, sizeof(int), orders.room, 0);
    orders.ways = room_for(orders.ways, sizeof(int), orders.room, 0);
  }
  orders.made[orders.at] = pick;
  orders.ways[orders.at++] = count;
  orders.met = true;
  return pick;
}
//// chance
/* @spec RACE-002 */
static void chance(const site *at, const char *what) {
  if (!choose_order) return;
  int others = 0;
  if (!held) {
    pthread_mutex_lock(&turns);
    ready_count = 0;
    find_ready(ROOT);
    others = ready_count - 1;
    if (others > 0 && turn == me) {
      int mine = 0;
      while (mine < ready_count && ready[mine] != me) mine++;
      memmove(ready + 1, ready, mine * sizeof *ready);
      ready[0] = me;
      int pick = choose(ready_count);
      if (pick) {
        turn = ready[pick];
        pthread_cond_signal(&turn->wake);
        sleep_on();
      }
    }
    pthread_mutex_unlock(&turns);
    STOPS;
  }
  if (orders.showing && (me->of || others > 0)) note_step(at, what);
}
//// note_step
/* Keeps what a task is about to do, for the message about the order that failed. */
static void note_step(const site *at, const char *what) {
  block *of = me->of;
  if (!orders.story) orders.story = text_room(64);
  text *it = orders.story;
  if (!of) it = text_say(it, "the test");
  else if (of == &test_programs) it = text_say(it, "the program");
  else if (me->job) it = text_say(text_add_int(text_say(it, "job "), me->number), "");
  else if (of->work == run_line) it = text_say(it, ((task_line *)of->from)[me->at].says);
  else it = text_add_int(text_say(it, "item "), me->at + 1);
  orders.story = text_say(text_say(text_say(text_say(text_say(it, "\x1f"), at->where), "\x1f"), what), "\x1e");
}
//// story_of_order
/* @spec RACE-005 */
static void story_of_order(void) {
  if (!orders.showing) return;
  orders.showing = false;
  tell_of(test_number, "order", text_add_int(text_room(20), orders.number), orders.story, 0);
  orders.story = 0;
}
//// order_begins
static void order_begins(void) {
  orders.at = 0;
  mock_now = orders.now_before;
}
//// run_test_again
/* Runs the whole test as a try. */
static bool run_test_again(void) {
  order_begins();
  depth = 0;
  start_limit();
  orders.ended_well = false;
  trying = true;
  if (!setjmp(after_try)) orders.test(test_number);
  /* What the test left open may have tasks of its own, which end with it. */
  if (opened) close_down(0);
  trying = acting = is_ending = false;
  ending = 0;
  if (failed) drop(failed);
  failed = 0;
  end_test();
  return orders.ended_well;
}
//// run_values_again
static bool run_values_again(void) { return any_try(orders.probe) != 2; }
//// plan_order
/* From here on, runs make these choices, and the usual ones after them. */
static void plan_order(const int *from, int64_t count) {
  int *plan = room_for(0, sizeof(int), count + 1, 0);
  if (count) memcpy(plan, from, count * sizeof *plan);
  free(orders.plan);
  orders.plan = plan, orders.planned = count, orders.rate = 0;
}
//// simpler_order
/* Looks for an order that still fails with fewer changes of task, and plans it.
   @spec RACE-005 */
static void simpler_order(void) {
  plan_order(orders.made, orders.at);
  int left = 300;
  for (int64_t size = orders.planned; size; size = size > 1 ? (size + 1) / 2 : 0) {
    for (int64_t from = 0; from < orders.planned && left > 0; from += size) {
      int64_t count = orders.planned, end = from + size < count ? from + size : count;
      bool any = false;
      for (int64_t i = from; i < end; i++) any |= orders.plan[i] != 0;
      if (!any) continue;
      int *old = room_for(0, sizeof(int), count, 0);
      memcpy(old, orders.plan, count * sizeof *old);
      memset(orders.plan + from, 0, (end - from) * sizeof *orders.plan);
      left--;
      if (orders.run()) memcpy(orders.plan, old, count * sizeof *old);
      free(old);
    }
  }
}
//// other_order
/* An order that is still to be tried: another one with one more change of task. */
typedef struct other_order { struct other_order *before; int64_t at; int way, level; } other_order;
/* Those to be tried, by how many changes they have. */
enum { MOST_CHANGES = 16 };
static struct { other_order **at; int64_t count, room; } waiting_orders[MOST_CHANGES];
static int64_t orders_left;
//// more_orders
/* Notes every order that is the last one with one more change after its own. Gives
   whether there was room for all. */
static bool more_orders(other_order *last) {
  int level = last ? last->level + 1 : 0, noted = 0;
  bool whole_row = true;
  for (int64_t at = last ? last->at + 1 : 0; at < orders.at; at++) {
    for (int way = 1; way < orders.ways[at]; way++) {
      if (level == MOST_CHANGES || noted++ > 5000) return false;
      if (waiting_orders[level].count == waiting_orders[level].room) {
        waiting_orders[level].room = roomy(waiting_orders[level].room);
        waiting_orders[level].at = room_for(waiting_orders[level].at, sizeof(other_order *), waiting_orders[level].room, 0);
      }
      other_order *made = room_for(0, 1, sizeof *made, 0);
      *made = (other_order){last, at, way, level};
      waiting_orders[level].at[waiting_orders[level].count++] = made;
      orders_left++;
    }
  }
  return whole_row;
}
//// next_order
/* Takes one of the orders with the fewest changes, and plans it. */
static other_order *next_order(void) {
  int level = 0;
  while (!waiting_orders[level].count) level++;
  uint64_t pick = order_chance(waiting_orders[level].count);
  other_order *next = waiting_orders[level].at[pick];
  waiting_orders[level].at[pick] = waiting_orders[level].at[--waiting_orders[level].count];
  orders_left--;
  int *plan = room_for(0, sizeof(int), next->at + 1, 1);
  memset(plan, 0, (next->at + 1) * sizeof *plan);
  for (other_order *it = next; it; it = it->before) plan[it->at] = it->way;
  plan_order(plan, next->at + 1);
  free(plan);
  return next;
}
//// by_chance
/* Plans an order that this number alone decides. */
static void by_chance(int64_t number) {
  static const int rates[] = {2, 4, 8, 32};
  plan_order(0, 0);
  orders.rate = rates[number % 4];
  orders.seed = number * 0x2545f4914f6cdd1dull;
}
//// told_number
static int64_t told_number(const char *name, int64_t otherwise) {
  const char *said = getenv(name);
  return said ? atoll(said) : otherwise;
}
//// find_order
/* Tries up to 100 orders, or as many as the tool says. Half have the fewest changes
   of task, unless there are few orders at all, and half come by chance. Gives whether
   one failed, which is then planned.
   @spec RACE-001, RACE-003, RACE-004, RACE-006, RACE-010 */
static bool find_order(void) {
  enum { USUAL = 100 };
  int64_t most = told_number("LIDRA_ORDERS", USUAL), from = told_number("LIDRA_ORDERS_FROM", 0), only = told_number("LIDRA_ORDER", 0);
  time_t late = time(0) + 10;
  for (int level = 0; level < MOST_CHANGES; level++) waiting_orders[level].count = 0;
  orders_left = 0;
  bool noted = more_orders(0);
  uint64_t seed = 1;
  for (int64_t tried = 1; only > USUAL || tried < most; tried++) {
    if (noted && !orders_left) {
      orders.all = !only;
      break;
    }
    orders.number = only > USUAL ? only : tried < USUAL ? tried + 1 : from + tried + 1;
    other_order *next = 0;
    if (orders.number <= USUAL && orders_left && (tried < USUAL / 2 || (noted && tried + orders_left <= USUAL))) {
      orders.seed = seed;
      next = next_order();
      seed = orders.seed;
    } else by_chance(orders.number);
    bool passes = orders.run();
    if (!passes && (!only || only == orders.number)) {
      simpler_order();
      return true;
    }
    if (only && orders.number >= only) break;
    if (next) noted &= more_orders(next);
    if (time(0) > late && !only && most <= USUAL) break;
  }
  return false;
}
//// orders_of_values
/* Tries the values that a test makes up again, each in an order of its own. The
   number of an order also says which values it is for.
   @spec RACE-001 */
static int orders_of_values(bool (*probe)(void)) {
  enum { VALUES = 100 };
  if (!orders.met) return 1;
  int64_t most = told_number("LIDRA_ORDERS", VALUES), from = told_number("LIDRA_ORDERS_FROM", 0) / VALUES * VALUES, only = told_number("LIDRA_ORDER", 0);
  orders.valued = true;
  orders.probe = probe, orders.run = run_values_again;
  for (int64_t tried = 0; tried < (only ? 1 : most); tried++) {
    orders.number = only ? only : from + VALUES + tried;
    by_chance(orders.number);
    int64_t turn = orders.number % VALUES;
    any_turn(turn, turn);
    if (any_try(probe) != 2) continue;
    plan_order(orders.made, orders.at);
    any_simpler(probe);
    /* The last try may have been one that passed. */
    orders.run();
    simpler_order();
    show_order();
    chosen.next = chosen.deep = 0;
    return 2;
  }
  return 1;
}
//// show_order
/* From here on, the test runs in the order that failed, and tells what it does. */
static void show_order(void) {
  order_begins();
  orders.showing = true;
  tell_story[3] = story_of_order;
}
//// calls_run
/* Calls to libraries that are watched. Each waits until no task can do anything else.
   Then all of them run at one moment, while no task has its turn.
   @spec RACE-024 */
static const char calls_wait;
static int calls_run;
//// calls_go
/* Lets the calls that wait begin. Gives whether any is still running. */
static bool calls_go(void) {
  looked_for = &calls_wait;
  for (task *it; (it = find_task(ROOT, waits_on_it)); calls_run++) {
    it->waits = &calls_run;
    pthread_cond_signal(&it->wake);
  }
  return calls_run;
}
//// call_apart
static bool call_apart(void) {
  if (held) return false;
  pthread_mutex_lock(&turns);
  me->waits = &calls_wait, me->where = &nowhere;
  awake--;
  settle_tasks();
  while (me->waits == &calls_wait) pthread_cond_wait(&me->wake, &turns);
  bool goes = me->waits;
  /* If not, it was asked to stop. */
  if (!goes) sleep_on();
  pthread_mutex_unlock(&turns);
  return goes;
}
//// call_over
static void call_over(void) {
  pthread_mutex_lock(&turns);
  calls_run--;
  wake_task(me);
  if (!turn) settle_tasks();
  sleep_on();
  pthread_mutex_unlock(&turns);
}
//// in_orders
/* Runs a test in the usual order, and then in others if its tasks have any.
   @spec RACE-001 */
static void in_orders(int64_t number, void (*test)(int64_t)) {
  orders.now_before = mock_now;
  orders.test = test;
  orders.at = orders.planned = orders.rate = 0;
  orders.met = orders.all = orders.valued = orders.ended_well = false;
  (void)chance;
  choose_order = pick_task, before_try = order_begins, other_orders = orders_of_values;
  pass_quietly = &orders.ended_well;
  if (getenv("LIDRA_WATCHED")) calls_out = calls_go, call_begins = call_apart, call_ends = call_over;
  test(number);
  bool passes = orders.ended_well;
  end_test();
  if (passes && orders.met && !orders.valued) {
    orders.run = run_test_again;
    if (find_order()) {
      show_order();
      depth = 0;
      test(number);
      if (orders.ended_well) raised(&nowhere, "This test failed in one order of its tasks, and then passed in the same one. Something it uses is not the same each time.");
      passes = false;
    }
  }
  choose_order = 0, before_try = 0, other_orders = 0, pass_quietly = 0;
  if (!passes) return;
  if (orders.met) tell_of(number, "orders", text_say(text_room(0), orders.all ? "every" : "some"), 0, 0);
  tell_of(number, "passed", 0, 0, 0);
}
