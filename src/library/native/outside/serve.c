//// visitor
/* A line from someone who asks. */
typedef struct visitor { openable base; struct visitor *next; wire wire; } visitor;
//// end_visitor
static void end_visitor(head *it) { free(it); }
//// close_visitor
/* Closes a line once the other side has read the last answer. */
static int close_visitor(openable *what) {
#ifndef __wasm__
  wire *it = &((visitor *)what)->wire;
  struct pollfd one = {it->line, POLLIN};
  shutdown(it->line, SHUT_WR);
  for (int turn = 0; turn < 64 && poll(&one, 1, 200) > 0 && recv(it->line, it->room, sizeof it->room, MSG_DONTWAIT) > 0;) turn++;
  close(it->line);
  return 0;
#endif
}
//// door
/* Where a server waits for those who ask. One task at a time watches the lines on
   which nothing is asked now, and hands its place to the next when one speaks. */
typedef struct { openable base; int listens, bell[2]; bool watched; visitor *quiet, *back; int64_t largest; } door;
//// end_door
static void end_door(head *it) { free(it); }
//// close_door
static int close_door(openable *what) {
  door *it = (door *)what;
  close(it->listens);
  close(it->bell[0]);
  close(it->bell[1]);
  for (int i = 0; i < 2; i++)
    for (visitor *one = i ? it->quiet : it->back, *next; one; one = next) next = one->next, close(one->wire.line), drop(one);
  return 0;
}
//// leave_door
/* Lets another task watch the door. */
static void leave_door(door *it) {
  pthread_mutex_lock(&turns);
  it->watched = false;
  looked_for = it;
  task *next = find_task(ROOT, waits_on_it);
  if (next) wake_task(next);
  pthread_mutex_unlock(&turns);
}
//// next_visitor
/* Waits until someone asks something. */
static visitor *next_visitor(door *it, const site *at) {
#ifndef __wasm__
  pthread_mutex_lock(&turns);
  while (it->watched) wait_on(it, at);
  it->watched = true;
  pthread_mutex_unlock(&turns);
  visitor *found = 0;
  while (!found && !must_stop()) {
    pthread_mutex_lock(&turns);
    for (visitor *one; (one = it->back); one->next = it->quiet, it->quiet = one) it->back = one->next;
    pthread_mutex_unlock(&turns);
    int count = 2;
    for (visitor *one = it->quiet; one; one = one->next) count++;
    struct pollfd *all = room_for(0, sizeof *all, count, 0);
    all[0] = (struct pollfd){it->listens, POLLIN}, all[1] = (struct pollfd){it->bell[0], POLLIN};
    count = 2;
    for (visitor *one = it->quiet; one; one = one->next) all[count++] = (struct pollfd){one->wire.line, POLLIN};
    poll(all, count, how_long() < 0 ? 1000 : how_long());
    if (all[1].revents) {
      char rung[64];
      if (read(it->bell[0], rung, sizeof rung)) {}
    }
    int64_t now = machine_time();
    int i = 2;
    for (visitor **from = &it->quiet, *one; (one = *from); i++) {
      bool late = !all[i].revents && (one->wire.until < now || count > 1000);
      if (!late && (found || !all[i].revents)) {
        from = &one->next;
        continue;
      }
      *from = one->next;
      if (!late) found = one;
      else close(one->wire.line), drop(one);
    }
    if (!found && all[0].revents) {
      int line = accept(it->listens, 0, 0), yes = 1;
      if (line >= 0) {
        fcntl(line, F_SETFD, FD_CLOEXEC);
        setsockopt(line, IPPROTO_TCP, TCP_NODELAY, &yes, sizeof yes);
#ifdef SO_NOSIGPIPE
        setsockopt(line, SOL_SOCKET, SO_NOSIGPIPE, &yes, sizeof yes);
#endif
        found = make(sizeof *found, end_visitor);
        begin_wire(&found->wire, line, 0);
      } else if (errno == EMFILE || errno == ENFILE) poll(0, 0, 20);
    }
    free(all);
  }
  leave_door(it);
  if (!found) stop_here();
  /* What this task has open is closed if it is stopped. */
  found->base.close = close_visitor, found->base.closed = false, found->base.below = opened;
  opened = &found->base;
  return found;
#endif
}
//// chunk_size
/* The size at the start of a piece of a body, or -1. */
static int64_t chunk_size(const text *line) {
  int64_t size = 0, i = 0;
  for (; i < line->size && hex_digit(line->at[i]) >= 0; i++)
    if (i == 15) return -1;
    else size = size * 16 + hex_digit(line->at[i]);
  return i && (i == line->size || line->at[i] == ';' || line->at[i] == ' ') ? size : -1;
}
//// read_body
/* Gives 0, or the status that says what is wrong, or -1 when the line has ended. */
static int read_body(wire *it, T_Map_Text_Text headers, int64_t largest, text **body) {
  text *names[3] = {text_say(text_room(0), "content-length"), text_say(text_room(0), "transfer-encoding"), text_say(text_room(0), "expect")};
  T_Option_Text all[3];
  for (int i = 0; i < 3; i++) all[i] = map_get_Text_Text(headers, names[i]), drop(names[i]);
  int64_t size = 0, room = 65536;
  int wrong = 0;
  bool parts = all[1].has;
  if (parts && (all[0].has || all[1].value->size != 7 || strncasecmp(all[1].value->at, "chunked", 7))) wrong = 400;
  if (all[0].has) {
    text *digits = all[0].value;
    if (!digits->size || digits->size > 18) wrong = 400;
    for (int64_t i = 0; !wrong && i < digits->size; i++) size = size * 10 + digits->at[i] - '0', wrong = digits->at[i] < '0' || digits->at[i] > '9' ? 400 : 0;
    if (!wrong && size > largest) wrong = 413;
  }
  if (!wrong && all[2].has && (size || parts) && !wire_send(it, "HTTP/1.1 100 Continue\r\n\r\n", 25)) wrong = -1;
  for (int i = 0; i < 3; i++)
    if (all[i].has) drop(all[i].value);
  text *line = text_room(0);
  while (!wrong && (parts || size)) {
    if (parts) {
      if ((wrong = wire_line(it, &line, &room))) break;
      size = chunk_size(line);
      if (size < 0) wrong = 400;
      else if (size > largest - (*body)->size) wrong = 413;
    }
    if (wrong || !size) break;
    *body = text_open(*body, size);
    if (!wire_take(it, (*body)->at + (*body)->size, size)) wrong = -1;
    (*body)->size += size, size = 0;
    if (parts && !wrong) wrong = wire_line(it, &line, &room), wrong = !wrong && line->size ? 400 : wrong;
  }
  /* What follows the last piece is of no use here. */
  while (!wrong && parts && !(wrong = wire_line(it, &line, &room)) && line->size) {}
  drop(line);
  return wrong;
}
//// read_request
/* Reads what someone asks. Gives 0, or the status that says what is wrong, or -1
   when the line has ended.
   @spec OUT-010, OUT-011 */
static int read_request(wire *it, int64_t largest, T_Request *to, bool *stays) {
  text *line = text_room(256), *target = 0, *method = 0, *body = text_room(0);
  T_Map_Text_Text headers = map_empty_Text_Text();
  int64_t room = 65536;
  int wrong = wire_line(it, &line, &room), hosts = 0, sizes = 0;
  while (!wrong && !line->size && room > 65000) wrong = wire_line(it, &line, &room);
  if (!wrong) {
    const char *first = memchr(line->at, ' ', line->size), *last = memrchr(line->at, ' ', line->size), *end = line->at + line->size;
    bool fits = first && last > first + 1 && !memchr(first + 1, ' ', last - first - 1) && is_token(line->at, first - line->at) && end - last == 9 && !memcmp(last, " HTTP/1.", 8) && (last[8] == '0' || last[8] == '1');
    for (int64_t i = 0; i < line->size; i++) fits = fits && (unsigned char)line->at[i] >= ' ' && line->at[i] != 127;
    fits = fits && (first[1] == '/' || (last == first + 2 && first[1] == '*') || !strncasecmp(first + 1, "http", 4)) && is_text(line);
    if (fits) method = text_of(line->at, first - line->at), target = text_of(first + 1, last - first - 1), *stays = last[8] == '1';
    else wrong = 400;
  }
  bool old = !wrong && !*stays;
  while (!wrong && !(wrong = wire_line(it, &line, &room)) && line->size) {
    const char *colon = memchr(line->at, ':', line->size);
    if (!colon || !is_token(line->at, colon - line->at)) wrong = 400;
    for (int64_t i = 0; !wrong && i < line->size; i++)
      if (((unsigned char)line->at[i] < ' ' && line->at[i] != '\t') || line->at[i] == 127) wrong = 400;
    if (wrong) break;
    int64_t size = colon - line->at, many = line->size - size - 1;
    if (size == 4 && !strncasecmp(line->at, "host", 4) && hosts++) wrong = 400;
    if (size == 14 && !strncasecmp(line->at, "content-length", 14) && sizes++) wrong = 400;
    if (size == 10 && !strncasecmp(line->at, "connection", 10)) {
      if (memmem(colon, many + 1, "close", 5) || memmem(colon, many + 1, "Close", 5)) *stays = false;
    }
    headers = add_header(headers, line->at, size, colon + 1, many);
  }
  if (!wrong && !hosts && !old) wrong = 400;
  if (!wrong) wrong = read_body(it, headers, largest, &body);
  drop(line);
  if (wrong) {
    if (method) drop(method), drop(target);
    drop(headers);
    drop(body);
    return wrong;
  }
  text *address = target;
  if (target->at[0] == '/' || target->at[0] == '*') {
    text *name = text_say(text_room(0), "host");
    T_Option_Text host = map_get_Text_Text(headers, name);
    address = text_say(text_room(0), "http://");
    if (host.has) address = text_add(address, host.value), drop(host.value);
    if (target->at[0] == '*') address = text_say(address, "/");
    address = text_add(address, target);
    drop(target);
    drop(name);
  }
  T_Request made = *to = make(sizeof *made, end_Request);
  made->f0 = address, made->f1 = method, made->f2 = headers, made->f3 = body;
  return 0;
}
//// send_answer
/* Sends an answer, or only its head. */
static bool send_answer(wire *it, int64_t status, T_Map_Text_Text headers, const text *body, bool head, bool stays) {
  char line[256], day[64];
  time_t now = time(0);
  struct tm parts;
  gmtime_r(&now, &parts);
  strftime(day, sizeof day, "%a, %d %b %Y %H:%M:%S GMT", &parts);
  bool fits = status >= 200 && status < 600;
  for (int64_t i = 0; headers && fits && i < headers->used; i++) fits = !headers->entries[i].live || is_header(headers->entries[i].key, headers->entries[i].value);
  /* What cannot be sent as it is must not become another answer. */
  if (!fits) status = 500, headers = 0;
  int64_t size = fits && body ? body->size : 0;
  snprintf(line, sizeof line, "HTTP/1.1 %d %s\r\nDate: %s\r\n%s", (int)status, status_words(status), day, stays ? "" : "Connection: close\r\n");
  text *made = text_say(text_room(size + 512), line);
  for (int64_t i = 0; headers && i < headers->used; i++) {
    if (!headers->entries[i].live) continue;
    text *name = headers->entries[i].key;
    static const char *own[] = {"content-length", "transfer-encoding", "connection", "date"};
    bool ours = false;
    for (int j = 0; j < 4; j++) ours |= name->size == (int64_t)strlen(own[j]) && !strncasecmp(name->at, own[j], name->size);
    if (!ours) made = text_say(text_add(text_say(text_add(made, name), ": "), headers->entries[i].value), "\r\n");
  }
  if (status != 204 && status != 304) {
    snprintf(line, sizeof line, "Content-Length: %lld\r\n", (long long)size);
    made = text_say(made, line);
  } else size = 0;
  made = text_say(made, "\r\n");
  if (size && !head) made = text_put(made, body->at, size);
  bool sent = wire_send(it, made->at, made->size);
  drop(made);
  return sent;
}
//// serve_one
/* Answers one request after another, each on whichever line it comes. */
static void serve_one(block *work, int64_t at) {
  door *from = work->from;
  for (;;) {
    visitor *one = next_visitor(from, work->made);
    bool stays = true;
    do {
      T_Request asked = 0;
      one->wire.until = machine_time() + 30000000000;
      int wrong = read_request(&one->wire, from->largest, &asked, &stays);
      if (wrong) {
        if (wrong > 0) send_answer(&one->wire, wrong, 0, 0, false, false);
        stays = false;
        break;
      }
      bool head = asked->f1->size == 4 && !memcmp(asked->f1->at, "HEAD", 4);
      T_Answer answer = ((T_Answer (*)(closure *, T_Request))work->how->code)(work->how, asked);
      one->wire.until = machine_time() + 30000000000;
      stays = send_answer(&one->wire, answer->f0, answer->f1, answer->f2, head, stays) && stays;
      drop(answer);
    } while (stays && one->wire.at < one->wire.size);
    opened = one->base.below;
    if (must_stop() || !stays) {
      close_visitor(&one->base);
      drop(one);
      STOPS;
      continue;
    }
    one->wire.until = machine_time() + 60000000000;
    pthread_mutex_lock(&turns);
    one->next = from->back, from->back = one;
    pthread_mutex_unlock(&turns);
    if (write(from->bell[1], "", 1)) {}
  }
}
//// open_door
/* Listens on a port. Gives 0 and says why if it cannot. */
static door *open_door(int64_t port, bool everyone) {
#ifndef __wasm__
  if (port < 0 || port > 65535) return say_why("a port is a number from 1 to 65535"), (door *)0;
  struct sockaddr_in where = {.sin_family = AF_INET, .sin_port = htons(port), .sin_addr.s_addr = htonl(everyone ? INADDR_ANY : INADDR_LOOPBACK)};
  int bell[2], yes = 1, line = socket(AF_INET, SOCK_STREAM, 0);
  if (line < 0) return say_trouble(errno), (door *)0;
  fcntl(line, F_SETFD, FD_CLOEXEC);
  setsockopt(line, SOL_SOCKET, SO_REUSEADDR, &yes, sizeof yes);
  if (bind(line, (struct sockaddr *)&where, sizeof where) || listen(line, 512) || !new_bell(bell)) {
    if (errno == EADDRINUSE) say_why("another program listens there");
    else say_trouble(errno);
    close(line);
    return 0;
  }
  fcntl(line, F_SETFL, O_NONBLOCK);
  fcntl(bell[0], F_SETFL, O_NONBLOCK);
  fcntl(bell[1], F_SETFL, O_NONBLOCK);
  door *made = make(sizeof *made, end_door);
  made->listens = line, made->bell[0] = bell[0], made->bell[1] = bell[1], made->watched = false, made->quiet = made->back = 0, made->largest = 0;
  return now_open(made, close_door);
#endif
}
//// network_serve
/* @spec OUT-010, OUT-012 */
static bool network_serve(T_Network net, int64_t port, closure *answer, bool everyone, int64_t largest, int64_t at_once, const site *at) {
  heard_status = 0;
  if (net->only) {
    drop(file_trouble);
    file_trouble = says_only(net);
    return false;
  }
  if (net->mocked && net->live) serve_test(net, answer, at);
  if (net->mocked) return say_why("a mock Network serves nobody"), false;
  door *made = port ? open_door(port, everyone) : (say_why("a port is a number from 1 to 65535"), (door *)0);
  if (!made) return false;
  made->largest = largest;
  at_once = how_many(INT64_MAX, at_once, at);
  block it = {.count = at_once, .all = at_once, .work = serve_one, .from = made, .how = answer, .made = (void *)at};
  share_Function(answer);
  /* The list of what is open has it now. */
  drop(made);
  run_block(&it, 0, 0);
  close_now(made);
  return true;
}
