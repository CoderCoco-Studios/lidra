//// character
/* How many bytes the letter here takes, or 0 if it is not UTF-8. */
static int character(const unsigned char *at, int64_t left) {
  int size = at[0] < 0x80 ? 1 : at[0] >= 0xc2 && at[0] < 0xe0 ? 2 : at[0] >= 0xe0 && at[0] < 0xf0 ? 3 : at[0] >= 0xf0 && at[0] < 0xf5 ? 4 : 0;
  if (!size || left < size) return 0;
  for (int i = 1; i < size; i++)
    if ((at[i] & 0xc0) != 0x80) return 0;
  if ((at[0] == 0xe0 && at[1] < 0xa0) || (at[0] == 0xed && at[1] > 0x9f)) return 0;
  if ((at[0] == 0xf0 && at[1] < 0x90) || (at[0] == 0xf4 && at[1] > 0x8f)) return 0;
  return size;
}
//// readable
/* A text of what was typed, with a mark in place of what is not UTF-8.
   @spec APP-037 */
static text *readable(const char *at, int64_t size) {
  text *made = text_room(size);
  for (int64_t i = 0; i < size;) {
    int64_t whole = i;
    int step;
    while (whole < size && (step = character((const unsigned char *)at + whole, size - whole))) whole += step;
    made = text_put(made, at + i, whole - i);
    if (whole < size) made = text_put(made, "\xef\xbf\xbd", 3);
    i = whole < size ? whole + 1 : whole;
  }
  return made;
}
//// typed_letter
/* The next letter that is typed. A task that is to stop does not wait for it.
   @spec TOG-011 */
static int typed_letter(void) {
  /* A library reads as the program that calls it does, so that neither takes from the
     other what it has not used. */
#if defined TASKS && !defined LIDRA_CALLED
  static unsigned char room[4096];
  static ssize_t size, at;
  if (at == size) {
    struct pollfd typed = {.fd = 0, .events = POLLIN};
    do
      if (__atomic_load_n(&me->stop, __ATOMIC_RELAXED)) stop_here();
    while (!poll(&typed, 1, 50));
    at = 0;
    size = read(0, room, sizeof room);
    if (size <= 0) {
      size = 0;
      return EOF;
    }
  }
  return room[at++];
#else
  return getchar();
#endif
}
//// await_line
/* How a program that a test runs waits for the next line. */
static void (*await_line)(struct Terminal *);
//// typed_line
/* Reads a line without its end, or nothing when there are no more. A person sees
   the prompt first. */
static text *typed_line(T_Terminal terminal, const char *prompt) {
  if (terminal->mocked) {
    if (terminal->live.on) await_line(terminal);
    if (terminal->live.more) terminal->live.more--;
    T_List_Text lines = terminal->typed;
    if (terminal->starts && terminal->next <= lines->count) terminal->starts[terminal->next] = terminal->printed->count;
    if (terminal->next >= lines->count) return terminal->next = lines->count + 1, (text *)0;
    text *line = lines->items[terminal->next++];
    keep(line);
    return line;
  }
  /* @spec TERM-053 */
  if (tty_taken && !hears_lines) raised(caller ? caller : &nowhere, "%s%s reads a line, but a screen is shown in this terminal and takes what is typed", caller ? caller->where : "", caller ? caller->code : "this program");
#ifdef LIDRA_CALLED
  struct { char *at; int64_t size, room; } typed = {0};
#else
  static struct { char *at; int64_t size, room; } typed;
#endif
  bool person = isatty(0);
  if (person) fputs(prompt, stdout);
  fflush(stdout);
  typed.size = 0;
  int letter;
  while ((letter = typed_letter()) != EOF && letter != '\n') {
    if (typed.size == typed.room) {
      typed.room = typed.room ? typed.room * 2 : 256;
      typed.at = room_for(typed.at, 1, typed.room, 0);
    }
    typed.at[typed.size++] = letter;
  }
  if (letter == EOF && !typed.size) {
    if (person) putchar('\n');
    return 0;
  }
  if (letter == '\n' && typed.size && typed.at[typed.size - 1] == '\r') typed.size--;
  return readable(typed.at, typed.size);
}
//// next_line
/* Reads a line without the spaces around it, or nothing when there are no more.
   @spec APP-030, APP-032, APP-033, APP-034 */
static text *next_line(T_Terminal terminal) {
  text *line = typed_line(terminal, "> ");
  if (!line) return 0;
  text *made = text_trimmed(line);
  drop(line);
  return made;
}
//// say_error
/* Prints the words of the error being given back, and lets go of it. */
static void say_error(T_Terminal terminal) {
  error *what = failed;
  failed = 0;
  text *words = what->kind->words(what);
  terminal_print(terminal, words);
  drop(words);
  drop(what);
}
//// any_attempt
/* Runs an action, and keeps what it leaves where the app says so. If either gives
   back an error or meets a bug, nothing changes.
   @spec APP-010, APP-011, ERR-010, ERR-022, MEM-013, STR-045, STR-046 */
static bool any_attempt(head **now, void *what, head *(*act)(head *, void *), closure *save) {
  head *volatile before = *now;
  head *volatile after = 0;
  openable *open = opened;
  keep(before);
  acting = true;
  bugged = false;
  if (!setjmp(after_bug)) {
    after = act(*now, what);
    if (!failed && save) {
      keep(after);
      ((void (*)(closure *, head *))save->code)(save, after);
      if (failed) drop(after);
    }
  }
  acting = false;
  depth = 0;
  if (failed || bugged) {
    *now = before;
    if (bugged) is_ending = false, ending = 0, close_down(open);
    return false;
  }
  *now = after;
  drop(before);
  return true;
}
//// any_run_app
/* Reads lines, does what each asks, and shows what became of it. An action goes in the
   room given for one.
   @spec APP-030, APP-031, APP-036 */
static void any_run_app(T_Terminal terminal, head *now, closure *read, closure *show, closure *save, void *what, bool (*reads)(closure *, text *, void *), head *(*act)(head *, void *)) {
  text *line;
  while ((line = next_line(terminal))) {
    if (!line->size) {
      drop(line);
      continue;
    }
    bool well = reads(read, line, what) && any_attempt(&now, what, act, save);
    if (failed) say_error(terminal);
    else if (well) {
      keep(now);
      text *shown = ((text *(*)(closure *, head *))show->code)(show, now);
      terminal_print(terminal, shown);
      drop(shown);
    }
  }
  drop(now);
}
