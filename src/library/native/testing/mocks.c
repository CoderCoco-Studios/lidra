//// stand_log
/* What each mock service and library was asked, in order, for when a test fails.
   @spec TEST-015 */
typedef struct asked_line { text *name, *what, *how; } asked_line;
static struct { asked_line *at; int64_t count, room; } stand_log;
//// forget_mocks
static void forget_mocks(void) {
  for (int64_t i = 0; i < stand_log.count; i++) {
    drop(stand_log.at[i].name), drop(stand_log.at[i].what);
    if (stand_log.at[i].how) drop(stand_log.at[i].how);
  }
  stand_log.count = 0;
}
//// add_short
/* Adds a text on one line, and only the start of a long one. */
static text *add_short(text *to, text *what) {
  int64_t size = what->size;
  if (size > 160) for (size = 160; size && (what->at[size] & 0xc0) == 0x80;) size--;
  int64_t first = to->size;
  to = text_put(to, what->at, size);
  for (int64_t i = first; i < to->size; i++)
    if (to->at[i] == '\n' || to->at[i] == '\r') to->at[i] = ' ';
  while (to->size > first && to->at[to->size - 1] == ' ') to->size--;
  return size < what->size ? text_say(to, "...") : to;
}
//// story_of_mocks
/* Tells what each mock was asked, when a test fails.
   @spec TEST-015, TEST-033 */
static void story_of_mocks(void) {
  text *all = text_room(0);
  for (int64_t i = 0; i < stand_log.count; i++) {
    bool told = false;
    for (int64_t at = 0; at < i; at++) told |= text_same(stand_log.at[at].name, stand_log.at[i].name);
    if (told) continue;
    all = text_say(text_add(all, stand_log.at[i].name), " was asked:\n");
    for (int64_t at = i; at < stand_log.count; at++) {
      if (!text_same(stand_log.at[at].name, stand_log.at[i].name)) continue;
      all = add_short(text_say(all, "  "), stand_log.at[at].what);
      all = text_say(all, "  ");
      if (stand_log.at[at].how) all = text_add(all, stand_log.at[at].how);
      else all = text_say(all, "failed");
      all = text_say(all, "\n");
    }
  }
  if (all->size) tell_of(test_number, "story", all, 0, 0);
  else drop(all);
}
//// stand_asked
/* Notes what a mock is asked. Gives its place among all that was. */
static int64_t stand_asked(text *name, text *what) {
  HOLD;
  tell_story[1] = story_of_mocks, after_test[1] = forget_mocks;
  if (stand_log.count == stand_log.room) {
    stand_log.room = roomy(stand_log.room);
    stand_log.at = room_for(stand_log.at, sizeof *stand_log.at, stand_log.room, 0);
  }
  share_Text(name), share_Text(what);
  keep(name), keep(what);
  stand_log.at[stand_log.count] = (asked_line){name, what, 0};
  int64_t at = stand_log.count++;
  LET_GO;
  return at;
}
//// stand_went
/* Notes what came of it. */
static void stand_went(int64_t asked, text *how) {
  HOLD;
  share_Text(how);
  keep(how);
  if (asked < stand_log.count) stand_log.at[asked].how = how;
  LET_GO;
}
//// is_asked_for
/* Whether the tool says this name under another. */
static bool is_asked_for(const char *what, text *name) {
  const char *now = getenv(what);
  return now && strlen(now) == (size_t)name->size && !memcmp(now, name->at, name->size);
}
//// tell_tool
static void tell_tool(const char *what, text *words) {
  HOLD;
  keep(words);
  tell_of(test_number, what, words, 0, 0);
  LET_GO;
}
//// saving_now
/* Whether a saved result is to be written anew.
   @spec TESTLIB-011 */
static bool saving_now(text *name) { return is_asked_for("LIDRA_SAVE", name); }
//// saving_tells
static void saving_tells(text *got) { tell_tool("saved", got); }
//// unlike_saved
/* Ends a test that gives something else than what was saved.
   @spec TESTLIB-010 */
static void unlike_saved(text *name, text *got, text *old) {
  next_try();
  tell_stories();
  keep(name), keep(got), keep(old);
  tell_of(test_number, "changed", name, got, old);
  test_over();
}
//// recording_now
/* Whether this program is run to record a service of this name. Only `lidra record`
   says so, and every other run of tests goes without.
   @spec TEST-041 */
static bool recording_now(text *name) { return is_asked_for("LIDRA_RECORD", name); }
//// recording_tells
/* Hands the tool one request and its answer. */
static void recording_tells(text *exchange) { tell_tool("recorded", exchange); }
//// recording_key
/* The value of a key, or nothing if it is not set. */
static T_Option_Text recording_key(text *name) {
  text *ended = text_put(text_of(name->at, name->size), "", 1);
  const char *found = getenv(ended->at);
  drop(ended);
  return found && *found ? (T_Option_Text){true, readable(found, strlen(found))} : (T_Option_Text){0};
}
//// recording_net
static T_Network recording_net(void) {
  static bool ready;
  HOLD;
  if (!ready) need_network(), ready = true;
  LET_GO;
  return &real_network;
}
//// all_swaps
/* The functions that the test now running has swapped. */
static struct { closure ***at; int64_t count, room; } all_swaps;
//// end_swaps
static void end_swaps(void) {
  for (int64_t i = 0; i < all_swaps.count; i++) {
    drop(*all_swaps.at[i]);
    *all_swaps.at[i] = 0;
  }
  all_swaps.count = 0;
}
//// swap_function
/* Lets another function do the work of one until the test is over. What was in its
   place may still run in some task, so it is kept until then.
   @spec TEST-060 */
static void swap_function(closure **place, closure *by) {
  HOLD;
  after_test[2] = end_swaps;
  share_Function(by);
  bool known = false;
  for (int64_t i = 0; i < all_swaps.count; i++) known |= all_swaps.at[i] == place;
  if (!known) {
    if (all_swaps.count == all_swaps.room) {
      all_swaps.room = roomy(all_swaps.room);
      all_swaps.at = room_for(all_swaps.at, sizeof *all_swaps.at, all_swaps.room, 0);
    }
    all_swaps.at[all_swaps.count++] = place;
  }
  __atomic_store_n(place, by, __ATOMIC_RELEASE);
  LET_GO;
}
//// stand_ins
/* What a test has in place of each library, by the library's language and name. */
typedef struct stand_in_of { text *library; closure *by; struct stand_in_of *next; } stand_in_of;
static stand_in_of *stand_ins;
//// stand_in_for
static closure *stand_in_for(text *library) {
  for (stand_in_of *at = __atomic_load_n(&stand_ins, __ATOMIC_ACQUIRE); at; at = at->next)
    if (text_same(at->library, library)) return __atomic_load_n(&at->by, __ATOMIC_ACQUIRE);
  return 0;
}
//// stood_in
/* Whether a mock does the work of a library now.
   @spec TEST-052 */
static bool stood_in(text *library) { return stand_in_for(library); }
//// stand_in
static void stand_in(text *library, closure *by) {
  HOLD;
  stand_in_of *at = stand_ins;
  while (at && !text_same(at->library, library)) at = at->next;
  if (!at) {
    at = malloc(sizeof *at);
    if (!at) abort();
    share_Text(library);
    keep(library);
    *at = (stand_in_of){library, 0, stand_ins};
    __atomic_store_n(&stand_ins, at, __ATOMIC_RELEASE);
  }
  LET_GO;
  swap_function(&at->by, by);
}
//// ask_mock
static text *ask_mock(text *library, text *name, T_List_Text given) {
  closure *by = stand_in_for(library);
  return ((text *(*)(closure *, text *, T_List_Text))by->code)(by, name, given);
}
//// stand_why
/* What went wrong in the last call that this thread made to a mock library. */
static _Thread_local text *stand_why;
//// stand_lost
static void stand_lost(text *why) {
  if (stand_why) drop(stand_why);
  keep(why);
  stand_why = why;
}
//// stand_fault
static text *stand_fault(void) {
  text *made = stand_why ? stand_why : text_room(0);
  return stand_why = 0, made;
}
//// stand_anys
/* What mocks gave where a library's types say only `Any`, as JSON. */
static struct { text **at; int64_t count, room; } stand_anys;
//// stand_any
static text *stand_any(text *value) {
  HOLD;
  if (stand_anys.count == stand_anys.room) {
    stand_anys.room = roomy(stand_anys.room);
    stand_anys.at = room_for(stand_anys.at, sizeof *stand_anys.at, stand_anys.room, 0);
  }
  share_Text(value);
  keep(value);
  stand_anys.at[stand_anys.count++] = value;
  int64_t place = stand_anys.count;
  LET_GO;
  return text_say(text_add_int(text_say(text_room(24), "["), place), ",-1]");
}
