//// shape_of_Terminal
/* The real terminal, or a mock one, which is given its lines and keeps what
   is printed.
   @spec STR-050 */
struct Terminal { head head; bool mocked; T_List_Text typed, printed, complained; int64_t next, *starts; live live; };
//// kind_by_end
/* What kind of file this is, by the end of its name. */
static const char *kind_by_end(const char *at, int64_t size) {
  static const char *kinds[][2] = {{"png", "image/png"}, {"jpg", "image/jpeg"}, {"jpeg", "image/jpeg"}, {"gif", "image/gif"}, {"webp", "image/webp"}, {"avif", "image/avif"}, {"svg", "image/svg+xml"}, {"ttf", "font/ttf"}, {"otf", "font/otf"}, {"woff", "font/woff"}, {"woff2", "font/woff2"}, {"mp4", "video/mp4"}, {"webm", "video/webm"}, {"mov", "video/quicktime"}, {"mp3", "audio/mpeg"}, {"m4a", "audio/mp4"}, {"wav", "audio/wav"}, {"ogg", "audio/ogg"}, {"vtt", "text/vtt; charset=utf-8"}, {"txt", "text/plain"}, {"md", "text/markdown"}, {"csv", "text/csv"}, {"html", "text/html"}, {"json", "application/json"}, {"pdf", "application/pdf"}, {"zip", "application/zip"}};
  for (size_t i = 0; i < sizeof kinds / sizeof *kinds; i++)
    if ((int64_t)strlen(kinds[i][0]) == size && !strncasecmp(kinds[i][0], at, size)) return kinds[i][1];
  return "application/octet-stream";
}
//// real_terminal
static struct Terminal real_terminal;
//// end_Terminal
static void end_Terminal(head *it) {
  T_Terminal terminal = (T_Terminal)it;
  drop(terminal->typed);
  drop(terminal->printed);
  drop(terminal->complained);
  free(terminal);
}
//// mock_terminal
static T_Terminal mock_terminal(T_List_Text typed) {
  T_Terminal made = make(sizeof *made, end_Terminal);
  made->mocked = true;
  share_List_Text(typed);
  made->typed = typed;
  made->printed = list_room_Text(0);
  made->complained = list_room_Text(0);
  made->next = 0;
  made->starts = 0;
  made->live = (live){0};
  return made;
}
//// terminal_print
/* @spec LANG-034 */
static void terminal_print(T_Terminal terminal, text *what) {
  HOLD;
  if (terminal->mocked) {
    share_Text(what);
    keep(what);
    terminal->printed = list_add_Text(terminal->printed, what);
  } else {
    fwrite(what->at, 1, what->size, stdout);
    putchar('\n');
    if (by_line) fflush(stdout);
  }
  LET_GO;
}
//// terminal_kept
/* What a mock terminal was given so far, of one kind. */
static T_List_Text terminal_kept(T_List_Text *from) {
  HOLD;
  T_List_Text kept = *from;
  share_List_Text(kept);
  keep(kept);
  LET_GO;
  return kept;
}
//// terminal_printed
static T_List_Text terminal_printed(T_Terminal terminal) { return terminal->mocked ? terminal_kept(&terminal->printed) : list_room_Text(0); }
//// terminal_complained
static T_List_Text terminal_complained(T_Terminal terminal) { return terminal->mocked ? terminal_kept(&terminal->complained) : list_room_Text(0); }
//// terminal_complain
/* @spec OUT-050 */
static void terminal_complain(T_Terminal terminal, text *what) {
  HOLD;
  if (terminal->mocked) {
    share_Text(what);
    keep(what);
    terminal->complained = list_add_Text(terminal->complained, what);
  } else {
    fflush(stdout);
    fwrite(what->at, 1, what->size, stderr);
    fputc('\n', stderr);
  }
  LET_GO;
}
//// terminal_ask
static T_Option_Text terminal_ask(T_Terminal terminal, text *what) {
  if (terminal->mocked) terminal_print(terminal, what);
  else fwrite(what->at, 1, what->size, stdout);
  text *line = typed_line(terminal, "");
  return (T_Option_Text){line, line};
}
//// shape_of_Typed
struct Typed { head head; T_Terminal from; };
//// end_Typed
static void end_Typed(head *it) {
  drop(((T_Typed)it)->from);
  free(it);
}
//// terminal_lines
static T_Typed terminal_lines(T_Terminal from) {
  T_Typed made = make(sizeof *made, end_Typed);
  made->from = from;
  return made;
}
//// typed_next
static T_Option_Text typed_next(T_Typed typed) {
  text *line = typed_line(typed->from, "");
  return (T_Option_Text){line, line};
}
//// shape_of_Settings
struct Settings { head head; bool mocked; T_List_Text words; T_Map_Text_Text variables; int system; };
//// real_settings
static struct Settings real_settings;
//// end_Settings
static void end_Settings(head *it) {
  drop(((T_Settings)it)->words);
  drop(((T_Settings)it)->variables);
  free(it);
}
//// mock_settings
static T_Settings mock_settings(T_List_Text words, T_Map_Text_Text variables, int system) {
  T_Settings made = make(sizeof *made, end_Settings);
  share_List_Text(words);
  share_Map_Text_Text(variables);
  made->mocked = true, made->words = words, made->variables = variables, made->system = system;
  return made;
}
//// settings_variable
/* @spec OUT-030 */
static T_Option_Text settings_variable(T_Settings settings, text *name) {
  if (settings->mocked) return map_get_Text_Text(settings->variables, name);
  if (memchr(name->at, 0, name->size)) return (T_Option_Text){0};
  text *ended = text_put(text_of(name->at, name->size), "", 1);
  const char *found = getenv(ended->at);
  drop(ended);
  return found ? (T_Option_Text){true, readable(found, strlen(found))} : (T_Option_Text){0};
}
//// settings_system
static int settings_system(T_Settings settings) {
  if (settings->mocked) return settings->system;
#if defined(__wasm__)
  return 3;
#elif defined(_WIN32)
  return 2;
#elif defined(__APPLE__)
  return 1;
#else
  return 0;
#endif
}
//// settings_words
/* A library in another program has no words of its own. */
static T_List_Text settings_words(T_Settings settings) {
  if (settings->mocked) {
    keep(settings->words);
    return settings->words;
  }
  T_List_Text words = list_room_Text(0);
#ifndef LIDRA_CALLED
  for (char **word = given_words + 1; *word; word++) words = list_add_Text(words, readable(*word, strlen(*word)));
#endif
  return words;
}
