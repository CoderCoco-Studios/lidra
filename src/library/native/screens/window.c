//// own_window
/* A window that shows the page through the system's web view, with no server: messages
   pass by the web view's own link. GTK belongs to one thread, which lasts as long as the
   program, and what other threads want of it goes through `gtk.later`.
   docs/intent/window/window-design.md
   @spec WINDOW-002, WINDOW-010 */
typedef struct own_window {
  T_Crew crew;
  text *name;
  char allows[700], kept[1100];
  void *frame, *view;
  /* What the bug that ends the program said, also for a page that is still on its way. */
  text *words;
  pthread_mutex_t guards;
  _Atomic bool ready, over, closed, left;
} own_window;
static own_window *windowed;
//// gtk
/* What is used of GTK, WebKitGTK and what they stand on, looked up while the program
   runs, so that a program that opens no window needs none of it. */
static struct {
  void (*keep_locale)(void), (*app_name)(const char *), (*size)(void *, int, int), (*sizes)(void *, int *, int *), (*fill)(void *, void *), (*show)(void *), (*close)(void *), (*title)(void *, const char *), (*widen)(void *), (*focus)(void *);
  int (*begin)(void), (*is_wide)(void *);
  void *(*window)(void), *(*loop)(void *, int), (*run)(void *);
  unsigned (*later)(int (*)(void *), void *);
  unsigned long (*on)(void *, const char *, void (*)(void), void *, void *, int);
  void *(*object)(unsigned long, const char *, ...), *(*own)(void *), (*let)(void *);
  unsigned long (*view_type)(void);
  void *(*policies)(const char *, ...), *(*session)(void), *(*context)(void *), *(*manager)(void *);
  void (*serve)(void *, const char *, void (*)(void *, void *), void *, void *);
  int (*hears)(void *, const char *, const char *);
  void *(*script)(const char *, int, int, const char *const *, const char *const *), (*add_script)(void *, void *);
  void (*load)(void *, const char *), (*evaluate)(void *, const char *, ssize_t, const char *, const char *, void *, void *, void *);
  const char *(*view_title)(void *);
  char *(*words)(void *);
  void (*free)(void *);
  const char *(*asked_path)(void *);
  void *(*asked_headers)(void *);
  const char *(*header)(void *, const char *);
  void *(*headers)(int), (*add_header)(void *, const char *, const char *);
  void *(*bytes)(const void *, size_t), *(*stream)(void *), (*let_bytes)(void *);
  void *(*answer)(void *, int64_t), (*status)(void *, unsigned, const char *), (*kind)(void *, const char *), (*with)(void *, void *), (*finish)(void *, void *);
  void *(*decision)(void *), *(*request)(void *);
  const char *(*address)(void *);
  void (*refuse)(void *);
  void *(*display)(void), *(*screens)(void *), *(*screen)(void *, unsigned);
  void (*screen_size)(void *, int[4]);
  void *(*press)(void), (*press_of)(void *, unsigned), (*press_when)(void *, int), (*hears_press)(void *, void *);
} gtk;
//// find_gtk
/* Looks for the web view. Gives why it cannot be used, or nothing.
   @spec WINDOW-003, WINDOW-004 */
static const char *find_gtk(void) {
#ifdef __linux__
  static const struct { const char *name; void *to; } calls[] = {
    {"gtk_disable_setlocale", &gtk.keep_locale}, {"g_set_prgname", &gtk.app_name}, {"gtk_window_set_default_size", &gtk.size}, {"gtk_window_get_default_size", &gtk.sizes},
    {"gtk_window_set_child", &gtk.fill}, {"gtk_window_present", &gtk.show}, {"gtk_window_destroy", &gtk.close}, {"gtk_window_set_title", &gtk.title}, {"gtk_window_maximize", &gtk.widen},
    {"gtk_widget_grab_focus", &gtk.focus}, {"gtk_init_check", &gtk.begin}, {"gtk_window_is_maximized", &gtk.is_wide}, {"gtk_window_new", &gtk.window}, {"g_main_loop_new", &gtk.loop},
    {"g_main_loop_run", &gtk.run}, {"g_idle_add", &gtk.later}, {"g_signal_connect_data", &gtk.on}, {"g_object_new", &gtk.object}, {"g_object_ref_sink", &gtk.own}, {"g_object_unref", &gtk.let},
    {"webkit_web_view_get_type", &gtk.view_type}, {"webkit_network_session_new_ephemeral", &gtk.session}, {"webkit_web_view_get_context", &gtk.context}, {"webkit_website_policies_new_with_policies", &gtk.policies},
    {"webkit_web_view_get_user_content_manager", &gtk.manager}, {"webkit_web_context_register_uri_scheme", &gtk.serve},
    {"webkit_user_content_manager_register_script_message_handler", &gtk.hears}, {"webkit_user_script_new", &gtk.script}, {"webkit_user_content_manager_add_script", &gtk.add_script},
    {"webkit_web_view_load_uri", &gtk.load}, {"webkit_web_view_evaluate_javascript", &gtk.evaluate}, {"webkit_web_view_get_title", &gtk.view_title}, {"jsc_value_to_string", &gtk.words},
    {"g_free", &gtk.free}, {"webkit_uri_scheme_request_get_path", &gtk.asked_path}, {"webkit_uri_scheme_request_get_http_headers", &gtk.asked_headers},
    {"soup_message_headers_get_one", &gtk.header}, {"soup_message_headers_new", &gtk.headers}, {"soup_message_headers_append", &gtk.add_header}, {"g_bytes_new", &gtk.bytes},
    {"g_memory_input_stream_new_from_bytes", &gtk.stream}, {"g_bytes_unref", &gtk.let_bytes}, {"webkit_uri_scheme_response_new", &gtk.answer}, {"webkit_uri_scheme_response_set_status", &gtk.status},
    {"webkit_uri_scheme_response_set_content_type", &gtk.kind}, {"webkit_uri_scheme_response_set_http_headers", &gtk.with}, {"webkit_uri_scheme_request_finish_with_response", &gtk.finish},
    {"webkit_navigation_policy_decision_get_navigation_action", &gtk.decision}, {"webkit_navigation_action_get_request", &gtk.request}, {"webkit_uri_request_get_uri", &gtk.address},
    {"webkit_policy_decision_ignore", &gtk.refuse}, {"gdk_display_get_default", &gtk.display}, {"gdk_display_get_monitors", &gtk.screens}, {"g_list_model_get_item", &gtk.screen},
    {"gdk_monitor_get_geometry", &gtk.screen_size}, {"gtk_gesture_click_new", &gtk.press}, {"gtk_gesture_single_set_button", &gtk.press_of},
    {"gtk_event_controller_set_propagation_phase", &gtk.press_when}, {"gtk_widget_add_controller", &gtk.hears_press},
  };
  void *library = dlopen("libwebkitgtk-6.0.so.4", RTLD_NOW);
  if (!library) return "This program shows its window through WebKitGTK, which is not on this system, so it opens in the browser. Install the package libwebkitgtk-6.0-4 (Debian, Ubuntu), webkitgtk6.0 (Fedora) or webkitgtk-6.0 (Arch) for a window.\n";
  for (size_t i = 0; i < sizeof calls / sizeof *calls; i++)
    if (!(*(void **)calls[i].to = dlsym(library, calls[i].name))) return "This program shows its window through WebKitGTK, which is too old on this system, so it opens in the browser.\n";
  return 0;
#else
  return "This program cannot open a window of its own on this system yet, so it opens in the browser.\n";
#endif
}
//// open_window
/* Shows the screen in a window, or in the browser where none can be opened.
   @spec WINDOW-002, WINDOW-003 */
static void open_window(T_Crew crew, text *name, T_Option_Network net) {
#ifndef __wasm__
  static pthread_mutex_t waits = PTHREAD_MUTEX_INITIALIZER;
  static bool runs;
  const char *why = runs ? 0 : find_gtk();
  own_window *it = room_for(0, sizeof *it, 1, 0);
  *it = (own_window){.crew = crew, .name = name, .guards = PTHREAD_MUTEX_INITIALIZER};
  if (!why && !runs) {
    gtk_start start = {PTHREAD_MUTEX_INITIALIZER, PTHREAD_COND_INITIALIZER, name, 0};
    pthread_t made;
    if (pthread_create(&made, 0, gtk_thread, &start)) raised(&nowhere, "this program could not start another task, because the system allows no more");
    pthread_detach(made);
    pthread_mutex_lock(&start.guards);
    while (!start.done) pthread_cond_wait(&start.wake, &start.guards);
    pthread_mutex_unlock(&start.guards);
    if (start.done < 0) why = start.why;
  }
  if (why) {
    free(it);
    fputs(why, stderr);
    layer = 0;
    open_page(crew, name, net);
    return;
  }
  if (!runs) gtk_ends = gtk.later, atexit(gtk_rests);
  runs = true;
  snprintf(it->allows, sizeof it->allows, "%s", page_allows(net.has ? net.value : 0));
  crew->page = (struct page *)it, crew->shut = close_window, crew->listens = true;
  pthread_cond_init(&crew->heard, 0);
  windowed = it;
  last_words = window_last_words;
  gtk.later(make_window, it);
#endif
}
//// gtk_start
/* What the thread that has GTK is started with, and whether that went well. */
typedef struct { pthread_mutex_t guards; pthread_cond_t wake; text *name; int done; const char *why; } gtk_start;
//// gtk_thread
static void *gtk_thread(void *given) {
  gtk_start *start = given;
  char name[200];
  snprintf(name, sizeof name, "%.*s", (int)start->name->size, start->name->at);
  /* Numbers are written with a point, whatever the person's language. */
  gtk.keep_locale();
  gtk.app_name(name);
  bool well = gtk.begin();
  void *loop = well ? gtk.loop(0, false) : 0;
  pthread_mutex_lock(&start->guards);
  start->done = well ? 1 : -1;
  start->why = "This program shows its window on a display, and there is none here, so it opens in the browser.\n";
  pthread_cond_signal(&start->wake);
  pthread_mutex_unlock(&start->guards);
  if (well) gtk.run(loop);
  return 0;
}
//// gtk_ends
/* How the thread that has GTK is told something, and whether it has stopped for good. */
static unsigned (*gtk_ends)(int (*)(void *), void *);
static _Atomic bool gtk_rested;
//// gtk_stops
static int gtk_stops(void *unused) {
  gtk_rested = true;
  while (true) poll(0, 0, 1000);
  return false;
}
//// gtk_rests
/* The system's libraries take themselves down when a program ends, so nothing may still be
   closing a window then. */
static void gtk_rests(void) {
  gtk_ends(gtk_stops, 0);
  for (int i = 0; i < 400 && !gtk_rested; i++) poll(0, 0, 5);
}
//// window_kept
/* Where a window's size is kept, in the folder that the system has for such things. */
static void window_kept(own_window *it) {
  const char *state = getenv("XDG_STATE_HOME"), *home = getenv("HOME"), *rest = "";
  if (!state || *state != '/') state = home, rest = "/.local/state";
  if (!state || *state != '/' || strlen(state) > 700) return;
  snprintf(it->kept, sizeof it->kept, "%s%s/lidra/%.*s.window", state, rest, (int)(it->name->size < 200 ? it->name->size : 200), it->name->at);
}
//// make_window
/* @spec WINDOW-011, WINDOW-020, WINDOW-021, WINDOW-024, WINDOW-026 */
static int make_window(void *given) {
  own_window *it = given;
  if (it->left) return false;
  int wide = 1000, tall = 700, widest = 0;
  unsigned at = 0;
  window_kept(it);
  FILE *kept = *it->kept ? fopen(it->kept, "r") : 0;
  if (kept) {
    if (fscanf(kept, "%d %d %d", &wide, &tall, &widest) != 3 || wide < 100 || tall < 100 || wide > 20000 || tall > 20000) wide = 1000, tall = 700, widest = 0;
    fclose(kept);
  }
  /* No larger than the largest screen that is there now. */
  int most_wide = 0, most_tall = 0, place[4];
  void *screens = gtk.screens(gtk.display());
  for (void *screen; (screen = gtk.screen(screens, at)); at++) {
    gtk.screen_size(screen, place);
    if (place[2] > most_wide) most_wide = place[2];
    if (place[3] > most_tall) most_tall = place[3];
    gtk.let(screen);
  }
  if (most_wide && wide > most_wide) wide = most_wide;
  if (most_tall && tall > most_tall) tall = most_tall;
  it->frame = gtk.window();
  gtk.size(it->frame, wide, tall);
  if (widest) gtk.widen(it->frame);
  char name[300];
  snprintf(name, sizeof name, "%.*s", (int)it->name->size, it->name->at);
  gtk.title(it->frame, name);
  /* An app of its own may play sound without being pressed first: 0 allows all. */
  void *session = gtk.session(), *policies = gtk.policies("autoplay", 0, (void *)0);
  it->view = gtk.own(gtk.object(gtk.view_type(), "network-session", session, "website-policies", policies, (void *)0));
  gtk.let(session), gtk.let(policies);
  static bool serves;
  if (!serves) gtk.serve(gtk.context(it->view), "lidra", window_file, 0, 0);
  serves = true;
  void *manager = gtk.manager(it->view);
  gtk.on(manager, "script-message-received::lidra", (void (*)(void))window_hears, it, 0, 0);
  gtk.hears(manager, "lidra", 0);
  /* The page finds its line to the program made. */
  static const char *line =
    "globalThis.lidra = { readyState: 1, send(words) { webkit.messageHandlers.lidra.postMessage(words); }, close() {} };\n"
    "addEventListener('DOMContentLoaded', () => lidra.onopen());\n"
    "addEventListener('keydown', (event) => { if (event.altKey && event.key === 'ArrowLeft') event.preventDefault(), history.back(); });\n"
    /* The web view's own menu is for text. Its Back and Reload are a browser's. */
    "addEventListener('contextmenu', (event) => { if (!event.target.matches?.('input, textarea') && String(getSelection()) === '') event.preventDefault(); });\n"
    /* WebKitGTK plays no film or sound of a scheme that a program made, so the page
       reads the packed file whole and plays that. */
    "{ const { get, set } = Object.getOwnPropertyDescriptor(HTMLMediaElement.prototype, 'src'), files = new Map(), wanted = new WeakMap();\n"
    "  Object.defineProperty(HTMLMediaElement.prototype, 'src', { get, set(to) {\n"
    "    wanted.set(this, to);\n"
    "    if (!/^\\/?file\\//.test(to)) return set.call(this, to);\n"
    "    if (!files.has(to)) files.set(to, fetch(to).then((file) => file.blob()).then(URL.createObjectURL));\n"
    "    files.get(to).then((made) => wanted.get(this) === to && set.call(this, made));\n"
    "  } }); }\n";
  gtk.add_script(manager, gtk.script(line, 1, 0, 0, 0));
  gtk.on(it->view, "notify::title", (void (*)(void))window_titled, it, 0, 0);
  gtk.on(it->view, "decide-policy", (void (*)(void))window_goes, it, 0, 0);
  gtk.on(it->frame, "close-request", (void (*)(void))window_closes, it, 0, 0);
  /* The mouse's back button, which the web view does not hear: 8 is its number in GTK,
     and 1 hears it before what stands inside. */
  void *press = gtk.press();
  gtk.press_of(press, 8);
  gtk.press_when(press, 1);
  gtk.on(press, "pressed", (void (*)(void))window_back, it, 0, 0);
  gtk.hears_press(it->frame, press);
  gtk.fill(it->frame, it->view);
  gtk.load(it->view, "lidra://app/#");
  gtk.show(it->frame);
  gtk.focus(it->view);
  return false;
}
//// window_back
static void window_back(void *press, int times, double x, double y, void *given) {
  own_window *it = given;
  if (!it->closed) gtk.evaluate(it->view, "history.back()", -1, 0, 0, 0, 0, 0);
}
//// window_titled
static void window_titled(void *view, void *what, void *given) {
  own_window *it = given;
  const char *title = gtk.view_title(view);
  if (title && *title && !it->closed) gtk.title(it->frame, title);
}
//// window_goes
/* Nothing but the program's own page is ever shown.
   @spec WINDOW-011 */
static int window_goes(void *view, void *decision, int kind, void *given) {
  if (kind > 1) return false;
  const char *to = gtk.address(gtk.request(gtk.decision(decision)));
  if (kind == 0 && to && !strncmp(to, "lidra://app/", 12)) return false;
  gtk.refuse(decision);
  return true;
}
//// window_closes
/* @spec WINDOW-021, WINDOW-023 */
static int window_closes(void *frame, void *given) {
  own_window *it = given;
  int wide = 0, tall = 0;
  gtk.sizes(frame, &wide, &tall);
  if (*it->kept && wide > 0 && tall > 0) {
    for (char *slash = it->kept + 1; (slash = strchr(slash, '/')); slash++) *slash = 0, mkdir(it->kept, 0700), *slash = '/';
    FILE *kept = fopen(it->kept, "w");
    if (kept) fprintf(kept, "%d %d %d\n", wide, tall, gtk.is_wide(frame) != 0), fclose(kept);
  }
  it->closed = true;
  if (it->over) return false;
  pthread_mutex_lock(&turns);
  if (!it->over) it->crew->listens = false, wake_crew(&it->crew->jobs);
  pthread_mutex_unlock(&turns);
  return false;
}
//// window_hears
/* Takes one report of the page. The first one of a page, also of one that was loaded
   again, is the key that a server would ask for. */
static void window_hears(void *manager, void *value, void *given) {
  own_window *it = given;
  char *words = gtk.words(value);
  if (*words != '{') {
    pthread_mutex_lock(&it->guards);
    it->ready = true;
    text *last = it->words;
    pthread_mutex_unlock(&it->guards);
    if (last) keep(last), window_show(&(window_words){it, last});
  } else if (!it->over) {
    text *report = text_say(text_room(0), words);
    pthread_mutex_lock(&turns);
    if (it->over || !is_text(report)) drop(report);
    else crew_send(it->crew, (sent){.line = report});
    pthread_mutex_unlock(&turns);
  }
  gtk.free(words);
}
//// window_words
typedef struct { own_window *it; text *words; } window_words;
//// window_show
/* Hands the page a message, as text that its own script reads. */
static void window_show(window_words *what) {
  if (!what->it->closed) {
    text *code = text_say(json_quote(text_say(text_room(0), "lidra.onmessage({ data: "), what->words), " })");
    gtk.evaluate(what->it->view, code->at, code->size, 0, 0, 0, 0, 0);
    drop(code);
  }
  drop(what->words);
}
//// window_shows
static int window_shows(void *given) {
  window_show(given);
  free(given);
  return false;
}
//// send_window
static void send_window(T_Crew crew, text *words) {
  window_words *what = room_for(0, sizeof *what, 1, 0);
  share_Text(words);
  keep(words);
  *what = (window_words){(own_window *)crew->page, words};
  gtk.later(window_shows, what);
}
//// has_window
static bool has_window(T_Crew crew) {
  own_window *it = (own_window *)crew->page;
  return it->ready && !it->closed;
}
//// window_part
/* One thing that the page asks for: a part of the page itself, or a packed file. */
typedef struct { text *body; const char *kind; int status; bool whole; char range[96], policy[2048]; } window_part;
//// window_part_of
/* `films` is where the page may take film and sound from, beside the addresses allowed.
   @spec WINDOW-011 */
static window_part window_part_of(const char *path, const char *range, const char *films) {
  static const char *names[] = {"/", "/page.css", "/page.js"}, *kinds[] = {"text/html", "text/css", "text/javascript"};
  window_part it = {.kind = "text/plain", .status = 200, .whole = true};
  const char *dot = strchr(path, '.');
  int at = 0;
  while (at < 3 && strcmp(path, names[at])) at++;
  if (at < 3) {
    it.body = page_part(at), it.kind = kinds[at];
    /* A window has the app's name until a Page gives it a title. */
    char *plain = at ? 0 : memmem(it.body->at, it.body->size, "<title>Lidra</title>", 20);
    if (plain) memset(plain, ' ', 20);
  } else if (strncmp(path, "/file/", 6) || !dot) it.body = text_room(0), it.status = 404;
  else {
    text *whole = packed_bytes(atoll(path + 6));
    int64_t start = 0, stop = whole->size - 1;
    it.kind = kind_by_end(dot + 1, strlen(dot + 1)), it.whole = false;
    if (range && in_range(range, &start, &stop)) snprintf(it.range, sizeof it.range, "bytes %lld-%lld/%lld", (long long)start, (long long)stop, (long long)whole->size), it.status = 206;
    it.body = text_of(whole->at + start, stop - start + 1);
    drop(whole);
  }
  snprintf(it.policy, sizeof it.policy, "default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; connect-src 'self'; img-src 'self'%s; media-src %s%s; base-uri 'none'; form-action 'none'; frame-ancestors 'none'", windowed->allows, films, windowed->allows);
  return it;
}
//// window_file
/* Gives the page its parts, and the files that the program packs. */
static void window_file(void *asks, void *unused) {
  void *asked = gtk.asked_headers(asks), *headers = gtk.headers(1);
  window_part part = window_part_of(gtk.asked_path(asks), asked ? gtk.header(asked, "Range") : 0, "blob:");
  if (!part.whole) gtk.add_header(headers, "Accept-Ranges", "bytes");
  if (*part.range) gtk.add_header(headers, "Content-Range", part.range);
  /* WebKit takes a style sheet only with the header, and not with the kind given below. */
  gtk.add_header(headers, "Content-Type", part.kind);
  gtk.add_header(headers, "Content-Security-Policy", part.policy);
  gtk.add_header(headers, "X-Content-Type-Options", "nosniff");
  gtk.add_header(headers, "Cache-Control", "no-store");
  void *bytes = gtk.bytes(part.body->at, part.body->size), *stream = gtk.stream(bytes), *answer = gtk.answer(stream, part.body->size);
  gtk.status(answer, part.status, 0);
  gtk.kind(answer, part.kind);
  gtk.with(answer, headers);
  gtk.finish(asks, answer);
  gtk.let(answer), gtk.let(stream), gtk.let_bytes(bytes);
  drop(part.body);
}
//// window_last_words
/* Shows the words of the bug that ends this program until the person closes the window.
   @spec WINDOW-025 */
static void window_last_words(const char *why, const char *purpose) {
  own_window *it = windowed;
  text *words = page_ending(why, purpose);
  it->over = true;
  share_Text(words);
  pthread_mutex_lock(&it->guards);
  bool ready = it->ready;
  it->words = words;
  pthread_mutex_unlock(&it->guards);
  if (ready) send_window(it->crew, words);
  while (!it->closed) poll(0, 0, 50);
}
//// close_window
static void close_window(void *given) {
  own_window *it = given;
  last_words = 0;
  pthread_mutex_lock(&turns);
  it->over = it->left = true;
  pthread_mutex_unlock(&turns);
  if (!it->closed) gtk.later(window_leaves, it);
}
//// window_leaves
static int window_leaves(void *given) {
  own_window *it = given;
  if (it->frame && !it->closed) it->closed = true, gtk.close(it->frame);
  return false;
}
