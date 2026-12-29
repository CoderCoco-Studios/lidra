//// tt_wides
/* The letters that take two columns in a terminal. From Unicode 15.1, wide and full width. */
static const struct { int from, end; } tt_wides[] = {
  {0x1100,0x115f},{0x231a,0x231b},{0x2329,0x232a},{0x23e9,0x23ec},{0x23f0,0x23f0},{0x23f3,0x23f3},{0x25fd,0x25fe},
  {0x2614,0x2615},{0x2648,0x2653},{0x267f,0x267f},{0x2693,0x2693},{0x26a1,0x26a1},{0x26aa,0x26ab},{0x26bd,0x26be},
  {0x26c4,0x26c5},{0x26ce,0x26ce},{0x26d4,0x26d4},{0x26ea,0x26ea},{0x26f2,0x26f3},{0x26f5,0x26f5},{0x26fa,0x26fa},
  {0x26fd,0x26fd},{0x2705,0x2705},{0x270a,0x270b},{0x2728,0x2728},{0x274c,0x274c},{0x274e,0x274e},{0x2753,0x2755},
  {0x2757,0x2757},{0x2795,0x2797},{0x27b0,0x27b0},{0x27bf,0x27bf},{0x2b1b,0x2b1c},{0x2b50,0x2b50},{0x2b55,0x2b55},
  {0x2e80,0x303e},{0x3041,0x3247},{0x3250,0x4dbf},{0x4e00,0xa4c6},{0xa960,0xa97c},{0xac00,0xd7a3},{0xf900,0xfaff},
  {0xfe10,0xfe19},{0xfe30,0xfe6b},{0xff01,0xff60},{0xffe0,0xffe6},{0x16fe0,0x1b2fb},{0x1f004,0x1f004},
  {0x1f0cf,0x1f0cf},{0x1f18e,0x1f18e},{0x1f191,0x1f19a},{0x1f200,0x1f320},{0x1f32d,0x1f335},{0x1f337,0x1f37c},
  {0x1f37e,0x1f393},{0x1f3a0,0x1f3ca},{0x1f3cf,0x1f3d3},{0x1f3e0,0x1f3f0},{0x1f3f4,0x1f3f4},{0x1f3f8,0x1f43e},
  {0x1f440,0x1f440},{0x1f442,0x1f4fc},{0x1f4ff,0x1f53d},{0x1f54b,0x1f54e},{0x1f550,0x1f567},{0x1f57a,0x1f57a},
  {0x1f595,0x1f596},{0x1f5a4,0x1f5a4},{0x1f5fb,0x1f64f},{0x1f680,0x1f6c5},{0x1f6cc,0x1f6cc},{0x1f6d0,0x1f6d2},
  {0x1f6d5,0x1f6df},{0x1f6eb,0x1f6ec},{0x1f6f4,0x1f6fc},{0x1f7e0,0x1f7f0},{0x1f90c,0x1f93a},{0x1f93c,0x1f945},
  {0x1f947,0x1f9ff},{0x1fa70,0x1faf8},{0x20000,0x3fffd},
};
//// tt_window
/* What a screen looks like in rows of characters. It is fed the same orders as the
   browser, holds the same elements, and draws them into cells, which a terminal shows or
   a test reads. One cell stands for 8 points across and 16 down.
   docs/intent/terminal/terminal-design.md

   The system's own controls are laid out here too. Then a cell is one point, and
   `measures` asks the system how much room its controls need.
   docs/intent/native/native-design.md
   @spec TERM-030, TERM-031, NATIVE-005 */

/* A piece of an order, as JSON says it. */
typedef struct tt_value { char kind; double number; text *name, *words; int count; struct tt_value *in; } tt_value;

/* What an element wears, once its variants have been weighed. A size is in cells, and
   below 0 when none is given. */
typedef struct {
  const tt_value *fill, *ink, *edge;
  bool hidden, bold, round, shares, covers;
  int across, down, wide, tall, shift_x, shift_y, stick;
  /* How much room the edge takes at each side. */
  int line;
  /* The edge of the window it is held at, and its own place in a stack, or below 0. */
  int pinned, place_x, place_y;
  double share, edge_wide;
  /* What only the system's own controls show. */
  const tt_value *shade, *face, *moves;
  int weight;
  double corner, letter, unseen, turn, grown;
} tt_worn;

typedef enum {
  TT_ROOT, TT_ROOM, TT_WORDS, TT_PROSE, TT_READOUT, TT_BUTTON, TT_PICKER, TT_SHORTCUT, TT_TOGGLE, TT_FIELD, TT_PAGE, TT_TILE, TT_SLIDER,
  TT_PICTURE, TT_GRID, TT_STACK, TT_SCROLL, TT_SHEET, TT_MENU, TT_HINT, TT_DRAWING, TT_DRAG, TT_LANDING, TT_VIDEO, TT_SOUND, TT_FEED, TT_PROGRESS, TT_POPUP,
  /* Only the system's own controls show these. A terminal is given a row of buttons, a
     menu and a field in their place. */
  TT_TABS, TT_CHOICE, TT_DAY, TT_KINDS
} tt_kind;

typedef struct { int left, top, right, bottom; } tt_clip;

typedef struct tt_el {
  int id, look, count;
  tt_kind kind;
  tt_value shows;
  const tt_value *holds;
  struct tt_el *up, **in;
  /* Where it stands, and the part of the window it may draw in. */
  int x, y, w, h;
  tt_clip clip;
  tt_worn worn;
  int worn_frame, worn_turn;
  int wrap_columns, wrap_count;
  /* What it owns: a field's text and cursor, a slider's value, a scroll's place. */
  text *own, *given, *told;
  double value, value_given, value_told;
  /* `moved` is set once the view's value has been another since it was last taken. */
  bool has_told, changed, moved;
  int64_t asks;
  int at, from, scroll, aside, content, content_wide, view, seen;
  bool away, open;
  /* Whether orders have come for it since the system showed it, and what the system has. */
  bool fresh;
  struct system_view *made;
  /* How far a person has dragged it, and the room a drawing was last told it has. */
  int off_x, off_y, room_w, room_h;
} tt_el;

/* One thing the keyboard or the mouse can be on: an element, or a part of one. */
typedef struct { int id, part; char what; } tt_stop;
typedef struct { int x, y, w, h; tt_stop stop; } tt_hit;

enum { TT_BOLD = 1, TT_LINE = 2, TT_TURNED = 4, TT_FAINT = 8, TT_NONE = -1, TT_AUTO = -2 };
typedef struct { char at[36]; unsigned char size, wide, marks, odd; int ink, fill; } tt_cell;

typedef struct tt_window {
  int columns, rows, turn;
  /* How many points a cell stands for. */
  double cell_x, cell_y;
  /* What a control of the system needs: the least width it can be read in, its width in
     the room given, or its height at the width given. Below 0 for what only holds others.
     And what is to be done when an element has gone. */
  int (*measures)(struct tt_window *, tt_el *, char what, int given);
  void (*parts)(struct tt_window *, tt_el *);
  bool calm;
  tt_cell *cells;
  tt_el root, **all;
  int count;
  tt_value *looks;
  int look_count;
  int light[7], dark[7];
  double narrow, roomy;
  /* The terminal's own colors, where it has told them. */
  int paper;
  bool is_dark, whole;
  text *notice;
  int64_t did;
  tt_stop focus, held;
  /* An open menu, the place in a field's offers, and whether they were sent away. */
  int menu, choice;
  bool quits_offers;
  tt_stop *stops;
  tt_hit *hits;
  int stop_count, hit_count;
  tt_el *modal;
  int cursor_x, cursor_y, moment;
  /* The words that the person looks for, and a list of files to hand over. */
  text *finds;
  int found;
  int bottom;
  tt_stop before, home;
  int before_modal, stop_at;
  /* Where what a person does goes, and how many times it did. */
  void (*hears)(void *, text *);
  void *to;
  int64_t told;
} tt_window;
//// tt_new
/* All that works on such a window. */

static bool tt_is(const text *it, const char *what) { return it && it->size == (int64_t)strlen(what) && !memcmp(it->at, what, it->size); }

/* ---- JSON ---- */

static const char *tt_skip(const char *at) {
  while (*at == ' ' || *at == '\n' || *at == '\t' || *at == '\r' || *at == ',' || *at == ':') at++;
  return at;
}
static const char *tt_string(const char *at, text **into) {
  text *made = text_room(16);
  at++;
  while (*at && *at != '"') {
    const char *from = at;
    while (*at && *at != '"' && *at != '\\') at++;
    made = text_put(made, from, at - from);
    if (*at != '\\') continue;
    at++;
    char it = *at++;
    if (it == 'u') {
      char hex[5] = {at[0], at[1], at[2], at[3], 0};
      int letter = strtol(hex, 0, 16);
      at += 4;
      if (letter >= 0xd800 && letter < 0xdc00 && at[0] == '\\' && at[1] == 'u') {
        char low[5] = {at[2], at[3], at[4], at[5], 0};
        letter = 0x10000 + ((letter - 0xd800) << 10) + (strtol(low, 0, 16) - 0xdc00);
        at += 6;
      }
      made = text_put_letter(made, letter);
    } else {
      it = it == 'n' ? '\n' : it == 't' ? '\t' : it == 'r' ? '\r' : it == 'b' ? '\b' : it == 'f' ? '\f' : it;
      made = text_put(made, &it, 1);
    }
  }
  *into = made;
  return *at ? at + 1 : at;
}
/* Reads what the program wrote itself, so it is always well made. */
static const char *tt_parse(const char *at, tt_value *into) {
  at = tt_skip(at);
  text *name = into->name;
  *into = (tt_value){.name = name, .kind = 'n'};
  if (*at == '"') {
    into->kind = 't';
    return tt_string(at, &into->words);
  }
  if (*at == '[' || *at == '{') {
    bool fields = *at == '{';
    into->kind = fields ? 'f' : 'l';
    int room = 0;
    for (at = tt_skip(at + 1); *at && *at != ']' && *at != '}'; at = tt_skip(at)) {
      if (into->count == room) into->in = room_for(into->in, sizeof *into->in, room = room ? room * 2 : 4, 0);
      tt_value *one = &into->in[into->count++];
      *one = (tt_value){0};
      if (fields) at = tt_string(at, &one->name);
      at = tt_parse(at, one);
    }
    return *at ? at + 1 : at;
  }
  if (*at == 't' || *at == 'f') {
    into->kind = 'b', into->number = *at == 't';
    return at + (*at == 't' ? 4 : 5);
  }
  if (*at == 'n') return at + 4;
  char *end;
  into->kind = '#', into->number = strtod(at, &end);
  return end > at ? end : at + 1;
}
static void tt_free(tt_value *it) {
  for (int i = 0; i < it->count; i++) tt_free(&it->in[i]);
  free(it->in);
  if (it->name) drop(it->name);
  if (it->words) drop(it->words);
  *it = (tt_value){0};
}
static const tt_value *tt_get(const tt_value *it, const char *name) {
  static const tt_value none = {.kind = 'n'};
  if (it && it->kind == 'f')
    for (int i = 0; i < it->count; i++)
      if (tt_is(it->in[i].name, name)) return &it->in[i];
  return &none;
}
/* The name of a case, and what it holds. */
static const text *tt_case(const tt_value *it, const tt_value **holds) {
  if (holds) *holds = it->kind == 'f' && it->count ? &it->in[0] : 0;
  return it->kind == 't' ? it->words : it->kind == 'f' && it->count ? it->in[0].name : 0;
}
static bool tt_case_is(const tt_value *it, const char *name) { return tt_is(tt_case(it, 0), name); }
static bool tt_yes(const tt_value *it, const char *name) { return tt_get(it, name)->number != 0; }
static text *tt_words(const tt_value *it, const char *name) {
  static text empty = {{0}};
  text *words = tt_get(it, name)->words;
  return words ? words : &empty;
}

/* The colors of the picture that a value leads to. Only a packed one is drawn. */
static tt_pixels tt_pixels_of(const tt_value *from) {
  const tt_value *holds;
  if (!tt_case_is(from, "Packed")) return (tt_pixels){0};
  tt_case(from, &holds);
  return packed_pixels((int64_t)tt_get(tt_get(holds, "file"), "number")->number);
}

/* ---- Sizes and colors ---- */

/* Room in whole cells, where half a cell is none. */
static int tt_cells(double points, double cell) { return points <= 0 ? 0 : (int)ceil(points / cell - 0.5); }
/* What so many columns or rows of a terminal are in the cells of this window. */
static int tt_x(const tt_window *win, int columns) { return columns * 8 / win->cell_x; }
static int tt_y(const tt_window *win, int rows) { return rows * 16 / win->cell_y; }
static int tt_least(int a, int b) { return a < b ? a : b; }
static int tt_most(int a, int b) { return a > b ? a : b; }
static double tt_points(const tt_value *size) {
  const tt_value *holds;
  const text *name = tt_case(size, &holds);
  static const struct { const char *name; double points; } steps[] = {{"Tiny", 4}, {"Small", 8}, {"Medium", 16}, {"Large", 24}, {"Huge", 40}};
  for (int i = 0; i < 5; i++)
    if (tt_is(name, steps[i].name)) return steps[i].points;
  return tt_get(holds, "points")->number;
}
/* The height of letters, in points: a size of its own, since words and gaps grow apart. */
static double tt_letters(const tt_value *size) {
  static const char *const names[] = {"Tiny", "Small", "Medium", "Large", "Huge"};
  static const int points[] = {12, 14, 16, 24, 36};
  for (int i = 0; i < 5; i++)
    if (tt_case_is(size, names[i])) return points[i];
  return tt_points(size);
}

static const char *const tt_roles[] = {"Paper", "Panel", "Well", "Accent", "Alert", "Ink", "Soft", "Lifted"};
static const tt_value *tt_role(int at) {
  static struct { head head; int64_t size, room; char at[8]; } names[8];
  static tt_value roles[8];
  if (!roles[at].kind) {
    names[at].size = strlen(tt_roles[at]);
    memcpy(names[at].at, tt_roles[at], names[at].size);
    roles[at] = (tt_value){.kind = 't', .words = (text *)&names[at]};
  }
  return &roles[at];
}
static int tt_mix(int one, int other, double part) {
  if (one < 0 || other < 0) return part < 0.5 ? one : other;
  int made = 0;
  for (int shift = 0; shift < 24; shift += 8) {
    double a = one >> shift & 255, b = other >> shift & 255;
    made |= (int)(a + (b - a) * part + 0.5) << shift;
  }
  return made;
}
/* The color of a paint at a place in what it covers, each way from 0 to 1. Paper is the
   terminal's own.
   @spec TERM-032 */
static int tt_color(tt_window *win, const tt_value *paint, double x, double y) {
  const tt_value *holds;
  const text *name = tt_case(paint, &holds);
  if (tt_is(name, "Tint")) return tt_get(holds, win->is_dark ? "dark" : "light")->number;
  if (tt_is(name, "Blend")) {
    double turn = tt_get(holds, "turn")->number * 3.14159265358979 / 180, across = sin(turn), down = -cos(turn);
    double part = ((x - 0.5) * across + (y - 0.5) * down) / (fabs(across) + fabs(down)) + 0.5;
    return tt_mix(tt_color(win, tt_get(holds, "from"), x, y), tt_color(win, tt_get(holds, "end"), x, y), part < 0 ? 0 : part > 1 ? 1 : part);
  }
  for (int i = 1; i < 7; i++)
    if (tt_is(name, tt_roles[i])) return (win->is_dark ? win->dark : win->light)[i];
  return win->paper;
}
/* The ink that stands out most from a color, or the terminal's own on its own paper. */
static int tt_on(tt_window *win, int fill) {
  if (fill < 0 || fill == win->paper) return TT_NONE;
  const int *theme = win->is_dark ? win->dark : win->light;
  return contrast(theme[0], fill) > contrast(theme[5], fill) ? theme[0] : theme[5];
}

/* ---- Looks ---- */

static tt_el *tt_find(tt_window *win, int id) {
  int low = 0, high = win->count;
  while (low < high) {
    int middle = (low + high) / 2;
    if (win->all[middle]->id < id) low = middle + 1;
    else high = middle;
  }
  return low < win->count && win->all[low]->id == id ? win->all[low] : 0;
}
enum { TT_START, TT_MIDDLE, TT_END, TT_STRETCH };
static int tt_align(const tt_value *it) { return tt_case_is(it, "Middle") ? TT_MIDDLE : tt_case_is(it, "End") ? TT_END : tt_case_is(it, "Stretch") ? TT_STRETCH : TT_START; }
static const tt_value *tt_look(tt_window *win, int number) {
  static const tt_value none = {.kind = 'l'};
  return number > 0 && number < win->look_count ? &win->looks[number] : &none;
}
static bool tt_selected(const tt_el *el) { return tt_yes(el->holds, el->kind == TT_TOGGLE ? "on" : "selected"); }

/* @spec TERM-036, LOOK-004 */
static void tt_wear(tt_window *win, tt_el *el, const tt_value *look, int frame, tt_worn *into) {
  for (int i = 0; i < look->count; i++) {
    const tt_value *holds;
    const text *name = tt_case(&look->in[i], &holds);
    const tt_value *inner = tt_get(holds, "look");
    if (inner->kind == 'l') {
      bool on = win->focus.id == el->id && el->id;
      bool worn = tt_is(name, "Like") || (tt_is(name, "InTerminal") && !win->measures)
        || (tt_is(name, "InWindow") && win->measures) || (tt_is(name, "Calm") && win->measures && win->calm)
        || (tt_is(name, "Focused") && on) || (tt_is(name, "Pressed") && win->held.id == el->id && el->id)
        || (tt_is(name, "Selected") && tt_selected(el)) || (tt_is(name, "Dark") && win->is_dark)
        || (tt_is(name, "Narrow") && frame * win->cell_x < win->narrow) || (tt_is(name, "Roomy") && frame * win->cell_x >= win->roomy);
      if (worn) tt_wear(win, el, inner, frame, into);
      continue;
    }
    if (tt_is(name, "Fill")) into->fill = tt_get(holds, "paint");
    else if (tt_is(name, "Inked")) into->ink = tt_get(holds, "paint");
    else if (tt_is(name, "Edge")) into->edge_wide = tt_get(holds, "wide")->number, into->edge = into->edge_wide > 0 ? tt_get(holds, "paint") : 0;
    else if (tt_is(name, "Corner")) into->corner = tt_get(holds, "points")->number, into->round = into->corner > 0;
    else if (tt_is(name, "Letter")) into->letter = tt_letters(tt_get(holds, "size")), into->bold |= into->letter >= 24;
    else if (tt_is(name, "Weight")) into->bold = tt_case_is(tt_get(holds, "weighing"), "Bold"), into->weight = into->bold ? 700 : tt_case_is(tt_get(holds, "weighing"), "Light") ? 300 : 400;
    else if (tt_is(name, "Shade")) into->shade = tt_get(holds, "shading");
    else if (tt_is(name, "Face")) into->face = tt_get(holds, "font");
    else if (tt_is(name, "Moves")) into->moves = tt_get(holds, "how");
    else if (tt_is(name, "Fade")) into->unseen = 1 - tt_get(holds, "shown")->number;
    else if (tt_is(name, "Turn")) into->turn = tt_get(holds, "degrees")->number;
    else if (tt_is(name, "Scale")) into->grown = tt_get(holds, "times")->number - 1;
    else if (tt_is(name, "Pad")) into->across = tt_cells(tt_points(tt_get(holds, "size")), win->cell_x), into->down = tt_cells(tt_points(tt_get(holds, "size")), win->cell_y);
    else if (tt_is(name, "Width")) into->wide = tt_cells(tt_get(holds, "points")->number, win->cell_x);
    else if (tt_is(name, "Height")) into->tall = tt_cells(tt_get(holds, "points")->number, win->cell_y);
    else if (tt_is(name, "Share")) into->shares = true, into->share = tt_get(holds, "parts")->number;
    else if (tt_is(name, "Hidden")) into->hidden = true;
    else if (tt_is(name, "Shift")) {
      double across = tt_get(holds, "across")->number, down = tt_get(holds, "down")->number;
      into->shift_x = across < 0 ? -tt_cells(-across, win->cell_x) : tt_cells(across, win->cell_x);
      into->shift_y = down < 0 ? -tt_cells(-down, win->cell_y) : tt_cells(down, win->cell_y);
    } else if (tt_is(name, "Stick")) {
      const tt_value *side = tt_get(holds, "side");
      into->stick = tt_case_is(side, "Top") ? 1 : tt_case_is(side, "Bottom") ? 2 : 0;
    } else if (tt_is(name, "Placed")) into->place_x = tt_align(tt_get(holds, "across")), into->place_y = tt_align(tt_get(holds, "down"));
    else if (tt_is(name, "Pinned")) {
      const tt_value *side = tt_get(holds, "side");
      into->pinned = tt_case_is(side, "Top") ? 1 : tt_case_is(side, "Bottom") ? 2 : tt_case_is(side, "Start") ? 3 : 4;
    }
  }
}
/* What a box that opens beside something wears before its own look.
   @spec PLACE-027, PLACE-030 */
static tt_worn tt_boxed(tt_window *win) {
  if (win->measures) return (tt_worn){.wide = -1, .tall = -1, .place_x = -1, .place_y = -1, .fill = tt_role(1), .round = true, .corner = 12, .across = 12, .down = 12, .shade = tt_role(7)};
  return (tt_worn){.wide = -1, .tall = -1, .place_x = -1, .place_y = -1, .fill = win->paper >= 0 ? tt_role(1) : 0, .edge = tt_role(6), .round = true, .across = 1};
}
static void tt_edged(const tt_window *win, tt_worn *worn) { worn->line = !worn->edge ? 0 : win->measures ? tt_most((int)(worn->edge_wide + 0.5), 1) : 1; }
/* The sheet or the popup that an element stands in. */
static tt_el *tt_float_of(const tt_el *el) {
  for (tt_el *up = el->up; up; up = up->up)
    if (up->kind == TT_SHEET || up->kind == TT_POPUP) return up;
  return 0;
}
/* What an element wears in a frame this many columns wide. */
static const tt_worn *tt_dress(tt_window *win, tt_el *el, int frame) {
  if (el->worn_turn == win->turn && el->worn_frame == frame) return &el->worn;
  tt_worn worn = {.wide = -1, .tall = -1, .place_x = -1, .place_y = -1};
  const tt_value *tone = tt_get(el->holds, "tone");
  bool own = win->paper >= 0 || win->measures;
  if (el->kind == TT_WORDS && tt_case_is(tone, "Strong")) worn.bold = true;
  if (!el->look) {
    bool button = el->kind == TT_BUTTON || el->kind == TT_PICKER, words = el->kind == TT_WORDS;
    /* Where the terminal has not told its colors, a quiet fill could be too bright or too dark. */
    const tt_value *panel = own ? tt_role(1) : 0;
    if (words && tt_case_is(tone, "Quiet")) worn.ink = tt_role(6);
    if (words && tt_case_is(tone, "Danger")) worn.ink = tt_role(4);
    if (button && !win->measures) worn.fill = tt_case_is(tone, "Strong") ? tt_role(3) : tt_case_is(tone, "Danger") ? tt_role(4) : tt_case_is(tone, "Quiet") ? 0 : panel;
    if (el->kind == TT_FIELD && !win->measures) worn.fill = own ? tt_role(2) : 0;
    if (el->kind == TT_TILE) worn.fill = panel, worn.across = tt_x(win, 2), worn.down = win->measures ? 12 : 0, worn.corner = 12;
    if (el->kind == TT_SHEET || (el->kind == TT_MENU && !win->measures)) worn.fill = panel, worn.edge = win->measures ? 0 : tt_role(6), worn.round = true, worn.corner = 16;
    if (el->kind == TT_PAGE) worn.across = tt_x(win, 2), worn.down = win->measures ? 16 : 0;
  }
  if (el->kind == TT_POPUP) worn = tt_boxed(win);
  if (win->measures && el->kind == TT_SHEET) worn.across = worn.down = 20;
  else if (!win->measures && (el->kind == TT_SHEET || el->kind == TT_MENU)) worn.across = 1;
  tt_wear(win, el, tt_look(win, el->look), frame, &worn);
  tt_edged(win, &worn);
  worn.covers = worn.fill && worn.wide < 0 && worn.tall < 0 && worn.place_x < 0;
  /* In what lies over the page, the edge is that of the box. @spec PLACE-012 */
  if (worn.pinned && tt_float_of(el)) worn.stick = worn.pinned < 3 ? worn.pinned : 0, worn.pinned = 0;
  el->worn = worn, el->worn_frame = frame, el->worn_turn = win->turn;
  return &el->worn;
}

/* ---- Letters ---- */

/* How many columns the sign from here to there takes. Marks what a terminal may count
   in another way.
   @spec TERM-035 */
static int tt_columns(text *of, int64_t at, int64_t end, bool *odd) {
  int size, letter = letter_at(of, at, &size), kind = kind_of_letter(letter), found = -1;
  *odd = end - at > size;
  if (letter < 0x20 || letter == 0x7f) return letter == '\t' ? 4 : 1;
  if (kind == CONTROL && letter >= 0xa0) return letter >= 0x202a && letter <= 0x202e ? 1 : letter >= 0x2066 && letter <= 0x2069 ? 1 : 0;
  if (*odd) {
    for (int64_t next = at + size; next < end;) {
      int more, other = letter_at(of, next, &more);
      if (other == 0xfe0f || kind_of_letter(other) == FLAG) return 2;
      next += more;
    }
  }
  FIND_RANGE(tt_wides, letter, found)
  return found >= 0 ? 2 : 1;
}
typedef struct { int from, end, wide; } tt_line;
typedef struct { tt_line *at; int count, room; } tt_lines;
static void tt_add_line(tt_lines *into, int from, int end, int wide) {
  if (into->count == into->room) into->at = room_for(into->at, sizeof(tt_line), into->room = into->room ? into->room * 2 : 8, 0);
  into->at[into->count++] = (tt_line){from, end, wide};
}
static int tt_wide_in(text *of, int64_t from, int64_t end) {
  int all = 0;
  bool odd;
  while (from < end) {
    int64_t next = of->at[from] >= 0x20 && from + 1 < of->size && of->at[from + 1] >= 0x20 ? from + 1 : character_end(of, from);
    all += next == from + 1 && of->at[from] >= 0x20 ? 1 : tt_columns(of, from, next, &odd);
    from = next;
  }
  return all;
}
/* Breaks a text into rows no wider than this, between words where it can. */
static void tt_wrap(text *of, int columns, tt_lines *into) {
  into->count = 0;
  if (columns < 1) columns = 1;
  int64_t from = 0, at = 0, breaks = -1;
  int wide = 0, wide_there = 0;
  bool odd;
  while (at < of->size) {
    int64_t end = character_end(of, at);
    if (of->at[at] == '\n' || (of->at[at] == '\r' && end - at == 2)) {
      tt_add_line(into, from, at, wide);
      from = at = end, breaks = -1, wide = 0;
      continue;
    }
    int size = tt_columns(of, at, end, &odd);
    bool space = of->at[at] == ' ';
    if (wide + size > columns && !space && at > from) {
      if (breaks > from) {
        int64_t stop = breaks;
        while (stop > from && of->at[stop - 1] == ' ') stop--;
        tt_add_line(into, from, stop, wide_there - (int)(breaks - stop));
        from = breaks;
        wide = tt_wide_in(of, from, at);
      } else {
        tt_add_line(into, from, at, wide);
        from = at, wide = 0;
      }
      breaks = -1;
      continue;
    }
    wide += size;
    at = end;
    if (space || size == 2 || of->at[at - 1] == '-') breaks = at, wide_there = wide;
  }
  tt_add_line(into, from, of->size, wide);
}
/* The widest of a text's own lines. */
static int tt_widest(text *of) {
  int most = 0;
  for (int64_t from = 0; from <= of->size;) {
    const char *end = memchr(of->at + from, '\n', of->size - from);
    int64_t to = end ? end - of->at : of->size;
    int wide = tt_wide_in(of, from, to);
    if (wide > most) most = wide;
    from = to + 1;
  }
  return most;
}
static text *tt_prose(const tt_el *el) {
  const tt_value *parts = tt_get(el->holds, "parts");
  text *made = text_room(64);
  for (int i = 0; i < parts->count; i++) {
    const tt_value *holds;
    tt_case(&parts->in[i], &holds);
    made = text_add(made, tt_words(holds, "words"));
  }
  return made;
}

/* ---- Room ---- */

typedef struct { tt_clip clip; int ink; unsigned char marks; } tt_pen;
static int tt_across_in(const tt_worn *worn) { return (worn->across + worn->line) * 2; }
static int tt_down_in(const tt_worn *worn) { return (worn->down + worn->line) * 2; }

static int tt_wide(tt_window *win, tt_el *el, int room, int frame);
static int tt_tall(tt_window *win, tt_el *el, int wide, int frame);
static void tt_place(tt_window *win, tt_el *el, int x, int y, int w, int h, int frame, tt_clip clip);
static int tt_lead(tt_window *win, tt_el *el);
static void tt_draw_picture(tt_window *win, tt_el *el, tt_pen pen, int x, int y, int w, int h);
static void tt_draw_drawing(tt_window *win, tt_el *el, tt_pen pen, int x, int y, int w, int h);
static int tt_picture_wide(tt_el *el, int room);
static int tt_picture_tall(tt_el *el, int wide);

/* Whether an element takes part in how the rest is laid out. */
static bool tt_there(tt_window *win, tt_el *el, int frame) {
  return el->kind != TT_SHORTCUT && el->kind != TT_HINT && el->kind != TT_SHEET && el->kind != TT_POPUP && el->kind != TT_SOUND && !tt_dress(win, el, frame)->hidden && !tt_dress(win, el, frame)->pinned;
}
/* Whether it lies over the page and can be reached there: a popup, or what is pinned. */
static bool tt_floats(const tt_el *el) { return !el->worn.hidden && (el->kind == TT_POPUP || el->worn.pinned); }
/* Whether it takes all the room across that there is. */
static bool tt_fills(tt_window *win, tt_el *el, int frame) {
  switch (el->kind) {
    case TT_SLIDER: case TT_GRID: case TT_SCROLL: case TT_FEED: case TT_DRAWING: case TT_PAGE: case TT_PROGRESS: return tt_dress(win, el, frame)->wide < 0;
    case TT_ROOM: case TT_DRAG: case TT_LANDING: case TT_TILE:
      if (tt_dress(win, el, frame)->wide >= 0) return false;
      for (int i = 0; i < el->count; i++)
        if (tt_there(win, el->in[i], frame) && (tt_fills(win, el->in[i], frame) || (el->kind == TT_ROOM && tt_yes(el->holds, "across") && tt_dress(win, el->in[i], frame)->shares))) return true;
      return false;
    default: return false;
  }
}
/* The part of the rows left over that an element takes where things stand one below another:
   what it asks for, or 1 for what holds something that does. */
static double tt_part(tt_window *win, tt_el *el, int frame) {
  const tt_worn *worn = tt_dress(win, el, frame);
  if (worn->shares) return worn->share;
  if (el->kind == TT_PAGE && el->up && (el->up->kind == TT_ROOT || (el->up->kind == TT_ROOM && el->up->up && el->up->up->kind == TT_ROOT))) return 1;
  if (el->kind != TT_ROOM || worn->tall >= 0) return 0;
  bool across = tt_yes(el->holds, "across");
  for (int i = 0; i < el->count; i++)
    if (tt_there(win, el->in[i], frame) && !(across && tt_dress(win, el->in[i], frame)->shares) && tt_part(win, el->in[i], frame) > 0) return 1;
  return 0;
}
static bool tt_scrolls(const tt_el *el) { return el->kind == TT_SCROLL || el->kind == TT_FEED || el->kind == TT_PAGE || el->kind == TT_SHEET || el->kind == TT_POPUP || el->kind == TT_ROOT; }
/* The width that `Narrow` and `Roomy` go by inside an element.
   @spec LOOK-013 */
static int tt_frame_in(const tt_el *el, const tt_worn *worn, int inner, int frame) { return (tt_scrolls(el) && el->kind != TT_POPUP) || worn->wide >= 0 ? inner : frame; }

typedef struct { bool across, wraps, stretches; int gap_x, gap_y, align; } tt_way;
static tt_way tt_way_of(const tt_window *win, const tt_el *el) {
  tt_way way = {0};
  double gap = el->kind == TT_ROOM || el->kind == TT_GRID ? tt_points(tt_get(el->holds, "gap")) : el->kind == TT_PAGE ? 20 : 0;
  way.gap_x = tt_cells(gap, win->cell_x), way.gap_y = tt_cells(gap, win->cell_y);
  if (el->kind == TT_ROOM) way.across = tt_yes(el->holds, "across"), way.wraps = tt_yes(el->holds, "wrap"), way.align = tt_align(tt_get(el->holds, "align"));
  if (el->kind == TT_SCROLL) way.across = tt_case_is(tt_get(el->holds, "along"), "Across");
  way.stretches = tt_scrolls(el) && el->kind != TT_POPUP;
  return way;
}
/* Whether this keeps its own width where others are as wide as what they stand in. */
static bool tt_own_wide(const tt_el *el) {
  switch (el->kind) {
    case TT_BUTTON: case TT_PICKER: case TT_TOGGLE: case TT_MENU: case TT_FIELD: case TT_PICTURE: case TT_DRAG: case TT_CHOICE: case TT_DAY: return true;
    default: return false;
  }
}
static int tt_across(int room, int w, int align) { return align == TT_MIDDLE ? (room - w) / 2 : align == TT_END ? room - w : 0; }
static int tt_wide_down(tt_window *win, tt_el *up, tt_el *el, tt_way way, int room, int frame) {
  const tt_worn *worn = tt_dress(win, el, frame);
  if (worn->wide >= 0) return tt_least(worn->wide, room);
  if (worn->shares || way.align == TT_STRETCH || (way.stretches && !tt_own_wide(el))) return room;
  return tt_wide(win, el, room, frame);
}
static bool tt_danger(const tt_el *el) { return el->kind == TT_WORDS && tt_case_is(tt_get(el->holds, "tone"), "Danger"); }
/* The width of the longest word. */
static int tt_word(text *of) {
  int most = 0;
  for (int64_t at = 0, from = 0; at <= of->size; at++)
    if (at == of->size || of->at[at] == ' ' || of->at[at] == '\n') most = tt_most(most, tt_wide_in(of, from, at)), from = at + 1;
  return most;
}
/* The least width that an element can be read in. */
static int tt_narrow(tt_window *win, tt_el *el, int frame) {
  const tt_worn *worn = tt_dress(win, el, frame);
  if (worn->wide >= 0) return tt_most(worn->wide, 1);
  int asked = win->measures ? win->measures(win, el, 'n', 0) : -1;
  if (asked >= 0) return asked;
  text *label = tt_words(el->holds, "label");
  int in = tt_across_in(worn);
  switch (win->measures ? TT_ROOT : el->kind) {
    case TT_WORDS: return tt_word(tt_words(el->holds, "words")) + 2 * tt_danger(el) + in;
    case TT_PROSE: {
      text *all = tt_prose(el);
      int most = tt_word(all);
      drop(all);
      return most + in;
    }
    case TT_READOUT: return tt_most(tt_word(label) + 1, tt_word(tt_words(el->holds, "words"))) + in;
    case TT_BUTTON: case TT_TOGGLE: return tt_widest(label) + 4 + in;
    case TT_PICKER: case TT_MENU: return tt_widest(label) + 6;
    case TT_FIELD: case TT_SLIDER: case TT_PROGRESS: return 12 + in;
    case TT_PICTURE: case TT_VIDEO: case TT_DRAWING: return 4 + in;
    default: break;
  }
  tt_way way = tt_way_of(win, el);
  bool across = way.across && !way.wraps && el->kind != TT_SCROLL;
  int most = 0, count = 0;
  for (int i = 0; i < el->count; i++)
    if (tt_there(win, el->in[i], frame)) {
      int one = tt_narrow(win, el->in[i], frame);
      most = across ? most + (count++ ? way.gap_x : 0) + one : tt_most(most, one);
    }
  return tt_most(most, 1) + in;
}
/* The widths of what stands side by side. */
static void tt_side(tt_window *win, tt_el **in, int count, int room, int gap, int frame, int *wide) {
  double parts = 0;
  int left = room - gap * (count - 1), taken = 0;
  for (int i = 0; i < count; i++) {
    const tt_worn *worn = tt_dress(win, in[i], frame);
    double share = worn->shares ? worn->share : tt_fills(win, in[i], frame) ? 1 : 0;
    parts += share;
    wide[i] = share > 0 ? 0 : tt_wide(win, in[i], tt_most(left, 1), frame);
    taken += wide[i];
  }
  /* Boxes to type in give way before words and buttons do. */
  for (int turn = 0; turn < 3 && taken > left - (parts > 0 ? tt_x(win, 6) : 0); turn++)
    for (int i = count - 1; i >= 0; i--) {
      int over = taken - left + (parts > 0 ? tt_x(win, 6) : 0);
      if (over <= 0) break;
      bool gives = turn == 0 ? in[i]->kind == TT_FIELD : true;
      int least = turn < 2 ? tt_narrow(win, in[i], frame) : 1;
      if (!gives || wide[i] <= least || tt_dress(win, in[i], frame)->wide >= 0) continue;
      int less = tt_least(over, wide[i] - least);
      wide[i] -= less, taken -= less;
    }
  double before = 0;
  int rest = tt_most(left - taken, 0);
  for (int i = 0; i < count; i++) {
    const tt_worn *worn = tt_dress(win, in[i], frame);
    double share = worn->shares ? worn->share : tt_fills(win, in[i], frame) ? 1 : 0;
    if (share <= 0) continue;
    int from = (int)(rest * before / parts);
    before += share;
    wide[i] = tt_most((int)(rest * before / parts) - from, 1);
  }
}

/* Lays out what an element holds in room of this size, where the height may be open
   (below 0), and gives the height it takes. Puts everything in place if asked. */
static int tt_flow(tt_window *win, tt_el *el, tt_way way, int x, int y, int w, int h, int frame, const tt_clip *clip, int lead) {
  tt_el **in = room_for(0, sizeof *in, el->count + 1, 0);
  int *size = room_for(0, sizeof *size, 2 * el->count + 2, 0), count = 0;
  for (int i = 0; i < el->count; i++)
    if (tt_there(win, el->in[i], frame)) in[count++] = el->in[i];
  int all = lead;
  if (way.across) {
    /* A row that cannot be read side by side goes on below. */
    int least = way.gap_x * (count - 1);
    for (int i = 0; i < count && !way.wraps; i++) least += tt_narrow(win, in[i], frame);
    bool folds = el->kind == TT_ROOM && !way.wraps && least > w;
    way.wraps |= folds;
    for (int from = 0; from < count;) {
      int end = count;
      if (way.wraps) {
        int taken = 0;
        for (end = from; end < count; end++) {
          int next = folds ? tt_least(tt_narrow(win, in[end], frame), w) : tt_wide(win, in[end], w, frame);
          if (end > from && taken + way.gap_x + next > w) break;
          taken += (end > from ? way.gap_x : 0) + next;
        }
      }
      if (from) all += way.gap_y;
      tt_side(win, in + from, end - from, w, way.gap_x, frame, size + from);
      int tall = 0;
      for (int i = from; i < end; i++) tall = tt_most(tall, size[count + i] = tt_tall(win, in[i], size[i], frame));
      if (h >= 0 && !way.wraps) tall = h - lead;
      if (clip) {
        int at = x;
        for (int i = from; i < end; i++) {
          bool whole = way.align == TT_STRETCH || tt_dress(win, in[i], frame)->shares;
          int own = whole || size[count + i] > tall ? tall : size[count + i];
          tt_place(win, in[i], at, y + all + tt_across(tall, own, way.align), size[i], own, frame, *clip);
          at += size[i] + way.gap_x;
        }
      }
      all += tall;
      from = end;
    }
  } else {
    int few = tt_y(win, 3);
    double parts = 0;
    int taken = lead + (count > 1 ? way.gap_y * (count - 1) : 0);
    for (int i = 0; i < count; i++) {
      double part = h >= 0 ? tt_part(win, in[i], frame) : 0;
      size[i] = tt_wide_down(win, el, in[i], way, w, frame);
      size[count + i] = part > 0 ? 0 : tt_tall(win, in[i], size[i], frame);
      parts += part;
      taken += size[count + i];
    }
    /* What can scroll gives way before the whole does. */
    for (int i = 0; h >= 0 && i < count && taken > h - (parts > 0 ? few : 0); i++)
      if ((in[i]->kind == TT_FEED || in[i]->kind == TT_SCROLL) && size[count + i] > few) {
        int less = tt_least(taken - h + (parts > 0 ? few : 0), size[count + i] - few);
        size[count + i] -= less, taken -= less;
      }
    double before = 0;
    int rest = tt_most(h - taken, 0);
    for (int i = 0; i < count; i++) {
      double part = h >= 0 ? tt_part(win, in[i], frame) : 0;
      if (part > 0) {
        int from = (int)(rest * before / parts);
        before += part;
        size[count + i] = (int)(rest * before / parts) - from;
        if (in[i]->kind == TT_FEED || in[i]->kind == TT_SCROLL || in[i]->kind == TT_DRAWING || !tt_dress(win, in[i], frame)->shares) size[count + i] = tt_most(size[count + i], few);
        else size[count + i] = tt_most(size[count + i], tt_tall(win, in[i], size[i], frame));
      }
      if (i) all += way.gap_y;
      if (clip) tt_place(win, in[i], x + tt_across(w, size[i], way.align), y + all, size[i], size[count + i], frame, *clip);
      all += size[count + i];
    }
  }
  free(in);
  free(size);
  return all;
}
/* A grid's columns, and its cells row by row.
   @spec LOOK-017 */
static int tt_grid(tt_window *win, tt_el *el, tt_way way, int x, int y, int w, int frame, const tt_clip *clip) {
  const tt_value *columns = tt_get(el->holds, "columns");
  int many = columns->count, count = 0, all = 0;
  if (!many) return 0;
  tt_el **in = room_for(0, sizeof *in, el->count + 1, 0);
  int *wide = room_for(0, sizeof *wide, many, 0), align = tt_align(tt_get(el->holds, "align"));
  for (int i = 0; i < el->count; i++)
    if (tt_there(win, el->in[i], frame)) in[count++] = el->in[i];
  double parts = 0;
  int left = w - way.gap_x * (many - 1);
  for (int c = 0; c < many; c++) {
    const tt_value *holds;
    const text *name = tt_case(&columns->in[c], &holds);
    wide[c] = 0;
    if (tt_is(name, "Share")) parts += tt_get(holds, "parts")->number;
    else if (tt_is(name, "Exactly")) wide[c] = tt_cells(tt_get(holds, "points")->number, win->cell_x);
    else
      for (int i = c; i < count; i += many) wide[c] = tt_most(wide[c], tt_wide(win, in[i], tt_most(left, 1), frame));
    left -= wide[c];
  }
  double before = 0;
  int rest = tt_most(left, 0);
  for (int c = 0; c < many; c++) {
    const tt_value *holds;
    if (!tt_is(tt_case(&columns->in[c], &holds), "Share")) continue;
    int from = (int)(rest * before / parts);
    before += tt_get(holds, "parts")->number;
    wide[c] = (int)(rest * before / parts) - from;
  }
  /* A column too narrow to be read takes what the others can spare. */
  for (int c = 0; c < many; c++) {
    int least = 1;
    for (int i = c; i < count; i += many) least = tt_most(least, tt_narrow(win, in[i], frame));
    for (int o = 0; o < many && wide[c] < least; o++) {
      int keeps = 1;
      for (int i = o; i < count; i += many) keeps = tt_most(keeps, tt_narrow(win, in[i], frame));
      int spare = o == c ? 0 : tt_least(wide[o] - keeps, least - wide[c]);
      if (spare > 0) wide[o] -= spare, wide[c] += spare;
    }
  }
  for (int row = 0; row * many < count; row++) {
    int tall = 0;
    if (row) all += way.gap_y;
    for (int pass = 0; pass < (clip ? 2 : 1); pass++)
      for (int c = 0, at = x; c < many && row * many + c < count; at += wide[c++] + way.gap_x) {
        tt_el *one = in[row * many + c];
        int within = tt_case_is(&columns->in[c], "Fit") ? frame : wide[c];
        int own = tt_dress(win, one, within)->shares || align == TT_STRETCH || tt_fills(win, one, within) ? wide[c] : tt_least(tt_wide(win, one, tt_most(wide[c], 1), within), wide[c]);
        if (!pass) tall = tt_most(tall, tt_tall(win, one, own, within));
        else tt_place(win, one, at + tt_across(wide[c], own, align), y + all, own, tt_tall(win, one, own, within), within, *clip);
      }
    all += tall;
  }
  free(in);
  free(wide);
  return all;
}

static int tt_wrapped(tt_el *el, int columns) {
  if (el->wrap_columns == columns && el->wrap_count) return el->wrap_count;
  tt_lines lines = {0};
  text *own = el->kind == TT_PROSE ? tt_prose(el) : 0;
  tt_wrap(own ? own : tt_words(el->holds, "words"), columns, &lines);
  if (own) drop(own);
  free(lines.at);
  el->wrap_columns = columns;
  return el->wrap_count = lines.count;
}
/* The least that a finger needs to press what the program draws itself. A control of the
   system sees to that alone. @spec PHONE-043 */
static int tt_finger(tt_window *win, const tt_el *el) { return win->measures && el->kind == TT_TILE ? 48 : 0; }
/* How wide an element would be with no more than this much room. */
static int tt_wide(tt_window *win, tt_el *el, int room, int frame) {
  const tt_worn *worn = tt_dress(win, el, frame);
  int in = el->kind == TT_MENU ? 0 : tt_across_in(worn), inner = tt_most(room - in, 1), wide = 0;
  text *label = tt_words(el->holds, "label");
  if (worn->wide >= 0) return tt_least(worn->wide, room);
  if (tt_fills(win, el, frame)) return room;
  int asked = win->measures ? win->measures(win, el, 'w', room) : -1;
  if (asked >= 0) return tt_least(asked, tt_most(room, 1));
  switch (el->kind) {
    case TT_WORDS: wide = tt_widest(tt_words(el->holds, "words")) + 2 * tt_danger(el); break;
    case TT_PROSE: {
      text *all = tt_prose(el);
      wide = tt_widest(all);
      drop(all);
      break;
    }
    case TT_READOUT: wide = tt_widest(label) + 2 + tt_widest(tt_words(el->holds, "words")); break;
    case TT_BUTTON: case TT_TOGGLE: wide = tt_widest(label) + 4; break;
    case TT_PICKER: case TT_MENU: wide = tt_widest(label) + 6; break;
    case TT_FIELD: wide = tt_most(24, tt_widest(label)); break;
    case TT_PICTURE: case TT_VIDEO: wide = tt_picture_wide(el, inner); break;
    case TT_STACK:
      for (int i = 0; i < el->count; i++)
        if (tt_there(win, el->in[i], frame)) wide = tt_most(wide, tt_wide(win, el->in[i], inner, frame));
      break;
    default: {
      tt_way way = tt_way_of(win, el);
      int count = 0, at = 0;
      for (int i = 0; i < el->count; i++) {
        if (!tt_there(win, el->in[i], frame)) continue;
        int one = tt_wide(win, el->in[i], inner, frame);
        if (way.across) at += (count++ ? way.gap_x : 0) + one, wide = tt_most(wide, at);
        else wide = tt_most(wide, one);
      }
    }
  }
  return tt_least(tt_most(tt_most(wide, 1) + in, tt_finger(win, el)), tt_most(room, 1));
}
static int tt_field_rows(tt_el *el, int inner) {
  int most = tt_get(el->holds, "lines")->number;
  if (most <= 1 || !el->own) return 1;
  tt_lines lines = {0};
  tt_wrap(el->own, tt_most(inner - 3, 1), &lines);
  free(lines.at);
  return tt_least(lines.count, most);
}
/* How tall an element is at this width. */
static int tt_tall(tt_window *win, tt_el *el, int wide, int frame) {
  tt_worn worn = *tt_dress(win, el, frame);
  if (el->kind == TT_MENU && !win->measures) return 1;
  int in = tt_down_in(&worn), inner = tt_most(wide - tt_across_in(&worn), 1), tall = 1;
  if (worn.tall >= 0 && el->kind != TT_WORDS) return worn.tall;
  int asked = win->measures ? win->measures(win, el, 't', wide) : -1;
  if (asked >= 0) return tt_most(asked, worn.tall);
  int within = tt_frame_in(el, &worn, inner, frame);
  switch (el->kind) {
    case TT_WORDS: case TT_PROSE: tall = tt_wrapped(el, inner - 2 * tt_danger(el)); break;
    case TT_READOUT: tall = tt_widest(tt_words(el->holds, "label")) + 2 + tt_widest(tt_words(el->holds, "words")) <= inner ? 1 : 2; break;
    case TT_FIELD: tall = 1 + tt_field_rows(el, inner); break;
    case TT_PICTURE: case TT_VIDEO: tall = tt_picture_tall(el, inner); break;
    case TT_DRAWING: tall = 9; break;
    case TT_GRID: tall = tt_grid(win, el, tt_way_of(win, el), 0, 0, inner, within, 0); break;
    case TT_STACK:
      tall = 0;
      for (int i = 0; i < el->count; i++)
        if (tt_there(win, el->in[i], frame)) tall = tt_most(tall, tt_tall(win, el->in[i], tt_wide(win, el->in[i], inner, frame), frame));
      break;
    case TT_ROOM: case TT_PAGE: case TT_TILE: case TT_SCROLL: case TT_FEED: case TT_DRAG: case TT_LANDING: case TT_SHEET: case TT_POPUP:
      tall = tt_flow(win, el, tt_way_of(win, el), 0, 0, inner, -1, within, 0, tt_lead(win, el));
      if (el->kind == TT_TILE && !tall) tall = 1;
      if (el->kind == TT_SCROLL || el->kind == TT_FEED) tall = tt_least(tall, win->rows);
      if (el->kind == TT_FEED) tall = tt_most(tall, 1);
      break;
    default: break;
  }
  if (el->kind == TT_WORDS && worn.tall > tall + in) return worn.tall;
  return tt_most(tall + in, tt_finger(win, el));
}

static tt_clip tt_both(tt_clip a, tt_clip b) { return (tt_clip){tt_most(a.left, b.left), tt_most(a.top, b.top), tt_least(a.right, b.right), tt_least(a.bottom, b.bottom)}; }
/* Rows that such an element has above what it holds: a way back, and its title. */
static int tt_lead(tt_window *win, tt_el *el) {
  if (win->measures) return tt_most(win->measures(win, el, 'l', 0), 0);
  if (el->kind == TT_PAGE) return (tt_yes(el->holds, "back") ? 1 : 0) + (tt_words(el->holds, "title")->size ? 1 : 0) + 1;
  return 0;
}
static void tt_place(tt_window *win, tt_el *el, int x, int y, int w, int h, int frame, tt_clip clip) {
  tt_worn worn = *tt_dress(win, el, frame);
  x += worn.shift_x + el->off_x, y += worn.shift_y + el->off_y;
  if (worn.stick == 1) y = tt_most(y, clip.top);
  if (worn.stick == 2) y = tt_least(y, clip.bottom - h);
  el->x = x, el->y = y, el->w = w, el->h = h, el->clip = clip;
  int left = x + worn.line + worn.across, top = y + worn.line + worn.down;
  int inner = tt_most(w - tt_across_in(&worn), 1), tall = tt_most(h - tt_down_in(&worn), 0), within = tt_frame_in(el, &worn, inner, frame);
  tt_way way = tt_way_of(win, el);
  tt_clip own = tt_both(clip, (tt_clip){left, top, left + inner, top + tall});
  switch (el->kind) {
    case TT_GRID: tt_grid(win, el, way, left, top, inner, within, &clip); return;
    case TT_STACK: {
      int align = tt_align(tt_get(el->holds, "align"));
      for (int i = 0; i < el->count; i++) {
        tt_el *one = el->in[i];
        if (!tt_there(win, one, frame)) continue;
        /* @spec PLACE-001, PLACE-002 */
        const tt_worn *its = tt_dress(win, one, frame);
        int across = its->covers ? TT_STRETCH : its->place_x >= 0 ? its->place_x : align, down = its->covers ? TT_STRETCH : its->place_y >= 0 ? its->place_y : align;
        int wide = across == TT_STRETCH ? inner : tt_wide(win, one, inner, frame), high = down == TT_STRETCH ? tall : tt_least(tt_tall(win, one, wide, frame), tall);
        tt_place(win, one, left + tt_across(inner, wide, across), top + tt_across(tall, high, down), wide, high, frame, clip);
      }
      return;
    }
    case TT_SCROLL: case TT_FEED: case TT_PAGE: case TT_SHEET: case TT_POPUP: {
      /* The rows are counted first, since the last ones are shown while nobody scrolls up. */
      int lead = tt_lead(win, el), wide = inner;
      /* A bar of the system stays where it is while what is under it scrolls. */
      if (win->measures) top += lead, tall = tt_most(tall - lead, 0), own.top = tt_most(own.top, top), lead = 0;
      bool aside = el->kind == TT_SCROLL && !tt_case_is(tt_get(el->holds, "along"), "Down");
      if (aside) {
        way.stretches = false;
        int most = 0, at = 0, count = 0;
        for (int i = 0; i < el->count; i++) {
          if (!tt_there(win, el->in[i], within)) continue;
          int one = tt_dress(win, el->in[i], within)->wide >= 0 ? el->in[i]->worn.wide : tt_wide(win, el->in[i], tt_x(win, 2000), within);
          at = way.across ? at + (count++ ? way.gap_x : 0) + one : one;
          most = tt_most(most, at);
        }
        wide = tt_most(most, inner);
      }
      int all = tt_flow(win, el, way, 0, 0, wide, el->kind == TT_PAGE ? tall : -1, within, 0, lead);
      /* One column shows where in it the person is. */
      if (all > tall && !win->measures && !aside && inner > 4 && el->kind != TT_PAGE) wide--, all = tt_flow(win, el, way, 0, 0, wide, -1, within, 0, lead);
      if (el->kind == TT_FEED && !el->away) el->scroll = all - tall;
      el->content = all, el->view = tall, el->content_wide = wide;
      el->scroll = tt_most(tt_least(el->scroll, all - tall), 0);
      el->aside = tt_most(tt_least(el->aside, wide - inner), 0);
      if (el->scroll >= all - tall) el->away = false;
      tt_flow(win, el, way, left - el->aside, top - el->scroll, wide, el->kind == TT_PAGE ? tall : -1, within, &own, lead);
      return;
    }
    case TT_ROOM: case TT_TILE: case TT_DRAG: case TT_LANDING: tt_flow(win, el, way, left, top, inner, tall, frame, &clip, 0); return;
    default: return;
  }
}

/* ---- Drawing ---- */

static tt_cell *tt_at(tt_window *win, int x, int y) { return &win->cells[y * win->columns + x]; }
static void tt_glyph(tt_window *win, tt_pen pen, int x, int y, const char *at, int size, int wide, bool odd) {
  if (y < pen.clip.top || y >= pen.clip.bottom || x + wide <= pen.clip.left || x >= pen.clip.right || !wide) return;
  if (x < pen.clip.left || x + wide > pen.clip.right || size > 36) at = " ", size = 1, odd = false;
  for (int i = 0; i < wide; i++) {
    if (x + i < pen.clip.left || x + i >= pen.clip.right) continue;
    tt_cell *cell = tt_at(win, x + i, y);
    /* Half of what takes two columns cannot stay. */
    if (!cell->wide && x + i > 0 && !(i && at[0] != ' ')) *tt_at(win, x + i - 1, y)->at = ' ', tt_at(win, x + i - 1, y)->size = tt_at(win, x + i - 1, y)->wide = 1;
    if (cell->wide == 2 && x + i + 1 < win->columns && i + 1 >= wide) *(cell + 1)->at = ' ', (cell + 1)->size = (cell + 1)->wide = 1;
    cell->ink = pen.ink == TT_AUTO ? tt_on(win, cell->fill) : pen.ink;
    cell->marks = pen.marks, cell->odd = odd;
    if (size == 1 && at[0] == ' ') cell->at[0] = ' ', cell->size = cell->wide = 1;
    else if (i) cell->size = cell->wide = 0;
    else memcpy(cell->at, at, size), cell->size = size, cell->wide = wide;
  }
}
/* Draws a part of a text in one row, and gives the column after it. */
static int tt_write(tt_window *win, tt_pen pen, int x, int y, text *of, int64_t from, int64_t end) {
  while (from < end) {
    int64_t next = character_end(of, from);
    bool odd;
    char room[8];
    int wide = tt_columns(of, from, next, &odd);
    const char *mark = tt_mark(of, from, room);
    if (mark && *mark == ' ') for (int i = 0; i < wide; i++) tt_glyph(win, pen, x + i, y, " ", 1, 1, false);
    else tt_glyph(win, pen, x, y, mark ? mark : of->at + from, mark ? strlen(mark) : next - from, wide, odd && !mark);
    x += wide, from = next;
  }
  return x;
}
static int tt_print(tt_window *win, tt_pen pen, int x, int y, const char *words) {
  for (; *words; x++) {
    int size = (*words & 0x80) == 0 ? 1 : (*words & 0xe0) == 0xc0 ? 2 : (*words & 0xf0) == 0xe0 ? 3 : 4;
    tt_glyph(win, pen, x, y, words, size, 1, false);
    words += size;
  }
  return x;
}
static void tt_paint(tt_window *win, const tt_value *paint, int x, int y, int w, int h, tt_clip clip) {
  bool blend = tt_case_is(paint, "Blend");
  int color = blend ? 0 : tt_color(win, paint, 0, 0);
  for (int row = tt_most(y, clip.top); row < tt_least(y + h, clip.bottom); row++)
    for (int at = tt_most(x, clip.left); at < tt_least(x + w, clip.right); at++) {
      tt_pen pen = {clip, TT_NONE, 0};
      tt_glyph(win, pen, at, row, " ", 1, 1, false);
      tt_at(win, at, row)->fill = blend ? tt_color(win, paint, (at - x + 0.5) / w, (row - y + 0.5) / h) : color;
    }
}
static void tt_box(tt_window *win, tt_pen pen, int x, int y, int w, int h, bool round) {
  const char *corners = round ? "╭╮╰╯" : "┌┐└┘";
  for (int i = 1; i < w - 1; i++) tt_glyph(win, pen, x + i, y, "─", 3, 1, false), tt_glyph(win, pen, x + i, y + h - 1, "─", 3, 1, false);
  for (int i = 1; i < h - 1; i++) tt_glyph(win, pen, x, y + i, "│", 3, 1, false), tt_glyph(win, pen, x + w - 1, y + i, "│", 3, 1, false);
  for (int i = 0; i < 4; i++) tt_glyph(win, pen, i % 2 ? x + w - 1 : x, i / 2 ? y + h - 1 : y, corners + i * 3, 3, 1, false);
}
static bool tt_same_stop(tt_stop a, tt_stop b) { return a.id == b.id && a.part == b.part && a.what == b.what; }
static void tt_hits(tt_window *win, int x, int y, int w, int h, tt_clip clip, tt_stop stop) {
  tt_clip own = tt_both(clip, (tt_clip){x, y, x + w, y + h});
  if (own.left >= own.right || own.top >= own.bottom) return;
  win->hits = room_for(win->hits, sizeof(tt_hit), win->hit_count + 1, 0);
  win->hits[win->hit_count++] = (tt_hit){own.left, own.top, own.right - own.left, own.bottom - own.top, stop};
}
/* The ink of a paint on what is behind, or the terminal's own where that would be hard to read. */
static int tt_ink(tt_window *win, const tt_worn *worn, double x, double y, int under) {
  if (!worn->ink) return TT_AUTO;
  int color = tt_color(win, worn->ink, x, y);
  if (under >= 0) return color;
  return win->paper < 0 || (color >= 0 && contrast(color, win->paper) < 300) ? TT_NONE : color;
}
static int tt_under(tt_window *win, int x, int y, tt_clip clip) { return x >= clip.left && x < clip.right && y >= clip.top && y < clip.bottom ? tt_at(win, x, y)->fill : TT_NONE; }

/* A thing to press: `[ Ask ]`, or `[▸Ask◂]` while the keyboard is on it.
   @spec TERM-034 */
static void tt_pressable(tt_window *win, tt_pen pen, int x, int y, int w, text *label, const char *after, tt_stop stop) {
  bool on = tt_same_stop(win->focus, stop);
  if (on) pen.marks |= TT_TURNED;
  int at = tt_print(win, pen, x, y, on ? "[▸" : "[ ");
  tt_pen words = pen;
  words.clip.right = tt_least(pen.clip.right, x + w - 2);
  at = tt_write(win, words, at, y, label, 0, label->size);
  if (*after) at = tt_print(win, words, at, y, after);
  for (; at < x + w - 2; at++) tt_glyph(win, pen, at, y, " ", 1, 1, false);
  tt_print(win, pen, x + w - 2, y, on ? "◂]" : " ]");
  tt_hits(win, x, y, w, 1, pen.clip, stop);
}
static void tt_bar(tt_window *win, tt_pen pen, int x, int y, int w, double part, bool knob) {
  int full = (int)(w * (part < 0 ? 0 : part > 1 ? 1 : part) + 0.5), knob_at = knob ? tt_least(full, w - 1) : -1;
  tt_pen rest = pen;
  rest.marks |= TT_FAINT;
  for (int i = 0; i < w; i++) tt_glyph(win, i < full || i == knob_at ? pen : rest, x + i, y, i == knob_at ? "●" : i < full ? "━" : "─", 3, 1, false);
}
/* What a number looks like as the person reads it. */
static text *tt_number(double value) {
  char digits[40];
  snprintf(digits, sizeof digits, "%.10g", value);
  return text_say(text_room(8), digits);
}

static void tt_draw(tt_window *win, tt_el *el, tt_pen pen);
static void tt_draw_in(tt_window *win, tt_el *el, tt_pen pen) {
  /* What sticks to a side stands over the rest. */
  for (int pass = 0; pass < 2; pass++)
    for (int i = 0; i < el->count; i++) {
      tt_el *one = el->in[i];
      if (tt_there(win, one, one->worn_frame) && (one->worn.stick > 0) == (pass > 0)) tt_draw(win, one, pen);
    }
}
static void tt_draw_words(tt_window *win, tt_el *el, tt_pen pen, int x, int y, int w) {
  bool prose = el->kind == TT_PROSE, danger = tt_danger(el);
  text *own = prose ? tt_prose(el) : 0, *words = own ? own : tt_words(el->holds, "words");
  const tt_value *parts = tt_get(el->holds, "parts");
  if (win->found && win->found == el->id) pen.marks |= TT_TURNED;
  if (danger) tt_print(win, pen, x, y, "! "), x += 2, w -= 2;
  tt_lines lines = {0};
  tt_wrap(words, w, &lines);
  for (int i = 0; i < lines.count; i++) {
    if (y + i < pen.clip.top || y + i >= pen.clip.bottom) continue;
    if (!prose) {
      tt_write(win, pen, x, y + i, words, lines.at[i].from, lines.at[i].end);
      continue;
    }
    int64_t from = 0;
    int at = x;
    for (int p = 0; p < parts->count; p++) {
      const tt_value *holds;
      const text *name = tt_case(&parts->in[p], &holds);
      int64_t end = from + tt_words(holds, "words")->size, first = from > lines.at[i].from ? from : lines.at[i].from, last = end < lines.at[i].end ? end : lines.at[i].end;
      from = end;
      if (first >= last) continue;
      tt_pen own_pen = pen;
      if (tt_is(name, "Link")) {
        tt_stop stop = {el->id, p, 'p'};
        own_pen.marks |= TT_LINE | (tt_same_stop(win->focus, stop) ? TT_TURNED : 0);
        tt_hits(win, at, y + i, tt_wide_in(words, first, last), 1, pen.clip, stop);
      } else if (tt_is(name, "Styled")) {
        tt_worn worn = {.wide = -1, .tall = -1};
        tt_wear(win, el, tt_look(win, tt_get(holds, "look")->number), el->worn_frame, &worn);
        if (worn.bold) own_pen.marks |= TT_BOLD;
        if (worn.ink) own_pen.ink = tt_ink(win, &worn, 0.5, 0.5, tt_under(win, at, y + i, pen.clip));
        if (worn.fill) tt_paint(win, worn.fill, at, y + i, tt_wide_in(words, first, last), 1, pen.clip);
      }
      at = tt_write(win, own_pen, at, y + i, words, first, last);
    }
  }
  free(lines.at);
  if (own) drop(own);
}
/* What a secret field shows for its words: a dot for each letter, and how far into them the cursor is.
   @spec PICK-002 */
static text *tt_dots(const text *own, int64_t *at) {
  text *dots = text_room(own->size * 3);
  int64_t cursor = 0;
  for (int64_t i = 0; i < own->size; i++) {
    if (((unsigned char)own->at[i] & 0xC0) == 0x80) continue;
    if (i < *at) cursor += 3;
    text_put(dots, "•", 3);
  }
  *at = cursor;
  return dots;
}
static void tt_draw_field(tt_window *win, tt_el *el, tt_pen pen, int x, int y, int w) {
  tt_stop stop = {el->id, -1, 'f'};
  bool on = tt_same_stop(win->focus, stop);
  text *label = tt_words(el->holds, "label"), *own = el->own, *dots = 0;
  int64_t at = el->at;
  if (tt_is(tt_words(el->holds, "kind"), "Secret")) own = dots = tt_dots(own, &at);
  tt_pen name = pen;
  if (!on) name.marks |= TT_FAINT;
  tt_write(win, name, x, y, label, 0, label->size);
  int rows = tt_field_rows(el, w), inner = tt_most(w - 3, 1);
  bool grows = tt_get(el->holds, "lines")->number > 1;
  if (win->paper >= 0) tt_paint(win, tt_role(2), x, y + 1, w, rows, pen.clip);
  tt_print(win, pen, x, y + 1, on ? "▸ " : "› ");
  tt_hits(win, x, y, w, rows + 1, pen.clip, stop);
  tt_lines lines = {0};
  if (grows) tt_wrap(own, inner, &lines);
  else tt_add_line(&lines, 0, own->size, 0);
  int row = 0, across = 0;
  for (int i = 0; i < lines.count; i++)
    if (at >= lines.at[i].from) row = i;
  across = tt_wide_in(own, lines.at[row].from, at);
  tt_pen box = pen;
  box.clip = tt_both(pen.clip, (tt_clip){x + 2, y + 1, x + w, y + 1 + rows});
  if (grows) {
    el->from = tt_most(tt_least(el->from, row), row - rows + 1);
    el->from = tt_most(tt_least(el->from, lines.count - rows), 0);
    for (int i = 0; i < rows && el->from + i < lines.count; i++) tt_write(win, box, x + 2, y + 1 + i, own, lines.at[el->from + i].from, lines.at[el->from + i].end);
    across = tt_least(across, inner);
    row -= el->from;
  } else {
    el->from = tt_most(tt_least(el->from, across), across - inner);
    tt_write(win, box, x + 2 - el->from, y + 1, own, 0, own->size);
    across -= el->from, row = 0;
  }
  free(lines.at);
  if (dots) drop(dots);
  int cx = x + 2 + across, cy = y + 1 + row;
  if (on && cx >= pen.clip.left && cx < pen.clip.right && cy >= pen.clip.top && cy < pen.clip.bottom) win->cursor_x = cx, win->cursor_y = cy;
}
static void tt_draw_scroll(tt_window *win, tt_el *el, tt_pen pen, int x, int y, int w, int h) {
  bool on = win->focus.id == el->id;
  if (el->content <= el->view || h < 1) return;
  if (el->kind != TT_PAGE || el->content > el->view) {
    int size = tt_most(h * el->view / el->content, 1), from = (h - size) * el->scroll / tt_most(el->content - el->view, 1);
    int at = el->kind == TT_PAGE || el->kind == TT_SHEET || el->kind == TT_POPUP ? el->x + el->w - 1 : x + w - 1;
    for (int i = 0; i < h; i++) {
      tt_pen own = pen;
      own.clip = el->clip;
      if (i < from || i >= from + size) own.marks |= TT_FAINT;
      else if (on) own.marks |= TT_BOLD;
      tt_glyph(win, own, at, y + i, i < from || i >= from + size ? "│" : "┃", 3, 1, false);
    }
  }
  /* @spec TERM-021 */
  int more = el->content - el->seen;
  if (el->kind == TT_FEED && el->away && more > 0) {
    char words[48];
    snprintf(words, sizeof words, " ↓ %d new ", more);
    int wide = strlen(words) - 2, left = x + (w - 1 - wide) / 2;
    tt_pen own = pen;
    own.marks |= TT_TURNED;
    tt_print(win, own, left, y + h - 1, words);
    tt_hits(win, left, y + h - 1, wide, 1, pen.clip, (tt_stop){el->id, -1, 'n'});
  }
}

static void tt_edge(tt_window *win, const tt_worn *worn, tt_pen line, int x, int y, int w, int h) {
  line.ink = tt_color(win, worn->edge, 0.5, 0.5);
  if (win->paper < 0 && !worn->fill) line.ink = tt_case_is(worn->edge, "Tint") || tt_case_is(worn->edge, "Accent") || tt_case_is(worn->edge, "Alert") ? line.ink : TT_NONE;
  if (line.ink < 0) line.ink = TT_AUTO;
  tt_box(win, line, x, y, w, h, worn->round);
}
static void tt_draw(tt_window *win, tt_el *el, tt_pen pen) {
  const tt_worn worn = el->worn;
  int x = el->x, y = el->y, w = el->w, h = el->h;
  tt_clip clip = tt_both(el->clip, pen.clip);
  if (el->kind == TT_ROOT) return tt_draw_in(win, el, pen);
  if (y >= clip.bottom || y + h <= clip.top || x >= clip.right || x + w <= clip.left) return;
  pen.clip = tt_both(clip, (tt_clip){x, y, x + w, y + h});
  if (worn.fill && el->kind != TT_MENU) tt_paint(win, worn.fill, x, y, w, h, pen.clip);
  if (worn.edge && el->kind != TT_MENU && w > 1 && h > 1) {
    tt_edge(win, &worn, pen, x, y, w, h);
  }
  int edge = worn.edge && el->kind != TT_MENU ? 1 : 0, left = x + edge + worn.across, top = y + edge + worn.down, inner = tt_most(w - 2 * (edge + worn.across), 1), tall = tt_most(h - 2 * (edge + worn.down), 0);
  if (el->kind == TT_MENU) left = x, top = y, inner = w, tall = h;
  pen.ink = tt_ink(win, &worn, 0.5, 0.5, tt_under(win, tt_most(left, pen.clip.left), tt_most(top, pen.clip.top), pen.clip));
  pen.marks = 0;
  if (worn.bold) pen.marks |= TT_BOLD;
  if (worn.ink && pen.ink == TT_NONE && tt_case_is(worn.ink, "Soft")) pen.marks |= TT_FAINT;
  text *label = tt_words(el->holds, "label");
  tt_stop stop = {el->id, -1, 'p'};
  bool on = win->focus.id == el->id;
  switch (el->kind) {
    case TT_WORDS: case TT_PROSE: tt_draw_words(win, el, pen, left, top, inner); break;
    case TT_READOUT: {
      text *words = tt_words(el->holds, "words");
      int at = tt_print(win, pen, tt_write(win, pen, left, top, label, 0, label->size), top, ": ");
      pen.marks |= TT_BOLD;
      if (tall > 1) at = left, top++;
      tt_write(win, pen, at, top, words, 0, words->size);
      break;
    }
    case TT_BUTTON: case TT_PICKER:
      if (tt_case_is(tt_get(el->holds, "tone"), "Strong") || tt_case_is(tt_get(el->holds, "tone"), "Danger")) pen.marks |= TT_BOLD;
      if (el->kind == TT_PICKER) stop.what = 'l';
      tt_pressable(win, pen, left, top + (tall - 1) / 2, inner, label, el->kind == TT_PICKER ? " …" : "", stop);
      break;
    case TT_MENU: stop.what = 'm', tt_pressable(win, pen, left, top, inner, label, el->open ? " ▴" : " ▾", stop); break;
    case TT_TOGGLE:
      if (on) pen.marks |= TT_TURNED;
      tt_write(win, pen, tt_print(win, pen, left, top, tt_selected(el) ? "[x] " : "[ ] "), top, label, 0, label->size);
      tt_hits(win, x, y, w, h, pen.clip, stop);
      break;
    case TT_FIELD: tt_draw_field(win, el, pen, left, top, inner); break;
    case TT_SLIDER: {
      double least = tt_get(el->holds, "least")->number, most = tt_get(el->holds, "most")->number;
      text *said = tt_number(el->value);
      tt_pen name = pen;
      if (on) name.marks |= TT_TURNED;
      int at = tt_write(win, name, left, top, label, 0, label->size) + 1, end = left + inner - tt_most(said->size, 4) - 1;
      stop.what = 's';
      if (end - at > 2) tt_bar(win, pen, at, top, end - at, most > least ? (el->value - least) / (most - least) : 0, true), tt_hits(win, at, top, end - at, 1, pen.clip, stop);
      tt_write(win, pen, end + 1, top, said, 0, said->size);
      drop(said);
      break;
    }
    case TT_PROGRESS: {
      const tt_value *part = tt_get(el->holds, "part");
      if (part->kind == 'n') {
        static const char *turns[] = {"⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"};
        tt_write(win, pen, tt_print(win, pen, left, top, turns[win->moment % 10]) + 1, top, label, 0, label->size);
        break;
      }
      char said[16];
      snprintf(said, sizeof said, "%d%%", (int)((part->number < 0 ? 0 : part->number > 1 ? 1 : part->number) * 100 + 0.5));
      int at = tt_write(win, pen, left, top, label, 0, label->size) + 1, end = tt_least(left + inner - 5, at + 40);
      if (end - at > 2) tt_bar(win, pen, at, top, end - at, part->number, false);
      else end = at - 1;
      tt_print(win, pen, end + 1, top, said);
      break;
    }
    case TT_PAGE: {
      int row = top - el->scroll;
      tt_pen within = pen;
      within.clip = tt_both(pen.clip, (tt_clip){left, top, left + inner, top + tall});
      if (tt_yes(el->holds, "back")) {
        tt_stop back = {el->id, -1, 'b'};
        tt_pen own = within;
        if (tt_same_stop(win->focus, back)) own.marks |= TT_TURNED;
        tt_print(win, own, left, row, "← Back");
        tt_hits(win, left, row++, 6, 1, within.clip, back);
      }
      text *title = tt_words(el->holds, "title");
      tt_pen own = within;
      own.marks |= TT_BOLD;
      tt_write(win, own, left, row, title, 0, title->size);
      tt_draw_in(win, el, pen);
      tt_draw_scroll(win, el, pen, left, top, inner, tall);
      break;
    }
    case TT_SHEET: {
      text *title = tt_words(el->holds, "title");
      tt_pen own = pen;
      own.marks |= TT_BOLD;
      own.clip = tt_both(pen.clip, (tt_clip){x + 1, y, x + w - 1, y + h});
      if (title->size) tt_print(win, own, tt_write(win, own, tt_print(win, own, x + 2, y, " "), y, title, 0, title->size), y, " ");
      if (tt_yes(el->holds, "close")) {
        static struct { head head; int64_t size, room; char at[6]; } close = {{0}, 5, 5, "Close"};
        tt_pressable(win, pen, x + w - 11, y + h - 1, 9, (text *)&close, "", (tt_stop){el->id, -1, 'b'});
      }
      tt_draw_in(win, el, pen);
      tt_draw_scroll(win, el, pen, left, top, inner, tall);
      break;
    }
    case TT_POPUP:
      tt_draw_in(win, el, pen);
      tt_draw_scroll(win, el, pen, left, top, inner, tall);
      break;
    case TT_SCROLL: case TT_FEED:
      tt_draw_in(win, el, pen);
      tt_draw_scroll(win, el, pen, left, top, inner, tall);
      if (on && el->content <= el->view) tt_glyph(win, pen, x + w - 1, y, "▪", 3, 1, false);
      break;
    case TT_TILE:
      tt_hits(win, x, y, w, h, pen.clip, stop);
      if (!el->count) tt_write(win, pen, left, top, label, 0, label->size);
      tt_draw_in(win, el, pen);
      if (tt_selected(el) || on) {
        pen.ink = on ? TT_AUTO : win->paper < 0 && !worn.fill ? TT_NONE : (win->is_dark ? win->dark : win->light)[3];
        pen.marks = on ? TT_TURNED : TT_BOLD;
        for (int i = 0; i < h; i++) tt_glyph(win, pen, x, y + i, on && i == 0 ? "▸" : tt_selected(el) ? i == 0 && !on ? "●" : "┃" : " ", tt_selected(el) || (on && i == 0) ? 3 : 1, 1, false);
      }
      break;
    case TT_DRAG: case TT_LANDING:
      stop.what = el->kind == TT_DRAG ? 'd' : 'l';
      if (el->kind == TT_DRAG || tt_yes(el->holds, "takes")) tt_hits(win, x, y, w, h, pen.clip, stop);
      tt_draw_in(win, el, pen);
      if (on || (el->kind == TT_LANDING && el->open)) {
        for (int row = tt_most(y, pen.clip.top); row < tt_least(y + h, pen.clip.bottom); row++)
          for (int at = tt_most(x, pen.clip.left); at < tt_least(x + w, pen.clip.right); at++) tt_at(win, at, row)->marks |= TT_TURNED;
      }
      break;
    case TT_PICTURE: case TT_VIDEO: tt_draw_picture(win, el, pen, left, top, inner, tall); break;
    case TT_DRAWING: tt_draw_drawing(win, el, pen, left, top, inner, tall); break;
    default: tt_draw_in(win, el, pen);
  }
}

/* ---- Pictures and drawings ---- */

typedef struct { double x, y; } tt_dot;
typedef struct { int w, h, *color; } tt_canvas;
enum { TT_OWN = -3 };

static int tt_picture_wide(tt_el *el, int room) {
  const tt_pixels its = tt_pixels_of(tt_get(el->holds, "from")), *it = &its;
  int label = tt_widest(tt_words(el->holds, "label"));
  return it->w ? tt_most(tt_least((it->w + 4) / 8, room), tt_least(label, room)) : label + 2;
}
static int tt_picture_tall(tt_el *el, int wide) {
  const tt_pixels its = tt_pixels_of(tt_get(el->holds, "from")), *it = &its;
  if (!it->w) return 1;
  int own = tt_least(tt_most((it->w + 4) / 8, 1), wide);
  return tt_most((int)((double)own * it->h / it->w / 2 + 0.5), 1) + 1;
}
/* Colored halves of a cell, one above the other, with the label under them. */
static void tt_draw_picture(tt_window *win, tt_el *el, tt_pen pen, int x, int y, int w, int h) {
  const tt_pixels its = tt_pixels_of(tt_get(el->holds, "from")), *it = &its;
  text *label = tt_words(el->holds, "label");
  if (!it->w) {
    tt_write(win, pen, tt_print(win, pen, x, y, "▧ "), y, label, 0, label->size);
    return;
  }
  int rows = h > 1 ? h - 1 : h;
  double scale = tt_most(it->w, 1) / (double)w, down = it->h / (double)(rows * 2);
  /* A picture given another shape is cut and not stretched. */
  double both = scale < down ? scale : down, left = (it->w - both * w) / 2, top = (it->h - both * rows * 2) / 2;
  for (int row = 0; row < rows; row++)
    for (int at = 0; at < w; at++) {
      int half[2];
      for (int i = 0; i < 2; i++) half[i] = tt_pixel(it, left + at * both, top + (row * 2 + i) * both, both);
      if (y + row < pen.clip.top || y + row >= pen.clip.bottom || x + at < pen.clip.left || x + at >= pen.clip.right) continue;
      tt_pen own = pen;
      own.marks = 0;
      if (half[0] < 0 && half[1] < 0) continue;
      bool lower = half[0] < 0;
      own.ink = lower ? half[1] : half[0];
      if (!lower && half[1] >= 0) tt_at(win, x + at, y + row)->fill = half[1];
      tt_glyph(win, own, x + at, y + row, lower ? "▄" : "▀", 3, 1, false);
    }
  if (h > 1) pen.marks |= TT_FAINT, tt_write(win, pen, x, y + rows, label, 0, label->size);
}

static void tt_dab(tt_canvas *on, double x, double y, double wide, int color) {
  int left = (int)floor((x - wide / 2) / 4), right = (int)floor((x + wide / 2) / 4), top = (int)floor((y - wide / 2) / 8), end = (int)floor((y + wide / 2) / 8);
  for (int row = top; row <= end; row++)
    for (int at = left; at <= right; at++) {
      double across = at * 4 + 2 - x, down = row * 8 + 4 - y;
      bool own = at == (int)floor(x / 4) && row == (int)floor(y / 8);
      if ((own || across * across + down * down <= wide * wide / 4) && at >= 0 && row >= 0 && at < on->w && row < on->h) on->color[row * on->w + at] = color;
    }
}
static void tt_stroke(tt_canvas *on, const tt_dot *dots, int count, double wide, int color) {
  for (int i = 0; i + 1 < count; i++) {
    double across = dots[i + 1].x - dots[i].x, down = dots[i + 1].y - dots[i].y, far = hypot(across, down);
    int steps = far > 40000 ? 20000 : (int)(far / 2) + 1;
    for (int at = 0; at <= steps; at++) tt_dab(on, dots[i].x + across * at / steps, dots[i].y + down * at / steps, wide, color);
  }
}
static void tt_fill_dots(tt_window *win, tt_canvas *on, const tt_dot *dots, int count, const tt_value *paint, int color) {
  double left = 1e9, top = 1e9, right = -1e9, end = -1e9;
  for (int i = 0; i < count; i++) left = fmin(left, dots[i].x), right = fmax(right, dots[i].x), top = fmin(top, dots[i].y), end = fmax(end, dots[i].y);
  for (int row = tt_most((int)fmax(top / 8 - 1, -1), 0); row < on->h && row * 8 <= end; row++)
    for (int at = tt_most((int)fmax(left / 4 - 1, -1), 0); at < on->w && at * 4 <= right; at++) {
      double x = at * 4 + 2, y = row * 8 + 4;
      int turns = 0;
      for (int i = 0; i < count; i++) {
        tt_dot a = dots[i], b = dots[(i + 1) % count];
        if ((a.y <= y) != (b.y <= y) && x < a.x + (y - a.y) * (b.x - a.x) / (b.y - a.y)) turns += a.y <= y ? 1 : -1;
      }
      if (turns) on->color[row * on->w + at] = paint ? tt_color(win, paint, (x - left) / fmax(right - left, 1), (y - top) / fmax(end - top, 1)) : color;
    }
}
static double tt_num(const tt_value *it, const char *name) { return tt_get(it, name)->number; }

typedef struct { tt_window *win; tt_el *el; tt_canvas *on; tt_pen pen; int x, y, spots; tt_clip bounds; bool letters; } tt_sketch;
static void tt_shapes(tt_sketch *to, const tt_value *shapes, tt_worn worn, double dx, double dy) {
  tt_window *win = to->win;
  for (int i = 0; i < shapes->count; i++) {
    const tt_value *it;
    const text *kind = tt_case(&shapes->in[i], &it);
    if (tt_is(kind, "Painted")) {
      tt_worn inner = worn;
      inner.shift_x = inner.shift_y = 0;
      tt_wear(win, to->el, tt_get(it, "look"), to->el->worn_frame, &inner);
      double across = 0, down = 0;
      const tt_value *look = tt_get(it, "look");
      for (int t = 0; t < look->count; t++) {
        const tt_value *holds;
        if (tt_is(tt_case(&look->in[t], &holds), "Shift")) across = tt_num(holds, "across"), down = tt_num(holds, "down");
      }
      if (!inner.hidden) tt_shapes(to, tt_get(it, "shapes"), inner, dx + across, dy + down);
      continue;
    }
    if (tt_is(kind, "Part") || tt_is(kind, "Spot")) {
      bool spot = tt_is(kind, "Spot");
      tt_clip before = to->bounds;
      if (spot) to->bounds = (tt_clip){1 << 20, 1 << 20, -(1 << 20), -(1 << 20)};
      int number = spot ? to->spots++ : 0;
      tt_shapes(to, tt_get(it, "shapes"), worn, dx, dy);
      if (spot && to->letters) {
        tt_clip own = to->bounds;
        tt_stop stop = {to->el->id, number, 'p'};
        tt_hits(win, to->x + own.left, to->y + own.top, own.right - own.left, own.bottom - own.top, to->pen.clip, stop);
        if (tt_same_stop(win->focus, stop))
          for (int row = tt_most(to->y + own.top, to->pen.clip.top); row < tt_least(to->y + own.bottom, to->pen.clip.bottom); row++)
            for (int at = tt_most(to->x + own.left, to->pen.clip.left); at < tt_least(to->x + own.right, to->pen.clip.right); at++) tt_at(win, at, row)->marks |= TT_TURNED;
      }
      if (spot) to->bounds = before;
      continue;
    }
    int ink = worn.ink ? tt_color(win, worn.ink, 0.5, 0.5) : TT_NONE;
    if (tt_is(kind, "Letters")) {
      text *words = tt_words(it, "words");
      const tt_value *place = tt_get(it, "place");
      int wide = tt_widest(words), align = tt_align(tt_get(it, "anchor"));
      int column = (int)floor((tt_num(place, "across") + dx) / 8 + (align == TT_MIDDLE ? 0.5 : 0.01)) - (align == TT_MIDDLE ? (wide + 1) / 2 : align == TT_END ? wide : 0), row = (int)floor((tt_num(place, "down") + dy - 4) / 16);
      to->bounds = (tt_clip){tt_least(to->bounds.left, column), tt_least(to->bounds.top, row), tt_most(to->bounds.right, column + wide), tt_most(to->bounds.bottom, row + 1)};
      if (!to->letters) continue;
      tt_pen pen = to->pen;
      pen.ink = worn.ink ? ink : TT_AUTO, pen.marks = worn.bold ? TT_BOLD : 0;
      tt_write(win, pen, to->x + column, to->y + row, words, 0, words->size);
      continue;
    }
    tt_dot *dots = 0;
    int count = 0, room = 0;
    bool closed = true;
#define DOT(across, down) do { if (count == room) dots = room_for(dots, sizeof *dots, room = room ? room * 2 : 40, 0); dots[count++] = (tt_dot){(across) + dx, (down) + dy}; } while (0)
    if (tt_is(kind, "Line")) {
      const tt_value *from = tt_get(it, "from"), *end = tt_get(it, "end");
      DOT(tt_num(from, "across"), tt_num(from, "down"));
      DOT(tt_num(end, "across"), tt_num(end, "down"));
      closed = false;
    } else if (tt_is(kind, "Path")) {
      const tt_value *from = tt_get(it, "from"), *legs = tt_get(it, "legs");
      tt_dot at = {tt_num(from, "across"), tt_num(from, "down")};
      DOT(at.x, at.y);
      for (int l = 0; l < legs->count; l++) {
        const tt_value *leg;
        bool curve = tt_is(tt_case(&legs->in[l], &leg), "Curve");
        tt_dot end = {tt_num(tt_get(leg, "end"), "across"), tt_num(tt_get(leg, "end"), "down")};
        if (curve) {
          tt_dot b = {tt_num(tt_get(leg, "by"), "across"), tt_num(tt_get(leg, "by"), "down")}, c = {tt_num(tt_get(leg, "then"), "across"), tt_num(tt_get(leg, "then"), "down")};
          for (int s = 1; s < 16; s++) {
            double t = s / 16.0, u = 1 - t;
            DOT(u * u * u * at.x + 3 * u * u * t * b.x + 3 * u * t * t * c.x + t * t * t * end.x, u * u * u * at.y + 3 * u * u * t * b.y + 3 * u * t * t * c.y + t * t * t * end.y);
          }
        }
        DOT(end.x, end.y);
        at = end;
      }
      closed = tt_yes(it, "closed");
    } else {
      double left = tt_num(it, "left"), top = tt_num(it, "top"), wide = tt_num(it, "wide"), tall = tt_num(it, "tall");
      if (tt_is(kind, "Oval")) {
        for (int s = 0; s < 40; s++) DOT(left + wide / 2 + cos(s * 0.157079632679) * wide / 2, top + tall / 2 + sin(s * 0.157079632679) * tall / 2);
      } else {
        DOT(left, top);
        DOT(left + wide, top);
        DOT(left + wide, top + tall);
        DOT(left, top + tall);
      }
      if (tt_is(kind, "Image") && !to->letters) {
        const tt_pixels its = tt_pixels_of(tt_get(it, "from")), *from = &its;
        for (int row = 0; from->w && row < to->on->h; row++)
          for (int at = 0; at < to->on->w; at++) {
            double x = (at * 4 + 2 - left - dx) / wide, y = (row * 8 + 4 - top - dy) / tall;
            int color = x < 0 || y < 0 || x >= 1 || y >= 1 ? -1 : tt_pixel(from, x * from->w, y * from->h, 4 / wide * from->w);
            if (color >= 0) to->on->color[row * to->on->w + at] = color;
          }
      }
    }
    for (int d = 0; d < count; d++)
      to->bounds = (tt_clip){tt_least(to->bounds.left, (int)floor(dots[d].x / 8)), tt_least(to->bounds.top, (int)floor(dots[d].y / 16)), tt_most(to->bounds.right, (int)ceil(dots[d].x / 8)), tt_most(to->bounds.bottom, (int)ceil(dots[d].y / 16))};
    if (!to->letters && !tt_is(kind, "Image")) {
      bool line = tt_is(kind, "Line"), thin = line || (!closed && !worn.fill);
      if (worn.fill && !line) tt_fill_dots(win, to->on, dots, count, worn.fill, 0);
      else if (!worn.edge && !thin) tt_fill_dots(win, to->on, dots, count, 0, TT_OWN);
      if (worn.edge || thin) {
        int color = worn.edge ? tt_color(win, worn.edge, 0.5, 0.5) : TT_OWN;
        if (closed && !line && count) DOT(dots[0].x - dx, dots[0].y - dy);
        tt_stroke(to->on, dots, count, worn.edge ? worn.edge_wide : 1, color);
      }
    }
    free(dots);
#undef DOT
  }
}
/* @spec TERM-030, DRAW-001 */
static void tt_draw_drawing(tt_window *win, tt_el *el, tt_pen pen, int x, int y, int w, int h) {
  static const char *const glyphs[] = {" ", "▘", "▝", "▀", "▖", "▌", "▞", "▛", "▗", "▚", "▐", "▜", "▄", "▙", "▟", "█"};
  tt_canvas on = {w * 2, h * 2, room_for(0, sizeof(int), (int64_t)w * h * 4 + 1, 0)};
  for (int i = 0; i < on.w * on.h; i++) on.color[i] = TT_NONE;
  tt_worn worn = {.wide = -1, .tall = -1, .ink = el->worn.ink, .bold = el->worn.bold};
  tt_sketch to = {win, el, &on, pen, x, y, 0, {0}, false};
  tt_shapes(&to, tt_get(el->holds, "shapes"), worn, 0, 0);
  for (int row = tt_most(y, pen.clip.top); row < tt_least(y + h, pen.clip.bottom); row++)
    for (int at = tt_most(x, pen.clip.left); at < tt_least(x + w, pen.clip.right); at++) {
      int four[4], under = TT_NONE, over = TT_NONE, most = 0, mask = 0;
      bool open = false;
      for (int i = 0; i < 4; i++) four[i] = on.color[((row - y) * 2 + i / 2) * on.w + (at - x) * 2 + i % 2], open |= four[i] == TT_NONE;
      for (int i = 0; i < 4; i++) {
        int same = 0;
        for (int j = 0; j < 4; j++) same += four[j] == four[i];
        if (four[i] != TT_NONE && same > most) most = same, over = four[i];
      }
      if (!most) continue;
      /* A cell has two colors at most, so the one that covers less is ink. */
      if (!open && over != TT_OWN) {
        under = over, over = TT_NONE;
        for (int i = 0; i < 4; i++)
          if (four[i] != under) over = four[i];
      } else if (!open)
        for (int i = 0; i < 4; i++)
          if (four[i] != TT_OWN) under = four[i];
      for (int i = 0; i < 4; i++) mask |= (four[i] != under && !(open && four[i] == TT_NONE)) << i;
      if (under != TT_NONE) tt_at(win, at, row)->fill = under;
      tt_pen own = pen;
      own.marks = 0;
      own.ink = over == TT_OWN ? TT_AUTO : over;
      tt_glyph(win, own, at, row, glyphs[mask], strlen(glyphs[mask]), 1, false);
    }
  to.letters = true, to.spots = 0;
  tt_shapes(&to, tt_get(el->holds, "shapes"), worn, 0, 0);
  free(on.color);
}
static const text *tt_spot(const tt_value *shapes, int *left) {
  for (int i = 0; i < shapes->count; i++) {
    const tt_value *it;
    const text *kind = tt_case(&shapes->in[i], &it);
    if (tt_is(kind, "Spot") && (*left)-- == 0) return tt_words(it, "label");
    const text *found = tt_is(kind, "Spot") || tt_is(kind, "Part") || tt_is(kind, "Painted") ? tt_spot(tt_get(it, "shapes"), left) : 0;
    if (found) return found;
  }
  return 0;
}

/* ---- What the keyboard can be on ---- */

static void tt_stop_at(tt_window *win, tt_el *el, int part, char what) {
  win->stops = room_for(win->stops, sizeof(tt_stop), win->stop_count + 1, 0);
  win->stops[win->stop_count++] = (tt_stop){el->id, part, what};
}
static void tt_stops_in(tt_window *win, tt_el *el);
static void tt_stops_of(tt_window *win, tt_el *el) {
  if (!tt_there(win, el, el->worn_frame) && !tt_floats(el)) return;
  switch (el->kind) {
    case TT_BUTTON: case TT_TOGGLE: case TT_TILE: tt_stop_at(win, el, -1, 'p'); return;
    case TT_PICKER: tt_stop_at(win, el, -1, 'l'); return;
    case TT_FIELD: tt_stop_at(win, el, -1, 'f'); return;
    case TT_SLIDER: tt_stop_at(win, el, -1, 's'); return;
    case TT_MENU: tt_stop_at(win, el, -1, 'm'); return;
    case TT_PROSE: {
      const tt_value *parts = tt_get(el->holds, "parts");
      for (int i = 0; i < parts->count; i++)
        if (tt_case_is(&parts->in[i], "Link")) tt_stop_at(win, el, i, 'p');
      return;
    }
    case TT_DRAWING:
      for (int i = 0;; i++) {
        int left = i;
        if (!tt_spot(tt_get(el->holds, "shapes"), &left)) return;
        tt_stop_at(win, el, i, 'p');
      }
    case TT_PAGE: if (tt_yes(el->holds, "back")) tt_stop_at(win, el, -1, 'b'); break;
    case TT_SCROLL: case TT_FEED: if (el->content > el->view || el->content_wide > el->w) tt_stop_at(win, el, -1, 'r'); break;
    case TT_DRAG: tt_stop_at(win, el, -1, 'd'); break;
    case TT_LANDING: if (tt_yes(el->holds, "takes")) tt_stop_at(win, el, -1, 'l'); break;
    default: break;
  }
  tt_stops_in(win, el);
}
static void tt_stops_in(tt_window *win, tt_el *el) {
  for (int i = 0; i < el->count; i++) tt_stops_of(win, el->in[i]);
}
static bool tt_shown(tt_window *win, tt_el *el) {
  for (tt_el *up = el; up->kind != TT_ROOT; up = up->up) {
    if (!up->up || up->worn.hidden) return false;
    if (up->up->kind == TT_MENU && !up->up->open) return false;
  }
  return true;
}
/* What a popup stands beside: the element before it. */
static tt_el *tt_block(const tt_el *popup) {
  for (int i = 1; popup->up && i < popup->up->count; i++)
    if (popup->up->in[i] == popup) return popup->up->in[i - 1];
  return 0;
}
/* Finds what can be reached now, and gives the keyboard to something where it has none.
   Says whether that changed. */
static bool tt_settle_focus(tt_window *win) {
  tt_stop before = win->focus;
  int modal = win->modal ? win->modal->id : 0;
  tt_el *menu = win->menu ? tt_find(win, win->menu) : 0;
  if (win->menu && !(menu && menu->open && tt_shown(win, menu))) win->menu = 0, menu = 0;
  win->stop_count = 0;
  if (menu) tt_stops_in(win, menu);
  else tt_stops_in(win, win->modal ? win->modal : &win->root);
  if (!menu && win->modal && tt_yes(win->modal->holds, "close")) tt_stop_at(win, win->modal, -1, 'b');
  if (modal != win->before_modal) {
    if (!win->before_modal) win->before = win->focus;
    win->focus = modal ? (tt_stop){0} : win->before;
    win->before_modal = modal;
    if (modal) win->stop_at = 0;
  }
  for (int i = 0; i < win->stop_count; i++)
    if (tt_same_stop(win->stops[i], win->focus)) {
      /* A popup that closes with the keyboard in it gives it back to its block. @spec PLACE-026 */
      tt_el *popup = tt_find(win, win->focus.id), *block;
      while (popup && popup->kind != TT_POPUP) popup = popup->up;
      win->home = (tt_stop){0};
      if (popup && (block = tt_block(popup)))
        for (int j = win->stop_count - 1; j >= 0; j--)
          for (tt_el *up = tt_find(win, win->stops[j].id); up; up = up->up)
            if (up == block) win->home = win->stops[j];
      return win->stop_at = i, !tt_same_stop(before, win->focus);
    }
  bool had = win->focus.id;
  for (int i = 0; i < win->stop_count && win->home.id; i++)
    if (tt_same_stop(win->stops[i], win->home)) return win->focus = win->home, win->home = (tt_stop){0}, win->stop_at = i, true;
  win->focus = (tt_stop){0};
  for (int i = 0; i < win->stop_count && !win->focus.id; i++)
    if (win->stops[i].what == 'f' && !menu) win->focus = win->stops[win->stop_at = i];
  if (!win->focus.id && win->stop_count && (had || modal || menu)) win->focus = win->stops[win->stop_at = tt_most(tt_least(win->stop_at, win->stop_count - 1), 0)];
  return !tt_same_stop(before, win->focus);
}

/* ---- The bottom line ---- */

static text *tt_keys(const tt_value *keys) {
  static const char *const names[][2] = {{"ArrowLeft", "←"}, {"ArrowRight", "→"}, {"ArrowUp", "↑"}, {"ArrowDown", "↓"}, {"EnterKey", "Enter"}, {"Escape", "Esc"}, {"Delete", "Del"}, {"EndKey", "End"}, {"PageUp", "PgUp"}, {"PageDown", "PgDn"}};
  static const char *const holding[][2] = {{"ControlKey", "Ctrl+"}, {"AltKey", "Alt+"}, {"CommandKey", "Ctrl+"}, {"ShiftKey", "Shift+"}};
  text *made = text_room(16);
  for (int h = 0; h < 4; h++)
    for (int i = 0; i < keys->count; i++)
      if (tt_case_is(&keys->in[i], holding[h][0])) made = text_say(made, holding[h][1]);
  for (int i = 0; i < keys->count; i++) {
    const tt_value *holds;
    const text *name = tt_case(&keys->in[i], &holds);
    const char *said = 0;
    for (int h = 0; h < 4; h++)
      if (tt_is(name, holding[h][0])) said = "";
    for (int n = 0; n < 10; n++)
      if (tt_is(name, names[n][0])) said = names[n][1];
    if (said) made = text_say(made, said);
    else if (tt_is(name, "Character")) {
      text *letter = tt_words(holds, "letter");
      made = letter->size == 1 && made->size && letter->at[0] >= 'a' && letter->at[0] <= 'z' ? text_put(made, (char[]){letter->at[0] - 32}, 1) : text_add(made, letter);
    } else if (tt_is(name, "Numbered")) made = text_add_int(text_say(made, "F"), (int64_t)tt_num(holds, "number"));
    else made = text_put(made, name->at, name->size);
  }
  return made;
}
/* The words of a hint about what the keyboard is on. */
static text *tt_hint(tt_window *win) {
  for (tt_el *el = win->focus.id ? tt_find(win, win->focus.id) : 0; el && el->up; el = el->up)
    for (int i = 0; i + 1 < el->up->count; i++)
      if (el->up->in[i] == el && el->up->in[i + 1]->kind == TT_HINT) return tt_words(el->up->in[i + 1]->holds, "words");
  return 0;
}
static bool tt_has_shortcut(tt_window *win) {
  for (int i = 0; i < win->count; i++)
    if (win->all[i]->kind == TT_SHORTCUT && win->all[i]->up) return true;
  return false;
}
/* What the program says about the last thing done, and one line of hints and keys. Gives
   the rows they take, and draws them from this row on if it is not below 0.
   @spec TERM-046 */
static int tt_draw_bottom(tt_window *win, int y) {
  int rows = 0;
  tt_pen pen = {{0, 0, win->columns, win->rows}, TT_AUTO, 0};
  if (win->notice) {
    tt_lines lines = {0};
    tt_wrap(win->notice, tt_most(win->columns - 4, 1), &lines);
    int count = tt_least(lines.count, 5);
    pen.marks = TT_TURNED;
    for (int i = 0; y >= 0 && i < count; i++) {
      for (int at = 0; at < win->columns; at++) tt_glyph(win, pen, at, y + i, " ", 1, 1, false);
      tt_print(win, pen, 1, y + i, i ? "  " : "! ");
      tt_write(win, pen, 3, y + i, win->notice, lines.at[i].from, lines.at[i].end);
    }
    rows += count, pen.marks = 0;
    free(lines.at);
  }
  text *hint = tt_hint(win);
  if (!win->finds && !hint && !tt_has_shortcut(win)) return rows;
  if (y < 0) return rows + 1;
  int at = 1, line = y + rows;
  if (win->finds) {
    at = tt_write(win, pen, tt_print(win, pen, at, line, "Find: "), line, win->finds, 0, win->finds->size);
    win->cursor_x = tt_least(at, win->columns - 1), win->cursor_y = line;
    if (win->finds->size && !win->found) pen.marks = TT_FAINT, tt_print(win, pen, at + 2, line, "(not here)");
    return rows + 1;
  }
  if (hint) at = tt_write(win, pen, at, line, hint, 0, hint->size) + 3;
  for (int i = 0; i < win->count; i++) {
    tt_el *el = win->all[i];
    if (el->kind != TT_SHORTCUT || !el->up) continue;
    text *keys = tt_keys(tt_get(el->holds, "keys")), *label = tt_words(el->holds, "label");
    int wide = tt_wide_in(keys, 0, keys->size) + 1 + tt_widest(label);
    if (at + wide < win->columns) {
      tt_pen own = pen;
      own.marks = TT_BOLD;
      int from = at;
      at = tt_write(win, own, at, line, keys, 0, keys->size) + 1;
      own.marks = TT_FAINT;
      at = tt_write(win, own, at, line, label, 0, label->size);
      tt_hits(win, from, line, wide, 1, pen.clip, (tt_stop){el->id, -1, 'p'});
      at += 3;
    }
    drop(keys);
  }
  return rows + 1;
}

/* ---- The whole ---- */

static void tt_blank(tt_window *win, int x, int y, int w, int h) {
  tt_clip whole = {0, 0, win->columns, win->rows};
  tt_pen pen = {whole, TT_NONE, 0};
  for (int row = tt_most(y, 0); row < tt_least(y + h, win->rows); row++)
    for (int at = tt_most(x, 0); at < tt_least(x + w, win->columns); at++) tt_glyph(win, pen, at, row, " ", 1, 1, false), tt_at(win, at, row)->fill = TT_NONE;
}
static bool tt_page_in(tt_window *win, tt_el *el) {
  for (int i = 0; i < el->count; i++)
    if (el->in[i]->kind == TT_PAGE || (el->in[i]->kind == TT_ROOM && tt_page_in(win, el->in[i]))) return true;
  return false;
}
static int64_t tt_report(tt_window *win, const char *what, int id, const char *more) {
  if (!win->hears) return 0;
  char start[80];
  text *line = text_say(text_room(96), "{\"count\":");
  line = text_say(text_add_int(line, ++win->told), ",\"what\":{\"");
  snprintf(start, sizeof start, id ? "%s\":{\"element\":%d" : "%s\":{%.0d", what, id);
  line = text_say(text_say(text_say(line, start), more), "}}}");
  win->hears(win->to, line);
  return win->told;
}
static void tt_measure(tt_window *win) {
  win->turn++;
  win->modal = 0;
  for (int i = 0; i < win->count; i++)
    if (win->all[i]->kind == TT_SHEET && win->all[i]->up && tt_shown(win, win->all[i])) win->modal = win->all[i];
}
/* The room that is kept at each edge for what is pinned there: at the top, the foot, the
   start and the end.
   @spec PLACE-011 */
static bool tt_pinned(tt_window *win, tt_el *el) { return el->up && tt_dress(win, el, win->columns)->pinned && !el->worn.hidden && tt_shown(win, el); }
static void tt_pins(tt_window *win, int *kept) {
  memset(kept, 0, 5 * sizeof *kept);
  for (int turn = 0; turn < 2; turn++)
    for (int i = 0; i < win->count; i++) {
      tt_el *el = win->all[i];
      if (!tt_pinned(win, el) || (el->worn.pinned > 2) != turn) continue;
      int wide = tt_wide(win, el, win->columns, win->columns), side = el->worn.pinned;
      if (side < 3 && el->worn.wide < 0) wide = win->columns;
      kept[side] = tt_most(kept[side], side < 3 ? tt_tall(win, el, wide, win->columns) : wide);
    }
}
/* @spec PLACE-010 */
static void tt_pin(tt_window *win, const int *kept, int rows) {
  for (int i = 0; i < win->count; i++) {
    tt_el *el = win->all[i];
    if (!tt_pinned(win, el)) continue;
    int side = el->worn.pinned, wide = side < 3 && el->worn.wide < 0 ? win->columns : tt_wide(win, el, win->columns, win->columns);
    int tall = side < 3 ? tt_tall(win, el, wide, win->columns) : tt_most(rows - kept[1] - kept[2], 1);
    int x = side < 3 ? (win->columns - wide) / 2 : side == 3 ? 0 : win->columns - wide, y = side == 1 ? 0 : side == 2 ? rows - tall : kept[1];
    tt_place(win, el, x, y, wide, tall, win->columns, (tt_clip){0, 0, win->columns, rows});
  }
}
/* Puts a popup beside its block, on the other side where only that has the room.
   @spec PLACE-024, PLACE-025 */
static void tt_set_beside(tt_window *win, tt_el *el, int rows) {
  tt_el *block = tt_block(el);
  tt_clip about = {win->columns, rows, 0, 0};
  el->w = el->h = 0;
  if (!block) return;
  if (block->kind != TT_ROOM) about = (tt_clip){block->x, block->y, block->x + block->w, block->y + block->h};
  for (int i = 0; block->kind == TT_ROOM && i < block->count; i++) {
    tt_el *one = block->in[i];
    if (tt_there(win, one, one->worn_frame)) about = (tt_clip){tt_least(about.left, one->x), tt_least(about.top, one->y), tt_most(about.right, one->x + one->w), tt_most(about.bottom, one->y + one->h)};
  }
  tt_clip seen = tt_both(about, block->clip);
  if (seen.left >= seen.right || seen.top >= seen.bottom) return;
  const tt_value *side = tt_get(el->holds, "side");
  int align = tt_align(tt_get(el->holds, "align")), beside = about.right - about.left, high = about.bottom - about.top;
  bool aside = tt_case_is(side, "Start") || tt_case_is(side, "End"), before = tt_case_is(side, "Start") || tt_case_is(side, "Top");
  int wide = tt_wide(win, el, win->columns, win->columns);
  if (!aside && align == TT_STRETCH) wide = tt_least(tt_most(wide, beside), win->columns);
  int tall = tt_least(tt_tall(win, el, wide, win->columns), rows);
  if (aside && align == TT_STRETCH) tall = tt_least(tt_most(tall, high), rows);
  int first = aside ? about.left : about.top, after = aside ? win->columns - about.right : rows - about.bottom, own = aside ? wide : tall;
  if ((before ? first : after) < own && (before ? after : first) > (before ? first : after)) before = !before;
  int along = before ? first - own : aside ? about.right : about.bottom;
  int x = aside ? along : about.left + tt_across(beside, wide, align), y = aside ? about.top + tt_across(high, tall, align) : along;
  tt_place(win, el, tt_most(tt_least(x, win->columns - wide), 0), tt_most(tt_least(y, rows - tall), 0), wide, tall, win->columns, (tt_clip){0, 0, win->columns, rows});
}
/* The rows that a screen with no `Page` needs.
   @spec TERM-012 */
static int tt_need(tt_window *win) {
  tt_measure(win);
  int kept[5];
  tt_pins(win, kept);
  int wide = tt_most(win->columns - kept[3] - kept[4], 1);
  int rows = tt_flow(win, &win->root, tt_way_of(win, &win->root), 0, 0, wide, -1, wide, 0, 0) + kept[1] + kept[2] + tt_draw_bottom(win, -1);
  for (int i = 0; i < win->count; i++)
    if (win->all[i]->kind == TT_POPUP && win->all[i]->up) rows += tt_tall(win, win->all[i], tt_wide(win, win->all[i], win->columns, win->columns), win->columns);
  for (int i = 0; i < win->count; i++)
    if (win->all[i]->kind == TT_SHEET && win->all[i]->up) rows = tt_most(rows, tt_tall(win, win->all[i], tt_least(72, win->columns), win->columns) + 2);
  return rows + (win->menu || (win->focus.what == 'f' && tt_find(win, win->focus.id) && tt_get(tt_find(win, win->focus.id)->holds, "offers")->count) ? 6 : 0);
}
static void tt_lay_out(tt_window *win) {
  tt_measure(win);
  win->whole = tt_page_in(win, &win->root);
  win->bottom = win->measures ? 0 : tt_draw_bottom(win, -1);
  int rows = tt_most(win->rows - win->bottom, 1), kept[5];
  tt_pins(win, kept);
  tt_clip area = {kept[3], kept[1], tt_most(win->columns - kept[4], kept[3] + 1), tt_most(rows - kept[2], kept[1] + 1)};
  win->root.w = area.right - area.left, win->root.h = area.bottom - area.top, win->root.clip = area;
  tt_flow(win, &win->root, tt_way_of(win, &win->root), area.left, area.top, win->root.w, win->root.h, win->root.w, &area, 0);
  tt_pin(win, kept, rows);
  area = (tt_clip){0, 0, win->columns, rows};
  tt_clip whole = {0, 0, win->columns, win->rows};
  for (int i = 0; i < win->count; i++) {
    tt_el *el = win->all[i];
    if (el->kind != TT_SHEET || !el->up || tt_dress(win, el, win->columns)->hidden) continue;
    int wide = el->worn.wide >= 0 ? tt_least(el->worn.wide, win->columns) : tt_least(tt_x(win, 72), tt_most(win->columns - tt_x(win, 4), 4)), tall = tt_least(tt_tall(win, el, wide, win->columns), tt_most(area.bottom - tt_y(win, 2), 3));
    tt_place(win, el, (win->columns - wide) / 2, tt_most((area.bottom - tall) / 2, 0), wide, tall, win->columns, whole);
  }
  for (int i = 0; i < win->count; i++)
    if (win->all[i]->kind == TT_POPUP && win->all[i]->up && !tt_dress(win, win->all[i], win->columns)->hidden && tt_shown(win, win->all[i])) tt_set_beside(win, win->all[i], rows);
}
/* The sheet that an element is in. */
static tt_el *tt_sheet_of(tt_el *el) {
  while (el && el->kind != TT_SHEET) el = el->up;
  return el;
}
/* Draws what is pinned, and the popups over the page, or those of a sheet. */
static void tt_draw_floats(tt_window *win, tt_el *sheet, tt_pen pen) {
  for (int turn = 0; turn < 2; turn++)
    for (int i = 0; i < win->count; i++) {
      tt_el *el = win->all[i];
      if (!el->up || !tt_floats(el) || (el->kind == TT_POPUP) != turn || tt_sheet_of(el) != sheet || !tt_shown(win, el) || !el->w) continue;
      tt_blank(win, el->x, el->y, el->w, el->h);
      tt_hits(win, el->x, el->y, el->w, el->h, pen.clip, (tt_stop){el->id, -1, 'q'});
      tt_draw(win, el, pen);
    }
}
static text *tt_offer(tt_el *el, int at) { return tt_get(el->holds, "offers")->in[at].words; }
static int tt_offers(tt_window *win, tt_el **of) {
  tt_el *el = win->focus.what == 'f' && !win->quits_offers ? tt_find(win, win->focus.id) : 0;
  *of = el;
  return el ? tt_get(el->holds, "offers")->count : 0;
}
static void tt_draw_over(tt_window *win) {
  tt_pen pen = {{0, 0, win->columns, win->rows}, TT_AUTO, 0};
  tt_draw_floats(win, 0, pen);
  for (int i = 0; i < win->count; i++) {
    tt_el *el = win->all[i];
    if (el->kind != TT_SHEET || !el->up || el->worn.hidden || !tt_shown(win, el)) continue;
    win->hit_count = 0;
    tt_blank(win, el->x, el->y, el->w, el->h);
    tt_draw(win, el, pen);
    tt_draw_floats(win, el, pen);
  }
  tt_el *menu = win->menu ? tt_find(win, win->menu) : 0;
  if (menu) {
    /* @spec PLACE-030 */
    tt_way way = {0};
    tt_worn list = tt_boxed(win);
    tt_wear(win, menu, tt_look(win, tt_num(menu->holds, "list")), win->columns, &list), tt_edged(win, &list);
    int in = tt_across_in(&list), wide = 8, line = list.edge ? 1 : 0;
    for (int i = 0; i < menu->count; i++)
      if (tt_there(win, menu->in[i], win->columns)) wide = tt_most(wide, tt_wide(win, menu->in[i], win->columns - in - 2, win->columns));
    if (list.wide >= 0) wide = tt_most(tt_least(list.wide, win->columns) - in, 1);
    int tall = tt_flow(win, menu, way, 0, 0, wide, -1, win->columns, 0, 0) + tt_down_in(&list), x = tt_most(tt_least(menu->x, win->columns - wide - in), 0), y = menu->y + 1;
    if (y + tall > win->rows - win->bottom && menu->y >= tall) y = menu->y - tall;
    else if (y + tall > win->rows - win->bottom) y = tt_most(win->rows - win->bottom - tall, 0);
    win->hit_count = 0;
    tt_blank(win, x, y, wide + in, tall);
    if (list.fill) tt_paint(win, list.fill, x, y, wide + in, tall, pen.clip);
    if (list.edge) tt_edge(win, &list, pen, x, y, wide + in, tall);
    tt_clip clip = tt_both(pen.clip, (tt_clip){x + line, y + line, x + wide + in - line, y + tall - line});
    tt_flow(win, menu, way, x + in / 2, y + line + list.down, wide, -1, win->columns, &clip, 0);
    tt_draw_in(win, menu, pen);
  }
  /* @spec TERM-023 */
  tt_el *field;
  int offers = tt_offers(win, &field);
  if (offers && win->cursor_y >= 0) {
    int most = tt_least(offers, 8), wide = 0, first = tt_most(tt_least(win->choice - most + 1, offers - most), 0);
    if (win->choice < 0) first = 0;
    for (int i = 0; i < offers; i++) wide = tt_most(wide, tt_widest(tt_offer(field, i)));
    wide = tt_least(tt_most(wide + 4, field->w), win->columns);
    int x = tt_most(tt_least(field->x, win->columns - wide), 0), y = field->y + field->h;
    if (y + most > win->rows - win->bottom) y = tt_most(field->y - most, 0);
    for (int i = 0; i < most; i++) {
      int at = first + i;
      tt_blank(win, x, y + i, wide, 1);
      tt_paint(win, win->paper >= 0 ? tt_role(1) : tt_role(0), x, y + i, wide, 1, pen.clip);
      pen.marks = at == win->choice ? TT_TURNED : 0;
      for (int c = 0; c < wide; c++) tt_glyph(win, pen, x + c, y + i, " ", 1, 1, false);
      tt_print(win, pen, x, y + i, at == win->choice ? "▸ " : "  ");
      tt_write(win, pen, x + 2, y + i, tt_offer(field, at), 0, tt_offer(field, at)->size);
      tt_hits(win, x, y + i, wide, 1, pen.clip, (tt_stop){field->id, at, 'o'});
    }
  }
}
static void tt_resize(tt_window *win, int columns, int rows) {
  win->columns = tt_most(columns, 1), win->rows = tt_most(rows, 1);
  if (!win->measures) win->cells = room_for(win->cells, sizeof(tt_cell), (int64_t)win->columns * win->rows, 0);
}
/* Works out every cell. */
static void tt_show(tt_window *win) {
  for (int turn = 0; turn < 3; turn++) {
    tt_lay_out(win);
    if (!tt_settle_focus(win)) break;
  }
  for (int64_t i = 0; i < (int64_t)win->columns * win->rows; i++) win->cells[i] = (tt_cell){.at = " ", .size = 1, .wide = 1, .ink = TT_NONE, .fill = TT_NONE};
  win->hit_count = 0, win->cursor_x = win->cursor_y = -1;
  tt_pen pen = {win->root.clip, TT_AUTO, 0};
  tt_draw(win, &win->root, pen);
  tt_draw_over(win);
  tt_draw_bottom(win, win->rows - win->bottom);
  for (int i = 0; i < win->count; i++) {
    tt_el *el = win->all[i];
    if (el->kind == TT_FEED && !el->away) el->seen = el->content;
    /* @spec DRAW-002 */
    if (el->kind != TT_DRAWING || !el->up || el->w < 1 || el->h < 1) continue;
    int wide = tt_most(el->w - tt_across_in(&el->worn), 1), tall = tt_most(el->h - tt_down_in(&el->worn), 1);
    if (el->room_w == wide && el->room_h == tall) continue;
    char room[80];
    el->room_w = wide, el->room_h = tall;
    snprintf(room, sizeof room, ",\"room\":{\"wide\":%d,\"tall\":%d}", wide * 8, tall * 16);
    tt_report(win, "Space", el->id, room);
  }
}

/* ---- Orders ---- */

static tt_kind tt_kind_of(const text *name) {
  static const char *const names[] = {"", "Room", "Words", "Prose", "Readout", "Button", "Picker", "Shortcut", "Toggle", "Field", "Page", "Tile", "Slider", "Picture", "Grid", "Stack", "Scroll", "Sheet", "Menu", "Hint", "Drawing", "Drag", "Landing", "Video", "Sound", "Feed", "Progress", "Popup", "Tabs", "Choice", "DayField"};
  for (int i = 1; i < TT_KINDS; i++)
    if (tt_is(name, names[i])) return i;
  return TT_ROOM;
}
static void tt_swap(text **to, text *with) {
  if (with) keep(with);
  if (*to) drop(*to);
  *to = with;
}
static void tt_end_el(tt_window *win, tt_el *el) {
  if (win->parts) win->parts(win, el);
  tt_free(&el->shows);
  tt_swap(&el->own, 0), tt_swap(&el->given, 0), tt_swap(&el->told, 0);
  free(el->in);
}
static void tt_take_shows(tt_el *el, const tt_value *order) {
  tt_value *from = (tt_value *)tt_get(order, "shows");
  tt_value before = el->shows;
  const tt_value *held = el->holds;
  el->shows = *from;
  *from = (tt_value){0};
  el->kind = tt_kind_of(tt_case(&el->shows, &el->holds));
  /* What went and came back while reports were on their way is new too. */
  if (held && el->kind == TT_FIELD) el->moved |= !text_same(tt_words(held, "text"), tt_words(el->holds, "text"));
  if (held && el->kind == TT_SLIDER) el->moved |= tt_num(held, "value") != tt_num(el->holds, "value");
  tt_free(&before);
  el->look = tt_num(order, "look");
  el->wrap_count = 0, el->worn_turn = 0, el->fresh = true;
}
/* A value that an element owns: the view's is taken only when the program has handled
   every report, and says something new.
   @spec VIEW-042, VIEW-043 */
static void tt_settle(tt_window *win, tt_el *el) {
  if (el->asks > win->did) return;
  if (el->kind == TT_FIELD) {
    text *view = tt_words(el->holds, "text");
    if (el->given && text_same(view, el->given) && !el->moved) return;
    el->moved = false;
    if (!el->own || !el->told || !text_same(view, el->told)) {
      bool at_end = !el->own || el->at == el->own->size;
      text *copy = text_of(view->at, view->size);
      tt_swap(&el->own, copy);
      drop(copy);
      el->at = at_end || el->at > view->size ? view->size : el->at;
      while (el->at > 0 && el->at < view->size && (view->at[el->at] & 0xc0) == 0x80) el->at--;
      el->changed = false;
    }
    text *copy = text_of(view->at, view->size);
    tt_swap(&el->given, copy);
    drop(copy);
    tt_swap(&el->told, 0);
  }
  /* What was let go stays there until the program has answered. */
  if (el->kind == TT_DRAG && el->has_told) el->has_told = false, el->off_x = el->off_y = 0;
  if (el->kind == TT_SLIDER) {
    double view = tt_num(el->holds, "value");
    if (el->given && view == el->value_given && !el->moved) return;
    el->moved = false;
    if (!el->has_told || view != el->value_told) el->value = view;
    if (!el->given) el->given = text_room(0);
    el->value_given = view, el->has_told = false;
  }
}
static void tt_clear(tt_window *win) {
  for (int i = 0; i < win->count; i++) tt_end_el(win, win->all[i]), free(win->all[i]);
  for (int i = 0; i < win->look_count; i++) tt_free(&win->looks[i]);
  free(win->root.in);
  win->root = (tt_el){.kind = TT_ROOT};
  win->count = win->look_count = 0, win->modal = 0, win->menu = 0;
  tt_swap(&win->notice, 0);
}
/* Takes the orders for one change. */
static void tt_take(tt_window *win, const char *orders) {
  tt_value all = {0};
  tt_parse(orders, &all);
  for (int i = 0; i < all.count; i++) {
    const tt_value *it;
    const text *what = tt_case(&all.in[i], &it);
    if (tt_is(what, "Start")) {
      const tt_value *theme = tt_get(it, "theme");
      static const char *const roles[] = {"paper", "panel", "well", "accent", "alert", "ink", "soft"};
      tt_clear(win);
      for (int r = 0; r < 7; r++) {
        const tt_value *tint;
        tt_case(tt_get(theme, roles[r]), &tint);
        win->light[r] = tt_num(tint, "light"), win->dark[r] = tt_num(tint, "dark");
      }
      win->narrow = tt_num(theme, "narrow"), win->roomy = tt_num(theme, "roomy");
    } else if (tt_is(what, "Look")) {
      int number = tt_num(it, "number");
      if (number >= win->look_count) {
        win->looks = room_for(win->looks, sizeof(tt_value), number + 1, 0);
        while (win->look_count <= number) win->looks[win->look_count++] = (tt_value){0};
      }
      tt_value *from = (tt_value *)tt_get(it, "traits");
      tt_free(&win->looks[number]);
      win->looks[number] = *from;
      *from = (tt_value){0};
    } else if (tt_is(what, "Add")) {
      tt_el *el = room_for(0, sizeof *el, 1, 0);
      *el = (tt_el){.id = tt_num(it, "element")};
      tt_take_shows(el, it);
      win->all = room_for(win->all, sizeof el, win->count + 1, 0);
      int at = win->count++;
      for (; at && win->all[at - 1]->id > el->id; at--) win->all[at] = win->all[at - 1];
      win->all[at] = el;
    } else if (tt_is(what, "Change")) {
      tt_el *el = tt_find(win, tt_num(it, "element"));
      if (el) tt_take_shows(el, it);
      if (el && el->id == win->focus.id && el->kind == TT_FIELD) win->choice = -1;
    } else if (tt_is(what, "Move")) {
      int inside = tt_num(it, "inside");
      tt_el *el = inside ? tt_find(win, inside) : &win->root;
      const tt_value *order = tt_get(it, "order");
      if (!el) continue;
      for (int c = 0; c < el->count; c++)
        if (el->in[c]->up == el) el->in[c]->up = 0;
      el->in = room_for(el->in, sizeof *el->in, order->count + 1, 0);
      el->count = 0;
      for (int c = 0; c < order->count; c++) {
        tt_el *one = tt_find(win, order->in[c].number);
        if (one) one->up = el, el->in[el->count++] = one;
      }
    } else if (tt_is(what, "Gone")) {
      tt_el *el = tt_find(win, tt_num(it, "element"));
      if (!el) continue;
      for (int c = 0; c < el->count; c++)
        if (el->in[c]->up == el) el->in[c]->up = 0;
      if (el->up) {
        int kept = 0;
        for (int c = 0; c < el->up->count; c++)
          if (el->up->in[c] != el) el->up->in[kept++] = el->up->in[c];
        el->up->count = kept;
      }
      int at = 0;
      while (win->all[at] != el) at++;
      memmove(win->all + at, win->all + at + 1, sizeof el * (--win->count - at));
      if (win->modal == el) win->modal = 0;
      tt_end_el(win, el);
      free(el);
    } else if (tt_is(what, "Went")) {
      /* @spec PHONE-031 */
      tt_el *el = tt_find(win, tt_num(it, "element"));
      if (el) el->aside = tt_num(it, "across"), el->scroll = tt_num(it, "down"), el->away = true;
    } else if (tt_is(what, "Say")) tt_swap(&win->notice, tt_get(it, "words")->words);
    else if (tt_is(what, "Count")) win->did = tt_num(it, "count");
  }
  tt_free(&all);
  for (int i = 0; i < win->count; i++) tt_settle(win, win->all[i]);
}
static tt_window *tt_new(int columns, int rows) {
  tt_window *win = room_for(0, sizeof *win, 1, 0);
  *win = (tt_window){.paper = TT_NONE, .is_dark = true, .cell_x = 8, .cell_y = 16, .choice = -1, .root = {.kind = TT_ROOT}};
  tt_resize(win, columns, rows);
  return win;
}
static void tt_end(tt_window *win) {
  tt_clear(win);
  tt_swap(&win->finds, 0);
  free(win->all), free(win->looks), free(win->cells), free(win->stops), free(win->hits);
  free(win);
}
/* One row as text, with no spaces at its end. */
static text *tt_row(tt_window *win, int y) {
  text *made = text_room(win->columns);
  for (int x = 0; x < win->columns; x++) made = text_put(made, tt_at(win, x, y)->at, tt_at(win, x, y)->size);
  while (made->size && made->at[made->size - 1] == ' ') made->size--;
  return made;
}
//// tt_fits
enum {
  TT_UP = 0x110000, TT_DOWN, TT_LEFT, TT_RIGHT, TT_HOME, TT_LAST, TT_PAGE_UP, TT_PAGE_DOWN, TT_DELETE, TT_BACKSPACE, TT_ENTER, TT_TAB, TT_ESCAPE, TT_F1,
  TT_SHIFT = 1, TT_ALT = 2, TT_CONTROL = 4, TT_COMMAND = 8
};
static const char *tt_key_name(int key) {
  static const char *const names[] = {"ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Home", "EndKey", "PageUp", "PageDown", "Delete", "Backspace", "EnterKey", "Tab", "Escape"};
  return key >= TT_UP && key <= TT_ESCAPE ? names[key - TT_UP] : key == ' ' ? "Space" : 0;
}
/* Whether these keys are the ones of a shortcut.
   @spec LAYER-017, TERM-041 */
static bool tt_same_keys(const tt_value *keys, int key, int holding) {
  int wanted = 0, others = 0;
  bool same = false, letter = key > ' ' && key < TT_UP, shifts = !letter || (key >= 'a' && key <= 'z') || holding & (TT_CONTROL | TT_ALT);
  for (int i = 0; i < keys->count; i++) {
    const tt_value *holds;
    const text *name = tt_case(&keys->in[i], &holds);
    if (tt_is(name, "ShiftKey")) wanted |= TT_SHIFT;
    else if (tt_is(name, "ControlKey") || tt_is(name, "CommandKey")) wanted |= TT_CONTROL;
    else if (tt_is(name, "AltKey")) wanted |= TT_ALT;
    else if (tt_is(name, "Character")) {
      int size;
      text *own = tt_words(holds, "letter");
      int one = own->size ? letter_at(own, 0, &size) : 0;
      others++, same = (one >= 'A' && one <= 'Z' ? one + 32 : one) == key;
    } else if (tt_is(name, "Numbered")) others++, same = key == TT_F1 - 1 + (int)tt_num(holds, "number");
    else others++, same = tt_key_name(key) && tt_is(name, tt_key_name(key));
  }
  if (holding & TT_COMMAND) holding = (holding & ~TT_COMMAND) | TT_CONTROL;
  if (!shifts) wanted &= ~TT_SHIFT, holding &= ~TT_SHIFT;
  return others == 1 && same && wanted == holding;
}
/* The shortcut with these keys, or none. A person who types a plain letter means the letter. */
static tt_el *tt_fits(tt_window *win, bool types, int key, int holding) {
  (void)tt_new;
  if (types && key >= ' ' && key < TT_UP && !(holding & ~TT_SHIFT)) return 0;
  for (int i = 0; i < win->count; i++) {
    tt_el *el = win->all[i];
    if (el->kind == TT_SHORTCUT && el->up && tt_same_keys(tt_get(el->holds, "keys"), key, holding)) return el;
  }
  return 0;
}
//// tt_pixels
/* A picture's colors, or nothing where it could not be read. */
typedef struct { int w, h; const unsigned char *at; } tt_pixels;
//// tt_pixel
/* The color of a picture around here, over this many of its dots, or below 0 where it can
   be seen through. */
static int tt_pixel(const tt_pixels *it, double x, double y, double wide) {
  int left = (int)x, top = (int)y, size = wide < 1 ? 1 : wide > 16 ? 16 : (int)(wide + 0.5), skip = wide > 16 ? (int)(wide / 16) : 1;
  int64_t sum[4] = {0}, count = 0;
  for (int row = 0; row < size; row++)
    for (int at = 0; at < size; at++) {
      int px = left + at * skip, py = top + row * skip;
      if (px < 0 || py < 0 || px >= it->w || py >= it->h) continue;
      const unsigned char *dot = it->at + ((int64_t)py * it->w + px) * 4;
      for (int i = 0; i < 3; i++) sum[i] += dot[i] * dot[3];
      sum[3] += dot[3], count++;
    }
  if (!count || sum[3] < count * 128) return -1;
  return (int)(sum[0] / sum[3]) << 16 | (int)(sum[1] / sum[3]) << 8 | (int)(sum[2] / sum[3]);
}
//// drawn_spaces
/* The room that each drawing gets in a window of this size, as a browser reports it.
   @spec TERM-070 */
static T_List_Text drawn_spaces(text *orders, int64_t columns, int64_t rows) {
  tt_window *win = tt_new(columns, rows);
  T_List_Text made = list_room_Text(0);
  win->hears = tt_told, win->to = &made;
  orders = text_put(text_of(orders->at, orders->size), "", 1);
  tt_take(win, orders->at);
  tt_show(win);
  drop(orders);
  tt_end(win);
  return made;
}
//// tt_told
static void tt_told(void *to, text *line) {
  T_List_Text *into = to;
  *into = list_add_Text(*into, line);
}
//// drawn_rows
/* The rows of a window of this size, as a terminal would show them.
   @spec TERM-070 */
static T_List_Text drawn_rows(text *orders, int64_t columns, int64_t rows) {
  tt_window *win = tt_new(columns, rows);
  orders = text_put(text_of(orders->at, orders->size), "", 1);
  tt_take(win, orders->at);
  if (!tt_page_in(win, &win->root)) tt_resize(win, columns, tt_least(tt_need(win), rows));
  tt_show(win);
  T_List_Text made = list_room_Text(win->rows);
  for (int y = 0; y < win->rows; y++) made->items[made->count++] = tt_row(win, y);
  drop(orders);
  tt_end(win);
  return made;
}
//// tt_mark
/* What stands for a sign that is not to be sent as it is.
   @spec TERM-050 */
static const char *tt_mark(text *of, int64_t at, char *room) {
  int size, letter = letter_at(of, at, &size);
  if (letter == '\t') return "    ";
  if (letter < 0x20) {
    room[0] = 0xe2, room[1] = 0x90, room[2] = 0x80 | letter, room[3] = 0;
    return room;
  }
  if (letter == 0x7f) return "\xe2\x90\xa1";
  bool turns = (letter >= 0x202a && letter <= 0x202e) || (letter >= 0x2066 && letter <= 0x2069);
  return (letter >= 0x80 && letter < 0xa0) || turns ? "\xef\xbf\xbd" : 0;
}
