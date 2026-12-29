//// curl
/* The calls of the system's libcurl that Lidra uses. It does the secure part, and
   the system's updates fix it. */
static struct {
  int (*start)(long);
  void *(*make)(void);
  int (*set)(void *, int, ...);
  int (*get)(void *, int, ...);
  void (*end)(void *);
  int (*send)(void *, const void *, size_t, size_t *);
  int (*receive)(void *, void *, size_t, size_t *);
  const char *(*why)(int);
  void *(*add)(void *, const char *);
  void (*forget)(void *);
  void *(*make_all)(void);
  int (*end_all)(void *);
  int (*join)(void *, void *);
  int (*leave)(void *, void *);
  int (*go)(void *, int *);
  int (*wait)(void *, void *, unsigned, int, int *);
  struct { int what; void *of; union { void *any; int why; } data; } *(*news)(void *, int *);
} curl;
//// need_network
/* Finds the system's libcurl before `main` runs.
   @spec OUT-007, CALLED-055 */
static void need_network(void) {
#ifdef LIDRA_CALLED
  static pthread_mutex_t finds = PTHREAD_MUTEX_INITIALIZER;
  static bool found;
  pthread_mutex_lock(&finds);
  const char *why = found ? 0 : find_network();
  found = !why;
  pthread_mutex_unlock(&finds);
  if (why) raised(&nowhere, "this library reaches the network through libcurl, which is %s", why);
#else
  const char *why = find_network();
  if (!why) return;
  fprintf(stderr, "This program reaches the network through libcurl, which is %s. Install the package libcurl4 (Debian, Ubuntu), libcurl (Fedora, Arch, Alpine) or curl (macOS), and run it again.\n", why);
  exit(1);
#endif
}
//// find_network
/* Loads libcurl, and gives what is wrong if it cannot. */
static const char *find_network(void) {
#ifndef __wasm__
#if defined(__APPLE__)
  const char *names[] = {"/usr/lib/libcurl.4.dylib", "libcurl.4.dylib"};
#else
  const char *names[] = {"libcurl.so.4", "libcurl-gnutls.so.4", "libcurl.so"};
#endif
  static const struct { const char *name; void *to; } calls[] = {
    {"curl_global_init", &curl.start}, {"curl_easy_init", &curl.make}, {"curl_easy_setopt", &curl.set}, {"curl_easy_getinfo", &curl.get},
    {"curl_easy_cleanup", &curl.end}, {"curl_easy_send", &curl.send}, {"curl_easy_recv", &curl.receive}, {"curl_easy_strerror", &curl.why},
    {"curl_slist_append", &curl.add}, {"curl_slist_free_all", &curl.forget}, {"curl_multi_init", &curl.make_all}, {"curl_multi_cleanup", &curl.end_all}, {"curl_multi_add_handle", &curl.join},
    {"curl_multi_remove_handle", &curl.leave}, {"curl_multi_perform", &curl.go}, {"curl_multi_poll", &curl.wait}, {"curl_multi_info_read", &curl.news},
  };
  void *library = 0;
  for (size_t i = 0; !library && i < sizeof names / sizeof *names; i++) library = dlopen(names[i], RTLD_NOW);
  bool all = library;
  for (size_t i = 0; all && i < sizeof calls / sizeof *calls; i++) all = *(void **)calls[i].to = dlsym(library, calls[i].name);
  if (all && !curl.start(3)) return 0;
  return library ? "too old on this system" : "not on this system";
#endif
}
//// asked_row
/* The requests that a mock network was given. */
typedef struct { head head; T_List_Request list; } asked_row;
//// end_asked_row
static void end_asked_row(head *it) {
  drop(((asked_row *)it)->list);
  free(it);
}
//// shape_of_Network
/* The network, or answers for a test. `only` narrows it to one host, and `none` to
   not even that. */
struct Network { head head; bool mocked, none; T_Mocked answers; head *asked; text *only; bool live, serves; head *question, *reply; };
//// real_network
static struct Network real_network;
//// end_Network
static void end_Network(head *it) {
  drop(((T_Network)it)->answers);
  drop(((T_Network)it)->asked);
  drop(((T_Network)it)->only);
  free(it);
}
//// new_network
/* @spec OUT-060 */
static T_Network new_network(T_Mocked answers) {
  T_Network made = make(sizeof *made, end_Network);
  asked_row *asked = make(sizeof *asked, end_asked_row);
  asked->list = list_room_Request(0);
  share(asked, 0);
  share_Mocked(answers);
  made->mocked = true, made->none = false, made->answers = answers, made->asked = &asked->head, made->only = 0, made->live = made->serves = false, made->question = made->reply = 0;
  return made;
}
//// quiet_network
/* What `main` is given in a test: a network where nothing answers.
   @spec STR-071, OUT-063 */
static T_Network quiet_network(void) {
  T_Network made = make(sizeof *made, end_Network);
  made->mocked = true, made->none = false, made->answers = 0, made->asked = 0, made->only = 0, made->live = made->serves = false, made->question = made->reply = 0;
  return made;
}
//// network_only
/* @spec OUT-004, STR-070 */
static T_Network network_only(T_Network net, text *address) {
  T_Network made = make(sizeof *made, end_Network);
  *made = (struct Network){made->head, net->mocked, net->none || (net->only && !text_same(net->only, address)), net->answers, net->asked, address};
  if (made->answers) keep(made->answers);
  if (made->asked) keep(made->asked);
  share_Text(address);
  keep(address);
  return made;
}
//// network_mock
static T_Option_Mocked network_mock(T_Network net) {
  if (net->answers) keep(net->answers);
  return (T_Option_Mocked){net->answers, net->answers};
}
//// network_note
static void network_note(T_Network net, T_Request request) {
  HOLD;
  asked_row *row = (asked_row *)net->asked;
  share_Request(request);
  keep(request);
  row->list = list_add_Request(row->list, request);
  LET_GO;
}
//// network_asked
static T_List_Request network_asked(T_Network net) {
  if (!net->asked) return list_room_Request(0);
  HOLD;
  T_List_Request list = ((asked_row *)net->asked)->list;
  share_List_Request(list);
  keep(list);
  LET_GO;
  return list;
}
//// never_comes
/* Waits for an answer that a mock network never gives. */
static void never_comes(void) {
  pthread_mutex_lock(&turns);
  wait_on(&never_comes, caller);
  pthread_mutex_unlock(&turns);
}
//// scheme_of
/* How many letters stand before the host of an address, or 0. */
static int scheme_of(const text *address, bool line) {
  static const char *known[2][2] = {{"http://", "https://"}, {"ws://", "wss://"}};
  for (int i = 0; i < 2; i++) {
    int size = strlen(known[line][i]);
    if (address->size >= size && !strncasecmp(address->at, known[line][i], size)) return size;
  }
  return 0;
}
//// is_secure
static bool is_secure(const text *address) {
  int size = scheme_of(address, (address->at[0] | 32) == 'w');
  return size == 6 || size == 8;
}
//// address_host
/* Finds the host and port that an address leads to, in small letters. It refuses
   what other programs might read in another way. Gives what is wrong, or 0. */
static const char *address_host(const text *address, bool line, char to[300]) {
  int from = scheme_of(address, line);
  if (!from) return line ? "that is not a ws or wss address" : "that is not an http or https address";
  for (int64_t i = 0; i < address->size; i++)
    if ((unsigned char)address->at[i] <= ' ' || address->at[i] == 127) return "an address may not hold a space";
  int64_t end = from, port = -1;
  while (end < address->size && !strchr("/?#", address->at[end])) {
    if (address->at[end] == '@') return "an address may not hold a name or a password";
    if (strchr("\\%<>\"{}|^`", address->at[end])) return "that is not an address";
    end++;
  }
  for (int64_t i = from; i < end; i++) {
    if (address->at[i] == ']') port = -1;
    if (address->at[i] == ':' && port < 0) port = i;
  }
  if (address->at[from] == '[' && !memchr(address->at + from, ']', end - from)) return "that is not an address";
  int64_t name = port < 0 ? end : port, number = is_secure(address) ? 443 : 80;
  if (name == from || name - from > 255) return "that is not an address";
  if (port >= 0 && port + 1 < end) {
    number = 0;
    for (int64_t i = port + 1; i < end; i++) {
      if (address->at[i] < '0' || address->at[i] > '9' || (number = number * 10 + address->at[i] - '0') > 65535) return "that is not an address";
    }
  }
  int size = 0;
  for (int64_t i = from; i < name; i++) to[size++] = address->at[i] >= 'A' && address->at[i] <= 'Z' ? address->at[i] + 32 : address->at[i];
  snprintf(to + size, 300 - size, ":%d", (int)number);
  return 0;
}
//// is_only
/* Whether what `only` names is this host, with or without its port. */
static bool is_only(const text *only, const char *host) {
  const char *from = only->at, *end = only->at + only->size, *scheme = memmem(from, only->size, "://", 3);
  if (scheme) from = scheme + 3;
  const char *slash = memchr(from, '/', end - from);
  size_t size = (slash ? slash : end) - from;
  return size && !strncasecmp(from, host, size) && (!host[size] || &host[size] == strrchr(host, ':'));
}
//// network_refuses
/* Why this network may not reach an address, or nothing.
   @spec OUT-004, STR-070 */
static T_Option_Text network_refuses(T_Network net, text *address, bool line) {
  char host[300];
  const char *why = address_host(address, line, host);
  if (net->only && (net->none || (!why && !is_only(net->only, host)))) return (T_Option_Text){true, says_only(net)};
  if (!why && net->mocked && !net->answers) why = "nothing answers there";
  return why ? (T_Option_Text){true, text_say(text_room(0), why)} : (T_Option_Text){0};
}
//// says_only
static text *says_only(T_Network net) {
  if (net->none) return text_say(text_room(0), "nothing may be reached here");
  return text_say(text_add(text_say(text_room(0), "only "), net->only), " may be reached here");
}
//// heard_status
/* The status that came with the last answer in this task, or 0. */
static _Thread_local int64_t heard_status;
//// network_status
static T_Option_Int network_status(void) { return (T_Option_Int){heard_status, heard_status}; }
//// status_words
/* What a status is called. */
static const char *status_words(int64_t status) {
  switch (status) {
  case 200: return "OK";
  case 201: return "Created";
  case 202: return "Accepted";
  case 204: return "No Content";
  case 301: return "Moved Permanently";
  case 302: return "Found";
  case 303: return "See Other";
  case 304: return "Not Modified";
  case 307: return "Temporary Redirect";
  case 308: return "Permanent Redirect";
  case 400: return "Bad Request";
  case 401: return "Unauthorized";
  case 403: return "Forbidden";
  case 404: return "Not Found";
  case 405: return "Method Not Allowed";
  case 409: return "Conflict";
  case 410: return "Gone";
  case 413: return "Content Too Large";
  case 415: return "Unsupported Media Type";
  case 422: return "Unprocessable Content";
  case 429: return "Too Many Requests";
  case 431: return "Request Header Fields Too Large";
  case 500: return "Internal Server Error";
  case 501: return "Not Implemented";
  case 502: return "Bad Gateway";
  case 503: return "Service Unavailable";
  case 504: return "Gateway Timeout";
  }
  return "";
}
//// status_said
static text *status_said(int64_t status) {
  char number[32];
  snprintf(number, sizeof number, "it answered %lld", (long long)status);
  text *made = text_say(text_room(64), number);
  const char *words = status_words(status);
  if (*words) made = text_say(made, ", ");
  for (; *words; words++) made = text_put(made, &(char){*words >= 'A' && *words <= 'Z' ? *words + 32 : *words}, 1);
  return made;
}
//// curl_said
/* Says why there is no answer. */
static void curl_said(int why) {
  switch (why) {
  case 5: say_why("no machine has the proxy's name"); return;
  case 6: say_why("no machine has that name"); return;
  case 7: say_why("nothing answers there"); return;
  case 18: say_why("the line broke before the answer was whole"); return;
  case 35: say_why("no secure line could be made"); return;
  case 52: say_why("it closed the line without an answer"); return;
  case 55:
  case 56: say_why("the line broke"); return;
  case 60: say_why("its certificate is not one that this system trusts"); return;
  }
  say_why("");
  const char *words = curl.why(why);
  file_trouble = text_say(text_put(file_trouble, &(char){*words | 32}, 1), words + 1);
}
//// hush_pipes
/* Keeps a line that the other side has closed from ending this program, until
   `unhush_pipes`. */
static sigset_t hush_pipes(void) {
#ifdef _WIN32
  return 0;
#else
  sigset_t broken, before;
  sigemptyset(&broken);
  sigaddset(&broken, SIGPIPE);
  pthread_sigmask(SIG_BLOCK, &broken, &before);
  return before;
#endif
}
//// unhush_pipes
static void unhush_pipes(sigset_t before) {
#ifndef _WIN32
  sigset_t broken, waits;
  int which, why = errno;
  sigemptyset(&broken);
  sigaddset(&broken, SIGPIPE);
  sigpending(&waits);
  if (sigismember(&waits, SIGPIPE) && !sigismember(&before, SIGPIPE)) sigwait(&broken, &which);
  pthread_sigmask(SIG_SETMASK, &before, 0);
  errno = why;
#endif
}
//// is_token
/* Whether a text can be a method or the name of a header. */
static bool is_token(const char *at, int64_t size) {
  for (int64_t i = 0; i < size; i++)
    if (at[i] <= ' ' || at[i] == 127 || strchr("\"(),/:;<=>?@[\\]{}", at[i])) return false;
  return size;
}
//// is_header
static bool is_header(const text *name, const text *what) {
  for (int64_t i = 0; i < what->size; i++)
    if (((unsigned char)what->at[i] < ' ' && what->at[i] != '\t') || what->at[i] == 127) return false;
  return is_token(name->at, name->size);
}
//// add_header
/* Adds a header that came, its name in small letters. One that comes again is
   added to the first. */
static T_Map_Text_Text add_header(T_Map_Text_Text headers, const char *at, int64_t size, const char *what, int64_t many) {
  text *name = text_of(at, size);
  for (int64_t i = 0; i < size; i++)
    if (at[i] >= 'A' && at[i] <= 'Z') name->at[i] = at[i] + 32;
  while (many && (*what == ' ' || *what == '\t')) what++, many--;
  while (many && (what[many - 1] == ' ' || what[many - 1] == '\t' || what[many - 1] == '\r' || what[many - 1] == '\n')) many--;
  text *made = readable(what, many);
  T_Option_Text old = map_get_Text_Text(headers, name);
  if (old.has) {
    bool cookie = name->size == 6 && !memcmp(name->at, "cookie", 6), set = name->size == 10 && !memcmp(name->at, "set-cookie", 10);
    text *both = text_add(text_say(text_of(old.value->at, old.value->size), set ? "\n" : cookie ? "; " : ", "), made);
    drop(old.value);
    drop(made);
    made = both;
  }
  return map_put_Text_Text(headers, name, made);
}
//// asking
/* An answer as it comes, and whether nothing may lead on to another host. */
typedef struct { void *of; T_Map_Text_Text headers; text *body; T_Writer into; bool stays; } asking;
//// hear_header
static size_t hear_header(char *at, size_t size, size_t many, void *to) {
  asking *it = to;
  many *= size;
  const char *colon = memchr(at, ':', many);
  if (many > 5 && !memcmp(at, "HTTP/", 5)) {
    drop(it->headers);
    it->headers = map_empty_Text_Text();
  } else if (colon && colon != at) it->headers = add_header(it->headers, at, colon - at, colon + 1, at + many - colon - 1);
  return many;
}
//// hear_body
static size_t hear_body(char *at, size_t size, size_t many, void *to) {
  asking *it = to;
  many *= size;
  long status = 0;
  curl.get(it->of, 0x200002, &status);
  if (!it->into) it->body = text_put(it->body, at, many);
  else if (status >= 200 && status < 300 && !writer_put(it->into, at, many)) return 0;
  return many;
}
//// idle_lines
/* What keeps lines open after a request, for the next one. */
typedef struct line_keeper { void *all; struct line_keeper *next; } line_keeper;
static line_keeper *idle_lines;
static pthread_mutex_t idle_lock = PTHREAD_MUTEX_INITIALIZER;
//// curl_goes
/* Sees a request through. Gives libcurl's number for how it went, or -1 when this
   task is to stop.
   @spec OUT-008 */
static int curl_goes(void *all, void *of) {
  sigset_t before = hush_pipes();
  int why = -1, some;
  curl.join(all, of);
  while (!must_stop()) {
    curl.go(all, &some);
    __auto_type news = curl.news(all, &some);
    if (news && news->what == 1) {
      why = news->data.why;
      break;
    }
    curl.wait(all, 0, 0, how_long() < 0 ? 1000 : how_long(), 0);
  }
  unhush_pipes(before);
  return why;
}
//// curl_asks
/* The same, over a line that an earlier request left open if there is one. */
static int curl_asks(void *of) {
  pthread_mutex_lock(&idle_lock);
  line_keeper *keeper = idle_lines;
  if (keeper) idle_lines = keeper->next;
  pthread_mutex_unlock(&idle_lock);
  if (!keeper) {
    LASTS(keeper = room_for(0, 1, sizeof *keeper, 0));
    keeper->all = curl.make_all();
  }
  int why = curl_goes(keeper->all, of);
  curl.leave(keeper->all, of);
  pthread_mutex_lock(&idle_lock);
  keeper->next = idle_lines;
  idle_lines = keeper;
  pthread_mutex_unlock(&idle_lock);
  return why;
}
//// written_address
/* An address as it is sent: letters beyond ASCII become `%` and two digits. */
static char *written_address(const text *address) {
  char *made = room_for(0, 3, address->size + 1, 0), *to = made;
  for (int64_t i = 0; i < address->size; i++) to += sprintf(to, address->at[i] & 128 ? "%%%02X" : "%c", (unsigned char)address->at[i]);
  *to = 0;
  return made;
}
//// curl_headers
/* The headers of a request, or without what is meant for the first host alone. */
static void *curl_headers(T_Request request, bool body, bool strange) {
  void *list = 0;
  bool kind = false;
  T_Map_Text_Text headers = request->f2;
  for (int64_t i = 0; i < headers->used; i++) {
    if (!headers->entries[i].live) continue;
    text *name = headers->entries[i].key, *what = headers->entries[i].value;
    bool of_body = name->size == 12 && !strncasecmp(name->at, "content-type", 12);
    if (of_body ? !body : strange && !(name->size >= 6 && !strncasecmp(name->at, "accept", 6))) continue;
    kind |= of_body;
    text *line = text_put(text_add(text_say(text_add(text_room(0), name), what->size ? ": " : ";"), what), "", 1);
    list = curl.add(list, line->at);
    drop(line);
  }
  return body && !kind ? curl.add(list, "Content-Type:") : list;
}
//// ask_once
/* Sends one request to one address. Gives how it went, and where it leads on to. */
static int ask_once(T_Request request, text *address, const char *method, bool body, bool strange, asking *it, text **next) {
  void *of = it->of = curl.make();
  char *where = written_address(address);
  void *headers = curl_headers(request, body, strange);
  curl.set(of, 10002, where);
  curl.set(of, 181, 3l);
  curl.set(of, 99, 1l);
  curl.set(of, 10102, "");
  curl.set(of, 10018, "Lidra");
  curl.set(of, 20079, hear_header);
  curl.set(of, 10029, it);
  curl.set(of, 20011, hear_body);
  curl.set(of, 10001, it);
  if (body) {
    curl.set(of, 30120, (int64_t)request->f3->size);
    curl.set(of, 10015, request->f3->at);
  }
  if (!strcmp(method, "HEAD")) curl.set(of, 44, 1l);
  else curl.set(of, 10036, method);
  curl.set(of, 10023, headers);
  int why = curl_asks(of);
  long status = 0;
  char *leads = 0;
  curl.get(of, 0x200002, &status);
  curl.get(of, 0x100000 + 31, &leads);
  heard_status = why ? 0 : status;
  *next = !why && leads && (status == 301 || status == 302 || status == 303 || status == 307 || status == 308) ? text_of(leads, strlen(leads)) : 0;
  curl.end(of);
  curl.forget(headers);
  free(where);
  return why;
}
//// ask_network
/* Sends a request, and follows where it leads. Gives nothing when no answer comes.
   @spec OUT-002, OUT-003, OUT-004, OUT-005 */
static T_Answer ask_network(T_Network net, T_Request request, T_Writer into) {
  text *address = request->f0, *next = 0;
  bool body = request->f3->size, strange = false;
  heard_status = 0;
  trouble_there = false;
  if (!is_token(request->f1->at, request->f1->size)) return say_why("that is not a method"), (T_Answer)0;
  for (int64_t i = 0; i < request->f2->used; i++)
    if (request->f2->entries[i].live && !is_header(request->f2->entries[i].key, request->f2->entries[i].value)) return say_why("a header may not hold a line break"), (T_Answer)0;
  char *method = strndup(request->f1->at, request->f1->size);
  asking it = {.headers = map_empty_Text_Text(), .body = text_room(0), .into = into, .stays = net->only};
  int why = 0;
  keep(address);
  for (int turn = 0;; turn++) {
    T_Option_Text refused = network_refuses(net, address, false);
    if (refused.has) {
      drop(file_trouble);
      file_trouble = refused.value;
      heard_status = 0;
      break;
    }
    why = ask_once(request, address, method, body, strange, &it, &next);
    /* The number for a file that could not be written, which has said why. */
    if (why == 23 && file_trouble) trouble_there = true;
    else if (why > 0) curl_said(why);
    if (why || !next) break;
    if (turn == 20) {
      say_why("it leads from one address to the next without end");
      heard_status = 0;
      break;
    }
    char from[300], to[300];
    strange |= address_host(address, false, from) || address_host(next, false, to) || strcmp(from, to);
    if ((heard_status == 303 && strcmp(method, "HEAD")) || ((heard_status == 301 || heard_status == 302) && !strcmp(method, "POST"))) {
      free(method);
      method = strdup("GET");
      body = false;
    }
    drop(address);
    drop(it.body);
    address = next, next = 0, it.body = text_room(0);
  }
  drop(address);
  if (next) drop(next);
  free(method);
  if (why || file_trouble) {
    drop(it.headers);
    drop(it.body);
    if (why < 0) stop_here();
    return 0;
  }
  T_Answer made = make(sizeof *made, end_Answer);
  made->f0 = heard_status, made->f1 = it.headers, made->f2 = it.body;
  return made;
}
//// network_ask
static T_Option_Answer network_ask(T_Network net, T_Request request) {
  T_Answer made = ask_network(net, request, 0);
  return (T_Option_Answer){made, made};
}
//// network_download
static T_Option_Answer network_download(T_Network net, T_Request request, T_Writer into) {
  still_open(&into->base);
  T_Answer made = ask_network(net, request, into);
  return (T_Option_Answer){made, made};
}
//// percent_read
/* Reads `%` and two digits as the byte they stand for, unless that gives what is
   not text. */
static text *percent_read(const char *at, int64_t size, bool plus) {
  text *made = text_room(size);
  for (int64_t i = 0; i < size; i++) {
    int high = i + 2 < size && at[i] == '%' ? hex_digit(at[i + 1]) : -1, low = high >= 0 ? hex_digit(at[i + 2]) : -1;
    made->at[made->size++] = low >= 0 ? (i += 2, high * 16 + low) : plus && at[i] == '+' ? ' ' : at[i];
  }
  if (is_text(made)) return made;
  drop(made);
  return text_of(at, size);
}
//// address_parts
/* Where the path of an address starts, and where it ends. */
static void address_parts(const text *address, int64_t *from, int64_t *end) {
  const char *scheme = memmem(address->at, address->size, "://", 3);
  *from = scheme && memchr(address->at, '/', address->size) == scheme + 1 ? scheme + 3 - address->at : 0;
  while (*from < address->size && !strchr("/?#", address->at[*from])) ++*from;
  for (*end = *from; *end < address->size && address->at[*end] != '?' && address->at[*end] != '#';) ++*end;
}
//// address_path
static text *address_path(text *address) {
  int64_t from, end;
  address_parts(address, &from, &end);
  return end > from ? percent_read(address->at + from, end - from, false) : text_of("/", 1);
}
//// address_query
/* The names and values after the `?`, by turns. */
static T_List_Text address_query(text *address) {
  T_List_Text made = list_room_Text(0);
  int64_t from, at;
  address_parts(address, &from, &at);
  if (at == address->size || address->at[at] != '?') return made;
  const char *hash = memchr(address->at + at, '#', address->size - at);
  int64_t end = hash ? hash - address->at : address->size;
  while (++at < end) {
    int64_t start = at, equals = -1;
    for (; at < end && address->at[at] != '&'; at++)
      if (address->at[at] == '=' && equals < 0) equals = at;
    if (at == start) continue;
    made = list_add_Text(made, percent_read(address->at + start, (equals < 0 ? at : equals) - start, true));
    made = list_add_Text(made, equals < 0 ? text_room(0) : percent_read(address->at + equals + 1, at - equals - 1, true));
  }
  return made;
}
//// can_go
/* Waits until one of these lines can be used, or for a time on `machine_time`,
   where 0 is without end. */
static bool can_go(struct pollfd *all, int count, int64_t until) {
  for (;;) {
    int most = how_long();
    if (until) {
      int64_t left = (until - machine_time()) / 1000000 + 1;
      if (left <= 0) return false;
      if (most < 0 || left < most) most = left;
    }
    if (must_stop()) return false;
    if (poll(all, count, most) > 0) return true;
  }
}
//// wire
/* A line to another machine, plain or through libcurl, and what came on it that
   nobody has read. */
typedef struct {
  int line;
  void *of;
  int64_t at, size, until;
  pthread_mutex_t uses, sends;
  char room[16384];
} wire;
//// begin_wire
static void begin_wire(wire *it, int line, void *of) {
  it->line = line, it->of = of, it->at = it->size = it->until = 0;
  pthread_mutex_init(&it->uses, 0);
  pthread_mutex_init(&it->sends, 0);
}
//// wire_more
/* Reads what has come. Gives 0 when the line has ended, broke, or must be given up. */
static bool wire_more(wire *it) {
#ifndef __wasm__
  for (;;) {
    ssize_t size;
    if (it->of) {
      size_t many = 0;
      pthread_mutex_lock(&it->uses);
      int why = curl.receive(it->of, it->room, sizeof it->room, &many);
      pthread_mutex_unlock(&it->uses);
      size = !why ? (ssize_t)many : why == 81 ? -1 : 0;
    } else {
      size = recv(it->line, it->room, sizeof it->room, MSG_DONTWAIT);
      if (size < 0 && errno != EAGAIN && errno != EWOULDBLOCK && errno != EINTR) size = 0;
    }
    if (size >= 0) return it->at = 0, it->size = size, size;
    if (!can_go(&(struct pollfd){it->line, POLLIN}, 1, it->until)) return false;
  }
#endif
}
//// wire_take
/* Takes exactly this many bytes. */
static bool wire_take(wire *it, void *to, int64_t size) {
  while (size) {
    if (it->at == it->size && !wire_more(it)) return false;
    int64_t some = it->size - it->at < size ? it->size - it->at : size;
    memcpy(to, it->room + it->at, some);
    it->at += some, size -= some, to = (char *)to + some;
  }
  return true;
}
//// wire_send
static bool wire_send(wire *it, const char *at, int64_t size) {
#ifndef __wasm__
  while (size) {
    ssize_t some;
    if (it->of) {
      size_t many = 0;
      pthread_mutex_lock(&it->uses);
      sigset_t before = hush_pipes();
      int why = curl.send(it->of, at, size, &many);
      unhush_pipes(before);
      pthread_mutex_unlock(&it->uses);
      if (why && why != 81) return false;
      some = many;
    } else {
#ifdef MSG_NOSIGNAL
      some = send(it->line, at, size, MSG_DONTWAIT | MSG_NOSIGNAL);
#else
      some = send(it->line, at, size, MSG_DONTWAIT);
#endif
      if (some < 0 && errno != EAGAIN && errno != EWOULDBLOCK && errno != EINTR) return false;
      if (some < 0) some = 0;
    }
    at += some, size -= some;
    if (size && !some && !can_go(&(struct pollfd){it->line, POLLOUT}, 1, it->until)) return false;
  }
  return true;
#endif
}
//// wire_line
/* Reads up to the end of a line of a head, and leaves that end out. Gives 0, or the
   status that says what is wrong, or -1 when the line has ended. */
static int wire_line(wire *it, text **to, int64_t *room) {
  text *line = *to;
  line->size = 0;
  for (;;) {
    if (it->at == it->size && !wire_more(it)) return -1;
    const char *start = it->room + it->at, *end = memchr(start, '\n', it->size - it->at);
    int64_t size = end ? end - start + 1 : it->size - it->at;
    if ((*room -= size) < 0) return 431;
    *to = line = text_put(line, start, size);
    it->at += size;
    if (!end) continue;
    if (line->size < 2 || line->at[line->size - 2] != '\r') return 400;
    line->size -= 2;
    return 0;
  }
}
//// sha1
static void sha1(const unsigned char *from, size_t size, unsigned char to[20]) {
  uint32_t state[5] = {0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0};
  for (size_t at = 0; at < (size + 8) / 64 + 1; at++) {
    unsigned char part[64] = {0};
    size_t start = at * 64, left = size > start ? size - start : 0;
    memcpy(part, from + (left ? start : 0), left < 64 ? left : 64);
    if (left < 64 && size >= start) part[left] = 0x80;
    if (at == (size + 8) / 64)
      for (int i = 0; i < 8; i++) part[63 - i] = (uint64_t)size * 8 >> 8 * i;
    uint32_t word[80], a = state[0], b = state[1], c = state[2], d = state[3], e = state[4];
    for (int i = 0; i < 16; i++) word[i] = (uint32_t)part[4 * i] << 24 | part[4 * i + 1] << 16 | part[4 * i + 2] << 8 | part[4 * i + 3];
    for (int i = 16; i < 80; i++) {
      uint32_t made = word[i - 3] ^ word[i - 8] ^ word[i - 14] ^ word[i - 16];
      word[i] = made << 1 | made >> 31;
    }
    for (int i = 0; i < 80; i++) {
      uint32_t mixed = i < 20 ? ((b & c) | (~b & d)) + 0x5A827999 : i < 40 ? (b ^ c ^ d) + 0x6ED9EBA1 : i < 60 ? ((b & c) | (b & d) | (c & d)) + 0x8F1BBCDC : (b ^ c ^ d) + 0xCA62C1D6;
      uint32_t made = (a << 5 | a >> 27) + mixed + e + word[i];
      e = d, d = c, c = b << 30 | b >> 2, b = a, a = made;
    }
    state[0] += a, state[1] += b, state[2] += c, state[3] += d, state[4] += e;
  }
  for (int i = 0; i < 20; i++) to[i] = state[i / 4] >> (24 - 8 * (i % 4));
}
//// line_proof
/* What a server answers to a client's key, to show that it keeps a line open. */
static text *line_proof(const char *key, int64_t size) {
  unsigned char made[20];
  text *whole = text_say(text_of(key, size), "258EAFA5-E914-47DA-95CA-C5AB0DC85B11");
  sha1((unsigned char *)whole->at, whole->size, made);
  drop(whole);
  text *hash = text_of((char *)made, 20), *proof = bytes_to_base64(hash);
  drop(hash);
  return proof;
}
//// send_frame
/* Sends one piece of a line that stays open. A client mixes what it sends with a
   number, as the protocol wants. */
static bool send_frame(wire *it, bool client, int kind, const char *at, int64_t size) {
  text *made = text_room(size + 14);
  unsigned char head[14] = {128 | kind}, *mix;
  int many = 2;
  if (size < 126) head[1] = size;
  else if (size < 65536) head[1] = 126, head[2] = size >> 8, head[3] = size, many = 4;
  else {
    head[1] = 127, many = 10;
    for (int i = 0; i < 8; i++) head[2 + i] = (uint64_t)size >> (56 - 8 * i);
  }
  if (client) head[1] |= 128, system_random(head + many, 4), many += 4;
  made = text_put(text_put(made, (char *)head, many), at, size);
  mix = (unsigned char *)made->at + many - 4;
  for (int64_t i = 0; client && i < size; i++) made->at[many + i] ^= mix[i & 3];
  pthread_mutex_lock(&it->sends);
  bool sent = wire_send(it, made->at, made->size);
  pthread_mutex_unlock(&it->sends);
  drop(made);
  return sent;
}
//// next_frame
/* Reads the next message, and answers what the protocol asks in between. Gives 1,
   0 when the other side closes, or -1 when the line broke. */
static int next_frame(wire *it, bool client, int64_t largest, text **to) {
  text *made = text_room(0);
  bool begun = false;
  for (;;) {
    unsigned char head[2], more[8], mix[4];
    if (!wire_take(it, head, 2)) break;
    int kind = head[0] & 15, wide = (head[1] & 127) == 126 ? 2 : (head[1] & 127) == 127 ? 8 : 0;
    uint64_t size = head[1] & 127;
    if (!wire_take(it, more, wide)) break;
    if (wide) size = 0;
    for (int i = 0; i < wide; i++) size = size << 8 | more[i];
    if (head[0] & 0x70 || client == (head[1] >> 7) || size > (uint64_t)largest || (!client && !wire_take(it, mix, 4))) break;
    text *part = text_open(text_room(0), size);
    if (!wire_take(it, part->at, size)) {
      drop(part);
      break;
    }
    part->size = size;
    for (uint64_t i = 0; !client && i < size; i++) part->at[i] ^= mix[i & 3];
    if (kind >= 8) {
      bool fits = size < 126 && head[0] & 128 && (kind == 9 || kind == 10 || kind == 8);
      if (fits && kind == 9) fits = send_frame(it, client, 10, part->at, size);
      if (fits && kind == 8) send_frame(it, client, 8, part->at, size < 2 ? 0 : 2);
      drop(part);
      if (fits && kind == 8) {
        drop(made);
        return 0;
      }
      if (!fits) break;
      continue;
    }
    bool fits = kind ? kind < 3 && !begun : begun;
    if (fits && made->size + (int64_t)size <= largest) made = text_add(made, part);
    else fits = false;
    drop(part);
    if (!fits) break;
    begun = true;
    if (head[0] & 128) return *to = made, 1;
  }
  drop(made);
  return -1;
}
//// shape_of_Connection
/* A line that stays open, or the messages of a mock one. */
struct Connection { openable base; text *address; T_List_Text told; head *asked; int64_t next; void *all; wire wire; };
//// end_Connection
static void end_Connection(head *it) {
  T_Connection line = (T_Connection)it;
  drop(line->address);
  drop(line->told);
  drop(line->asked);
  free(it);
}
//// end_line
static void end_line(void *all, void *of) {
  curl.leave(all, of);
  curl.end(of);
  curl.end_all(all);
}
//// close_connection
static int close_connection(openable *what) {
  T_Connection it = (T_Connection)what;
  if (it->told) return 0;
  it->wire.until = machine_time() + 1000000000;
  send_frame(&it->wire, true, 8, "\3\350", 2);
  end_line(it->all, it->wire.of);
  return 0;
}
//// new_connection
static T_Connection new_connection(text *address, T_List_Text told, head *asked) {
  T_Connection made = make(sizeof *made, end_Connection);
  share_Text(address);
  keep(address);
  if (asked) keep(asked);
  made->address = address, made->told = told, made->asked = asked, made->next = 0;
  return made;
}
//// mock_line
static T_Connection mock_line(T_Network net, text *address, T_List_Text told) {
  share_List_Text(told);
  keep(told);
  return now_open(new_connection(address, told, net->asked), close_connection);
}
//// greet_line
/* Asks a server to keep the line open. Gives whether it will. */
static bool greet_line(wire *it, text *address) {
  char host[300], key[16];
  address_host(address, true, host);
  char *port = strrchr(host, ':');
  if (!strcmp(port, is_secure(address) ? ":443" : ":80")) *port = 0;
  char *where = written_address(address), *path = where + scheme_of(address, true);
  path += strcspn(path, "/?#");
  path[strcspn(path, "#")] = 0;
  system_random(key, sizeof key);
  text *any = text_of(key, sizeof key), *words = bytes_to_base64(any), *asks = text_say(text_say(text_room(0), "GET "), *path == '/' ? "" : "/");
  asks = text_say(text_say(text_say(text_say(asks, path), " HTTP/1.1\r\nHost: "), host), "\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Version: 13\r\nUser-Agent: Lidra\r\nSec-WebSocket-Key: ");
  asks = text_say(text_add(asks, words), "\r\n\r\n");
  text *proof = line_proof(words->at, words->size), *line = text_room(0);
  int64_t room = 65536;
  bool proved = false, well = wire_send(it, asks->at, asks->size) && !wire_line(it, &line, &room) && line->size >= 12 && !memcmp(line->at, "HTTP/1.1 ", 9);
  if (well) heard_status = atoi((char[]){line->at[9], line->at[10], line->at[11], 0});
  if (!well && !must_stop()) say_why("the line broke");
  while (well && !wire_line(it, &line, &room) && line->size) {
    if (line->size < 21 || strncasecmp(line->at, "sec-websocket-accept:", 21)) continue;
    int64_t from = 21, end = line->size;
    while (from < end && line->at[from] == ' ') from++;
    while (from < end && line->at[end - 1] == ' ') end--;
    proved = end - from == proof->size && !memcmp(line->at + from, proof->at, proof->size);
  }
  if (well && heard_status == 101) heard_status = 0;
  else if (well) proved = false;
  if (well && !proved) say_why("it does not keep a line open");
  drop(any);
  drop(words);
  drop(asks);
  drop(proof);
  drop(line);
  free(where);
  return proved;
}
//// network_connect
/* @spec OUT-006 */
static T_Option_Connection network_connect(T_Network net, text *address) {
  heard_status = 0;
  bool secure = is_secure(address);
  text *plain = text_put(text_say(text_room(0), secure ? "https" : "http"), address->at + (secure ? 3 : 2), address->size - (secure ? 3 : 2));
  char *where = written_address(plain);
  void *of = curl.make(), *all = curl.make_all();
  drop(plain);
  curl.set(of, 10002, where);
  curl.set(of, 181, 3l);
  curl.set(of, 99, 1l);
  curl.set(of, 84, 2l);
  curl.set(of, 61, 1l);
  curl.set(of, 141, 1l);
  int why = curl_goes(all, of);
  free(where);
  if (why) {
    end_line(all, of);
    if (why < 0) stop_here();
    curl_said(why);
    return (T_Option_Connection){0};
  }
  int line = -1;
  curl.get(of, 0x500000 + 44, &line);
  T_Connection made = new_connection(address, 0, 0);
  begin_wire(&made->wire, line, of);
  made->all = all;
  if (greet_line(&made->wire, address)) return (T_Option_Connection){true, now_open(made, close_connection)};
  end_line(all, of);
  drop(made);
  if (must_stop()) stop_here();
  return (T_Option_Connection){0};
}
//// connection_address
static text *connection_address(T_Connection line) {
  keep(line->address);
  return line->address;
}
//// mock_send
/* Notes what is sent to a mock line. */
static void mock_send(T_Connection line, text *what) {
  if (!line->asked) return;
  T_Request made = make(sizeof *made, end_Request);
  share_Text(what);
  keep(what);
  keep(line->address);
  made->f0 = line->address, made->f1 = text_of("SEND", 4), made->f2 = map_empty_Text_Text(), made->f3 = what;
  share_Request(made);
  HOLD;
  asked_row *row = (asked_row *)line->asked;
  row->list = list_add_Request(row->list, made);
  LET_GO;
}
//// connection_send
static bool connection_send(T_Connection line, text *what) {
  still_open(&line->base);
  if (line->told) return mock_send(line, what), true;
  heard_status = 0;
  if (send_frame(&line->wire, true, 1, what->at, what->size)) return true;
  if (must_stop()) stop_here();
  say_why("the line broke");
  return false;
}
//// shape_of_Messages
struct Messages { head head; T_Connection from; };
//// end_Messages
static void end_Messages(head *it) {
  drop(((T_Messages)it)->from);
  free(it);
}
//// connection_messages
static T_Messages connection_messages(T_Connection from) {
  still_open(&from->base);
  T_Messages made = make(sizeof *made, end_Messages);
  made->from = from;
  return made;
}
//// messages_from
static T_Connection messages_from(T_Messages it) {
  keep(it->from);
  return it->from;
}
//// mock_message
static T_Option_Text mock_message(T_Connection from) {
  if (from->next == from->told->count) return (T_Option_Text){0};
  text *one = from->told->items[from->next++];
  keep(one);
  return (T_Option_Text){true, one};
}
//// message_next
static T_Option_Text message_next(T_Messages it) {
  T_Connection from = it->from;
  still_open(&from->base);
  if (from->told) return mock_message(from);
  heard_status = 0;
  text *made = 0;
  int how = next_frame(&from->wire, true, 1 << 30, &made);
  if (how < 0 && must_stop()) stop_here();
  if (how < 0) say_why("the line broke");
  if (made && !is_text(made)) say_why("what it sent is not UTF-8 text");
  return (T_Option_Text){made, made};
}
