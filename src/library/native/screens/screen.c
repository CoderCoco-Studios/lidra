//// shape_of_Screen
/* A screen: the real one, which a page draws, or a mock one, with its steps.
   @spec VIEW-054, VIEW-075 */
struct Screen {
  head head;
  T_List_Step steps;
  T_List_Text shown;
  int64_t width;
  T_Size room;
  bool real, terminal;
  /* What `drawn` shows: the orders that a layer would get for it. */
  void *nodes;
  text *notice;
  void *theme;
  int64_t next;
  live live;
};
//// end_Screen
static void end_Screen(head *it) {
  drop(((T_Screen)it)->steps);
  drop(((T_Screen)it)->shown);
  drop(((T_Screen)it)->room);
  drop(((T_Screen)it)->nodes);
  drop(((T_Screen)it)->notice);
  drop(((T_Screen)it)->theme);
  free(it);
}
//// mock_screen
static T_Screen mock_screen(T_List_Step steps, int64_t width, T_Size room, bool terminal) {
  T_Screen made = make(sizeof *made, end_Screen);
  made->steps = steps;
  made->shown = list_room_Text(0);
  made->width = width;
  made->room = room;
  made->real = false;
  made->terminal = terminal;
  made->nodes = 0, made->notice = 0, made->theme = 0;
  made->next = 0;
  made->live = (live){0};
  return made;
}
//// screen_width
static int64_t screen_width(T_Screen screen) { return screen->real ? 800 : screen->width; }
//// screen_terminal
static bool screen_terminal(T_Screen screen) { return screen->terminal; }
//// screen_room
static T_Option_Size screen_room(T_Screen screen) {
  if (!screen->room) return (T_Option_Size){0};
  keep(screen->room);
  return (T_Option_Size){true, screen->room};
}
//// light_of
/* How much light a color gives, from 0 to 1000000000, as WCAG 2 works it out. The
   table holds each step from 0 to 255 made linear.
   https://www.w3.org/TR/WCAG21/#dfn-relative-luminance */
static int64_t light_of(int64_t color) {
  static const uint32_t linear[256] = {
    0, 303527, 607054, 910581, 1214108, 1517635, 1821162, 2124689, 2428216, 2731743, 3035270, 3346536,
    3676507, 4024717, 4391442, 4776953, 5181517, 5605392, 6048833, 6512091, 6995410, 7499032, 8023193, 8568126,
    9134059, 9721217, 10329823, 10960094, 11612245, 12286488, 12983032, 13702083, 14443844, 15208514, 15996293, 16807376,
    17641954, 18500220, 19382361, 20288563, 21219010, 22173885, 23153366, 24157632, 25186860, 26241222, 27320892, 28426040,
    29556834, 30713444, 31896033, 33104767, 34339807, 35601315, 36889450, 38204372, 39546235, 40915197, 42311411, 43735029,
    45186204, 46665086, 48171824, 49706566, 51269458, 52860647, 54480276, 56128490, 57805430, 59511238, 61246054, 63010018,
    64803267, 66625939, 68478170, 70360096, 72271851, 74213568, 76185381, 78187422, 80219820, 82282707, 84376212, 86500462,
    88655586, 90841711, 93058963, 95307467, 97587347, 99898728, 102241733, 104616484, 107023103, 109461711, 111932428, 114435374,
    116970668, 119538428, 122138772, 124771818, 127437680, 130136477, 132868322, 135633330, 138431615, 141263291, 144128471, 147027266,
    149959790, 152926152, 155926464, 158960835, 162029376, 165132195, 168269400, 171441101, 174647404, 177888416, 181164244, 184474995,
    187820772, 191201683, 194617830, 198069320, 201556254, 205078736, 208636870, 212230757, 215860500, 219526200, 223227957, 226965874,
    230740049, 234550582, 238397574, 242281122, 246201327, 250158285, 254152094, 258182853, 262250658, 266355605, 270497791, 274677312,
    278894263, 283148740, 287440838, 291770650, 296138271, 300543794, 304987314, 309468923, 313988713, 318546778, 323143209, 327778098,
    332451536, 337163615, 341914425, 346704056, 351532600, 356400144, 361306780, 366252596, 371237680, 376262123, 381326011, 386429434,
    391572478, 396755231, 401977780, 407240212, 412542613, 417885071, 423267670, 428690497, 434153636, 439657174, 445201195, 450785783,
    456411023, 462077000, 467783796, 473531496, 479320183, 485149940, 491020850, 496932995, 502886458, 508881321, 514917665, 520995573,
    527115126, 533276404, 539479489, 545724461, 552011402, 558340390, 564711506, 571124829, 577580440, 584078418, 590618841, 597201788,
    603827339, 610495571, 617206562, 623960392, 630757136, 637596874, 644479682, 651405637, 658374817, 665387298, 672443157, 679542470,
    686685312, 693871761, 701101892, 708375780, 715693501, 723055129, 730460740, 737910409, 745404210, 752942217, 760524505, 768151147,
    775822218, 783537792, 791297940, 799102738, 806952258, 814846572, 822785754, 830769877, 838799012, 846873232, 854992608, 863157213,
    871367119, 879622397, 887923118, 896269353, 904661174, 913098652, 921581856, 930110858, 938685728, 947306537, 955973353, 964686248,
    973445290, 982250550, 991102097, 1000000000,
  };
  return (linear[color >> 16 & 255] * 2126LL + linear[color >> 8 & 255] * 7152LL + linear[color & 255] * 722LL) / 10000;
}
//// contrast
/* The contrast of two colors in hundredths: 2100 for black on white.
   @spec LOOK-020, LOOK-021 */
static int64_t contrast(int64_t one, int64_t other) {
  int64_t a = light_of(one) + 50000000, b = light_of(other) + 50000000;
  return a > b ? a * 100 / b : b * 100 / a;
}
//// screen_next
/* The next step on a mock screen, or none if none is left. */
static T_List_Step screen_next(T_Screen screen) {
  T_List_Step one = list_room_Step(1);
  if (screen->next >= screen->steps->count) return one;
  if (screen->live.more) screen->live.more--;
  T_Step what = screen->steps->items[screen->next++];
  keep_Step(what);
  return list_add_Step(one, what);
}
//// screen_live
static bool screen_live(T_Screen screen) { return screen->live.on; }
//// asked_at
/* The line of a test whose step is being done. */
static const site *asked_at;
//// screen_shows
static void screen_shows(T_Screen screen, T_List_Text lines) {
  drop(screen->shown);
  screen->shown = lines;
}
//// screen_keeps
/* Holds what is shown now, for `drawn`. */
static void screen_keeps(T_Screen screen, T_List_Node nodes, text *notice, T_Theme theme) {
  drop(screen->nodes), drop(screen->notice), drop(screen->theme);
  screen->nodes = nodes, screen->notice = notice, screen->theme = theme;
}
//// screen_nodes
static T_List_Node screen_nodes(T_Screen screen) {
  if (!screen->nodes) raised(&nowhere, "nothing has been shown on this screen yet, so there is nothing to draw");
  keep(screen->nodes);
  return screen->nodes;
}
//// screen_notice
static text *screen_notice(T_Screen screen) {
  keep(screen->notice);
  return screen->notice;
}
//// screen_theme
static T_Theme screen_theme(T_Screen screen) {
  keep(screen->theme);
  return screen->theme;
}
//// screen_read
static T_List_Text screen_read(T_Screen screen) {
  keep(screen->shown);
  return screen->shown;
}
//// astray_words
static _Noreturn void astray_words(text *why) { raised(asked_at ? asked_at : &nowhere, "%s%.*s", asked_at ? asked_at->where : "", (int)why->size, why->at); }
//// attempt_said
/* What stopped the last attempt, for the person who asked for it. */
static _Thread_local text *attempt_said;
//// attempt_words
static T_Option_Text attempt_words(void) {
  text *words = attempt_said;
  attempt_said = 0;
  return words ? (T_Option_Text){true, words} : (T_Option_Text){0};
}
//// any_attempted
/* Does some work, and gives nothing if it gave back an error or met a bug. A bug
   while reading a line ends the program, and one in an action ends the action.
   @spec VIEW-051, VIEW-052 */
static bool any_attempted(T_Attempt what, closure *work, void *to, bool (*gives)(closure *, void *)) {
  openable *open = opened;
  volatile bool well = false;
  acting = what > 0, catching = what > 1;
  bugged = false;
  if (!setjmp(after_bug)) well = gives(work, to);
  acting = catching = false;
  if (bugged) {
    depth = 0;
    is_ending = false, ending = 0, close_down(open);
    if (what > 1) attempt_said = text_say(text_room(0), "That did nothing, because of a mistake in the program.");
  } else if (failed) {
    error *why = failed;
    failed = 0;
    attempt_said = why->kind->words(why);
    drop(why);
  }
  return well;
}
