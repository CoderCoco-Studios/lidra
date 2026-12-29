//// page
/* The page that draws a screen: a server on this machine for one page at a time,
   whose reports arrive as a terminal's lines do. It lasts as long as the program,
   since a line to a page may still be closing when the screen has ended.
   @spec PAGE-001, PAGE-030, PAGE-031 */
typedef struct page {
  T_Crew crew;
  int door, port;
  char key[33];
  const char *allows;
  text *name;
  /* The line to the page that is shown, if any, which visit it is among those of all
     pages, and when the last one left. */
  wire *shown;
  bool came;
  int64_t visit;
  _Atomic bool over;
  int64_t left_at;
  pthread_mutex_t guards;
} page;
static page *paged;
//// page_visits
static _Atomic int64_t page_visits;
//// page_there
/* Which visit of a page is there now: 0 for none, and less while one is on its way. */
static int64_t page_there(void) {
  page *it = paged;
  if (!it || it->over) return 0;
  pthread_mutex_lock(&it->guards);
  int64_t visit = it->shown ? it->visit : it->came && machine_time() - it->left_at > 10000000000 ? 0 : -1;
  pthread_mutex_unlock(&it->guards);
  return visit;
}
//// page_crew
/* The jobs of the screen that is shown. */
static T_Crew page_crew(void) { return paged && !paged->over ? paged->crew : 0; }
//// page_send
/* Sends to this visit of the page, if it is still there. */
static bool page_send(text *words, int64_t visit) {
  page *it = paged;
  pthread_mutex_lock(&it->guards);
  bool sent = it->visit == visit && page_say(it, words);
  pthread_mutex_unlock(&it->guards);
  return sent;
}
//// real_screen
static struct Screen real_screen = {.real = true};
//// screen_mocked
static bool screen_mocked(T_Screen screen) {
  /* Tests have only mock screens, and Clang leaves out what cannot run. */
#ifdef TESTS
  return true;
#else
  return !screen->real;
#endif
}
//// page_say
/* Sends to the page that is shown, if any. The lock is held. */
static bool page_say(page *it, const text *words) {
#ifndef __wasm__
  return it->shown && send_frame(it->shown, false, 1, words->at, words->size);
#endif
}
//// send_page
static void send_page(T_Crew crew, text *words) {
#ifndef __wasm__
  page *it = crew->page;
  pthread_mutex_lock(&it->guards);
  page_say(it, words);
  pthread_mutex_unlock(&it->guards);
#endif
}
//// has_page
static bool has_page(T_Crew crew) {
#ifndef __wasm__
  page *it = crew->page;
  pthread_mutex_lock(&it->guards);
  bool has = it->shown;
  pthread_mutex_unlock(&it->guards);
  return has;
#endif
}
//// crew_report
static T_Option_Text crew_report(T_Crew crew) {
  text *line = crew->now.line;
  if (line) keep(line);
  return (T_Option_Text){line, line};
}
//// page_ending
/* A message that ends the page, and says why. */
static text *page_ending(const char *why, const char *more) {
  text *words = text_say(text_say(text_say(text_room(0), why), "\n"), more);
  text *made = text_say(json_quoted(text_say(text_room(0), "[{\"End\":{\"words\":"), words), "}}]");
  return made;
}
//// page_last_words
/* Shows the words of the bug that ends this program, also on a page that is still
   on its way.
   @spec PAGE-004 */
static void page_last_words(const char *why, const char *purpose) {
#ifndef __wasm__
  page *it = paged;
  text *words = page_ending(why, purpose);
  bool told = false, waits = true;
  for (int turn = 0; turn < 550 && waits; turn++) {
    if (turn) poll(0, 0, 20);
    pthread_mutex_lock(&it->guards);
    if (!told && page_say(it, words)) {
      told = true, turn = 500;
      shutdown(it->shown->line, SHUT_WR);
    }
    /* A page that was told has read it once it leaves. */
    waits = told ? it->shown != 0 : (it->shown || !it->came) && turn < 500;
    pthread_mutex_unlock(&it->guards);
  }
  drop(words);
#endif
}
//// number_bytes
static text *number_bytes(T_List_Float32 it) { return text_of((const char *)it->items, it->count * (int64_t)sizeof(float)); }
//// page_header
static T_Map_Text_Text page_header(T_Map_Text_Text to, const char *name, const char *value) { return add_header(to, name, strlen(name), value, strlen(value)); }
//// page_frame_kind
static const char page_frame_kind[] = "text/html;charset=utf-8";
//// page_answer
/* Answers with what the page may do: run its own script, and load only from this
   program and from where the program's network may go.
   @spec PAGE-032, MEDIA-029 */
static bool page_answer(page *it, wire *to, int status, const char *kind, const text *body, T_Map_Text_Text headers, bool head, bool stays) {
#ifndef __wasm__
  char policy[2048];
  snprintf(policy, sizeof policy, "default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self'%s; media-src 'self'%s; connect-src 'self' ws://127.0.0.1:%d ws://localhost:%d; frame-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'", it->allows, it->allows, it->port, it->port);
  /* What runs on the page may reach what it likes, and bring no other code. @spec WEBJS-030 */
  if (page_free) strcpy(policy, "default-src 'self' http: https: data: blob:; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self' blob:; style-src 'self' 'unsafe-inline' http: https:; connect-src 'self' http: https: ws: wss: data: blob:; base-uri 'none'; form-action 'none'; frame-ancestors 'none'");
  /* The frame of an imported view says for itself what it may do, which is less. */
  if (!strcmp(kind, page_frame_kind)) strcpy(policy, "frame-ancestors 'self'");
  headers = page_header(headers, "content-security-policy", policy);
  headers = page_header(headers, "x-content-type-options", "nosniff");
  headers = page_header(headers, "referrer-policy", "no-referrer");
  headers = page_header(headers, "cross-origin-resource-policy", "same-origin");
  headers = page_header(headers, "content-type", kind);
  bool sent = send_answer(to, status, headers, body, head, stays);
  drop(headers);
  return sent;
#endif
}
//// page_file
/* Gives a packed file, or the part of it that a player asks for. */
static bool page_file(page *it, wire *to, const char *path, T_Map_Text_Text asked, bool head, bool stays) {
#ifndef __wasm__
  const char *dot = strchr(path, '.'), *mark = strchr(path, '?');
  if (!dot || !mark || !page_opens(it, mark + 1, strlen(mark + 1))) return page_answer(it, to, 403, "text/plain", 0, map_empty_Text_Text(), head, stays);
  text *whole = packed_bytes(atoll(path)), *name = text_say(text_room(0), "range");
  T_Option_Text range = map_get_Text_Text(asked, name);
  drop(name);
  const char *kind = kind_by_end(dot + 1, mark - dot - 1);
  T_Map_Text_Text headers = page_header(page_header(map_empty_Text_Text(), "accept-ranges", "bytes"), "cache-control", "private, max-age=86400");
  int64_t start = 0, stop = whole->size - 1;
  int status = 200;
  if (range.has) {
    char words[64];
    snprintf(words, sizeof words, "%.*s", (int)(range.value->size < 60 ? range.value->size : 60), range.value->at);
    drop(range.value);
    if (in_range(words, &start, &stop)) {
      status = 206;
      char says[96];
      snprintf(says, sizeof says, "bytes %lld-%lld/%lld", (long long)start, (long long)stop, (long long)whole->size);
      headers = page_header(headers, "content-range", says);
    }
  }
  text *part = status == 206 ? text_of(whole->at + start, stop - start + 1) : whole;
  bool sent = page_answer(it, to, status, kind, part, headers, head, stays);
  if (part != whole) drop(part);
  drop(whole);
  return sent;
#endif
}
//// in_range
/* Whether a player asks for a part that is there. `stop` starts as the last byte. */
static bool in_range(const char *asked, int64_t *start, int64_t *stop) {
  long long from = 0, to = *stop;
  int found = sscanf(asked, "bytes=%lld-%lld", &from, &to);
  if (found < 1 || from < 0 || from > to || from > *stop) return false;
  *start = from;
  if (to < *stop) *stop = to;
  return true;
}
//// page_opens
/* Whether this is the run's key, in the same time whichever letter is wrong. */
static bool page_opens(page *it, const char *key, int64_t size) {
#ifndef __wasm__
  int wrong = size != (int64_t)strlen(it->key);
  for (int64_t i = 0; i < (int64_t)strlen(it->key); i++) wrong |= it->key[i] ^ (i < size ? key[i] : 0);
  return !wrong;
#endif
}
//// page_header_is
/* Whether a header names this machine and this port, after what comes first. */
static bool page_header_is(page *it, T_Map_Text_Text headers, const char *name, const char *start) {
#ifndef __wasm__
  text *key = text_say(text_room(0), name);
  T_Option_Text value = map_get_Text_Text(headers, key);
  drop(key);
  if (!value.has) return false;
  bool same = false;
  for (int i = 0; i < 2; i++) {
    char wanted[64];
    snprintf(wanted, sizeof wanted, "%s%s:%d", start, i ? "localhost" : "127.0.0.1", it->port);
    same |= value.value->size == (int64_t)strlen(wanted) && !memcmp(value.value->at, wanted, value.value->size);
  }
  drop(value.value);
  return same;
#endif
}
//// page_line
/* Takes the reports of one page until it leaves.
   @spec PAGE-002, PAGE-030, PAGE-031 */
static void page_line(page *it, wire *line, T_Map_Text_Text headers) {
#ifndef __wasm__
  text *name = text_say(text_room(0), "sec-websocket-key"), *said = 0;
  T_Option_Text key = map_get_Text_Text(headers, name);
  drop(name);
  if (!key.has || !page_header_is(it, headers, "origin", "http://")) {
    if (key.has) drop(key.value);
    page_answer(it, line, 403, "text/plain", 0, map_empty_Text_Text(), false, false);
    return;
  }
  text *proof = line_proof(key.value->at, key.value->size), *answer = text_say(text_room(0), "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: ");
  answer = text_say(text_add(answer, proof), "\r\n\r\n");
  bool well = wire_send(line, answer->at, answer->size) && next_frame(line, false, 256, &said) == 1;
  drop(answer);
  drop(proof);
  drop(key.value);
  if (well) well = page_opens(it, said->at, said->size), drop(said);
  if (!well) return;
  line->until = 0;
  /* A page that is loaded again comes before the old one has quite left. */
  bool ours = false;
  int64_t visit = 0;
  for (int turn = 0; turn < 50 && !ours; turn++) {
    pthread_mutex_lock(&it->guards);
    ours = !it->shown && !it->over;
    if (ours) it->shown = line, it->came = true, it->visit = visit = ++page_visits;
    pthread_mutex_unlock(&it->guards);
    if (!ours) poll(0, 0, 20);
  }
  if (!ours) {
    text *words = page_ending("This program is already open.", "Close its other page to use it here, and load this one again.");
    send_frame(line, false, 1, words->at, words->size);
    drop(words);
    return;
  }
  for (text *report; next_frame(line, false, 1 << 28, &report) == 1;) {
    if (page_hears(report, visit)) continue;
    pthread_mutex_lock(&turns);
    if (it->over || !is_text(report)) drop(report);
    else crew_send(it->crew, (sent){.line = report});
    pthread_mutex_unlock(&turns);
  }
  pthread_mutex_lock(&it->guards);
  it->shown = 0;
  it->left_at = machine_time();
  pthread_mutex_unlock(&it->guards);
  page_hears(0, visit);
#endif
}
//// page_visit
/* Answers one line to the page's server. */
static void *page_visit(void *given) {
#ifndef __wasm__
  wire *line = given;
  page *it = line->of;
  line->of = 0;
  bool stays = true;
  while (stays) {
    T_Request asked = 0;
    line->until = machine_time() + 30000000000;
    int wrong = read_request(line, 0, &asked, &stays);
    if (wrong) {
      if (wrong > 0) send_answer(line, wrong, 0, 0, false, false);
      break;
    }
    bool head = asked->f1->size == 4 && !memcmp(asked->f1->at, "HEAD", 4), reads = head || (asked->f1->size == 3 && !memcmp(asked->f1->at, "GET", 3));
    text *address = text_put(text_of(asked->f0->at, asked->f0->size), "", 1);
    const char *path = strstr(address->at, "://");
    path = path ? strchr(path + 3, '/') : 0;
    text *name = text_say(text_room(0), "upgrade");
    T_Option_Text upgrade = map_get_Text_Text(asked->f2, name);
    drop(name);
    T_Map_Text_Text none = map_empty_Text_Text();
    bool sent = true;
    /* A page of another site that has this address under its own name is refused. */
    if (!page_header_is(it, asked->f2, "host", "")) page_answer(it, line, 403, "text/plain", 0, none, head, false), sent = false;
    else if (!reads) sent = page_answer(it, line, 405, "text/plain", 0, none, head, stays);
    else if (path && !strcmp(path, "/line") && upgrade.has) drop(none), page_line(it, line, asked->f2), sent = false;
    else if (path && !strncmp(path, "/file/", 6)) drop(none), sent = page_file(it, line, path + 6, asked->f2, head, stays);
    else {
      static const char *names[] = {"/", "/page.css", "/page.js", "/frame.html", "/browser.js", "/on_page.js"}, *kinds[] = {"text/html; charset=utf-8", "text/css; charset=utf-8", "text/javascript; charset=utf-8", page_frame_kind, "text/javascript; charset=utf-8", "text/javascript; charset=utf-8"};
      int at = 0, count = page_free ? 6 : 4;
      while (at < count && !(path && !strcmp(path, names[at]))) at++;
      text *body = at < count ? page_part(at) : 0;
      sent = page_answer(it, line, at < count ? 200 : 404, at < count ? kinds[at] : "text/plain", body, page_header(none, "cache-control", "no-store"), head, stays);
      if (body) drop(body);
    }
    if (upgrade.has) drop(upgrade.value);
    drop(address);
    drop(asked);
    stays = stays && sent;
  }
  shutdown(line->line, SHUT_WR);
  struct pollfd one = {line->line, POLLIN};
  for (int turn = 0; turn < 64 && poll(&one, 1, 200) > 0 && recv(line->line, line->room, sizeof line->room, MSG_DONTWAIT) > 0;) turn++;
  close(line->line);
  free(line);
  return 0;
#endif
}
//// page_watch
/* Lets pages in, and ends the screen when none has been here for 10 seconds.
   @spec PAGE-003 */
static void *page_watch(void *given) {
#ifndef __wasm__
  page *it = given;
  struct pollfd door = {it->door, POLLIN};
  while (!it->over) {
    int yes = 1, line = poll(&door, 1, 200) > 0 ? accept(it->door, 0, 0) : -1;
    if (line >= 0) {
      fcntl(line, F_SETFD, FD_CLOEXEC);
      setsockopt(line, IPPROTO_TCP, TCP_NODELAY, &yes, sizeof yes);
#ifdef SO_NOSIGPIPE
      setsockopt(line, SOL_SOCKET, SO_NOSIGPIPE, &yes, sizeof yes);
#endif
      wire *made = room_for(0, sizeof *made, 1, 0);
      begin_wire(made, line, it);
      pthread_t visit;
      if (pthread_create(&visit, 0, page_visit, made)) close(line), free(made);
      else pthread_detach(visit);
    }
    pthread_mutex_lock(&it->guards);
    bool left = it->came && !it->shown && machine_time() - it->left_at > 10000000000;
    pthread_mutex_unlock(&it->guards);
    if (!left) continue;
    pthread_mutex_lock(&turns);
    if (!it->over) it->crew->listens = false, wake_crew(&it->crew->jobs);
    pthread_mutex_unlock(&turns);
    break;
  }
  close(it->door);
  return 0;
#endif
}
//// page_allows
/* Where the page may load pictures, sound and film from, besides the program. */
static const char *page_allows(T_Network net) {
  static char made[700];
  made[0] = 0;
  if (page_free) return " http: https: data: blob:";
  if (!net || net->none || net->mocked) return made;
  if (!net->only) return " http: https:";
  const char *from = net->only->at, *end = from + net->only->size, *scheme = memmem(from, end - from, "://", 3);
  if (scheme) from = scheme + 3;
  const char *slash = memchr(from, '/', end - from);
  int size = (slash ? slash : end) - from;
  for (int i = 0; i < size; i++)
    if (size > 300 || !(is_header_letter(from[i]) || from[i] == ':')) return made;
  const char *port = memchr(from, ':', size) ? "" : ":*";
  snprintf(made, sizeof made, " http://%.*s%s https://%.*s%s", size, from, port, size, from, port);
  return made;
}
//// is_header_letter
static bool is_header_letter(char it) { return (it >= 'a' && it <= 'z') || (it >= 'A' && it <= 'Z') || (it >= '0' && it <= '9') || it == '.' || it == '-'; }
//// close_page
static void close_page(void *given) {
#ifndef __wasm__
  page *it = given;
  last_words = 0;
  pthread_mutex_lock(&turns);
  it->over = true;
  pthread_mutex_unlock(&turns);
  pthread_mutex_lock(&it->guards);
  if (it->shown) shutdown(it->shown->line, SHUT_RDWR);
  pthread_mutex_unlock(&it->guards);
#endif
}
//// open_page
/* Serves the page, says where, and asks the system to show it.
   @spec PAGE-001, LAYER-010 */
static void open_page(T_Crew crew, text *name, T_Option_Network net) {
#ifndef __wasm__
  page *it = room_for(0, sizeof *it, 1, 0);
  struct sockaddr_in where = {.sin_family = AF_INET, .sin_addr.s_addr = htonl(INADDR_LOOPBACK)};
  socklen_t size = sizeof where;
  *it = (page){.crew = crew, .door = socket(AF_INET, SOCK_STREAM, 0), .guards = PTHREAD_MUTEX_INITIALIZER, .allows = page_allows(net.has ? net.value : 0), .name = name};
  if (it->door < 0 || bind(it->door, (struct sockaddr *)&where, sizeof where) || listen(it->door, 64) || getsockname(it->door, (struct sockaddr *)&where, &size)) raised(&nowhere, "this program cannot show its page, because no port of this machine is free");
  fcntl(it->door, F_SETFD, FD_CLOEXEC);
  it->port = ntohs(where.sin_port);
  static const char letters[] = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
  unsigned char any[32];
  system_random(any, sizeof any);
  for (int i = 0; i < 32; i++) it->key[i] = letters[any[i] & 63];
  char address[128];
  snprintf(address, sizeof address, "http://127.0.0.1:%d/#%s", it->port, it->key);
  printf("Showing %.*s at %s\n", (int)name->size, name->at, address);
  fflush(stdout);
  crew->page = it, crew->shut = close_page, crew->listens = true;
  pthread_cond_init(&crew->heard, 0);
  /* What an earlier screen left is still held by its last lines. */
  paged = it;
  last_words = page_last_words;
  pthread_t watch;
  if (pthread_create(&watch, 0, page_watch, it)) raised(&nowhere, "this program could not start another task, because the system allows no more");
  pthread_detach(watch);
#ifdef _WIN32
  /* As `xdg-open` does, it heeds who names a browser of their own.
     @spec SYS-023 */
  wchar_t *wide = to_wide(address), *own = _wgetenv(L"BROWSER");
  ShellExecuteW(0, own && *own ? 0 : L"open", own && *own ? own : wide, own && *own ? wide : 0, 0, SW_SHOWNORMAL);
  free(wide);
#else
#ifdef __APPLE__
  char asks[] = "open \"$1\" >/dev/null 2>&1 &";
#else
  char asks[] = "xdg-open \"$1\" >/dev/null 2>&1 &";
#endif
  extern char **environ;
  char *words[] = {"sh", "-c", asks, "sh", address, 0};
  pid_t child;
  int code;
  if (!posix_spawn(&child, "/bin/sh", 0, 0, words, environ)) waitpid(child, &code, 0);
#endif
#endif
}
//// shape_of_Memo
/* What each part of a screen showed last time, by its place, so that a view with
   the same inputs and memory is not worked out again.
   @spec VIEW-088, VIEW-089 */
typedef struct memo_item { text *path; T_View view; T_List_Node nodes; struct memo_item *old, *in, *last, *next, *up; } memo_item;
struct Memo { head head; memo_item top, *at; T_List_Text changed; };
//// end_Memo
static void end_Memo(head *it) {
  memo_forget((T_Memo)it);
  drop(((T_Memo)it)->changed);
  free(it);
}
//// new_memo
static T_Memo new_memo(void) {
  T_Memo made = make(sizeof *made, end_Memo);
  memset(&made->top, 0, sizeof made->top);
  made->at = &made->top;
  made->changed = 0;
  return made;
}
//// memo_drop
static void memo_drop(memo_item *it) {
  while (it) {
    memo_item *next = it->next;
    memo_drop(it->old);
    memo_drop(it->in);
    drop(it->path);
    drop_View(it->view);
    drop(it->nodes);
    free(it);
    it = next;
  }
}
//// memo_forget
static void memo_forget(T_Memo memo) {
  for (memo_item *it = memo->at, *up; it != &memo->top; it = up) {
    up = it->up;
    it->next = 0;
    memo_drop(it);
  }
  memo_drop(memo->top.old);
  memo_drop(memo->top.in);
  memset(&memo->top, 0, sizeof memo->top);
  memo->at = &memo->top;
}
//// memo_start
/* Begins to work out the screen, where these views have changed what they remember. */
static void memo_start(T_Memo memo, T_List_Text changed) {
  if (memo->at != &memo->top) memo_forget(memo);
  keep(changed);
  drop(memo->changed);
  memo->changed = changed;
  memo_drop(memo->top.old);
  memo->top.old = memo->top.in;
  memo->top.in = memo->top.last = 0;
}
//// memo_begin
/* Gives what this view showed here before, if that still holds. If not, what comes
   until `memo_finish` belongs to it. */
static T_Option_List_Node memo_begin(T_Memo memo, text *path, T_View view) {
  memo_item *up = memo->at, **from = &up->old, *found;
  while (*from && !text_same((*from)->path, path)) from = &(*from)->next;
  if ((found = *from)) *from = found->next, found->next = 0;
  bool holds = found && same_View(found->view, view);
  for (int64_t i = 0; holds && i < memo->changed->count; i++) {
    text *one = memo->changed->items[i];
    holds = !(one->size >= path->size && !memcmp(one->at, path->at, path->size) && (one->size == path->size || one->at[path->size] == '/'));
  }
  if (holds) {
    if (up->last) up->last->next = found;
    else up->in = found;
    up->last = found;
    keep(found->nodes);
    return (T_Option_List_Node){true, found->nodes};
  }
  memo_item *made = room_for(0, sizeof *made, 1, 0);
  keep(path);
  keep_View(view);
  *made = (memo_item){.path = path, .view = view, .up = up};
  if (found) made->old = found->in, found->in = 0, memo_drop(found);
  memo->at = made;
  return (T_Option_List_Node){0};
}
//// memo_finish
static void memo_finish(T_Memo memo, T_List_Node nodes) {
  memo_item *it = memo->at, *up = it->up;
  memo_drop(it->old);
  it->old = 0;
  keep(nodes);
  it->nodes = nodes;
  if (up->last) up->last->next = it;
  else up->in = it;
  up->last = it;
  memo->at = up;
}
//// same_function
/* Whether two function values have the same code and hold the same values. */
static bool same_function(closure *one, closure *other) { return one == other || (one->code == other->code && one->same && one->same(one, other)); }
