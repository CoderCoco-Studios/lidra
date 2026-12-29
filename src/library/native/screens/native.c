//// nt_look
/* A screen shown with the controls of the system it runs on. This is the part that every
   system shares: it holds the elements, lays them out in points with the terminal's
   rules, and tells the system's small part, `nt`, what to make, wear and put where. All
   of it runs on the one thread that the system draws on.
   docs/intent/native/native-design.md
   @spec NATIVE-001, NATIVE-002, NATIVE-005 */

/* What a control wears, in numbers. A color is below 0, and a size 0, where the system's
   own stands. `end` and `slant` are for a fill that goes from one color to another. */
typedef struct nt_look {
  int fill, end, ink, edge, line, weight, shade, face, across, down, over;
  double slant, corner, letter, shown, turn, scale;
  /* How far a movement is at each of its 41 steps, where `over` milliseconds are given. */
  double steps[41];
} nt_look;
//// nt_made
/* One view of the system: the one of an element, or the box that an open menu shows. */
typedef struct system_view {
  int id, kind, count, first;
  void *view;
  struct system_view **in, *up;
  /* Where it was put, how large what it scrolls is, and how far that is scrolled. */
  int x, y, w, h, wide, tall, scroll, aside;
  bool put, worn, sticks;
  nt_look look;
  /* What a field's box holds, and what the system answered about room. */
  text *text;
  double value;
  int least, own, given[4], high[4], next;
  /* What was last drawn of a drawing. */
  int drawn_w, drawn_h;
  bool drawn;
  /* The words of the hint about it. */
  text *hint;
} nt_made;
//// nt
/* What the system's part does. Its words are UTF-8, and a view's names for what it is
   given are letters: l a label, w words, t a field's text, h a hint,
   d a day, and c one more of what can be chosen, where none begins the list anew. A
   picture given to a list belongs to the last of them.
   @spec NATIVE-005 */
static struct {
  void (*make)(nt_made *), (*gone)(nt_made *);
  void (*words)(nt_made *, char what, text *), (*number)(nt_made *, char what, double);
  /* One stretch of a text, with its look and, where it can be pressed, its number. */
  void (*phrase)(nt_made *, text *, const nt_look *, int link);
  void (*wear)(nt_made *, const nt_look *);
  /* What stands inside a view, or over the page where there is none, in order. */
  void (*order)(nt_made *, nt_made **, int);
  /* The least width (n), its own width (w), the height at a width (t), a page's bar (b). */
  int (*room)(nt_made *, char what, int given);
  void (*place)(nt_made *);
  void (*draw)(nt_made *, const nt_sketch *);
  void (*picture)(nt_made *, const unsigned char *, int, int);
  void (*say)(text *), (*title)(text *), (*theme)(const int *, bool own), (*frames)(bool), (*hides)(bool);
  void (*later)(int (*)(void *), void *);
  void (*ended)(const char *);
} nt;
//// nt_sketch
/* What a drawing shows: a row of numbers, each step beginning with its letter. */
typedef struct nt_spot { const text *label; double left, top, right, bottom; bool press; } nt_spot;
typedef struct nt_sketch { double *at; int count, room; const text **words; int word_count; nt_spot *spots; int spot_count; } nt_sketch;
//// nt_live
typedef struct nt_live {
  T_Crew crew;
  tt_window *win;
  int wide, tall, inset[4];
  _Atomic bool over, closed;
  bool shows, frames, hides;
  /* The app's own colors, or the system's. */
  bool themed;
  int colors[2][7];
  nt_made root, over_page, *menu;
  text *title;
  double pointer_x, pointer_y;
  bool pointer;
  int64_t waits;
} nt_live;
static nt_live *nt_now;
//// nt_aside
/* The note that brings an app back as it was after the system ended it. The program's own
   thread writes it, and the system's waits for that, but not for long. */
#define NT_NOTE ".lidra-note"
static struct { _Atomic bool back; _Atomic int asked, written; } nt_aside;
//// nt_takes_note
/* @spec PHONE-031, PHONE-032 */
static T_Option_Text nt_takes_note(void) {
  T_Option_Text made = {0};
  FILE *from = nt_aside.back ? fopen(NT_NOTE, "rb") : 0;
  if (from) {
    char part[4096];
    text *all = text_room(4096);
    for (size_t size; (size = fread(part, 1, sizeof part, from));) all = text_put(all, part, size);
    fclose(from);
    made = (T_Option_Text){true, all};
  }
  remove(NT_NOTE);
  return made;
}
//// nt_puts_note
/* No words at all are for no note.
   @spec PHONE-030, PHONE-033 */
static void nt_puts_note(text *words) {
  if (!words->size) {
    remove(NT_NOTE);
    nt_aside.written++;
    return;
  }
  FILE *to = fopen(NT_NOTE ".new", "wb");
  bool well = to && fwrite(words->at, 1, words->size, to) == (size_t)words->size;
  if (to) well = !fclose(to) && well;
  if (well) rename(NT_NOTE ".new", NT_NOTE);
  else remove(NT_NOTE ".new");
  nt_aside.written++;
}
//// nt_goes_aside
/* The app goes out of sight, and may be ended there with no further word. */
static void nt_goes_aside(void) {
  nt_live *it = nt_now;
  if (!it || !it->shows || it->over) return;
  text *all = text_say(text_room(100), "{\"count\":0,\"what\":{\"Aside\":{\"spots\":[");
  bool any = false;
  for (int i = 0; i < it->win->count; i++) {
    tt_el *el = it->win->all[i];
    if (!tt_scrolls(el) || (!el->aside && !el->scroll) || (el->kind == TT_FEED && !el->away)) continue;
    char one[120];
    snprintf(one, sizeof one, "%s{\"element\":%d,\"across\":%d,\"down\":%d}", any ? "," : "", el->id, el->aside, el->scroll);
    all = text_say(all, one), any = true;
  }
  int turn = ++nt_aside.asked;
  nt_hear(it, text_say(all, "]}}}"));
  for (int i = 0; i < 200 && nt_aside.written < turn && !it->over; i++) usleep(5000);
}
//// nt_run
/* ---- Telling the program ---- */

/* @spec NATIVE-003 */
static void nt_hear(void *to, text *line) {
  nt_live *it = to;
  if (it->over) return drop(line);
  pthread_mutex_lock(&turns);
  if (it->crew->listens && !it->over) crew_send(it->crew, (sent){.line = line});
  else drop(line);
  pthread_mutex_unlock(&turns);
}
static int64_t nt_tells(const char *what, int id, text *holds) {
  holds = text_put(holds, "", 1);
  int64_t told = tt_report(nt_now->win, what, id, holds->at);
  drop(holds);
  return told;
}
static text *nt_holds(const char *name, const text *words) {
  text *to = text_say(text_say(text_say(text_room(32), ",\""), name), "\":");
  return words ? json_quote(to, (text *)words) : text_say(to, "null");
}
static void nt_told(tt_el *el, const char *what, text *holds) {
  tt_swap(&el->told, 0);
  el->told = text_of(el->own->at, el->own->size);
  el->asks = nt_tells(what, el->id, holds);
}

/* ---- What a control wears ---- */

/* The colors at both ends of a paint. */
static void nt_ends(const tt_value *paint, int *from, int *end, double *slant) {
  const tt_value *holds;
  tt_window *win = nt_now->win;
  *slant = 0;
  if (!tt_is(tt_case(paint, &holds), "Blend")) {
    *from = *end = tt_color(win, paint, 0.5, 0.5);
    return;
  }
  double other;
  int unused;
  *slant = tt_num(holds, "turn");
  nt_ends(tt_get(holds, "from"), from, &unused, &other);
  nt_ends(tt_get(holds, "end"), &unused, end, &other);
}
/* The ink of the theme that stands out most from a paint. */
static int nt_on(const tt_value *paint) {
  tt_window *win = nt_now->win;
  const int *theme = win->is_dark ? win->dark : win->light;
  int from, end;
  double slant;
  nt_ends(paint, &from, &end, &slant);
  int64_t paper = contrast(theme[0], from), ink = contrast(theme[5], from), other = contrast(theme[0], end), last = contrast(theme[5], end);
  return (other < paper ? other : paper) > (last < ink ? last : ink) ? theme[0] : theme[5];
}
/* @spec NATIVE-014 */
static void nt_moves(const tt_value *how, nt_look *into) {
  const tt_value *holds;
  const text *name = tt_case(how, &holds);
  if (nt_now->win->calm || !name || tt_is(name, "Still")) return;
  if (tt_is(name, "Timed")) {
    const tt_value *curve = tt_get(holds, "curve");
    into->over = tt_most((int)(tt_num(holds, "over") * 1000), 1);
    for (int i = 0; i <= 40; i++) {
      double t = i / 40.0;
      into->steps[i] = tt_case_is(curve, "EaseIn") ? t * t : tt_case_is(curve, "EaseOut") ? 1 - (1 - t) * (1 - t) : tt_case_is(curve, "EaseBoth") ? (t < 0.5 ? 2 * t * t : 1 - 2 * (1 - t) * (1 - t)) : t;
    }
    return;
  }
  /* A spring, as the page works it out. */
  double slows = 1 - tt_num(holds, "bounce"), pull = 2 * 3.14159265358979 / 500;
  slows = slows < 0.08 ? 0.08 : slows > 1 ? 1 : slows;
  double over = 6.5 / (slows * pull);
  over = over > 4000 ? 4000 : over;
  into->over = over;
  for (int i = 0; i <= 40; i++) {
    double t = over * i / 40, fades = exp(-slows * pull * t), swings = pull * sqrt(1 - slows * slows);
    into->steps[i] = i == 40 ? 1 : 1 - fades * (slows == 1 ? 1 + pull * t : cos(swings * t) + slows * pull / swings * sin(swings * t));
  }
}
/* @spec NATIVE-010, NATIVE-011, NATIVE-012 */
static nt_look nt_look_of(const tt_worn *worn, const tt_value *behind) {
  nt_look look;
  /* All of it, so that two looks can be told apart as bytes. */
  memset(&look, 0, sizeof look);
  look.fill = look.end = look.ink = look.edge = look.face = -1;
  look.shown = 1 - worn->unseen, look.scale = 1 + worn->grown, look.turn = worn->turn;
  look.weight = worn->weight ? worn->weight : worn->bold ? 700 : 0, look.letter = worn->letter, look.corner = worn->corner;
  look.across = worn->across, look.down = worn->down, look.line = worn->line;
  double slant;
  int end;
  if (worn->fill) nt_ends(worn->fill, &look.fill, &look.end, &look.slant), behind = worn->fill;
  if (worn->edge) nt_ends(worn->edge, &look.edge, &end, &slant);
  if (worn->ink) nt_ends(worn->ink, &look.ink, &end, &slant), look.ink = tt_mix(look.ink, end, 0.5);
  else if (behind) look.ink = nt_on(behind);
  if (worn->shade) look.shade = tt_case_is(worn->shade, "Lifted") ? 2 : tt_case_is(worn->shade, "Soft") ? 1 : 0;
  if (worn->face) look.face = tt_num(worn->face, "number");
  if (worn->moves) nt_moves(worn->moves, &look);
  return look;
}
/* The paint that an element stands on, or none where that is the window's own. */
static const tt_value *nt_behind(const tt_el *el) {
  for (const tt_el *up = el->up; up; up = up->up)
    if (up->worn.fill) return up->worn.fill;
  return 0;
}

/* ---- Views ---- */

static nt_made *nt_made_of(int id, int kind) {
  nt_made *made = room_for(0, sizeof *made, 1, 0);
  *made = (nt_made){.id = id, .kind = kind, .value = NAN};
  nt.make(made);
  return made;
}
static void nt_forget(nt_made *made) {
  nt.gone(made);
  tt_swap(&made->text, 0), tt_swap(&made->hint, 0);
  free(made->in);
  free(made);
}
static void nt_parts(tt_window *win, tt_el *el) {
  if (!el->made) return;
  /* No list may name what has gone. */
  nt_made *lists[] = {&nt_now->root, &nt_now->over_page, el->made->up, nt_now->menu};
  for (int l = 0; l < 4; l++) {
    nt_made *up = lists[l];
    if (!up) continue;
    int kept = 0;
    for (int i = 0; i < up->count; i++)
      if (up->in[i] != el->made) up->in[kept++] = up->in[i];
    up->count = kept;
  }
  for (int i = 0; i < el->made->count; i++) el->made->in[i]->up = 0;
  nt_forget(el->made);
  el->made = 0;
}
static void nt_number(nt_made *made, char what, const tt_value *holds, const char *name) { nt.number(made, what, tt_num(holds, name)); }
static int nt_tone(const tt_value *tone) { return tt_case_is(tone, "Strong") ? 1 : tt_case_is(tone, "Quiet") ? 2 : tt_case_is(tone, "Danger") ? 3 : 0; }
/* Plain is 0, and the others follow as the library has them. */
static int nt_field_kind(const tt_el *el) {
  static const char *const names[] = {"Plain", "Email", "Number", "Phone", "WebAddress", "Secret"};
  for (int i = 5; i > 0; i--)
    if (tt_is(tt_words(el->holds, "kind"), names[i])) return i;
  return 0;
}
static bool nt_secret(const tt_el *el) { return el->kind == TT_FIELD && nt_field_kind(el) == 5; }
/* Has a control show what the program holds, whatever the person did to it. */
static void nt_stand(tt_el *el) {
  const tt_value *holds = el->holds;
  int on = -1;
  if (el->kind == TT_DAY) return nt.words(el->made, 'd', tt_words(holds, "day"));
  if (el->kind == TT_TOGGLE) return nt.number(el->made, 'o', tt_yes(holds, "on"));
  const tt_value *all = tt_get(holds, el->kind == TT_TABS ? "tabs" : "options");
  if (el->kind != TT_TABS && el->kind != TT_CHOICE) return;
  for (int i = 0; i < all->count; i++)
    if (el->kind == TT_TABS ? tt_yes(&all->in[i], "selected") : text_same(all->in[i].words, tt_words(holds, "chosen"))) on = i;
  nt.number(el->made, 'o', on);
}
/* Gives a view what its element holds. */
static void nt_fill(tt_el *el) {
  nt_made *made = el->made;
  const tt_value *holds = el->holds;
  if (tt_get(holds, "label")->words) nt.words(made, 'l', tt_words(holds, "label"));
  switch (el->kind) {
    case TT_WORDS: nt.number(made, 'k', nt_tone(tt_get(holds, "tone"))), nt.words(made, 'w', tt_words(holds, "words")); return;
    case TT_READOUT: nt.words(made, 'w', tt_words(holds, "words")); return;
    /* The buttons in a menu are its rows, so they have no fill of their own. */
    case TT_BUTTON: nt.number(made, 'k', nt_tone(tt_get(holds, "tone")) ? nt_tone(tt_get(holds, "tone")) : el->up && el->up->kind == TT_MENU ? 2 : 0); return;
    case TT_TOGGLE: case TT_DAY: nt_stand(el); return;
    /* @spec PICK-002 */
    case TT_TABS: case TT_CHOICE: {
      const tt_value *all = tt_get(holds, el->kind == TT_TABS ? "tabs" : "options");
      nt.words(made, 'c', 0);
      for (int i = 0; i < all->count; i++) {
        nt.words(made, 'c', el->kind == TT_TABS ? tt_words(&all->in[i], "label") : all->in[i].words);
        const tt_pixels its = el->kind == TT_TABS ? tt_pixels_of(tt_get(&all->in[i], "picture")) : (tt_pixels){0};
        if (its.w) nt.picture(made, its.at, its.w, its.h);
      }
      nt_stand(el);
      return;
    }
    case TT_TILE: nt.number(made, 'o', tt_get(holds, "selected")->kind == 'b' ? tt_yes(holds, "selected") : -1); return;
    case TT_FIELD: nt.number(made, 'i', nt_field_kind(el)), nt_number(made, 'n', holds, "lines"), nt.number(made, 'e', tt_yes(holds, "enters")); return;
    case TT_SLIDER: nt_number(made, 'a', holds, "least"), nt_number(made, 'z', holds, "most"); return;
    case TT_PROGRESS: nt.number(made, 'v', tt_get(holds, "part")->kind == '#' ? tt_num(holds, "part") : -1); return;
    case TT_PAGE: nt.words(made, 'w', tt_words(holds, "title")), nt.number(made, 'b', tt_yes(holds, "back")); return;
    case TT_SHEET: nt.words(made, 'w', tt_words(holds, "title")), nt.number(made, 'b', tt_yes(holds, "close")); return;
    case TT_SCROLL: nt.number(made, 'd', tt_case_is(tt_get(holds, "along"), "Down") ? 0 : tt_case_is(tt_get(holds, "along"), "Across") ? 1 : 2); return;
    case TT_PICTURE: {
      const tt_pixels its = tt_pixels_of(tt_get(holds, "from"));
      nt.picture(made, its.at, its.w, its.h);
      return;
    }
    case TT_PROSE: {
      const tt_value *parts = tt_get(holds, "parts"), *part;
      nt.words(made, 'w', 0);
      for (int i = 0; i < parts->count; i++) {
        const text *kind = tt_case(&parts->in[i], &part);
        nt_look look;
        if (tt_is(kind, "Styled")) {
          tt_worn worn = {.wide = -1, .tall = -1, .place_x = -1, .place_y = -1};
          tt_wear(nt_now->win, el, tt_look(nt_now->win, tt_num(part, "look")), el->worn_frame, &worn);
          look = nt_look_of(&worn, 0);
        }
        nt.phrase(made, tt_words(part, "words"), tt_is(kind, "Styled") ? &look : 0, tt_is(kind, "Link") ? i : -1);
      }
      return;
    }
    default: return;
  }
}
/* Makes the view of an element where it has none, and gives it what is new. */
static nt_made *nt_ready(tt_window *win, tt_el *el) {
  if (!el->made) el->made = nt_made_of(el->id, el->kind), el->fresh = true;
  nt_made *made = el->made;
  tt_worn worn = el->worn;
  /* A tile with no look of its own shows that it is the selected one. */
  if (el->kind == TT_TILE && !el->look && tt_selected(el)) worn.edge = tt_role(3), worn.line = 2;
  /* A button that the system fills has the system's ink on it. */
  int tone = el->kind == TT_BUTTON ? nt_tone(tt_get(el->holds, "tone")) : 0;
  nt_look look = nt_look_of(&worn, tone & 1 ? 0 : nt_behind(el));
  if (el->fresh || !made->worn || memcmp(&look, &made->look, sizeof look)) {
    if (el->fresh) nt_fill(el);
    made->look = look, made->worn = true, made->drawn = el->fresh = false;
    made->least = made->own = -1;
    for (int i = 0; i < 4; i++) made->given[i] = -1;
    nt.wear(made, &made->look);
  }
  /* What the person changes is put back only where it has to be another. */
  if (el->kind == TT_FIELD && !(made->text && text_same(made->text, el->own))) {
    text *copy = text_of(el->own->at, el->own->size);
    tt_swap(&made->text, copy);
    drop(copy);
    nt.words(made, 't', made->text);
    for (int i = 0; i < 4; i++) made->given[i] = -1;
  }
  if (el->kind == TT_SLIDER && made->value != el->value) nt.number(made, 'v', made->value = el->value);
  return made;
}
/* @spec NATIVE-005 */
static int nt_measures(tt_window *win, tt_el *el, char what, int given) {
  if (what == 'l') return (el->kind == TT_PAGE || el->kind == TT_SHEET) && (tt_words(el->holds, "title")->size || tt_yes(el->holds, el->kind == TT_PAGE ? "back" : "close")) ? nt.room(0, 'b', 0) : 0;
  int in = what == 't' ? tt_down_in(&el->worn) : tt_across_in(&el->worn);
  switch (el->kind) {
    case TT_DRAWING: return what == 't' ? 150 : 32;
    case TT_PICTURE: {
      const tt_pixels its = tt_pixels_of(tt_get(el->holds, "from"));
      if (!its.w) break;
      int inner = tt_least(tt_most(given - tt_across_in(&el->worn), 1), its.w);
      return what == 'n' ? 32 + in : what == 'w' ? its.w + in : (int)((double)inner * its.h / its.w + 0.5) + in;
    }
    case TT_WORDS: case TT_PROSE: case TT_READOUT: case TT_BUTTON: case TT_MENU: case TT_TOGGLE: case TT_FIELD: case TT_SLIDER: case TT_PROGRESS: case TT_TABS: case TT_CHOICE: case TT_DAY: break;
    default: return -1;
  }
  nt_made *made = nt_ready(win, el);
  bool box = el->kind == TT_FIELD || el->kind == TT_CHOICE || el->kind == TT_DAY || el->kind == TT_SLIDER || el->kind == TT_PROGRESS;
  /* As on the page, so that keys of one letter stand in columns. @spec NATIVE-049 */
  int least = el->kind == TT_BUTTON || el->kind == TT_MENU ? 56 : 0;
  if (what == 'n') return made->least >= 0 ? made->least : (made->least = box ? 128 : tt_most(nt.room(made, 'n', 0), least));
  if (what == 'w') return made->own >= 0 ? made->own : (made->own = tt_most(nt.room(made, 'w', 0), box ? 192 : least));
  for (int i = 0; i < 4; i++)
    if (made->given[i] == given) return made->high[i];
  int at = made->next++ % 4;
  made->given[at] = given;
  return made->high[at] = nt.room(made, 't', given);
}

/* ---- Drawings ---- */

static void nt_put(nt_sketch *to, int count, ...) {
  va_list values;
  va_start(values, count);
  if (to->count + count > to->room) to->at = room_for(to->at, sizeof(double), to->room = to->room * 2 + count + 60, 0);
  while (count--) to->at[to->count++] = va_arg(values, double);
  va_end(values);
}
typedef struct { double left, top, right, bottom; } nt_box;
static nt_box nt_around(nt_box a, nt_box b) { return (nt_box){fmin(a.left, b.left), fmin(a.top, b.top), fmax(a.right, b.right), fmax(a.bottom, b.bottom)}; }
static const nt_box nt_nowhere = {1e9, 1e9, -1e9, -1e9};
static double nt_ink(int color, double shown) { return (double)((uint32_t)(shown * 255 + 0.5) << 24 | (uint32_t)(color & 0xffffff)); }
/* The colors of a paint, as a step: both ends and where the first one begins. */
static void nt_paint(nt_sketch *to, char what, const tt_value *paint, int own, double shown) {
  int from = own, end = own;
  double slant = 0;
  if (paint) nt_ends(paint, &from, &end, &slant);
  nt_put(to, 4, (double)what, nt_ink(from, shown), nt_ink(end, shown), slant);
}
/* @spec DRAW-001 */
static nt_box nt_shapes(nt_sketch *to, tt_el *el, const tt_value *shapes, tt_worn worn, int own) {
  nt_box all = nt_nowhere;
  tt_window *win = nt_now->win;
  for (int i = 0; i < shapes->count; i++) {
    const tt_value *it;
    const text *kind = tt_case(&shapes->in[i], &it);
    nt_box box = nt_nowhere;
    if (tt_is(kind, "Painted")) {
      tt_worn inner = worn;
      inner.shift_x = inner.shift_y = 0, inner.turn = inner.grown = 0;
      tt_wear(win, el, tt_get(it, "look"), el->worn_frame, &inner);
      if (inner.hidden) continue;
      bool moves = inner.shift_x || inner.shift_y || inner.turn || inner.grown;
      int at = to->count, first = to->spot_count;
      if (moves) nt_put(to, 7, (double)'(', 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
      box = nt_shapes(to, el, tt_get(it, "shapes"), inner, own);
      if (moves) {
        double set[] = {(box.left + box.right) / 2, (box.top + box.bottom) / 2, inner.shift_x, inner.shift_y, inner.turn, 1 + inner.grown};
        memcpy(to->at + at + 1, set, sizeof set);
        nt_put(to, 1, (double)')');
        box.left += inner.shift_x, box.right += inner.shift_x, box.top += inner.shift_y, box.bottom += inner.shift_y;
        for (int s = first; s < to->spot_count; s++) to->spots[s].left += inner.shift_x, to->spots[s].right += inner.shift_x, to->spots[s].top += inner.shift_y, to->spots[s].bottom += inner.shift_y;
      }
    } else if (tt_is(kind, "Part") || tt_is(kind, "Spot")) {
      int at = to->spot_count++;
      to->spots = room_for(to->spots, sizeof *to->spots, to->spot_count, 0);
      box = nt_shapes(to, el, tt_get(it, "shapes"), worn, own);
      to->spots[at] = (nt_spot){tt_words(it, "label"), box.left, box.top, box.right, box.bottom, tt_is(kind, "Spot")};
    } else if (tt_is(kind, "Letters")) {
      const tt_value *place = tt_get(it, "place");
      const text *words = tt_words(it, "words");
      double x = tt_num(place, "across"), y = tt_num(place, "down"), size = worn.letter ? worn.letter : 16, wide = 0;
      int anchor = tt_align(tt_get(it, "anchor"));
      for (int64_t at = 0; at < words->size; at = character_end((text *)words, at)) wide += size * 0.55;
      to->words = room_for(to->words, sizeof *to->words, to->word_count + 1, 0);
      to->words[to->word_count] = words;
      nt_paint(to, 'f', worn.ink, own, 1 - worn.unseen);
      nt_put(to, 7, (double)'t', (double)to->word_count++, x, y, (double)anchor, size, (double)worn.weight);
      x -= anchor == TT_MIDDLE ? wide / 2 : anchor == TT_END ? wide : 0;
      box = (nt_box){x, y - size, x + wide, y + size / 4};
    } else if (tt_is(kind, "Image")) {
      const tt_value *holds;
      double left = tt_num(it, "left"), top = tt_num(it, "top"), wide = tt_num(it, "wide"), tall = tt_num(it, "tall");
      box = (nt_box){left, top, left + wide, top + tall};
      if (tt_is(tt_case(tt_get(it, "from"), &holds), "Packed")) nt_put(to, 6, (double)'i', tt_num(tt_get(holds, "file"), "number"), left, top, wide, tall);
    } else {
      bool line = tt_is(kind, "Line"), closed = !line;
      nt_put(to, 1, (double)'p');
      if (line) {
        const tt_value *from = tt_get(it, "from"), *end = tt_get(it, "end");
        double x = tt_num(from, "across"), y = tt_num(from, "down"), to_x = tt_num(end, "across"), to_y = tt_num(end, "down");
        nt_put(to, 6, (double)'m', x, y, (double)'l', to_x, to_y);
        box = (nt_box){fmin(x, to_x), fmin(y, to_y), fmax(x, to_x), fmax(y, to_y)};
      } else if (tt_is(kind, "Path")) {
        const tt_value *from = tt_get(it, "from"), *legs = tt_get(it, "legs");
        nt_put(to, 3, (double)'m', tt_num(from, "across"), tt_num(from, "down"));
        box = (nt_box){tt_num(from, "across"), tt_num(from, "down"), tt_num(from, "across"), tt_num(from, "down")};
        for (int l = 0; l < legs->count; l++) {
          const tt_value *leg;
          bool curve = tt_is(tt_case(&legs->in[l], &leg), "Curve");
          static const char *const names[] = {"by", "then", "end"};
          nt_put(to, 1, curve ? (double)'c' : (double)'l');
          for (int n = curve ? 0 : 2; n < 3; n++) {
            double x = tt_num(tt_get(leg, names[n]), "across"), y = tt_num(tt_get(leg, names[n]), "down");
            nt_put(to, 2, x, y);
            box = nt_around(box, (nt_box){x, y, x, y});
          }
        }
        closed = tt_yes(it, "closed");
        if (closed) nt_put(to, 1, (double)'z');
      } else {
        double left = tt_num(it, "left"), top = tt_num(it, "top"), wide = tt_num(it, "wide"), tall = tt_num(it, "tall");
        box = (nt_box){left, top, left + wide, top + tall};
        if (tt_is(kind, "Oval")) nt_put(to, 5, (double)'o', left, top, wide, tall);
        else nt_put(to, 6, (double)'r', left, top, wide, tall, worn.corner);
      }
      bool thin = line || (!closed && !worn.fill);
      if (!line && (worn.fill || (!worn.edge && !thin))) nt_paint(to, 'f', worn.fill, own, 1 - worn.unseen), nt_put(to, 1, (double)'g');
      if (worn.edge || thin) nt_paint(to, 'f', worn.edge, own, 1 - worn.unseen), nt_put(to, 2, (double)'s', worn.edge ? worn.edge_wide : 1.0);
    }
    all = nt_around(all, box);
  }
  return all;
}
static nt_sketch nt_sketched(tt_el *el) {
  nt_sketch to = {0};
  tt_window *win = nt_now->win;
  tt_worn worn = {.wide = -1, .tall = -1, .ink = el->worn.ink};
  nt_shapes(&to, el, tt_get(el->holds, "shapes"), worn, el->made->look.ink >= 0 ? el->made->look.ink : (win->is_dark ? win->dark : win->light)[5]);
  return to;
}
static void nt_let(nt_sketch *it) { free(it->at), free(it->words), free(it->spots); }

/* ---- The whole ---- */

static void nt_order(nt_made *up, nt_made **in, int count) {
  if (count != up->count || memcmp(in, up->in, count * sizeof *in)) {
    up->in = room_for(up->in, sizeof *in, count + 1, 0);
    memcpy(up->in, in, count * sizeof *in);
    up->count = count;
    nt.order(up, in, count);
  }
  for (int i = 0; i < count; i++) in[i]->up = up;
  free(in);
}
static bool nt_same_place(const nt_made *a, int x, int y, int w, int h, int wide, int tall) { return a->put && a->x == x && a->y == y && a->w == w && a->h == h && a->wide == wide && a->tall == tall; }
static void nt_put_at(nt_made *made, int x, int y, int w, int h, int wide, int tall) {
  if (nt_same_place(made, x, y, w, h, wide, tall)) return;
  made->x = x, made->y = y, made->w = w, made->h = h, made->wide = wide, made->tall = tall;
  nt.place(made);
  made->put = true;
}
/* What a hint is about is whatever stands in it: the box around it, and each control inside,
   since a control keeps a press from the box.
   @spec PHONE-044 */
static text *nt_hint_of(tt_el *el) {
  bool inside = el->kind == TT_BUTTON || el->kind == TT_TILE || el->kind == TT_TOGGLE || el->kind == TT_SLIDER || el->kind == TT_MENU;
  for (; el && el->up; el = inside ? el->up : 0)
    for (int i = 0; i + 1 < el->up->count; i++)
      if (el->up->in[i] == el && el->up->in[i + 1]->kind == TT_HINT) return tt_words(el->up->in[i + 1]->holds, "words");
  return 0;
}
static void nt_hint(nt_made *made, text *words) {
  if (words == made->hint || (words && made->hint && text_same(words, made->hint))) return;
  tt_swap(&made->hint, words ? text_of(words->at, words->size) : 0);
  nt.words(made, 'h', made->hint);
}
/* Puts an element, and all that it holds, where the layout has them. A place is counted
   from the corner of what it stands in, and moves with it. */
static void nt_place(tt_window *win, tt_el *el, int from_x, int from_y) {
  nt_made *made = nt_ready(win, el);
  bool scrolls = tt_scrolls(el);
  int bar = tt_lead(win, el), wide = 0, tall = 0;
  if (scrolls) {
    wide = tt_most(el->content_wide, 0) + tt_across_in(&el->worn), tall = el->content + tt_down_in(&el->worn);
    made->first = bar;
  }
  nt_put_at(made, el->x - from_x, el->y - from_y, el->w, el->h, wide, tall);
  nt_hint(made, nt_hint_of(el));
  if (scrolls && made->scroll != el->scroll) nt.number(made, 'y', made->scroll = el->scroll);
  if (scrolls && made->aside != el->aside) nt.number(made, 'x', made->aside = el->aside);
  if (el->kind == TT_FEED && !el->away) el->seen = el->content;
  if (el->kind == TT_MENU) return;
  nt_made **in = room_for(0, sizeof *in, el->count + 1, 0);
  int count = 0;
  for (int i = 0; i < el->count; i++) {
    tt_el *one = el->in[i];
    if (!tt_there(win, one, one->worn_frame)) continue;
    nt_place(win, one, el->x - (scrolls ? el->aside : 0), el->y + bar - (scrolls ? el->scroll : 0));
    in[count++] = one->made;
  }
  nt_order(made, in, count);
  if (el->kind != TT_DRAWING || el->w < 1 || el->h < 1) return;
  int inner = tt_most(el->w - tt_across_in(&el->worn), 1), high = tt_most(el->h - tt_down_in(&el->worn), 1);
  /* @spec DRAW-002 */
  if (el->room_w != inner || el->room_h != high) {
    char room[80];
    el->room_w = inner, el->room_h = high;
    snprintf(room, sizeof room, ",\"room\":{\"wide\":%d,\"tall\":%d}", inner, high);
    tt_report(win, "Space", el->id, room);
  }
  if (made->drawn) return;
  nt_sketch what = nt_sketched(el);
  nt.draw(made, &what);
  nt_let(&what);
  made->drawn = true;
}
/* The box of the menu that is open, beside its button.
   @spec PLACE-030 */
static nt_made *nt_open_menu(tt_window *win) {
  tt_el *menu = win->menu ? tt_find(win, win->menu) : 0;
  if (!menu || !menu->up || !tt_shown(win, menu)) {
    if (nt_now->menu) {
      nt_made *old = nt_now->menu;
      nt_now->menu = 0;
      for (int i = 0; i < old->count; i++) old->in[i]->up = 0;
      nt_forget(old);
    }
    win->menu = 0;
    return 0;
  }
  nt_made *box = nt_now->menu ? nt_now->menu : (nt_now->menu = nt_made_of(-menu->id, TT_POPUP));
  tt_worn list = tt_boxed(win);
  tt_wear(win, menu, tt_look(win, tt_num(menu->holds, "list")), win->columns, &list), tt_edged(win, &list);
  nt_look look = nt_look_of(&list, 0);
  if (!box->worn || memcmp(&look, &box->look, sizeof look)) box->look = look, box->worn = true, nt.wear(box, &box->look);
  tt_way way = {.align = TT_STRETCH};
  int in = tt_across_in(&list), wide = 160, x, y;
  for (int i = 0; i < menu->count; i++)
    if (tt_there(win, menu->in[i], win->columns)) wide = tt_most(wide, tt_wide(win, menu->in[i], win->columns - in - 16, win->columns));
  if (list.wide >= 0) wide = tt_most(tt_least(list.wide, win->columns) - in, 1);
  int content = tt_flow(win, menu, way, 0, 0, wide, -1, win->columns, 0, 0) + tt_down_in(&list), tall = tt_least(content, win->rows);
  x = tt_most(tt_least(menu->x, win->columns - wide - in), 0), y = menu->y + menu->h;
  if (y + tall > win->rows) y = menu->y >= tall ? menu->y - tall : win->rows - tall;
  const tt_worn before = menu->worn;
  menu->worn.fill = list.fill;
  tt_clip clip = {0, 0, win->columns, win->rows};
  tt_flow(win, menu, way, x + in / 2, y + list.line + list.down, wide, -1, win->columns, &clip, 0);
  nt_put_at(box, x, y, wide + in, tall, wide + in, content);
  nt_made **all = room_for(0, sizeof *all, menu->count + 1, 0);
  int count = 0;
  for (int i = 0; i < menu->count; i++)
    if (tt_there(win, menu->in[i], win->columns)) nt_place(win, menu->in[i], x, y), all[count++] = menu->in[i]->made;
  nt_order(box, all, count);
  menu->worn = before;
  return box;
}
/* What lies over the page, from below: what is pinned, popups, sheets with their own, and
   an open menu. */
static void nt_floats(tt_window *win, tt_el *sheet, nt_made **in, int *count) {
  for (int turn = 0; turn < 2; turn++)
    for (int i = 0; i < win->count; i++) {
      tt_el *el = win->all[i];
      if (!el->up || !tt_floats(el) || (el->kind == TT_POPUP) != turn || tt_sheet_of(el) != sheet || !tt_shown(win, el) || !el->w) continue;
      nt_place(win, el, 0, 0);
      in[(*count)++] = el->made;
    }
}
static void nt_show(void) {
  nt_live *it = nt_now;
  tt_window *win = it->win;
  if (!it->wide || !it->shows || it->over) return;
  /* The room inside is counted from the corner of what the system leaves free. */
  tt_resize(win, it->wide - it->inset[0] - it->inset[2], it->tall - it->inset[1] - it->inset[3]);
  tt_lay_out(win);
  nt_made **in = room_for(0, sizeof *in, win->root.count + 1, 0), **over = room_for(0, sizeof *over, 2 * win->count + 2, 0);
  int count = 0, floats = 0;
  const tt_value *fill = 0;
  text *title = 0;
  bool frames = false, sticks = false, hides = false;
  for (int i = 0; i < win->root.count; i++) {
    tt_el *el = win->root.in[i];
    if (!tt_there(win, el, el->worn_frame)) continue;
    nt_place(win, el, 0, 0);
    in[count++] = el->made;
  }
  nt_floats(win, 0, over, &floats);
  for (int i = 0; i < win->count; i++) {
    tt_el *el = win->all[i];
    if (!el->up || !tt_shown(win, el)) continue;
    if (el->kind == TT_PAGE) title = tt_words(el->holds, "title"), fill = el->worn.fill ? el->worn.fill : fill;
    frames |= el->kind == TT_DRAWING && tt_yes(el->holds, "framed");
    hides |= nt_secret(el);
    sticks |= el->worn.stick || el->kind == TT_POPUP;
    if (el->kind != TT_SHEET) continue;
    nt_place(win, el, 0, 0);
    over[floats++] = el->made;
    nt_floats(win, el, over, &floats);
  }
  nt_made *menu = nt_open_menu(win);
  if (menu) over[floats++] = menu;
  nt_order(&it->root, in, count);
  nt_order(&it->over_page, over, floats);
  it->root.sticks = sticks;
  /* A page's fill reaches the edges of the window. @spec PHONE-041 */
  tt_worn whole = {.fill = fill};
  nt_look look = nt_look_of(&whole, 0);
  if (!it->root.worn || memcmp(&look, &it->root.look, sizeof look)) it->root.look = look, it->root.worn = true, nt.wear(&it->root, &it->root.look);
  if (title && !(it->title && text_same(title, it->title))) {
    text *copy = text_of(title->at, title->size);
    tt_swap(&it->title, copy);
    drop(copy);
    nt.title(it->title);
  }
  if (frames != it->frames) nt.frames(it->frames = frames);
  /* @spec PHONE-033 */
  if (hides != it->hides) nt.hides(it->hides = hides);
}
/* Takes the colors of the system where the app has no theme of its own.
   @spec NATIVE-012 */
static void nt_themes(void) {
  static const int light[] = {0xffffff, 0xf4f5f6, 0xe9eaec, 0x0b57d0, 0xb3261e, 0x17181a, 0x55585e}, dark[] = {0x121316, 0x1c1e22, 0x26292e, 0x8ab4f8, 0xf2b8b5, 0xf2f3f5, 0xb4b8bf};
  nt_live *it = nt_now;
  tt_window *win = it->win;
  it->themed = memcmp(win->light, light, sizeof light) || memcmp(win->dark, dark, sizeof dark);
  if (!it->themed) memcpy(win->light, it->colors[0], sizeof light), memcpy(win->dark, it->colors[1], sizeof dark);
  const int *now = win->is_dark ? win->dark : win->light;
  win->paper = now[0];
  nt.theme(now, it->themed);
}
/* Every look is worked out anew, since the colors or the letters are others. */
static void nt_anew(void) {
  tt_window *win = nt_now->win;
  for (int i = 0; i < win->count; i++)
    if (win->all[i]->made) win->all[i]->made->worn = false;
  nt_now->root.worn = false;
  nt_themes();
  nt_show();
}
/* @spec NATIVE-003 */
static int nt_takes(void *given) {
  text *told = given;
  nt_live *it = nt_now;
  if (it && !it->over) {
    tt_window *win = it->win;
    text *said = win->notice;
    bool starts = strstr(told->at, "{\"Start\":") != 0;
    if (said) keep(said);
    tt_take(win, told->at);
    if (starts) it->shows = true, nt_themes();
    /* What was pressed or chosen stands as the program has it, also where that changed nothing. */
    for (int i = 0; i < win->count; i++)
      if (win->all[i]->made && win->all[i]->asks <= win->did) nt_stand(win->all[i]);
    nt_show();
    if (win->notice != said) nt.say(win->notice);
    if (said) drop(said);
  }
  drop(told);
  return false;
}

/* ---- What the person does ---- */

/* @spec NATIVE-003, LAYER-015 */
static void nt_pressed(int id, const text *part) {
  tt_window *win = nt_now->win;
  tt_el *el = tt_find(win, id);
  if (!el) return;
  if (el->kind == TT_MENU) {
    for (int i = 0; i < win->count; i++) win->all[i]->open = false;
    win->menu = win->menu == id ? 0 : id, el->open = win->menu == id;
    return nt_show();
  }
  bool closes = win->menu != 0;
  for (int i = 0; closes && i < win->count; i++) win->all[i]->open = false;
  win->menu = 0;
  el->asks = nt_tells("Pressed", id, nt_holds("part", part));
  if (closes) nt_show();
}
/* One of several was chosen, or a day.
   @spec PICK-002 */
static void nt_chose(int id, const char *value) {
  tt_el *el = tt_find(nt_now->win, id);
  if (!el || (el->kind != TT_CHOICE && el->kind != TT_DAY)) return;
  text *words = text_say(text_room(0), value);
  if (is_text(words) && !text_same(words, tt_words(el->holds, el->kind == TT_DAY ? "day" : "chosen"))) el->asks = nt_tells("Chose", id, nt_holds("value", words));
  drop(words);
}
/* A link in a text, or a tab, was pressed. */
static void nt_linked(int id, int link) {
  char part[16];
  snprintf(part, sizeof part, "%d", link);
  text *name = text_say(text_room(0), part);
  nt_pressed(id, name);
  drop(name);
}
/* @spec PAGE-013 */
static void nt_typed(int id, const char *words) {
  tt_el *el = tt_find(nt_now->win, id);
  if (!el || el->kind != TT_FIELD || !el->made) return;
  text *typed = text_say(text_room(0), words);
  if (is_text(typed) && !text_same(typed, el->own)) {
    tt_swap(&el->own, typed), tt_swap(&el->made->text, typed);
    el->at = typed->size, el->changed = true;
    nt_told(el, "Changed", nt_holds("text", el->own));
    if (tt_num(el->holds, "lines") > 1) {
      for (int i = 0; i < 4; i++) el->made->given[i] = -1;
      nt_show();
    }
  }
  drop(typed);
}
static void nt_done(tt_el *el) {
  if (!el->changed) return;
  el->changed = false;
  nt_told(el, "Done", nt_holds("text", el->own));
}
static void nt_entered(int id) {
  tt_el *el = tt_find(nt_now->win, id);
  if (!el || el->kind != TT_FIELD) return;
  nt_done(el);
  nt_told(el, "Entered", text_room(0));
}
static void nt_focused(int id, bool on) {
  tt_window *win = nt_now->win;
  tt_el *el = tt_find(win, id);
  if (el && !on && el->kind == TT_FIELD) nt_done(el);
  if (on) win->focus = (tt_stop){id, -1, 'p'};
  else if (win->focus.id == id) win->focus = (tt_stop){0};
  if (el && el->look) nt_show();
}
/* A finger or the mouse is held on something. */
static void nt_held(int id, bool on) {
  tt_window *win = nt_now->win;
  tt_el *el = tt_find(win, id);
  win->held = on ? (tt_stop){id, -1, 'p'} : (tt_stop){0};
  if (el && el->look) nt_show();
}
static void nt_slid(int id, double value) {
  tt_el *el = tt_find(nt_now->win, id);
  if (!el || el->kind != TT_SLIDER || !el->made || value == el->value) return;
  char number[40];
  el->value = el->value_told = el->made->value = value, el->has_told = true;
  snprintf(number, sizeof number, ",\"value\":%.10g", value);
  el->asks = nt_tells("Slid", id, text_say(text_room(0), number));
}
static void nt_scrolled(int id, int across, int down) {
  tt_el *el = tt_find(nt_now->win, id);
  if (!el || !el->made || !tt_scrolls(el)) return;
  el->aside = el->made->aside = across, el->scroll = el->made->scroll = down;
  el->away = down < el->content - el->view - 4;
  if (nt_now->root.sticks) nt_show();
}
/* The person asks to go back, or presses beside what lies over the page. Says whether
   there was something to leave.
   @spec PHONE-040, PLACE-022 */
static bool nt_back(void) {
  tt_window *win = nt_now->win;
  if (win->menu) {
    for (int i = 0; i < win->count; i++) win->all[i]->open = false;
    win->menu = 0;
    nt_show();
    return true;
  }
  tt_el *top = 0;
  for (int i = 0; i < win->count; i++) {
    tt_el *el = win->all[i];
    if (!el->up || !tt_shown(win, el)) continue;
    bool over = el->kind == TT_POPUP || el->kind == TT_SHEET;
    if (over || (el->kind == TT_PAGE && !(top && top->kind != TT_PAGE))) top = el;
  }
  if (!top || (top->kind == TT_PAGE && !tt_yes(top->holds, "back"))) return false;
  if (top->kind == TT_SHEET && !tt_yes(top->holds, "close")) return true;
  nt_tells("Back", top->id, text_room(0));
  return true;
}
/* Keys were pressed on a computer. Says whether they are those of a shortcut.
   @spec NATIVE-045 */
static bool nt_key(int key, int holding) {
  tt_window *win = nt_now->win;
  tt_el *in = tt_find(win, win->focus.id), *el = tt_fits(win, in && in->kind == TT_FIELD, key, holding);
  if (el) nt_pressed(el->id, 0);
  return el;
}
/* A drawing was pressed here. The part drawn last lies on top.
   @spec DRAW-034 */
static void nt_touched(int id, double x, double y) {
  tt_el *el = tt_find(nt_now->win, id);
  if (!el || el->kind != TT_DRAWING || !el->made) return;
  nt_sketch what = nt_sketched(el);
  const nt_spot *found = 0;
  /* Something small is met a little beside it as well. */
  for (int slop = 0; slop <= 12 && !found; slop += 12)
    for (int i = 0; i < what.spot_count; i++) {
      const nt_spot *one = &what.spots[i];
      if (one->press && x >= one->left - slop && x < one->right + slop && y >= one->top - slop && y < one->bottom + slop) found = one;
    }
  if (found) nt_pressed(id, found->label);
  nt_let(&what);
}
/* Asks for the next picture of a game, once the last has been answered.
   @spec PAGE-014 */
static void nt_ticked(double gone) {
  static double left;
  tt_window *win = nt_now->win;
  left += gone;
  if (win->did < nt_now->waits) return;
  for (int i = 0; i < win->count; i++) {
    tt_el *el = win->all[i];
    if (el->kind != TT_DRAWING || !el->up || !el->room_w || !tt_yes(el->holds, "framed")) continue;
    char tick[200], place[80] = "null";
    if (nt_now->pointer) snprintf(place, sizeof place, "{\"across\":%.2f,\"down\":%.2f}", nt_now->pointer_x, nt_now->pointer_y);
    snprintf(tick, sizeof tick, ",\"tick\":{\"passed\":%.6f,\"held\":[],\"pressed\":[],\"pointer\":%s}", left, place);
    nt_now->waits = nt_tells("Ticked", el->id, text_say(text_room(0), tick));
  }
  left = 0;
}
/* The window has this much room, of which the system keeps some at the start, the top,
   the end and the foot. */
/* What a control needs has changed, though the program changed nothing. */
static void nt_grown(int id) {
  tt_el *el = tt_find(nt_now->win, id);
  if (nt_now->over || !el || !el->made) return;
  el->made->least = el->made->own = -1;
  memset(el->made->given, 0xff, sizeof el->made->given);
  nt_show();
}
static void nt_roomed(int wide, int tall, const int *inset) {
  nt_live *it = nt_now;
  if (it->wide == wide && it->tall == tall && !memcmp(it->inset, inset, sizeof it->inset)) return;
  it->wide = wide, it->tall = tall;
  memcpy(it->inset, inset, sizeof it->inset);
  nt_show();
}
static void nt_colored(const int *light, const int *dark, bool is_dark) {
  memcpy(nt_now->colors[0], light, sizeof nt_now->colors[0]), memcpy(nt_now->colors[1], dark, sizeof nt_now->colors[1]);
  nt_now->win->is_dark = is_dark;
  if (nt_now->shows) nt_anew();
}
/* Forgets every view, for a system that has to make them all again. */
static void nt_remake(void) {
  nt_live *it = nt_now;
  tt_window *win = it->win;
  for (int i = 0; i < win->count; i++)
    if (win->all[i]->made) nt_forget(win->all[i]->made), win->all[i]->made = 0;
  if (it->menu) nt_forget(it->menu), it->menu = 0;
  it->root.count = it->over_page.count = 0, it->root.worn = false;
}
/* Shows the words of the bug that ends this program. */
static int nt_parting(void *given) {
  text *words = given;
  nt.ended(words->at);
  drop(words);
  return false;
}
/* The person closed the app. */
static void nt_closes(void) {
  nt_live *it = nt_now;
  it->closed = true;
  if (it->over) return;
  pthread_mutex_lock(&turns);
  if (!it->over) it->crew->listens = false, wake_crew(&it->crew->jobs);
  pthread_mutex_unlock(&turns);
}
static void nt_run(T_Crew crew) {
  (void)tt_new, (void)nt_key, (void)nt_grown;
  nt_live *it = room_for(0, sizeof *it, 1, 0);
  *it = (nt_live){.crew = crew, .root = {.kind = TT_ROOT}, .over_page = {.id = -1, .kind = TT_ROOT}};
  it->win = room_for(0, sizeof *it->win, 1, 0);
  *it->win = (tt_window){.paper = 0xffffff, .cell_x = 1, .cell_y = 1, .choice = -1, .root = {.kind = TT_ROOT}, .measures = nt_measures, .parts = nt_parts, .hears = nt_hear, .to = it};
  nt_now = it;
  crew->page = (struct page *)it, crew->listens = true;
  pthread_cond_init(&crew->heard, 0);
}
