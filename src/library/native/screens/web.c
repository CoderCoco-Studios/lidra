//// page
/* In a web page the program is part of the page, so these take the place of what
   serves one, and of the system's libcurl. `turns.js` has the host's half. */
typedef struct page page;
//// web_crew
/* What the page's reports go to, while a screen is shown. */
static T_Crew web_crew;
//// open_web
/* Shows a screen in the page that this program is in.
   @spec WASM-020 */
static void open_web(T_Crew crew, text *name, T_Option_Network net) {
  static bool listens;
  const char *allows = page_allows(net.has ? net.value : 0);
  web_crew = crew;
  crew->shut = close_web, crew->listens = true;
  pthread_cond_init(&crew->heard, 0);
  last_words = web_last_words;
  lidra_open(name->at, name->size, allows, strlen(allows));
  if (listens) return;
  pthread_t made;
  listens = true;
  if (pthread_create(&made, 0, listen_web, 0)) raised(&nowhere, "this program ran out of memory");
  pthread_detach(made);
}
//// close_web
static void close_web(void *unused) { web_crew = 0, last_words = 0; }
//// page_there
static int64_t page_there(void) { return web_crew != 0; }
//// page_crew
static T_Crew page_crew(void) { return web_crew; }
//// page_send
static bool page_send(text *words, int64_t visit) { return lidra_show(words->at, words->size), true; }
//// send_web
static void send_web(T_Crew crew, text *words) { lidra_show(words->at, words->size); }
//// has_web
static bool has_web(T_Crew crew) { return crew == web_crew; }
//// listen_web
/* Takes what the page reports for as long as it is there. */
static void *listen_web(void *unused) {
  for (int size; (size = lidra_next()) >= 0;) {
    text *report = handed(size);
    if (page_hears(report, 0)) continue;
    pthread_mutex_lock(&turns);
    if (web_crew && is_text(report)) crew_send(web_crew, (sent){.line = report});
    else drop(report);
    pthread_mutex_unlock(&turns);
  }
  return 0;
}
//// handed
/* What the host hands over. */
static text *handed(int size) {
  text *made = text_room(size);
  lidra_take(made->at);
  made->size = size;
  return made;
}
//// web_last_words
/* @spec WASM-026 */
static void web_last_words(const char *why, const char *purpose) {
  text *words = page_ending(why, purpose);
  lidra_show(words->at, words->size);
  drop(words);
}
//// need_network
static void need_network(void) {}
//// web_why
/* Why the last request had no answer. */
static text *web_why;
//// curl_said
static void curl_said(int why) {
  drop(file_trouble);
  file_trouble = web_why;
  web_why = 0;
}
//// web_news
/* Waits for the next news of a request or a line, unless this task is to stop. */
static int web_news(int of) {
  int news = 0;
  while (!news && !must_stop()) news = lidra_news(of, how_long() < 0 ? 1000 : how_long());
  return news;
}
//// ask_once
/* The browser sends the request, and follows where it leads.
   @spec WASM-024, WASM-027 */
static int ask_once(T_Request request, text *address, const char *method, bool body, bool strange, asking *it, text **next) {
  T_Map_Text_Text headers = request->f2;
  text *lines = text_room(0);
  for (int64_t i = 0; i < headers->used; i++) {
    if (!headers->entries[i].live) continue;
    text *name = headers->entries[i].key;
    if (!body && name->size == 12 && !strncasecmp(name->at, "content-type", 12)) continue;
    lines = text_say(text_add(text_say(text_add(lines, name), "\n"), headers->entries[i].value), "\n");
  }
  char *where = written_address(address);
  int of = lidra_ask(where, strlen(where), method, strlen(method), lines->at, lines->size, request->f3->at, body ? request->f3->size : -1, it->stays), why = 0, news;
  drop(lines);
  free(where);
  int64_t status = 0;
  *next = 0;
  for (bool more = true; more && (news = web_news(of));) {
    text *part = handed(lidra_size());
    if (news == 1) {
      const char *at = memchr(part->at, '\n', part->size) + 1;
      status = atoi(part->at);
      for (const char *end = part->at + part->size; at < end;) {
        const char *what = memchr(at, '\n', end - at) + 1, *over = memchr(what, '\n', end - what);
        it->headers = add_header(it->headers, at, what - at - 1, what, over - what);
        at = over + 1;
      }
    } else if (news == 2) {
      if (!it->into) it->body = text_put(it->body, part->at, part->size);
      else if (status >= 200 && status < 300 && !writer_put(it->into, part->at, part->size)) why = 23, more = false;
    } else more = false;
    if (news == 4) drop(web_why), web_why = part, why = 7;
    else drop(part);
  }
  if (must_stop()) why = -1;
  lidra_leave(of);
  heard_status = why ? 0 : status;
  return why;
}
//// shape_of_Connection
/* A line that stays open, or the messages of a mock one. */
struct Connection { openable base; text *address; T_List_Text told; head *asked; int64_t next; int line; };
//// close_connection
static int close_connection(openable *what) {
  T_Connection it = (T_Connection)what;
  if (!it->told) lidra_leave(it->line);
  return 0;
}
//// network_connect
/* @spec WASM-024 */
static T_Option_Connection network_connect(T_Network net, text *address) {
  heard_status = 0;
  char *where = written_address(address);
  int line = lidra_connect(where, strlen(where));
  free(where);
  int news = web_news(line);
  if (news == 1) {
    T_Connection made = new_connection(address, 0, 0);
    made->line = line;
    return (T_Option_Connection){true, now_open(made, close_connection)};
  }
  if (news) drop(file_trouble), file_trouble = handed(lidra_size());
  lidra_leave(line);
  if (!news) stop_here();
  return (T_Option_Connection){0};
}
//// connection_send
static bool connection_send(T_Connection line, text *what) {
  still_open(&line->base);
  if (line->told) return mock_send(line, what), true;
  heard_status = 0;
  if (lidra_say(line->line, what->at, what->size)) return true;
  say_why("the line broke");
  return false;
}
//// message_next
static T_Option_Text message_next(T_Messages it) {
  T_Connection from = it->from;
  still_open(&from->base);
  if (from->told) return mock_message(from);
  heard_status = 0;
  int news = web_news(from->line);
  if (!news) stop_here();
  text *made = handed(lidra_size());
  if (news == 2) return (T_Option_Text){true, made};
  if (news == 4) drop(file_trouble), file_trouble = made;
  else drop(made);
  return (T_Option_Text){0};
}
//// far_nest
/* A call from a library of a function of the program, and what to go back to if it
   does not end as usual. */
typedef struct far_nest {
  int depth;
#ifdef TASKS
  hold *held;
#endif
  struct far_nest *outer;
} far_nest;
static far_nest *far_inner;
//// far_unnest
static void far_unnest(void) {
  far_inside(far_at(0), -1);
  far_inner = far_inner->outer;
  lidra_inside = far_inner != 0;
}
//// lidra_lent
/* Runs a function of the program for a library, which cannot wait for it.
   @spec WEBJS-010, WEBJS-012 */
FROM_PROGRAM("lidra_lent") void lidra_lent(far_waiting *call, int number, int size) {
  far_engine *at = far_at(0);
  text *given = handed(size), *made = 0;
  closure *run = far_lent_for(at, number);
  far_nest mine = {.depth = depth, .outer = far_inner};
#ifdef TASKS
  mine.held = held;
#endif
  far_inner = &mine;
  lidra_inside = true;
  far_inside(at, 1);
  if (run) made = ((text *(*)(closure *, text *))run->code)(run, given);
  far_unnest();
  text *line = far_gave(call, run, given, made);
  lidra_back(line->at, line->size);
  drop(line);
}
//// lidra_unlent
/* A function that a library called was left halfway. */
FROM_PROGRAM("lidra_unlent") void lidra_unlent(void) {
#ifdef TASKS
  while (held != far_inner->held) let_go_held();
#endif
  depth = far_inner->depth;
  far_unnest();
}
//// far_ask
/* The browser's own engine runs the libraries, beside the program in its worker. How a
   call went: 0 for well, 1 for not over yet, 2 where there is no such library, 3 for
   badly, and 4 and more where the program's own error with that number less 4 ended it.
   @spec WEBJS-010, WEBJS-011 */
static T_Option_Text far_ask(text *runs, text *library, text *name, text *rest) {
  far_engine *at = far_engine_for(runs);
  if (!strcmp(at->is->key, "browser")) return far_beyond(at, library, name, rest);
  if (strcmp(at->is->key, "js")) not_inside(at->is->title);
  at->born = 1;
  far_waiting call = {0};
  text *line = far_asking(at, library, name, rest);
  fflush(stdout);
  (void)lidra_lent, (void)lidra_unlent;
  int how = lidra_call(&call, line->at, line->size);
  drop(line);
  while (how == 1 && !must_stop()) how = lidra_later(&call, how_long());
  if (how == 2) not_inside(at->is->title);
  if (how == 1) {
    lidra_forget(&call);
    if (call.lost) drop(call.lost);
#ifdef TASKS
    stop_here();
#endif
  }
  text *answer = handed(lidra_size());
  for (int number; (number = lidra_gone());) far_dropped(at, number);
  return far_outcome(&call, how, answer);
}
//// far_drop
static void far_drop(far_engine *at, T_Held held) {
  if (!strcmp(at->is->key, "browser")) return far_beyond_drop(at, held);
  if (at->born && at->born == held->born) lidra_drop(held->number, held->freed->at, held->freed->size);
}
