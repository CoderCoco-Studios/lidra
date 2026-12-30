//// terminal_first
/* Whether the program's app opens in a terminal, so its tests are as there.
   @spec TERM-072 */
static bool terminal_first(void) { return first_layer; }
//// layer
/* The layer the program runs on: 0 for the page, 1 for the terminal, 2 for lines, 3 for a window, 4 for a phone,
   5 for a window with the system's own controls. */
static int layer;
//// has_desktop
/* Whether a window that opens here would be seen. A service of Windows and what is started
   over SSH have a desktop too, but one that nobody sees. On macOS no window is drawn yet.
   @spec WINDOW-030, WINDOW-031 */
static bool has_desktop(void) {
#ifdef _WIN32
  USEROBJECTFLAGS how = {0};
  return GetUserObjectInformationW(GetProcessWindowStation(), UOI_FLAGS, &how, sizeof how, 0) && how.dwFlags & WSF_VISIBLE;
#elif defined __linux__
  const char *wayland = getenv("WAYLAND_DISPLAY"), *x = getenv("DISPLAY");
  return (wayland && *wayland) || (x && *x);
#else
  return false;
#endif
}
//// pick_layer
/* Finds the layer that the person asks for, or the first of these. A program that `picks`
   takes the page where no window can be seen. Says why and gives false when the program
   cannot run there.
   @spec TERM-003, TERM-004, TERM-005, WINDOW-030 */
static bool pick_layer(const char *const *names, int count, bool picks) {
  static const char *const all[] = {"page", "terminal", "lines", "window", "phone", "native window"};
  const char *asked = getenv("LIDRA_ON");
  bool found = false, lines = false;
  if (!asked || !*asked) asked = picks && !has_desktop() ? names[count - 1] : names[0];
  for (int i = 0; i < count; i++) {
    found |= !strcmp(names[i], asked);
    lines |= !strcmp(names[i], "terminal");
  }
  if (!found && !(lines && !strcmp(asked, "lines"))) {
    fprintf(stderr, "This program does not run on %s. It runs on ", asked);
    for (int i = 0; i < count; i++) fprintf(stderr, "%s%s", i == 0 ? "" : i + 1 == count && !lines ? " or " : ", ", names[i]);
    fprintf(stderr, "%s.\n", lines ? " or lines" : "");
    const char *adds = strcmp(asked, "lines") ? asked : "terminal";
    for (int i = 0; i < 6; i++) {
      if (i == 2 || i == 4 || strcmp(all[i], adds)) continue;
      fprintf(stderr, "  try: in the app line of the program, write on ");
      for (int j = 0; j < count; j++) fprintf(stderr, "%s, ", names[j]);
      fprintf(stderr, "%s\n", adds);
    }
    return false;
  }
  while (strcmp(all[layer], asked)) layer++;
  if (layer == 1 && !(isatty(0) && isatty(1))) {
    fprintf(stderr, "This program draws in a terminal, and there is none here.\n");
    return false;
  }
  return true;
}
//// tty_taken
/* Whether a screen is shown in the terminal now, so lines can't be read from it. */
static _Atomic bool tty_taken;
//// hears_lines
/* Whether this thread is the one that reads lines for the screen. */
static _Thread_local bool hears_lines;
//// tt_live
/* A screen in a real terminal. It has a thread of its own, which reads the keyboard and
   the mouse and draws. The program's orders come in behind `guards`.
   @spec TERM-010, TERM-012, TERM-037 */
/* A list of files to hand over: where it stands, what is there, and what is chosen. */
typedef struct { int id; char *at; char **names; int count, choice; text *wants; } tt_files;

typedef struct tt_live {
  T_Crew crew;
  tt_window *win;
  pthread_mutex_t guards;
  pthread_t draws;
  int wake[2];
  bool lines, dirty, answered, closing;
  _Atomic bool over;
  /* What the terminal shows now, and how it shows it. */
  tt_cell *front;
  int front_columns, front_rows, at_x, at_y, colors, sent_ink, sent_fill, sent_marks;
  bool whole, clean, cursor;
  text *title;
  int64_t began, drew, turned, ticked, asks_tick;
  /* What came from the keyboard and has not been understood yet. */
  char *typed;
  int64_t typed_size, typed_room, typed_at;
  bool pastes;
  /* The mouse: what it went down on, and the words it was dragged over. */
  tt_stop down;
  int down_x, down_y, to_x, to_y;
  bool selects, moved;
  tt_clip within;
  /* What is carried, and how far, in points. */
  int carries, by_mouse;
  double across, sinks;
  int64_t since;
  char *keys;
  tt_files files;
  /* The bytes for the terminal, gathered so that they go at once. */
  char *out;
  int64_t out_size, out_room;
} tt_live;
//// tty_was
#ifndef __wasm__
/* How the terminal was set before the program took it. */
#include <sys/ioctl.h>
#include <termios.h>
static struct termios tty_was;
#endif
//// tt_tty
/* What a signal or the end of the program needs to leave the terminal as it was. */
static struct { bool on, holds; volatile bool whole; volatile int below; int out, err, held; bool holds_err; } tt_tty;
//// tty_take
/* No echo, and each key at once. */
static void tty_take(void) {
#ifndef __wasm__
  struct termios raw = tty_was;
  raw.c_iflag &= ~(BRKINT | ICRNL | INLCR | IGNCR | INPCK | ISTRIP | IXON);
  raw.c_lflag &= ~(ECHO | ECHONL | ICANON | IEXTEN | ISIG);
  raw.c_cc[VMIN] = 1, raw.c_cc[VTIME] = 0;
  tcsetattr(0, TCSADRAIN, &raw);
#endif
}
//// tty_give
static void tty_give(void) {
#ifndef __wasm__
  tcsetattr(0, TCSAFLUSH, &tty_was);
#endif
}
//// tty_size
/* How many columns and rows the window has now. */
static void tty_size(int *columns, int *rows) {
#ifndef __wasm__
  struct winsize room = {0};
  bool well = !ioctl(tt_tty.out, TIOCGWINSZ, &room) && room.ws_col && room.ws_row;
  *columns = well ? room.ws_col : 80, *rows = well ? room.ws_row : 24;
#endif
}
//// tty_hold
/* Notes how the terminal is set, and keeps what the program prints for later. */
static bool tty_hold(void) {
#ifndef __wasm__
  char path[] = "/tmp/lidra-held-XXXXXX";
  if ((tt_tty.held = mkstemp(path)) < 0) return false;
  unlink(path);
  if (tcgetattr(0, &tty_was)) return close(tt_tty.held), false;
  fcntl(tt_tty.held, F_SETFD, FD_CLOEXEC);
  tt_tty.out = dup(1), tt_tty.err = dup(2), tt_tty.holds_err = isatty(2);
  fcntl(tt_tty.out, F_SETFD, FD_CLOEXEC), fcntl(tt_tty.err, F_SETFD, FD_CLOEXEC);
  dup2(tt_tty.held, 1);
  if (tt_tty.holds_err) dup2(tt_tty.held, 2);
  return true;
#endif
}
//// tty_new_wake
static bool tty_new_wake(int wake[2]) {
  if (pipe(wake)) return false;
  for (int i = 0; i < 2; i++) fcntl(wake[i], F_SETFD, FD_CLOEXEC), fcntl(wake[i], F_SETFL, O_NONBLOCK);
  return true;
}
//// tty_wakes
static void tty_wakes(const int wake[2]) { write(wake[1], "", 1); }
//// tty_end_wake
static void tty_end_wake(const int wake[2]) { close(wake[0]), close(wake[1]); }
//// tty_waits
/* Waits for so many milliseconds. Gives 1 for keys and 2 for a wake, or both, and less
   than 0 when it cannot wait. */
static int tty_waits(const int wake[2], int most) {
  struct pollfd all[2] = {{0, POLLIN}, {wake[0], POLLIN}};
  char some[4096];
  int ready = poll(all, 2, most);
  if (ready < 0) return errno == EINTR ? 0 : -1;
  if (all[1].revents) read(wake[0], some, sizeof some);
  return (all[0].revents ? 1 : 0) | (all[1].revents ? 2 : 0);
}
//// tty_reads
static ssize_t tty_reads(char *to, size_t size) { return read(0, to, size); }
//// tt_put_back
/* It calls nothing that a signal may not.
   @spec TERM-051, TERM-052 */
static void tt_put_back(void) {
  if (!__atomic_exchange_n(&tt_tty.on, false, __ATOMIC_SEQ_CST)) return;
  static const char ends[] = "\033[?7h\033[0m\033[?1006l\033[?1002l\033[?2004l\033[<u\033[?25h", leaves[] = "\033[?1049l";
  static const char last[] = "\033[23;2t\033[?2026l";
  char down[24];
  int size = 0, below = tt_tty.below, digits = 0;
  write(tt_tty.out, ends, sizeof ends - 1);
  if (tt_tty.whole) write(tt_tty.out, leaves, sizeof leaves - 1);
  else {
    if (below > 0) {
      char number[12];
      for (int left = below; left; left /= 10) number[digits++] = '0' + left % 10;
      down[size++] = '\033', down[size++] = '[';
      while (digits) down[size++] = number[--digits];
      down[size++] = 'B';
    }
    down[size++] = '\r', down[size++] = '\n';
    write(tt_tty.out, down, size);
  }
  write(tt_tty.out, last, sizeof last - 1);
  tty_give();
  tt_tty.whole = false, tt_tty.below = 0;
}
//// tt_let_out
/* Writes what the program printed while its screen was shown. */
static void tt_let_out(void) {
  if (!__atomic_exchange_n(&tt_tty.holds, false, __ATOMIC_SEQ_CST)) return;
  char some[4096];
  dup2(tt_tty.out, 1);
  if (tt_tty.holds_err) dup2(tt_tty.err, 2);
  lseek(tt_tty.held, 0, SEEK_SET);
  for (ssize_t size; (size = read(tt_tty.held, some, sizeof some)) > 0;) write(1, some, size);
  close(tt_tty.held);
  tty_taken = false;
}
//// tt_ended
/* Leaves the terminal as it was when a signal ends the program. */
static void tt_ended(int which) {
  tt_put_back();
  tt_let_out();
  signal(which, SIG_DFL);
  raise(which);
}
//// tt_left
static void tt_left(void) {
  fflush(stdout);
  tt_put_back();
  tt_let_out();
}
//// tt_now
/* The screen that is shown in the terminal, if one is. */
static tt_live *volatile tt_now;
//// tt_resumed
/* Whether the program goes on after a pause. */
static volatile sig_atomic_t tt_resumed;
//// tt_stirred
/* The window has another size, or the program goes on after a pause. */
static void tt_stirred(int which) {
  int was = errno;
  if (which == SIGCONT) tt_resumed = 1;
  if (tt_now) tty_wakes(tt_now->wake);
  errno = was;
}
//// tty_watch
/* Sees that whatever ends the program leaves the terminal as it was, and that another
   size of the window draws everything again. */
static void tty_watch(void) {
  static const int ends[] = {SIGINT, SIGTERM, SIGHUP, SIGQUIT, SIGSEGV, SIGBUS, SIGFPE, SIGILL, SIGABRT};
  for (int i = 0; i < (int)(sizeof ends / sizeof *ends); i++) signal(ends[i], tt_ended);
  signal(SIGWINCH, tt_stirred), signal(SIGCONT, tt_stirred);
}
//// tt_run
/* ---- Writing to the terminal ---- */

static void tt_put(tt_live *it, const char *at, int64_t size) {
  if (it->out_size + size > it->out_room) it->out_room = 2 * (it->out_size + size) + 4096, it->out = room_for(it->out, 1, it->out_room, 0);
  memcpy(it->out + it->out_size, at, size);
  it->out_size += size;
}
static void tt_say(tt_live *it, const char *words) { tt_put(it, words, strlen(words)); }
__attribute__((format(printf, 2, 3))) static void tt_sayf(tt_live *it, const char *format, ...) {
  char room[96];
  va_list values;
  va_start(values, format);
  vsnprintf(room, sizeof room, format, values);
  va_end(values);
  tt_say(it, room);
}
static void tt_flush(tt_live *it) {
  for (int64_t at = 0; at < it->out_size;) {
    ssize_t size = write(tt_tty.out, it->out + at, it->out_size - at);
    if (size < 0 && errno != EINTR && errno != EAGAIN) break;
    if (size > 0) at += size;
  }
  it->out_size = 0;
}
/* Words that the layer sends in a code, with nothing in them that could end it. */
static void tt_say_plain(tt_live *it, const text *words) {
  for (int64_t i = 0; i < words->size;) {
    int size, letter = letter_at((text *)words, i, &size);
    if (letter >= 0x20 && !(letter >= 0x7f && letter < 0xa0)) tt_put(it, words->at + i, size);
    i += size;
  }
}
/* @spec TERM-045 */
static void tt_copy(tt_live *it, text *words) {
  text *letters = bytes_to_base64(words);
  tt_say(it, "\033]52;c;");
  tt_put(it, letters->at, letters->size);
  tt_say(it, "\a");
  drop(letters);
  tt_flush(it);
}

/* ---- Colors ---- */

/* @spec TERM-033 */
static int tt_colors(void) {
  const char *none = getenv("NO_COLOR"), *many = getenv("COLORTERM"), *kind = getenv("TERM");
#ifdef _WIN32
  /* Every console there shows all colors, and none says so. */
  if (!kind) kind = "", many = "truecolor";
#endif
  if ((none && *none) || !kind || !strcmp(kind, "dumb")) return 0;
  if (many && (!strcmp(many, "truecolor") || !strcmp(many, "24bit"))) return 3;
  return strstr(kind, "256color") || strstr(kind, "kitty") || strstr(kind, "ghostty") ? 2 : 1;
}
static int tt_apart(int one, int other) {
  int red = (one >> 16 & 255) - (other >> 16 & 255), green = (one >> 8 & 255) - (other >> 8 & 255), blue = (one & 255) - (other & 255);
  return 2 * red * red + 4 * green * green + 3 * blue * blue;
}
/* One color in the words of this terminal, for the ink or for what is behind it. */
static void tt_say_color(tt_live *it, int color, bool behind) {
  if (color < 0 || !it->colors) return;
  if (it->colors == 3) return tt_sayf(it, ";%d;2;%d;%d;%d", behind ? 48 : 38, color >> 16 & 255, color >> 8 & 255, color & 255);
  static const int sixteen[] = {0x000000, 0xcd0000, 0x00cd00, 0xcdcd00, 0x0000ee, 0xcd00cd, 0x00cdcd, 0xe5e5e5, 0x7f7f7f, 0xff0000, 0x00ff00, 0xffff00, 0x5c5cff, 0xff00ff, 0x00ffff, 0xffffff};
  if (it->colors == 1) {
    int best = 0;
    for (int i = 1; i < 16; i++)
      if (tt_apart(color, sixteen[i]) < tt_apart(color, sixteen[best])) best = i;
    return tt_sayf(it, ";%d", (best < 8 ? 30 + best : 82 + best) + (behind ? 10 : 0));
  }
  static const int steps[] = {0, 95, 135, 175, 215, 255};
  int near[3], made = 0;
  for (int c = 0; c < 3; c++) {
    int one = color >> (16 - 8 * c) & 255;
    near[c] = 0;
    for (int i = 1; i < 6; i++)
      if (abs(one - steps[i]) < abs(one - steps[near[c]])) near[c] = i;
    made = made << 8 | steps[near[c]];
  }
  int mean = ((color >> 16 & 255) + (color >> 8 & 255) + (color & 255)) / 3, gray = tt_most(tt_least((mean - 3) / 10, 23), 0), level = 8 + 10 * gray;
  bool plain = tt_apart(color, level << 16 | level << 8 | level) < tt_apart(color, made);
  tt_sayf(it, ";%d;5;%d", behind ? 48 : 38, plain ? 232 + gray : 16 + 36 * near[0] + 6 * near[1] + near[2]);
}
static void tt_say_style(tt_live *it, const tt_cell *cell) {
  if (cell->ink == it->sent_ink && cell->fill == it->sent_fill && cell->marks == it->sent_marks) return;
  tt_say(it, "\033[0");
  if (cell->marks & TT_BOLD) tt_say(it, ";1");
  if (cell->marks & TT_FAINT) tt_say(it, ";2");
  if (cell->marks & TT_LINE) tt_say(it, ";4");
  if (cell->marks & TT_TURNED) tt_say(it, ";7");
  tt_say_color(it, cell->ink, false);
  tt_say_color(it, cell->fill, true);
  tt_say(it, "m");
  it->sent_ink = cell->ink, it->sent_fill = cell->fill, it->sent_marks = cell->marks;
}

/* ---- Drawing ---- */

/* Goes to a cell. Where the whole window is not drawn in, rows are counted from the
   first one drawn, since nothing says where in the window that is. */
static void tt_go(tt_live *it, int x, int y) {
  if (it->at_x == x && it->at_y == y) return;
  if (it->whole) tt_sayf(it, "\033[%d;%dH", y + 1, x + 1);
  else {
    if (y != it->at_y) tt_sayf(it, "\033[%d%c", abs(y - it->at_y), y > it->at_y ? 'B' : 'A');
    tt_say(it, "\r");
    if (x) tt_sayf(it, "\033[%dC", x);
  }
  it->at_x = x, it->at_y = y;
}
static bool tt_same_cell(const tt_cell *a, const tt_cell *b) { return a->size == b->size && a->wide == b->wide && a->marks == b->marks && a->ink == b->ink && a->fill == b->fill && !memcmp(a->at, b->at, a->size); }

/* Takes the terminal: no echo, each key at once, pasted text marked, and keys told apart
   where the terminal can. */
static void tt_begin_tty(tt_live *it) {
  tty_take();
  tt_tty.whole = false, tt_tty.below = 0, tt_tty.on = true;
  it->whole = it->clean = it->cursor = false;
  it->front_rows = it->at_x = it->at_y = 0;
  it->sent_ink = it->sent_fill = -9;
  tt_say(it, "\033[22;2t\033[?2004h\033[>1u");
  it->dirty = true;
}
/* Goes to the other screen of the terminal, or back from it.
   @spec TERM-010 */
static void tt_turn(tt_live *it, bool whole) {
  if (whole == it->whole) return;
  if (whole) {
    if (it->front_rows) tt_go(it, 0, 0), tt_say(it, "\033[0m\033[J");
    tt_say(it, "\033[<u\033[?1049h\033[>1u\033[?1002h\033[?1006h");
  } else tt_say(it, "\033[?1006l\033[?1002l\033[<u\033[?1049l\033[>1u");
  it->whole = tt_tty.whole = whole, tt_tty.below = 0;
  /* The other screen starts wherever the last one was, and this one where it was left. */
  it->front_rows = it->at_y = 0, it->at_x = whole ? -1 : 0, it->clean = false;
}
static void tt_over_files(tt_live *it);
/* The words that the mouse was dragged over, from one cell to another as text runs. */
static bool tt_in_selection(tt_live *it, int x, int y) {
  int from = it->down_y * it->win->columns + it->down_x, to = it->to_y * it->win->columns + it->to_x, at = y * it->win->columns + x;
  return it->selects && it->moved && x >= it->within.left && x < it->within.right && y >= it->within.top && y < it->within.bottom && at >= tt_least(from, to) && at <= tt_most(from, to);
}
static text *tt_selection(tt_live *it) {
  tt_window *win = it->win;
  text *made = text_room(64);
  int64_t ends = 0;
  int last = -1;
  for (int y = 0; y < win->rows; y++)
    for (int x = 0; x < win->columns; x++) {
      if (!tt_in_selection(it, x, y)) continue;
      if (last >= 0 && y != last) made->size = ends, made = text_say(made, "\n"), ends = made->size;
      last = y;
      tt_cell *cell = tt_at(win, x, y);
      made = text_put(made, cell->at, cell->size);
      if (cell->size && cell->at[0] != ' ') ends = made->size;
    }
  made->size = ends;
  return made;
}
/* Draws what has changed since the last time, as one update.
   @spec TERM-012, TERM-013, TERM-014, TERM-035, TERM-037 */
static void tt_draw_out(tt_live *it) {
  tt_window *win = it->win;
  int columns, most;
  tty_size(&columns, &most);
  int rows = most;
  if (win->columns != columns) win->columns = columns, win->rows = tt_least(win->rows, most), tt_resize(win, columns, win->rows);
  bool whole = tt_page_in(win, &win->root) || it->files.at;
  if (!whole) {
    if (win->rows != most) tt_resize(win, columns, most);
    rows = tt_most(tt_need(win), 1);
    whole = rows > most;
    if (whole) rows = most;
  }
  if (win->rows != rows) tt_resize(win, columns, rows);
  tt_show(win);
  if (it->files.at) tt_over_files(it);
  for (int y = 0; it->selects && it->moved && y < rows; y++)
    for (int x = 0; x < columns; x++)
      if (tt_in_selection(it, x, y)) tt_at(win, x, y)->marks ^= TT_TURNED;
  tt_say(it, "\033[?2026h");
  if (it->cursor) tt_say(it, "\033[?25l"), it->cursor = false;
  tt_say(it, "\033[?7l");
  tt_turn(it, whole);
  if (it->front_columns != columns || (whole && it->front_rows != rows)) it->clean = false;
  if (!it->clean) {
    if (it->front_rows || whole) tt_go(it, 0, 0);
    tt_say(it, "\033[0m\033[J");
    it->sent_ink = it->sent_fill = TT_NONE, it->sent_marks = 0;
    if (!whole) it->front_rows = 0;
  }
  it->front = room_for(it->front, sizeof *it->front, (int64_t)columns * rows, 0);
  int had = it->clean ? it->front_rows : 0;
  if (!whole && rows != it->front_rows) {
    if (rows > it->front_rows) {
      if (it->front_rows) tt_go(it, 0, it->front_rows - 1);
      for (int i = tt_most(it->front_rows, 1); i < rows; i++) tt_say(it, "\r\n"), it->at_y++, it->at_x = 0;
    } else {
      tt_go(it, 0, rows);
      tt_say(it, "\033[0m\033[J");
      it->sent_ink = it->sent_fill = TT_NONE, it->sent_marks = 0;
      tt_go(it, 0, rows - 1);
    }
  }
  for (int64_t i = (int64_t)columns * tt_least(had, rows); i < (int64_t)columns * rows; i++) it->front[i] = (tt_cell){.at = " ", .size = 1, .wide = 1, .ink = TT_NONE, .fill = TT_NONE};
  it->front_columns = columns, it->front_rows = rows, it->clean = true;
  for (int y = 0; y < rows; y++)
    for (int x = 0, must = 0; x < columns; x++) {
      tt_cell *cell = tt_at(win, x, y), *old = it->front + (int64_t)y * columns + x;
      bool same = tt_same_cell(cell, old) && !(cell->wide == 2 && x + 1 < columns && !tt_same_cell(cell + 1, old + 1));
      if (cell->wide && (must || !same)) {
        tt_go(it, x, y);
        tt_say_style(it, cell);
        tt_put(it, cell->at, cell->size);
        it->at_x += cell->wide;
        /* Terminals do not agree on how wide this is, so what follows is placed anew. */
        must = cell->odd;
        if (cell->odd) it->at_x = -1;
      }
      *old = *cell;
    }
  tt_say(it, "\033[?7h");
  /* What only colors the ends of rows must not spill into rows that come later. */
  if (it->sent_fill >= 0 || it->sent_marks) tt_say(it, "\033[0m"), it->sent_ink = it->sent_fill = TT_NONE, it->sent_marks = 0;
  if (win->cursor_x >= 0 && win->cursor_y >= 0) tt_go(it, win->cursor_x, win->cursor_y), tt_say(it, "\033[?25h"), it->cursor = true;
  tt_tty.below = rows - 1 - it->at_y;
  text *title = 0;
  for (int i = 0; i < win->count; i++)
    if (win->all[i]->kind == TT_PAGE && win->all[i]->up) title = tt_words(win->all[i]->holds, "title");
  if (title && !(it->title && text_same(title, it->title))) {
    tt_say(it, "\033]2;"), tt_say_plain(it, title), tt_say(it, "\a");
    if (it->title) drop(it->title);
    it->title = text_of(title->at, title->size);
  }
  tt_say(it, "\033[?2026l");
  tt_flush(it);
  it->dirty = false, it->drew = machine_time();
}

/* ---- Telling the program ---- */

/* @spec PAGE-013 */
static void tt_hear(void *to, text *line) {
  tt_live *it = to;
  pthread_mutex_lock(&turns);
  if (it->crew->listens && !it->over) crew_send(it->crew, (sent){.line = line});
  else drop(line);
  pthread_mutex_unlock(&turns);
}
/* One more thing that a report holds, as JSON. */
static text *tt_holds(text *to, const char *name, text *words) {
  to = text_say(text_say(text_say(to, ",\""), name), "\":");
  return words ? json_quote(to, words) : text_say(to, "null");
}
static int64_t tt_tells(tt_live *it, const char *what, int id, text *holds) {
  holds = text_put(holds, "", 1);
  int64_t told = tt_report(it->win, what, id, holds->at);
  drop(holds);
  return told;
}
static void tt_changed(tt_live *it, tt_el *el) {
  tt_window *win = it->win;
  tt_swap(&el->told, 0);
  el->told = text_of(el->own->at, el->own->size);
  el->changed = true, win->choice = -1, win->quits_offers = false, el->wrap_count = 0;
  el->asks = tt_tells(it, "Changed", el->id, tt_holds(text_room(0), "text", el->own));
}
static void tt_done(tt_live *it, tt_el *el) {
  if (!el->changed) return;
  el->changed = false;
  tt_swap(&el->told, 0);
  el->told = text_of(el->own->at, el->own->size);
  el->asks = tt_tells(it, "Done", el->id, tt_holds(text_room(0), "text", el->own));
}
static void tt_entered(tt_live *it, tt_el *el) {
  tt_done(it, el);
  tt_swap(&el->told, 0);
  el->told = text_of(el->own->at, el->own->size);
  el->asks = tt_tells(it, "Entered", el->id, text_room(0));
}
/* Changes a field: takes these bytes out and puts others in their place. */
static void tt_splice(tt_live *it, tt_el *el, int from, int end, const char *with, int size) {
  text *made = text_put(text_put(text_put(text_room(el->own->size + size), el->own->at, from), with, size), el->own->at + end, el->own->size - end);
  tt_swap(&el->own, 0);
  el->own = made, el->at = from + size;
  tt_changed(it, el);
}

/* ---- What the keyboard is on ---- */

static void tt_focus_on(tt_live *it, tt_stop stop) {
  tt_window *win = it->win;
  if (tt_same_stop(win->focus, stop)) return;
  tt_el *was = win->focus.id ? tt_find(win, win->focus.id) : 0;
  if (was && was->kind == TT_FIELD && was->id != stop.id) tt_done(it, was);
  win->focus = stop, win->choice = -1, win->quits_offers = false;
  for (int i = 0; i < win->stop_count; i++)
    if (tt_same_stop(win->stops[i], stop)) win->stop_at = i;
}
/* Scrolls whatever holds an element until it is in sight. */
static void tt_reveal(tt_el *el) {
  int y = el->y, h = el->h;
  if (tt_floats(el)) return;
  for (tt_el *up = el->up; up && up->kind != TT_ROOT; up = up->up) {
    if (up->worn.pinned) return;
    if (!tt_scrolls(up) || up->content <= up->view) continue;
    int top = up->y + (up->worn.edge ? 1 : 0) + up->worn.down, less = 0;
    if (y < top) less = y - top;
    else if (y + h > top + up->view) less = tt_least(y + h - top - up->view, y - top);
    if (!less) continue;
    if (up->kind == TT_FEED && !up->away) up->away = true, up->seen = up->content;
    up->scroll += less, y -= less;
  }
}
static void tt_next_stop(tt_live *it, int by) {
  tt_window *win = it->win;
  if (!win->stop_count) return;
  int at = win->focus.id ? (win->stop_at + by + win->stop_count) % win->stop_count : by > 0 ? 0 : win->stop_count - 1;
  tt_focus_on(it, win->stops[at]);
  tt_el *el = tt_find(win, win->focus.id);
  if (el && win->focus.what != 'r') tt_reveal(el);
}
/* The nearest thing to press in this direction, inside the same grid. */
static bool tt_beside(tt_live *it, int across, int down) {
  tt_window *win = it->win;
  tt_el *el = tt_find(win, win->focus.id), *grid = el;
  while (grid && grid->kind != TT_GRID && grid->kind != TT_ROOT) grid = grid->up;
  if (!el || !grid || grid->kind != TT_GRID) return false;
  int best = -1, least = 0;
  for (int i = 0; i < win->stop_count; i++) {
    tt_el *one = tt_find(win, win->stops[i].id), *up = one;
    while (up && up != grid) up = up->up;
    if (!up || one == el) continue;
    int x = 2 * one->x + one->w - 2 * el->x - el->w, y = 2 * (2 * one->y + one->h - 2 * el->y - el->h), ahead = across ? x * across : y * down, aside = across ? abs(y) : abs(x);
    if (ahead <= 0 || aside > ahead * 2) continue;
    if (best < 0 || ahead + 2 * aside < least) best = i, least = ahead + 2 * aside;
  }
  if (best < 0) return true;
  tt_focus_on(it, win->stops[best]);
  tt_reveal(tt_find(win, win->focus.id));
  return true;
}

/* ---- Scrolling ---- */

static tt_el *tt_first_scroller(tt_window *win, tt_el *el, bool feeds) {
  for (int i = 0; i < el->count; i++) {
    tt_el *one = el->in[i];
    if (!tt_there(win, one, one->worn_frame) || (one->kind == TT_MENU)) continue;
    if ((feeds ? one->kind == TT_FEED : tt_scrolls(one)) && one->content > one->view) return one;
    one = tt_first_scroller(win, one, feeds);
    if (one) return one;
  }
  return 0;
}
/* What the arrow keys scroll: what holds the keyboard's place, or else a feed. */
static tt_el *tt_scroller(tt_window *win) {
  for (tt_el *el = win->focus.id ? tt_find(win, win->focus.id) : 0; el && el->kind != TT_ROOT; el = el->up)
    if (tt_scrolls(el) && el->kind != TT_PAGE && el->content > el->view) return el;
  tt_el *in = win->modal ? win->modal : &win->root, *found = tt_first_scroller(win, in, true);
  return found ? found : tt_first_scroller(win, in, false);
}
/* @spec TERM-021 */
static bool tt_scroll_by(tt_el *el, int rows, int columns) {
  if (!el) return false;
  if (columns) el->aside = tt_most(el->aside + columns, 0);
  if (!rows) return columns != 0;
  if (el->kind == TT_FEED && !el->away) el->away = true, el->seen = el->content;
  el->scroll = tt_most(tt_least(el->scroll + rows, el->content - el->view), 0);
  if (el->scroll >= el->content - el->view) el->away = false;
  return true;
}

/* ---- Finding words ---- */

static bool tt_has_words(tt_el *el, text *wanted) {
  if (el->kind != TT_WORDS && el->kind != TT_PROSE && el->kind != TT_READOUT) return false;
  text *own = el->kind == TT_PROSE ? tt_prose(el) : tt_words(el->holds, "words");
  bool found = false;
  for (int64_t i = 0; !found && i + wanted->size <= own->size; i++) found = !strncasecmp(own->at + i, wanted->at, wanted->size);
  if (el->kind == TT_PROSE) drop(own);
  return found;
}
static void tt_list_found(tt_el *in, text *wanted, int **found, int *count) {
  for (int i = 0; i < in->count; i++) {
    if (tt_has_words(in->in[i], wanted)) *found = room_for(*found, sizeof **found, *count + 1, 0), (*found)[(*count)++] = in->in[i]->id;
    tt_list_found(in->in[i], wanted, found, count);
  }
}
/* Goes to the next words that match, or stays where they still do. The last ones come
   first, since those are the newest. */
static void tt_find_words(tt_live *it, int by) {
  tt_window *win = it->win;
  int *found = 0, count = 0, at = -1;
  if (win->finds->size) tt_list_found(win->modal ? win->modal : &win->root, win->finds, &found, &count);
  for (int i = 0; i < count; i++)
    if (found[i] == win->found) at = i;
  win->found = count ? found[at < 0 ? count - 1 : (at + by + count) % count] : 0;
  free(found);
  tt_el *el = win->found ? tt_find(win, win->found) : 0;
  if (el && tt_shown(win, el)) tt_reveal(el);
}
static void tt_stop_finding(tt_window *win) { tt_swap(&win->finds, 0), win->found = 0; }

/* ---- Files to hand over ---- */

static void tt_drop_names(tt_files *of) {
  for (int i = 0; i < of->count; i++) free(of->names[i]);
  of->count = 0;
}
static int tt_by_name(const void *a, const void *b) {
  const char *one = *(char *const *)a, *other = *(char *const *)b;
  bool folder = one[strlen(one) - 1] == '/', folders = other[strlen(other) - 1] == '/';
  return folder != folders ? folders - folder : strcasecmp(one, other);
}
static void tt_list_files(tt_live *it) {
  tt_files *of = &it->files;
  tt_drop_names(of);
  DIR *folder = opendir(of->at);
  for (struct dirent *one; folder && (one = readdir(folder));) {
    if (one->d_name[0] == '.' && !(of->wants->size && of->wants->at[0] == '.')) continue;
    if (!strcmp(one->d_name, ".") || !strcmp(one->d_name, "..")) continue;
    bool fits = !of->wants->size;
    int size = strlen(one->d_name);
    for (int i = 0; !fits && i + of->wants->size <= size; i++) fits = !strncasecmp(one->d_name + i, of->wants->at, of->wants->size);
    if (!fits) continue;
    char *whole = room_for(0, 1, strlen(of->at) + size + 3, 0);
    struct stat about;
    sprintf(whole, "%s/%s", of->at, one->d_name);
    bool there = !stat(whole, &about), inside = there && S_ISDIR(about.st_mode);
    if (there && (inside || S_ISREG(about.st_mode))) {
      sprintf(whole, "%s%s", one->d_name, inside ? "/" : "");
      of->names = room_for(of->names, sizeof *of->names, of->count + 1, 0);
      of->names[of->count++] = whole;
    } else free(whole);
  }
  if (folder) closedir(folder);
  if (of->count) qsort(of->names, of->count, sizeof *of->names, tt_by_name);
  of->choice = 0;
}
static void tt_open_files(tt_live *it, int id) {
  char at[4096];
  if (!getcwd(at, sizeof at)) strcpy(at, "/");
  it->files.id = id, it->files.at = strdup(at), it->files.wants = text_room(0);
  tt_list_files(it);
}
static void tt_close_files(tt_live *it) {
  tt_drop_names(&it->files);
  free(it->files.at), free(it->files.names), drop(it->files.wants);
  it->files = (tt_files){0};
}
/* Gives the program a file that the person chose.
   @spec LAYER-014 */
static void tt_hand(tt_live *it, int id, const char *path) {
  FILE *file = fopen(path, "rb");
  text *all = text_room(0), *notice = 0;
  char some[16384];
  if (!file) notice = text_say(text_room(0), "This file could not be read.");
  for (size_t size; file && !notice && (size = fread(some, 1, sizeof some, file));) {
    all = text_put(all, some, size);
    if (all->size > 150000000) notice = text_say(text_room(0), "These files are too large to hand over here.");
  }
  if (file) fclose(file);
  if (notice) tt_swap(&it->win->notice, notice), drop(notice);
  else {
    const char *name = strrchr(path, '/'), *ends;
    name = name ? name + 1 : path;
    ends = strrchr(name, '.');
    const char *kind = kind_by_end(ends ? ends + 1 : "", ends ? strlen(ends + 1) : 0);
    text *called = readable(name, strlen(name)), *letters = bytes_to_base64(all), *said = text_say(text_of(kind, strlen(kind)), "");
    text *holds = json_quote(text_say(text_room(0), ",\"files\":[{\"name\":"), called);
    holds = text_add(text_say(tt_holds(holds, "kind", said), ",\"bytes\":\""), letters);
    tt_tells(it, "Handed", id, text_say(holds, "\"}]"));
    drop(called), drop(letters), drop(said);
  }
  drop(all);
}
static void tt_over_files(tt_live *it) {
  tt_window *win = it->win;
  tt_files *of = &it->files;
  tt_pen pen = {{0, 0, win->columns, win->rows}, TT_AUTO, 0};
  int wide = tt_least(win->columns, 64), tall = tt_most(tt_least(win->rows - 2, 20), 5), x = (win->columns - wide) / 2, y = tt_most((win->rows - tall) / 2, 0), room = tall - 4;
  win->hit_count = 0;
  tt_blank(win, x, y, wide, tall);
  if (win->paper >= 0) tt_paint(win, tt_role(1), x, y, wide, tall, pen.clip);
  tt_box(win, pen, x, y, wide, tall, true);
  pen.clip = (tt_clip){x + 2, y, x + wide - 2, y + tall};
  text *at = readable(of->at, strlen(of->at));
  int long_by = tt_most(tt_widest(at) - wide + 6, 0);
  tt_pen name = pen;
  name.marks = TT_BOLD;
  tt_write(win, name, x + 2 - long_by, y + 1, at, 0, at->size);
  drop(at);
  win->cursor_x = tt_least(tt_write(win, pen, tt_print(win, pen, x + 2, y + 2, "Find: "), y + 2, of->wants, 0, of->wants->size), x + wide - 2), win->cursor_y = y + 2;
  int first = tt_most(tt_least(of->choice - room / 2, of->count - room), 0);
  for (int i = 0; i < room && first + i < of->count; i++) {
    tt_pen own = pen;
    int row = y + 3 + i;
    if (first + i == of->choice) {
      own.marks = TT_TURNED;
      for (int c = x + 2; c < x + wide - 2; c++) tt_glyph(win, own, c, row, " ", 1, 1, false);
    }
    text *words = readable(of->names[first + i], strlen(of->names[first + i]));
    tt_write(win, own, tt_print(win, own, x + 2, row, first + i == of->choice ? "▸ " : "  "), row, words, 0, words->size);
    drop(words);
    tt_hits(win, x + 2, row, wide - 4, 1, pen.clip, (tt_stop){of->id, first + i, 'L'});
  }
  if (!of->count) pen.marks = TT_FAINT, tt_print(win, pen, x + 4, y + 3, "No files here.");
}
static void tt_choose_file(tt_live *it, int which) {
  tt_files *of = &it->files;
  if (which < 0 || which >= of->count) return;
  const char *name = of->names[which];
  char *path = room_for(0, 1, strlen(of->at) + strlen(name) + 2, 0);
  sprintf(path, "%s/%s", strcmp(of->at, "/") ? of->at : "", name);
  if (path[strlen(path) - 1] == '/') {
    path[strlen(path) - 1] = 0;
    free(of->at), drop(of->wants);
    of->at = path, of->wants = text_room(0);
    return tt_list_files(it);
  }
  int id = of->id;
  tt_close_files(it);
  tt_hand(it, id, path);
  free(path);
}
static void tt_key_files(tt_live *it, int key, int holding, const char *letters, int size) {
  tt_files *of = &it->files;
  if (key == TT_ESCAPE) return tt_close_files(it);
  if (key == TT_UP) of->choice = tt_most(of->choice - 1, 0);
  else if (key == TT_DOWN) of->choice = tt_most(tt_least(of->choice + 1, of->count - 1), 0);
  else if (key == TT_PAGE_UP) of->choice = tt_most(of->choice - 10, 0);
  else if (key == TT_PAGE_DOWN) of->choice = tt_most(tt_least(of->choice + 10, of->count - 1), 0);
  else if (key == TT_ENTER || key == TT_RIGHT) tt_choose_file(it, of->choice);
  else if (key == TT_LEFT || (key == TT_BACKSPACE && !of->wants->size)) {
    char *cut = strrchr(of->at, '/');
    if (cut == of->at) cut++;
    if (cut) *cut = 0;
    tt_list_files(it);
  } else if (key == TT_BACKSPACE) {
    while (of->wants->size && (of->wants->at[--of->wants->size] & 0xc0) == 0x80) {}
    tt_list_files(it);
  } else if (size && !(holding & (TT_CONTROL | TT_ALT))) of->wants = text_put(of->wants, letters, size), tt_list_files(it);
}

/* ---- Doing ---- */

static void tt_close_menu(tt_live *it) {
  tt_window *win = it->win;
  tt_el *menu = win->menu ? tt_find(win, win->menu) : 0;
  win->menu = 0;
  if (menu) menu->open = false, win->focus = (tt_stop){menu->id, -1, 'm'};
}
/* @spec TERM-023 */
static void tt_take_offer(tt_live *it, tt_el *el, int at) {
  text *words = tt_offer(el, at);
  tt_splice(it, el, 0, el->own->size, words->at, words->size);
  it->win->quits_offers = true;
}
static void tt_do(tt_live *it, tt_stop stop) {
  tt_window *win = it->win;
  tt_el *el = tt_find(win, stop.id);
  if (!el) return;
  switch (stop.what) {
    case 'p': {
      text *part = 0;
      if (el->kind == TT_PROSE) part = text_add_int(text_room(8), stop.part);
      if (el->kind == TT_DRAWING) {
        int left = stop.part;
        const text *label = tt_spot(tt_get(el->holds, "shapes"), &left);
        if (label) part = text_of(label->at, label->size);
      }
      /* @spec LAYER-015 */
      const tt_value *copies = tt_get(el->holds, "copies");
      if (el->kind == TT_BUTTON && copies->kind == 't') tt_copy(it, copies->words);
      if (win->menu) tt_close_menu(it);
      tt_tells(it, "Pressed", el->id, tt_holds(text_room(0), "part", part));
      if (part) drop(part);
      return;
    }
    case 'm':
      if (el->open) return tt_close_menu(it);
      el->open = true, win->menu = el->id, win->focus = (tt_stop){0};
      return;
    case 'b': tt_tells(it, "Back", el->id, text_room(0)); return;
    case 'l': tt_open_files(it, el->id); return;
    case 'n': el->away = false; return;
    case 'o': tt_take_offer(it, el, stop.part); return;
    default: return;
  }
}
static double tt_slide_step(tt_el *el) {
  double least = tt_num(el->holds, "least"), most = tt_num(el->holds, "most");
  return least == floor(least) && most == floor(most) && most - least >= 10 ? 1 : (most - least) / 100;
}
static void tt_slide(tt_live *it, tt_el *el, double to) {
  double least = tt_num(el->holds, "least"), most = tt_num(el->holds, "most"), step = tt_slide_step(el);
  if (step > 0) to = least + round((to - least) / step) * step;
  to = to < least ? least : to > most ? most : to;
  if (to == el->value) return;
  el->value = el->value_told = to, el->has_told = true;
  text *said = tt_number(to), *holds = text_add(text_say(text_room(32), ",\"value\":"), said);
  drop(said);
  el->asks = tt_tells(it, "Slid", el->id, holds);
}

/* ---- Carrying ---- */

/* The landing that what is carried is over. */
static tt_el *tt_landing(tt_live *it, tt_el *el) {
  tt_window *win = it->win;
  int x = it->by_mouse ? it->to_x : el->x + el->w / 2, y = it->by_mouse ? it->to_y : el->y + el->h / 2;
  tt_el *found = 0;
  for (int i = 0; i < win->count; i++) {
    tt_el *one = win->all[i];
    if (one->kind != TT_LANDING || !one->up || x < one->x || x >= one->x + one->w || y < one->y || y >= one->y + one->h || !tt_shown(win, one)) continue;
    bool inside = false;
    for (tt_el *up = one; up; up = up->up) inside |= up == el;
    if (!inside && (!found || one->w * one->h <= found->w * found->h)) found = one;
  }
  return found;
}
static void tt_mark_landing(tt_live *it, tt_el *on) {
  for (int i = 0; i < it->win->count; i++)
    if (it->win->all[i]->kind == TT_LANDING) it->win->all[i]->open = it->win->all[i] == on;
}
/* @spec MOVE-027, MOVE-028, MOVE-029 */
static void tt_carry(tt_live *it, tt_el *el, double across, double down) {
  const tt_value *along = tt_get(el->holds, "along");
  int was_x = el->off_x, was_y = el->off_y;
  if (tt_case_is(along, "Down")) across = 0;
  if (tt_case_is(along, "Across")) down = 0;
  it->carries = el->id, it->across = across, it->sinks = down;
  el->off_x = (int)round(across / 8), el->off_y = (int)round(down / 16), el->has_told = false;
  el->x += el->off_x - was_x, el->y += el->off_y - was_y;
  tt_mark_landing(it, tt_landing(it, el));
}
static void tt_let_go(tt_live *it, bool drops) {
  tt_el *el = tt_find(it->win, it->carries);
  it->carries = 0;
  tt_mark_landing(it, 0);
  if (!el) return;
  if (!drops) {
    el->off_x = el->off_y = 0;
    return;
  }
  tt_el *onto = tt_landing(it, el);
  char room[120];
  snprintf(room, sizeof room, ",\"across\":%d,\"down\":%d,\"speed_across\":0,\"speed_down\":0", (int)it->across, (int)it->sinks);
  el->has_told = true;
  el->asks = tt_tells(it, "Dropped", el->id, tt_holds(text_say(text_room(0), room), "onto", onto ? tt_words(onto->holds, "label") : 0));
}

/* ---- Keys ---- */

static bool tt_shortcut(tt_live *it, int key, int holding) {
  tt_window *win = it->win;
  tt_el *el = tt_fits(win, win->focus.what == 'f', key, holding);
  if (el) tt_tells(it, "Pressed", el->id, tt_holds(text_room(0), "part", 0));
  return el;
}
static int tt_before(text *of, int at) {
  int from = 0;
  for (int next = 0; next < at; next = character_end(of, next)) from = next;
  return from;
}
static bool tt_is_blank(text *of, int at) { return of->at[at] == ' ' || of->at[at] == '\n' || of->at[at] == '\t'; }
static int tt_word_before(text *of, int at) {
  while (at > 0 && tt_is_blank(of, at - 1)) at--;
  while (at > 0 && !tt_is_blank(of, at - 1)) at--;
  return at;
}
static int tt_word_after(text *of, int at) {
  while (at < of->size && tt_is_blank(of, at)) at++;
  while (at < of->size && !tt_is_blank(of, at)) at++;
  return at;
}
static int tt_field_inner(const tt_el *el) { return tt_most(el->w - tt_across_in(&el->worn) - 3, 1); }
/* The place in a line nearest to this many columns from its start. */
static int tt_place_in(text *of, int from, int end, int across) {
  bool odd;
  int at = from, wide = 0;
  while (at < end) {
    int next = character_end(of, at), one = tt_columns(of, at, next, &odd);
    if (wide + one > across) break;
    wide += one, at = next;
  }
  return at;
}
/* Goes to the start or the end of the line that the cursor is in. */
static void tt_line_end(tt_el *el, bool last) {
  tt_lines lines = {0};
  int row = 0;
  tt_wrap(el->own, tt_num(el->holds, "lines") > 1 ? tt_field_inner(el) : 1 << 30, &lines);
  for (int i = 0; i < lines.count; i++)
    if (el->at >= lines.at[i].from) row = i;
  el->at = last ? lines.at[row].end : lines.at[row].from;
  free(lines.at);
}
/* Goes a line up or down in a field of several. Gives false when there is none. */
static bool tt_line_by(tt_el *el, int by) {
  tt_lines lines = {0};
  int row = 0;
  tt_wrap(el->own, tt_field_inner(el), &lines);
  for (int i = 0; i < lines.count; i++)
    if (el->at >= lines.at[i].from) row = i;
  int to = row + by, across = tt_wide_in(el->own, lines.at[row].from, el->at);
  bool can = to >= 0 && to < lines.count;
  if (can) el->at = tt_place_in(el->own, lines.at[to].from, lines.at[to].end, across);
  free(lines.at);
  return can;
}
static bool tt_key_field(tt_live *it, tt_el *el, int key, int holding, const char *letters, int size) {
  tt_window *win = it->win;
  tt_el *of;
  text *own = el->own;
  int offers = tt_offers(win, &of), many = tt_num(el->holds, "lines") > 1, control = holding & TT_CONTROL, alt = holding & TT_ALT;
  if (offers && !control && !alt) {
    if (key == TT_DOWN) return win->choice = (win->choice + 1) % offers, true;
    if (key == TT_UP) return win->choice = win->choice <= 0 ? offers - 1 : win->choice - 1, true;
    if (key == TT_ENTER && !holding && win->choice >= 0) return tt_take_offer(it, el, tt_least(win->choice, offers - 1)), true;
    if (key == TT_ESCAPE) return win->quits_offers = true;
  }
  if (many && ((key == TT_ENTER && (holding & (TT_SHIFT | TT_ALT) || !tt_yes(el->holds, "enters"))) || (key == 'j' && control))) return tt_splice(it, el, el->at, el->at, "\n", 1), true;
  if (key == TT_ENTER) return tt_entered(it, el), true;
  if (key == TT_BACKSPACE && el->at) return tt_splice(it, el, alt || control ? tt_word_before(own, el->at) : tt_before(own, el->at), el->at, "", 0), true;
  if (key == TT_DELETE && el->at < own->size) return tt_splice(it, el, el->at, alt || control ? tt_word_after(own, el->at) : character_end(own, el->at), "", 0), true;
  if (key == TT_BACKSPACE || key == TT_DELETE) return true;
  if (key == 'w' && control) return el->at ? tt_splice(it, el, tt_word_before(own, el->at), el->at, "", 0) : (void)0, true;
  if (key == 'u' && control) return el->at ? tt_splice(it, el, 0, el->at, "", 0) : (void)0, true;
  if (key == 'k' && control) return el->at < own->size ? tt_splice(it, el, el->at, own->size, "", 0) : (void)0, true;
  if ((key == TT_LEFT && (control || alt)) || (key == 'b' && alt)) return el->at = tt_word_before(own, el->at), true;
  if ((key == TT_RIGHT && (control || alt)) || (key == 'f' && alt)) return el->at = tt_word_after(own, el->at), true;
  if (key == TT_LEFT) return el->at = tt_before(own, el->at), true;
  if (key == TT_RIGHT) return el->at = el->at < own->size ? character_end(own, el->at) : el->at, true;
  if (key == TT_HOME || (key == 'a' && control)) return tt_line_end(el, false), true;
  if (key == TT_LAST || (key == 'e' && control)) return tt_line_end(el, true), true;
  if (many && key == TT_UP && tt_line_by(el, -1)) return true;
  if (many && key == TT_DOWN && tt_line_by(el, 1)) return true;
  if (size && !control && !alt) return tt_splice(it, el, el->at, el->at, letters, size), true;
  return false;
}
/* The popup that lies over the others now. */
static tt_el *tt_top_popup(tt_window *win) {
  for (int i = win->count - 1; i >= 0; i--) {
    tt_el *el = win->all[i];
    if (el->kind == TT_POPUP && el->up && tt_sheet_of(el) == win->modal && tt_shown(win, el)) return el;
  }
  return 0;
}
static bool tt_within(int x, int y, int left, int top, int w, int h) { return x >= left && x < left + w && y >= top && y < top + h; }
/* @spec PLACE-022, PLACE-023 */
static void tt_press_outside(tt_live *it, int x, int y) {
  tt_el *popup = tt_top_popup(it->win), *block = popup ? tt_block(popup) : 0;
  if (!popup || it->win->menu || tt_within(x, y, popup->x, popup->y, popup->w, popup->h)) return;
  bool on = block && block->kind != TT_ROOM && tt_within(x, y, block->x, block->y, block->w, block->h);
  for (int i = 0; block && block->kind == TT_ROOM && i < block->count; i++) on |= tt_within(x, y, block->in[i]->x, block->in[i]->y, block->in[i]->w, block->in[i]->h);
  if (!on) tt_tells(it, "Back", popup->id, text_room(0));
}
static tt_el *tt_top(tt_window *win) {
  tt_el *popup = tt_top_popup(win);
  if (popup) return popup;
  if (win->modal) return tt_yes(win->modal->holds, "close") ? win->modal : 0;
  for (int i = win->count - 1; i >= 0; i--)
    if (win->all[i]->kind == TT_PAGE && win->all[i]->up && tt_yes(win->all[i]->holds, "back")) return win->all[i];
  return 0;
}
/* Asks the app to close, as leaving a page does. */
static void tt_close(tt_live *it) {
  if (it->closing) {
    /* It was asked before and has not closed, so the person means it. */
    tt_left();
    signal(SIGINT, SIG_DFL);
    raise(SIGINT);
    _exit(130);
  }
  it->closing = true;
  pthread_mutex_lock(&turns);
  it->crew->listens = false, wake_crew(&it->crew->jobs);
  pthread_mutex_unlock(&turns);
}
/* A program cannot be paused from its window on Windows.
   @spec TERM-054 */
static void tt_pause(tt_live *it) {
#ifndef _WIN32
  tt_flush(it);
  tt_put_back();
  tt_resumed = 0;
  kill(0, SIGTSTP);
  for (int turn = 0; turn < 30 && !tt_resumed; turn++) tty_waits(it->wake, 10);
  /* Seen here, so the next byte that wakes the drawing is not taken for it. */
  tt_resumed = 0;
  tt_begin_tty(it);
#endif
}
/* @spec TERM-040 */
static void tt_key(tt_live *it, int key, int holding, const char *letters, int size) {
  tt_window *win = it->win;
  it->dirty = true, it->selects = false;
  if (key >= 'A' && key <= 'Z') key += 32, holding |= TT_SHIFT;
  if (key == 'c' && holding == TT_CONTROL) return tt_close(it);
  if (it->files.at) return tt_key_files(it, key, holding, letters, size);
  if (win->finds) {
    if (key == TT_ESCAPE || (key == 'f' && holding == TT_CONTROL)) return tt_stop_finding(win);
    if (key == TT_ENTER || key == TT_UP) return tt_find_words(it, holding & TT_SHIFT ? 1 : -1);
    if (key == TT_DOWN) return tt_find_words(it, 1);
    if (key == TT_BACKSPACE) {
      win->finds->size = tt_before(win->finds, win->finds->size), win->found = 0;
      return tt_find_words(it, 0);
    }
    if (size && !(holding & (TT_CONTROL | TT_ALT))) win->finds = text_put(win->finds, letters, size), win->found = 0, tt_find_words(it, 0);
    return;
  }
  tt_el *el = win->focus.id ? tt_find(win, win->focus.id) : 0;
  int across = key == TT_LEFT ? -1 : key == TT_RIGHT ? 1 : 0, down = key == TT_UP ? -1 : key == TT_DOWN ? 1 : 0;
  if (it->carries && el && el->id == it->carries) {
    if (across || down) return it->by_mouse = false, tt_carry(it, el, it->across + across * 8, it->sinks + down * 16);
    if (key == TT_ENTER || key == ' ') return tt_let_go(it, true);
    tt_let_go(it, false);
    if (key == TT_ESCAPE) return;
  }
  if (win->menu) {
    if (key == TT_ESCAPE) return tt_close_menu(it);
    if (down) return tt_next_stop(it, down);
  }
  tt_el *of;
  if (key == TT_ESCAPE && tt_offers(win, &of) && !win->quits_offers) {
    win->quits_offers = true;
    return;
  }
  if (tt_shortcut(it, key, holding)) return;
  if (key == 'z' && holding == TT_CONTROL) return tt_pause(it);
  if (key == 'f' && holding == TT_CONTROL && tt_scroller(win)) {
    win->finds = text_room(16), win->found = 0;
    return;
  }
  if (key == TT_ESCAPE) {
    tt_el *top = tt_top(win);
    if (top) tt_tells(it, "Back", top->id, text_room(0));
    return;
  }
  if (key == TT_TAB) return tt_next_stop(it, holding & TT_SHIFT ? -1 : 1);
  if (el && win->focus.what == 'f' && tt_key_field(it, el, key, holding, letters, size)) return;
  if (el && (key == TT_ENTER || key == ' ') && !(holding & ~TT_SHIFT) && win->focus.what != 'f' && win->focus.what != 's' && win->focus.what != 'r') {
    if (win->focus.what == 'd') return it->by_mouse = false, tt_carry(it, el, 0, 0);
    return tt_do(it, win->focus);
  }
  if (el && win->focus.what == 's') {
    double step = tt_slide_step(el);
    if (across || down) return tt_slide(it, el, el->value + step * (across ? across : -down));
    if (key == TT_PAGE_UP || key == TT_PAGE_DOWN) return tt_slide(it, el, el->value + step * (key == TT_PAGE_UP ? 10 : -10));
    if (key == TT_HOME || key == TT_LAST) return tt_slide(it, el, tt_num(el->holds, key == TT_HOME ? "least" : "most"));
  }
  if (it->keys) {
    text *name = text_room(24);
    if (tt_key_name(key)) name = text_say(text_say(text_say(name, "\""), tt_key_name(key)), "\"");
    else if (key >= TT_F1) name = text_say(text_add_int(text_say(name, "{\"Numbered\":{\"number\":"), key - TT_F1 + 1), "}}");
    else {
      text *letter = text_put_letter(text_room(4), key);
      name = text_say(json_quote(text_say(name, "{\"Character\":{\"letter\":"), letter), "}}");
      drop(letter);
    }
    name = text_put(name, "", 1);
    free(it->keys);
    it->keys = strdup(name->at), it->since = machine_time();
    drop(name);
    if (across || down || !el) return;
  }
  if (el && (across || down) && win->focus.what != 'f' && tt_beside(it, across, down)) return;
  tt_el *scrolls = tt_scroller(win);
  if (!scrolls) return;
  int page = tt_most(scrolls->view - 1, 1);
  if (across && scrolls->content_wide > scrolls->w) tt_scroll_by(scrolls, 0, across * 4);
  else if (down) tt_scroll_by(scrolls, down, 0);
  else if (key == TT_PAGE_UP || key == TT_PAGE_DOWN || key == ' ') tt_scroll_by(scrolls, key == TT_PAGE_UP ? -page : page, 0);
  else if (key == TT_HOME || key == TT_LAST) tt_scroll_by(scrolls, key == TT_HOME ? -scrolls->content : scrolls->content, 0);
}
/* @spec TERM-044 */
static void tt_paste(tt_live *it, const char *at, int64_t size) {
  tt_window *win = it->win;
  tt_el *el = win->focus.id ? tt_find(win, win->focus.id) : 0;
  text *all = readable(at, size), *kept = text_room(size);
  bool many = el && el->kind == TT_FIELD && tt_num(el->holds, "lines") > 1;
  it->dirty = true;
  for (int64_t i = 0; i < all->size; i++) {
    char letter = all->at[i];
    if (letter == '\r' && i + 1 < all->size && all->at[i + 1] == '\n') continue;
    if (letter == '\r') letter = '\n';
    if (letter == '\n' && !many) letter = ' ';
    if ((unsigned char)letter < ' ' && letter != '\n' && letter != '\t') continue;
    kept = text_put(kept, &letter, 1);
  }
  if (it->files.at) it->files.wants = text_add(it->files.wants, kept), tt_list_files(it);
  else if (win->finds) win->finds = text_add(win->finds, kept), win->found = 0, tt_find_words(it, 0);
  else if (win->focus.what == 'f' && el) tt_splice(it, el, el->at, el->at, kept->at, kept->size);
  else if (win->focus.what == 'l' && el) {
    /* A file dropped on a terminal comes as its path. */
    text *path = text_room(kept->size);
    for (int64_t i = 0; i < kept->size; i++)
      if (kept->at[i] != '\'' && !(kept->at[i] == '\\' && i + 1 < kept->size) && !(kept->at[i] == ' ' && i + 1 == kept->size)) path = text_put(path, kept->at + i, 1);
    path = text_put(path, "", 1);
    struct stat about;
    if (!stat(path->at, &about) && S_ISREG(about.st_mode)) tt_hand(it, el->id, path->at);
    drop(path);
  }
  drop(all), drop(kept);
}

/* ---- The mouse ---- */

static bool tt_hit_at(tt_window *win, int x, int y, tt_hit *found) {
  for (int i = win->hit_count - 1; i >= 0; i--) {
    tt_hit one = win->hits[i];
    if (x >= one.x && x < one.x + one.w && y >= one.y && y < one.y + one.h) return *found = one, true;
  }
  return false;
}
static tt_el *tt_scroller_at(tt_window *win, tt_el *in, int x, int y) {
  tt_el *found = 0;
  for (int i = 0; i < in->count; i++) {
    tt_el *one = in->in[i], *deeper = tt_scroller_at(win, one, x, y);
    if (deeper) found = deeper;
    else if (tt_scrolls(one) && one->content > one->view && x >= one->x && x < one->x + one->w && y >= one->y && y < one->y + one->h && tt_shown(win, one)) found = one;
  }
  return found;
}
static void tt_slide_to(tt_live *it, tt_el *el, tt_hit hit, int x) {
  double least = tt_num(el->holds, "least"), most = tt_num(el->holds, "most");
  tt_slide(it, el, least + (most - least) * tt_most(tt_least(x - hit.x, hit.w - 1), 0) / tt_most(hit.w - 1, 1));
}
/* @spec TERM-045 */
static void tt_mouse(tt_live *it, int what, int x, int y, bool down) {
  tt_window *win = it->win;
  tt_hit hit = {0};
  bool on = tt_hit_at(win, x, y, &hit);
  it->dirty = true;
  if (what & 64) {
    if (!down) return;
    int rows = what & 2 ? 0 : what & 1 ? 3 : -3, columns = what & 2 ? what & 1 ? 4 : -4 : 0;
    if (it->files.at) it->files.choice = tt_most(tt_least(it->files.choice + rows, it->files.count - 1), 0);
    else tt_scroll_by(tt_scroller_at(win, win->modal ? win->modal->up : &win->root, x, y), rows, columns);
    return;
  }
  if ((what & 3) != 0) return;
  if (what & 32) {
    if (x == it->to_x && y == it->to_y) return;
    it->to_x = x, it->to_y = y, it->moved = true;
    tt_el *el = it->down.id ? tt_find(win, it->down.id) : 0;
    if (el && it->down.what == 'd') return it->by_mouse = true, tt_carry(it, el, (x - it->down_x) * 8, (y - it->down_y) * 16);
    if (el && it->down.what == 's')
      for (int i = 0; i < win->hit_count; i++)
        if (tt_same_stop(win->hits[i].stop, it->down)) return tt_slide_to(it, el, win->hits[i], x);
    return;
  }
  if (down) {
    it->down = on ? hit.stop : (tt_stop){0};
    it->down_x = it->to_x = x, it->down_y = it->to_y = y, it->moved = false;
    it->selects = !on || hit.stop.what == 'q';
    if (!it->files.at) tt_press_outside(it, x, y);
    /* What scrolls keeps the words of its own, without the bar beside them. */
    tt_el *scrolls = tt_scroller_at(win, win->modal ? win->modal->up : &win->root, x, y);
    it->within = scrolls ? (tt_clip){scrolls->x, scrolls->y, scrolls->x + scrolls->w - 1, scrolls->y + scrolls->h} : (tt_clip){0, 0, win->columns, win->rows};
    win->held = it->down;
    if (!on && win->menu) return it->selects = false, tt_close_menu(it);
    tt_el *el = on ? tt_find(win, hit.stop.id) : 0;
    if (!el || strchr("Lonq", hit.stop.what)) return;
    if (hit.stop.what != 'm') tt_focus_on(it, hit.stop);
    if (hit.stop.what == 's') tt_slide_to(it, el, hit, x);
    if (hit.stop.what == 'f') {
      int row = y - hit.y - 1, across = tt_most(x - hit.x - 2, 0);
      if (tt_num(el->holds, "lines") > 1) {
        tt_lines lines = {0};
        tt_wrap(el->own, tt_field_inner(el), &lines);
        int at = tt_most(tt_least(row + el->from, lines.count - 1), 0);
        el->at = tt_place_in(el->own, lines.at[at].from, lines.at[at].end, across);
        free(lines.at);
      } else el->at = tt_place_in(el->own, 0, el->own->size, across + el->from);
    }
    return;
  }
  win->held = (tt_stop){0};
  if (it->down.what == 'd') {
    if (it->carries) tt_let_go(it, true);
  } else if (it->selects && it->moved) {
    text *words = tt_selection(it);
    if (words->size) tt_copy(it, words);
    drop(words);
  } else if (on && tt_same_stop(hit.stop, it->down)) {
    if (hit.stop.what == 'L') tt_choose_file(it, hit.stop.part);
    else if (!strchr("fsr", hit.stop.what)) tt_do(it, hit.stop);
  }
  it->down = (tt_stop){0};
}

/* ---- What the terminal sends ---- */

/* Takes one key or answer from what has come, and gives how many bytes it took, or 0
   when more must come first. `last` says that nothing more will. */
static int tt_understand(tt_live *it, const char *at, int size, bool last) {
  static const struct { char ends; int key; } keys[] = {{'A', TT_UP}, {'B', TT_DOWN}, {'C', TT_RIGHT}, {'D', TT_LEFT}, {'H', TT_HOME}, {'F', TT_LAST}, {'P', TT_F1}, {'Q', TT_F1 + 1}, {'R', TT_F1 + 2}, {'S', TT_F1 + 3}};
  static const struct { int number, key; } numbered[] = {{1, TT_HOME}, {3, TT_DELETE}, {4, TT_LAST}, {5, TT_PAGE_UP}, {6, TT_PAGE_DOWN}, {7, TT_HOME}, {8, TT_LAST}, {11, TT_F1}, {12, TT_F1 + 1}, {13, TT_F1 + 2}, {14, TT_F1 + 3}, {15, TT_F1 + 4}, {17, TT_F1 + 5}, {18, TT_F1 + 6}, {19, TT_F1 + 7}, {20, TT_F1 + 8}, {21, TT_F1 + 9}, {23, TT_F1 + 10}, {24, TT_F1 + 11}};
  unsigned char first = at[0];
  if (first == 27) {
    if (size == 1) return last ? tt_key(it, TT_ESCAPE, 0, "", 0), 1 : 0;
    if (at[1] == ']' || at[1] == 'P' || at[1] == '_') {
      int end = 2;
      while (end < size && at[end] != 7 && !(at[end] == 27 && end + 1 < size && at[end + 1] == '\\')) end++;
      if (end == size) return last ? size : 0;
      /* The color behind the words. @spec TERM-032 */
      int red, green, blue;
      if (!strncmp(at, "\033]11;rgb:", 9) && sscanf(at + 9, "%4x/%4x/%4x", &red, &green, &blue) == 3) {
        int digits = strcspn(at + 9, "/") > 2 ? 8 : 0;
        it->win->paper = (red >> digits) << 16 | (green >> digits) << 8 | (blue >> digits);
        it->win->is_dark = tt_apart(it->win->paper, 0) < tt_apart(it->win->paper, 0xffffff);
        it->dirty = true;
      }
      return end + (at[end] == 7 ? 1 : 2);
    }
    if (at[1] == 'O' && size > 2) {
      for (int i = 0; i < 10; i++)
        if (keys[i].ends == at[2]) tt_key(it, keys[i].key, 0, "", 0);
      return 3;
    }
    if (at[1] == '[' && size > 2) {
      int end = 2;
      while (end < size && !(at[end] >= '@' && at[end] <= '~')) end++;
      if (end == size) return last ? size : 0;
      int numbers[4] = {0}, count = 0;
      for (int i = 2 + (at[2] == '<' || at[2] == '?'); i < end && count < 4; i++) {
        numbers[count] = strtol(at + i, 0, 10);
        /* What follows a colon says more about the number before it. */
        while (i < end && at[i] != ';') i++;
        count++;
      }
      int holding = count > 1 && numbers[1] ? numbers[1] - 1 & 15 : 0;
      char kind = at[end];
      if (at[2] == '<' && (kind == 'M' || kind == 'm')) tt_mouse(it, numbers[0], numbers[1] - 1, numbers[2] - 1, kind == 'M');
      else if (at[2] == '?' && kind == 'c') it->answered = it->dirty = true;
      else if (kind == '~' && numbers[0] == 200) it->pastes = true;
      else if (kind == 'Z') tt_key(it, TT_TAB, TT_SHIFT, "", 0);
      else if (kind == 'u' || (kind == '~' && numbers[0] == 27)) {
        int key = kind == 'u' ? numbers[0] : numbers[2];
        key = key == 13 || key == 57414 ? TT_ENTER : key == 9 ? TT_TAB : key == 27 ? TT_ESCAPE : key == 127 || key == 8 ? TT_BACKSPACE : key;
        if (key < 0xe000 || (key >= TT_UP && key <= TT_ESCAPE)) tt_key(it, key, holding, "", 0);
      } else if (kind == '~') {
        for (int i = 0; i < (int)(sizeof numbered / sizeof *numbered); i++)
          if (numbered[i].number == numbers[0]) tt_key(it, numbered[i].key, holding, "", 0);
      } else if (at[2] != '?' && at[2] != '<')
        for (int i = 0; i < 10; i++)
          if (keys[i].ends == kind) tt_key(it, keys[i].key, holding, "", 0);
      return end + 1;
    }
    if (size == 2 && (at[1] == '[' || at[1] == 'O') && !last) return 0;
    if (at[1] == 27) return tt_key(it, TT_ESCAPE, 0, "", 0), 1;
    /* A key with Alt comes as Escape and the key. */
    unsigned char next = at[1];
    int key = next == 13 ? TT_ENTER : next == 127 || next == 8 ? TT_BACKSPACE : next == 9 ? TT_TAB : next < 27 ? next + 96 : next;
    if (next < 0x80) return tt_key(it, key, TT_ALT | (next < 27 && next != 13 && next != 8 && next != 9 ? TT_CONTROL : 0), "", 0), 2;
    return 1;
  }
  if (first == 13) return tt_key(it, TT_ENTER, 0, "", 0), 1;
  if (first == 9) return tt_key(it, TT_TAB, 0, "", 0), 1;
  if (first == 127 || first == 8) return tt_key(it, TT_BACKSPACE, first == 8 ? TT_CONTROL : 0, "", 0), 1;
  if (first < 27 && first) return tt_key(it, first + 96, TT_CONTROL, "", 0), 1;
  if (first < 32) return tt_key(it, first ? first + 64 : ' ', TT_CONTROL, "", 0), 1;
  int wants = first < 0x80 ? 1 : first >= 0xf0 ? 4 : first >= 0xe0 ? 3 : 2;
  if (size < wants && !last) return 0;
  text *one = readable(at, tt_least(wants, size));
  int more, letter = letter_at(one, 0, &more);
  tt_key(it, letter, 0, one->at, one->size);
  drop(one);
  return tt_least(wants, size);
}
static void tt_typed(tt_live *it, bool last) {
  while (it->typed_at < it->typed_size) {
    char *at = it->typed + it->typed_at;
    int64_t size = it->typed_size - it->typed_at;
    if (it->pastes) {
      int64_t end = 0;
      while (end + 6 <= size && memcmp(at + end, "\033[201~", 6)) end++;
      if (end + 6 > size) return;
      it->pastes = false;
      tt_paste(it, at, end);
      it->typed_at += end + 6;
      continue;
    }
    int took = tt_understand(it, at, size > 1 << 20 ? 1 << 20 : size, last);
    if (!took) return;
    it->typed_at += took;
    /* What a key opened or moved is laid out before the next one is taken. */
    if (it->typed_at < it->typed_size && it->dirty && !it->files.at) tt_show(it->win);
  }
  it->typed_at = it->typed_size = 0;
}

/* ---- Its own time ---- */

/* @spec PAGE-014 */
static bool tt_tick(tt_live *it, int64_t now) {
  bool games = false;
  tt_window *win = it->win;
  for (int i = 0; i < win->count; i++) {
    tt_el *el = win->all[i];
    if (el->kind != TT_DRAWING || !el->up || !tt_yes(el->holds, "framed")) continue;
    games = true;
    if (!it->keys) it->keys = strdup(""), it->ticked = now;
    if (win->did < it->asks_tick || now - it->ticked < 33000000) continue;
    char passed[48];
    snprintf(passed, sizeof passed, ",\"tick\":{\"passed\":%.6f,\"held\":[", (now - it->ticked) / 1e9);
    bool fresh = it->keys[0] && it->since > it->ticked, held = it->keys[0] && now - it->since < 180000000;
    text *holds = text_say(text_say(text_say(text_room(0), passed), held || fresh ? it->keys : ""), "],\"pressed\":[");
    holds = text_say(text_say(holds, fresh ? it->keys : ""), "],\"pointer\":null}");
    it->asks_tick = tt_tells(it, "Ticked", el->id, holds), it->ticked = now;
  }
  if (!games && it->keys) free(it->keys), it->keys = 0;
  return games;
}
static bool tt_turns(tt_window *win) {
  for (int i = 0; i < win->count; i++)
    if (win->all[i]->kind == TT_PROGRESS && win->all[i]->up && tt_get(win->all[i]->holds, "part")->kind == 'n') return true;
  return false;
}
static void *tt_run(void *given) {
  tt_live *it = given;
  while (!it->over) {
    int wait = -1;
    pthread_mutex_lock(&it->guards);
    int64_t now = machine_time();
    /* The colors of the terminal are asked for first, but not waited for long. */
    if (!it->answered && now - it->began > 200000000) it->answered = true;
    if (tt_tick(it, now)) wait = 16;
    if (tt_turns(it->win)) {
      if (now - it->turned > 90000000) it->win->moment++, it->turned = now, it->dirty = true;
      wait = wait < 0 ? 90 : wait;
    }
    if (it->dirty && !it->over) {
      if (!it->answered) wait = 20;
      else if (now - it->drew < 16000000) wait = 16 - (int)((now - it->drew) / 1000000);
      else tt_draw_out(it);
    }
    if (it->typed_size && !it->pastes) wait = 30;
    pthread_mutex_unlock(&it->guards);
    int ready = tty_waits(it->wake, wait);
    char some[4096];
    if (ready < 0) break;
    if (ready & 2) {
      pthread_mutex_lock(&it->guards);
      it->dirty = true;
      if (tt_resumed && tt_tty.on && !it->over) tt_begin_tty(it);
      tt_resumed = 0;
      pthread_mutex_unlock(&it->guards);
    }
    pthread_mutex_lock(&it->guards);
    if (ready & 1) {
      ssize_t size = tty_reads(some, sizeof some);
      if (size > 0) {
        if (it->typed_size + size > it->typed_room) it->typed_room = 2 * (it->typed_size + size), it->typed = room_for(it->typed, 1, it->typed_room + 1, 0);
        memcpy(it->typed + it->typed_size, some, size);
        it->typed_size += size, it->typed[it->typed_size] = 0;
        tt_typed(it, false);
      } else if (size == 0 || errno != EINTR) {
        /* The terminal has gone. */
        if (!it->closing) tt_close(it);
        pthread_mutex_unlock(&it->guards);
        break;
      }
    } else if (!ready && it->typed_size && !it->pastes) tt_typed(it, true);
    pthread_mutex_unlock(&it->guards);
  }
  return 0;
}
//// tt_print_feeds
/* Writes every row of each feed shown, as ordinary text.
   @spec TERM-011 */
static void tt_print_feeds(tt_live *it) {
  tt_window *win = it->win;
  (void)tt_run;
  win->focus = (tt_stop){0};
  tt_stop_finding(win);
  for (int i = 0; i < win->count; i++) {
    tt_el *el = win->all[i];
    if (el->kind != TT_FEED || !el->up || !tt_shown(win, el) || !el->content) continue;
    int wide = win->columns, tall = tt_least(el->content, 100000);
    tt_window own = *win;
    own.cells = 0, own.hits = 0, own.hit_count = 0, own.turn++, own.held = (tt_stop){0};
    tt_resize(&own, wide, tall);
    /* The rows may wrap otherwise in the whole width, so they are counted first. */
    el->away = false;
    tt_place(&own, el, 0, 0, wide, tall, wide, (tt_clip){0, 0, wide, tall});
    if (el->content != tall) tall = tt_most(el->content, 1), tt_resize(&own, wide, tall), own.turn++, tt_place(&own, el, 0, 0, wide, tall, wide, (tt_clip){0, 0, wide, tall});
    for (int64_t c = 0; c < (int64_t)wide * tall; c++) own.cells[c] = (tt_cell){.at = " ", .size = 1, .wide = 1, .ink = TT_NONE, .fill = TT_NONE};
    tt_draw(&own, el, (tt_pen){{0, 0, wide, tall}, TT_AUTO, 0});
    it->sent_ink = it->sent_fill = TT_NONE, it->sent_marks = 0;
    for (int y = 0; y < tall; y++) {
      int last = wide;
      while (last && tt_at(&own, last - 1, y)->size == 1 && tt_at(&own, last - 1, y)->at[0] == ' ' && tt_at(&own, last - 1, y)->fill < 0 && !(tt_at(&own, last - 1, y)->marks & TT_TURNED)) last--;
      for (int x = 0; x < last; x++) {
        tt_cell *cell = tt_at(&own, x, y);
        if (!cell->wide) continue;
        tt_say_style(it, cell);
        tt_put(it, cell->at, cell->size);
      }
      static const tt_cell plain = {.ink = TT_NONE, .fill = TT_NONE};
      tt_say_style(it, &plain);
      tt_say(it, "\r\n");
    }
    free(own.cells), free(own.hits);
    win->turn = own.turn;
  }
  tt_flush(it);
}
//// tt_finish
/* Ends the drawing, and leaves the terminal as it was. The lock may be held by a thread
   that met the bug that ends the program, so it is not waited for long. */
static void tt_finish(tt_live *it) {
#ifndef __wasm__
  if (!tt_now) return;
  tt_now = 0;
  bool mine = false, whole = false;
  for (int turn = 0; turn < 100 && !mine; turn++) {
    mine = !pthread_mutex_trylock(&it->guards);
    if (!mine) poll(0, 0, 5);
  }
  fflush(stdout);
  if (mine) whole = tt_tty.whole && tt_page_in(it->win, &it->win->root);
  tt_put_back();
  if (whole) tt_print_feeds(it);
  tt_let_out();
  if (mine) pthread_mutex_unlock(&it->guards);
#endif
}
//// tt_last_words
static void tt_last_words(const char *why, const char *purpose) {
  if (!tt_now) return;
  tt_now->over = true;
  tt_finish(tt_now);
}
//// close_terminal
static void close_terminal(void *given) {
  tt_live *it = given;
  last_words = 0;
  if (it->over) return;
  it->over = true;
  tty_wakes(it->wake);
  pthread_join(it->draws, 0);
  tt_finish(it);
  tty_end_wake(it->wake);
}
//// open_terminal
/* @spec TERM-010, TERM-051, TERM-052 */
static void open_terminal(T_Crew crew, text *name, T_Option_Network net) {
  tt_live *it = room_for(0, sizeof *it, 1, 0);
  *it = (tt_live){.crew = crew, .guards = PTHREAD_MUTEX_INITIALIZER, .colors = tt_colors(), .began = machine_time()};
  it->win = tt_new(80, 24);
  it->win->hears = tt_hear, it->win->to = it;
  fflush(stdout);
  if (!tty_new_wake(it->wake) || !tty_hold()) raised(&nowhere, "this program cannot draw in this terminal, because the system refused it");
  setvbuf(stdout, 0, _IOLBF, 0);
  tt_tty.holds = tty_taken = true;
  tt_now = it;
  static bool ready;
  if (!ready) {
    ready = true;
    atexit(tt_left);
    tty_watch();
  }
  crew->page = (struct page *)it, crew->shut = close_terminal, crew->listens = true;
  pthread_cond_init(&crew->heard, 0);
  last_words = tt_last_words;
  tt_begin_tty(it);
  /* Asks for the color behind the words, and then for something every terminal answers. */
  tt_say(it, "\033]11;?\a\033[c");
  tt_flush(it);
  it->dirty = false;
  tt_hear(it, text_say(text_room(0), "{\"count\":0,\"what\":{\"Hello\":{\"address\":\"\"}}}"));
  if (pthread_create(&it->draws, 0, tt_run, it)) raised(&nowhere, "this program could not start another task, because the system allows no more");
}
//// send_terminal
static void send_terminal(T_Crew crew, text *words) {
  tt_live *it = (tt_live *)crew->page;
  text *orders = text_put(text_put(text_room(words->size + 1), words->at, words->size), "", 1);
  pthread_mutex_lock(&it->guards);
  tt_take(it->win, orders->at);
  it->dirty = true;
  pthread_mutex_unlock(&it->guards);
  tty_wakes(it->wake);
  drop(orders);
}
//// has_terminal
static bool has_terminal(T_Crew crew) { return true; }
//// in_lines
/* Whether the person asked for lines, which a screen reader or an agent can follow.
   @spec TERM-060 */
static bool in_lines(void) { return layer == 2; }
//// in_rows
/* Whether the screen is drawn in rows of characters. */
static bool in_rows(void) { return layer == 1; }
//// has_bar
/* Whether tabs stand in a bar of the system's own, apart from what they show. */
static bool has_bar(void) { return layer == 4; }
//// has_controls
static bool has_controls(void) { return layer == 5; }
//// all_typed
/* The terminal, whose lines are for the screen from now on. */
static T_Terminal all_typed(void) {
  tty_taken = true;
  keep(&real_terminal);
  return &real_terminal;
}
//// with_marks
/* Words with a mark for each sign that would command a terminal. */
static text *with_marks(text *of) {
  text *made = text_room(of->size);
  char room[8];
  for (int64_t at = 0; at < of->size;) {
    int64_t end = character_end(of, at);
    const char *mark = of->at[at] == '\n' ? 0 : tt_mark(of, at, room);
    made = mark ? text_say(made, mark) : text_put(made, of->at + at, end - at);
    at = end;
  }
  return made;
}
//// file_kind
static text *file_kind(text *path) {
  int64_t from = path->size;
  while (from && path->at[from - 1] != '.' && path->at[from - 1] != '/') from--;
  bool ends = from && path->at[from - 1] == '.';
  return text_say(text_room(0), kind_by_end(path->at + from, ends ? path->size - from : 0));
}
//// file_bytes
static T_Option_Bytes file_bytes(text *path) {
  text *name = text_put(text_add(text_room(path->size + 1), path), "", 1), *all = text_room(0);
  FILE *file = fopen(name->at, "rb");
  drop(name);
  char some[16384];
  for (size_t size; file && (size = fread(some, 1, sizeof some, file));) all = text_put(all, some, size);
  bool whole = file && !ferror(file);
  if (file) fclose(file);
  if (whole) return (T_Option_Bytes){true, all};
  drop(all);
  return (T_Option_Bytes){0};
}
