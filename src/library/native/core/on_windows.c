//// new_pipe
static bool new_pipe(int ends[2]) { return pipe_of(ends, true, false); }
//// new_pipe_out
static bool new_pipe_out(int ends[2]) { return pipe_of(ends, false, true); }
//// new_bell
static bool new_bell(int ends[2]) { return bell_of(ends); }
//// new_way
static bool new_way(int ends[2]) { return pipe_of(ends, true, true); }
//// cc_move
/* Here a move goes on by itself, and is given up only before the helper is ended. */
static int cc_move(int way, char *at, int64_t size, bool out, bool patient) {
  static _Thread_local HANDLE ends;
  if (!ends) ends = CreateEventW(0, true, false, 0);
  while (size) {
    OVERLAPPED turn = {.hEvent = ends};
    DWORD some = size > 1 << 30 ? 1 << 30 : (DWORD)size, moved = 0;
    bool well = out ? WriteFile(handle_of(way), at, some, 0, &turn) : ReadFile(handle_of(way), at, some, 0, &turn), stops = false;
    if (!well && GetLastError() != ERROR_IO_PENDING) return 0;
    while (!stops && WaitForSingleObject(ends, patient ? INFINITE : (DWORD)how_long()) == WAIT_TIMEOUT)
      if (must_stop()) stops = true, CancelIoEx(handle_of(way), &turn);
    well = GetOverlappedResult(handle_of(way), &turn, &moved, true);
    if (stops) return -1;
    if (!well || !moved) return 0;
    at += moved, size -= moved;
  }
  return 1;
}
//// curl
/* No plain line goes through libcurl here. */
static struct { int (*send)(void *, const void *, size_t, size_t *), (*receive)(void *, void *, size_t, size_t *); } curl;
//// win_http
/* On Windows these take the place of what speaks to libcurl. The system's own library
   does the secure part, and its updates fix it. It tells how a request goes on in a
   thread of its own.
   @spec SYS-011 */
#include <winhttp.h>
typedef struct {
  HINTERNET line, request;
  /* What came of the last step, and of the last thing sent on a line that stays open. */
  HANDLE heard, sent, closed;
  DWORD size, why, kind, failed_to_send;
} win_http;
/* Every line that this program uses is opened through this, which keeps those that nobody
   uses for the next request. */
static HINTERNET win_lines;
//// win_hears
static void CALLBACK win_hears(HINTERNET of, DWORD_PTR given, DWORD what, void *more, DWORD size) {
  win_http *it = (win_http *)given;
  if (!it) return;
  WINHTTP_ASYNC_RESULT *result = more;
  switch (what) {
  case WINHTTP_CALLBACK_STATUS_SENDREQUEST_COMPLETE:
  case WINHTTP_CALLBACK_STATUS_HEADERS_AVAILABLE: SetEvent(it->heard); return;
  case WINHTTP_CALLBACK_STATUS_READ_COMPLETE:
    if (it->kind == ~0u) it->size = size;
    else it->size = ((WINHTTP_WEB_SOCKET_STATUS *)more)->dwBytesTransferred, it->kind = ((WINHTTP_WEB_SOCKET_STATUS *)more)->eBufferType;
    SetEvent(it->heard);
    return;
  case WINHTTP_CALLBACK_STATUS_WRITE_COMPLETE:
  case WINHTTP_CALLBACK_STATUS_CLOSE_COMPLETE: SetEvent(it->sent); return;
  case WINHTTP_CALLBACK_STATUS_REQUEST_ERROR:
    if (it->kind != ~0u && ((WINHTTP_WEB_SOCKET_ASYNC_RESULT *)more)->Operation != WINHTTP_WEB_SOCKET_RECEIVE_OPERATION) it->failed_to_send = result->dwError, SetEvent(it->sent);
    else it->why = result->dwError, SetEvent(it->heard);
    return;
  case WINHTTP_CALLBACK_STATUS_HANDLE_CLOSING: SetEvent(it->closed); return;
  }
}
//// need_network
static void need_network(void) {
  win_lines = WinHttpOpen(L"Lidra", WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, 0, 0, WINHTTP_FLAG_ASYNC);
  if (!win_lines) {
    fprintf(stderr, "This program reaches the network through Windows, which refused it: error %lu.\n", GetLastError());
    exit(1);
  }
  /* An answer may take any time, as it may on every system. */
  WinHttpSetTimeouts(win_lines, 0, 60000, 0, 0);
  DWORD secure = WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2 | WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_3, newer = WINHTTP_PROTOCOL_FLAG_HTTP2, packed = WINHTTP_DECOMPRESSION_FLAG_ALL, many = 1000;
  if (!WinHttpSetOption(win_lines, WINHTTP_OPTION_SECURE_PROTOCOLS, &secure, sizeof secure)) secure = WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2, WinHttpSetOption(win_lines, WINHTTP_OPTION_SECURE_PROTOCOLS, &secure, sizeof secure);
  WinHttpSetOption(win_lines, WINHTTP_OPTION_ENABLE_HTTP_PROTOCOL, &newer, sizeof newer);
  WinHttpSetOption(win_lines, WINHTTP_OPTION_DECOMPRESSION, &packed, sizeof packed);
  WinHttpSetOption(win_lines, WINHTTP_OPTION_MAX_CONNS_PER_SERVER, &many, sizeof many);
  WinHttpSetStatusCallback(win_lines, win_hears, WINHTTP_CALLBACK_FLAG_ALL_COMPLETIONS | WINHTTP_CALLBACK_FLAG_HANDLES, 0);
}
//// win_why
/* The number that libcurl has for what went wrong, so that every system says the same. */
static int win_why(DWORD why) {
  switch (why) {
  case ERROR_WINHTTP_NAME_NOT_RESOLVED: return 6;
  case ERROR_WINHTTP_CANNOT_CONNECT: case ERROR_WINHTTP_TIMEOUT: return 7;
  case ERROR_WINHTTP_SECURE_CHANNEL_ERROR: return 35;
  case ERROR_WINHTTP_SECURE_FAILURE: case ERROR_WINHTTP_SECURE_INVALID_CA: case ERROR_WINHTTP_SECURE_CERT_DATE_INVALID: case ERROR_WINHTTP_SECURE_CERT_CN_INVALID: return 60;
  case ERROR_WINHTTP_CONNECTION_ERROR: case ERROR_WINHTTP_INVALID_SERVER_RESPONSE: return 52;
  }
  return 1000000 + (int)why;
}
//// curl_said
/* Says why there is no answer. */
static void curl_said(int why) {
  switch (why) {
  case 6: say_why("no machine has that name"); return;
  case 7: say_why("nothing answers there"); return;
  case 18: say_why("the line broke before the answer was whole"); return;
  case 35: say_why("no secure line could be made"); return;
  case 52: say_why("it closed the line without an answer"); return;
  case 56: say_why("the line broke"); return;
  case 60: say_why("its certificate is not one that this system trusts"); return;
  }
  char words[64];
  snprintf(words, sizeof words, "Windows gives error %d", why % 1000000);
  say_why(words);
}
//// win_waits
/* Waits for what was asked, until a time on `machine_time` where 0 is without end. Gives 0, or what went wrong, or -1 when this task is to stop. */
static int win_waits(HANDLE for_it, const DWORD *why, int64_t until) {
  for (;;) {
    int most = how_long();
    if (until) {
      int64_t left = (until - machine_time()) / 1000000 + 1;
      if (left <= 0) return 7;
      if (most < 0 || left < most) most = left;
    }
    if (must_stop()) return -1;
    if (WaitForSingleObject(for_it, most < 0 ? INFINITE : most) == WAIT_OBJECT_0) return *why ? win_why(*why) : 0;
  }
}
//// win_ends
/* Gives a request up, and waits until the system has let go of it. */
static void win_ends(win_http *it) {
  if (it->request) {
    ResetEvent(it->closed);
    WinHttpCloseHandle(it->request);
    WaitForSingleObject(it->closed, INFINITE);
  }
  if (it->line) WinHttpCloseHandle(it->line);
  CloseHandle(it->heard), CloseHandle(it->sent), CloseHandle(it->closed);
  free(it);
}
//// win_begins
/* Makes a request for an address. Gives 0 if the system refuses it. */
static win_http *win_begins(text *address, const char *method) {
  win_http *it = room_for(0, 1, sizeof *it, 0);
  *it = (win_http){.heard = CreateEventW(0, false, false, 0), .sent = CreateEventW(0, false, false, 0), .closed = CreateEventW(0, true, false, 0), .kind = ~0u};
  bool line = (address->at[0] | 32) == 'w', secure = is_secure(address);
  char host[300], *where = written_address(address), *path = where + scheme_of(address, line);
  address_host(address, line, host);
  char *port = strrchr(host, ':');
  *port = 0;
  path += strcspn(path, "/?#");
  path[strcspn(path, "#")] = 0;
  text *whole = text_put(text_say(text_say(text_room(0), *path == '/' ? "" : "/"), path), "", 1);
  /* The system has its own way to write a machine's number. */
  size_t size = strlen(host);
  if (host[0] == '[' && size > 2) memmove(host, host + 1, size), host[size - 2] = 0;
  wchar_t *wide_host = to_wide(host), *wide_path = to_wide(whole->at), *wide_method = to_wide(method);
  it->line = WinHttpConnect(win_lines, wide_host, atoi(port + 1), 0);
  if (it->line) it->request = WinHttpOpenRequest(it->line, wide_method, wide_path, 0, WINHTTP_NO_REFERER, WINHTTP_DEFAULT_ACCEPT_TYPES, WINHTTP_FLAG_ESCAPE_DISABLE | WINHTTP_FLAG_ESCAPE_DISABLE_QUERY | (secure ? WINHTTP_FLAG_SECURE : 0));
  it->why = GetLastError();
  free(wide_host), free(wide_path), free(wide_method), free(where);
  drop(whole);
  if (!it->request) return it;
  it->why = 0;
  DWORD_PTR own = (DWORD_PTR)it;
  DWORD off = WINHTTP_DISABLE_REDIRECTS | WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_AUTHENTICATION;
  WinHttpSetOption(it->request, WINHTTP_OPTION_CONTEXT_VALUE, &own, sizeof own);
  WinHttpSetOption(it->request, WINHTTP_OPTION_DISABLE_FEATURE, &off, sizeof off);
  return it;
}
//// win_goes
/* Sends a request, and waits for the head of its answer. Gives as `win_waits` does. */
static int win_goes(win_http *it, const text *body, int64_t *status) {
  if (!it->request) return win_why(it->why);
  DWORD size = body ? body->size : 0;
  if (!WinHttpSendRequest(it->request, WINHTTP_NO_ADDITIONAL_HEADERS, 0, size ? (void *)body->at : WINHTTP_NO_REQUEST_DATA, size, size, (DWORD_PTR)it)) return win_why(GetLastError());
  int why = win_waits(it->heard, &it->why, 0);
  if (why) return why;
  if (!WinHttpReceiveResponse(it->request, 0)) return win_why(GetLastError());
  if ((why = win_waits(it->heard, &it->why, 0))) return why;
  DWORD number = 0, room = sizeof number;
  WinHttpQueryHeaders(it->request, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_HEADER_NAME_BY_INDEX, &number, &room, WINHTTP_NO_HEADER_INDEX);
  *status = number;
  return 0;
}
//// win_headers
/* Reads the head of an answer. */
static T_Map_Text_Text win_headers(win_http *it) {
  T_Map_Text_Text made = map_empty_Text_Text();
  DWORD size = 0;
  WinHttpQueryHeaders(it->request, WINHTTP_QUERY_RAW_HEADERS_CRLF, WINHTTP_HEADER_NAME_BY_INDEX, 0, &size, WINHTTP_NO_HEADER_INDEX);
  wchar_t *wide = room_for(0, 1, size + sizeof(wchar_t), 0);
  if (!WinHttpQueryHeaders(it->request, WINHTTP_QUERY_RAW_HEADERS_CRLF, WINHTTP_HEADER_NAME_BY_INDEX, wide, &size, WINHTTP_NO_HEADER_INDEX)) return free(wide), made;
  wide[size / sizeof(wchar_t)] = 0;
  char *all = from_wide(wide), *line = strstr(all, "\r\n");
  free(wide);
  for (char *end; line && *(line += 2) && (end = strstr(line, "\r\n")); line = end) {
    char *colon = memchr(line, ':', end - line);
    if (colon && colon != line) made = add_header(made, line, colon - line, colon + 1, end - colon - 1);
  }
  free(all);
  return made;
}
//// win_leads
/* The whole address that an answer leads on to, which may be written from where it came. */
static text *win_leads(const text *from, text *to) {
  if (scheme_of(to, false) || memmem(to->at, to->size, "://", 3)) return to;
  int64_t start = scheme_of(from, false), top = start, end;
  while (top < from->size && !strchr("/?#", from->at[top])) top++;
  for (end = top; end < from->size && !strchr("?#", from->at[end]);) end++;
  if (to->size > 1 && to->at[0] == '/' && to->at[1] == '/') end = start - 2;
  else if (to->size && to->at[0] == '/') end = top;
  else if (to->size && to->at[0] != '?' && to->at[0] != '#')
    while (end > top && from->at[end - 1] != '/') end--;
  text *made = text_of(from->at, end);
  if (end == top && end > start && to->size && to->at[0] != '/') made = text_say(made, "/");
  made = text_add(made, to);
  drop(to);
  return made;
}
//// win_adds
/* Adds a header to a request. */
static void win_adds(win_http *it, const char *name, int64_t size, const char *what, int64_t many) {
  text *line = text_put(text_put(text_say(text_of(name, size), ": "), what, many), "", 1);
  wchar_t *wide = to_wide(line->at);
  WinHttpAddRequestHeaders(it->request, wide, -1, many ? WINHTTP_ADDREQ_FLAG_ADD | WINHTTP_ADDREQ_FLAG_REPLACE : WINHTTP_ADDREQ_FLAG_ADD);
  free(wide);
  drop(line);
}
//// ask_once
/* Sends one request to one address. Gives how it went, and where it leads on to. */
static int ask_once(T_Request request, text *address, const char *method, bool body, bool strange, asking *to, text **next) {
  *next = 0;
  heard_status = 0;
  if (request->f3->size > 0x7fffffff) return 1000000 + ERROR_INVALID_PARAMETER;
  win_http *it = win_begins(address, method);
  T_Map_Text_Text headers = request->f2;
  bool accepts = false;
  for (int64_t i = 0; it->request && i < headers->used; i++) {
    if (!headers->entries[i].live) continue;
    text *name = headers->entries[i].key, *what = headers->entries[i].value;
    bool of_body = name->size == 12 && !strncasecmp(name->at, "content-type", 12);
    if (of_body ? !body : strange && !(name->size >= 6 && !strncasecmp(name->at, "accept", 6))) continue;
    accepts |= name->size == 6 && !strncasecmp(name->at, "accept", 6);
    win_adds(it, name->at, name->size, what->at, what->size);
  }
  if (it->request && !accepts) win_adds(it, "Accept", 6, "*/*", 3);
  int64_t status = 0;
  int why = win_goes(it, body ? request->f3 : 0, &status);
  if (!why) {
    drop(to->headers);
    to->headers = win_headers(it);
  }
  char *part = room_for(0, 1, 65536, 0);
  bool wanted = status >= 200 && status < 300;
  while (!why) {
    it->size = 0;
    if (!WinHttpReadData(it->request, part, 65536, 0)) why = win_why(GetLastError());
    else why = win_waits(it->heard, &it->why, 0);
    /* The line had an answer on it, which has now broken off. */
    if (why > 0) why = 18;
    if (why || !it->size) break;
    if (!to->into) to->body = text_put(to->body, part, it->size);
    else if (wanted && !writer_put(to->into, part, it->size)) why = 23;
  }
  /* The room is the system's until the request has ended. */
  win_ends(it);
  free(part);
  heard_status = why ? 0 : status;
  if (why || !(status == 301 || status == 302 || status == 303 || status == 307 || status == 308)) return why;
  text *name = text_say(text_room(0), "location");
  T_Option_Text leads = map_get_Text_Text(to->headers, name);
  drop(name);
  if (leads.has && leads.value->size) *next = win_leads(address, text_of(leads.value->at, leads.value->size));
  if (leads.has) drop(leads.value);
  return 0;
}
//// close_connection
static int close_connection(openable *what) {
  T_Connection line = (T_Connection)what;
  if (line->told) return 0;
  win_http *it = line->all;
  int64_t until = machine_time() + 1000000000;
  pthread_mutex_lock(&line->wire.sends);
  it->failed_to_send = 0;
  if (!WinHttpWebSocketShutdown(it->request, 1000, 0, 0)) win_waits(it->sent, &it->failed_to_send, until);
  pthread_mutex_unlock(&line->wire.sends);
  win_ends(it);
  return 0;
}
//// network_connect
/* @spec OUT-006 */
static T_Option_Connection network_connect(T_Network net, text *address) {
  heard_status = 0;
  win_http *it = win_begins(address, "GET");
  int64_t status = 0;
  if (it->request) WinHttpSetOption(it->request, WINHTTP_OPTION_UPGRADE_TO_WEB_SOCKET, 0, 0);
  int why = win_goes(it, 0, &status);
  HINTERNET open = !why && status == 101 ? WinHttpWebSocketCompleteUpgrade(it->request, (DWORD_PTR)it) : 0;
  if (!open) {
    win_ends(it);
    if (why < 0) stop_here();
    if (why) curl_said(why);
    else heard_status = status == 101 ? 0 : status, say_why("it does not keep a line open");
    return (T_Option_Connection){0};
  }
  WinHttpCloseHandle(it->request);
  WaitForSingleObject(it->closed, INFINITE);
  it->request = open, it->kind = 0;
  T_Connection made = new_connection(address, 0, 0);
  begin_wire(&made->wire, -1, it);
  made->all = it;
  return (T_Option_Connection){true, now_open(made, close_connection)};
}
//// connection_send
static bool connection_send(T_Connection line, text *what) {
  still_open(&line->base);
  if (line->told) return mock_send(line, what), true;
  heard_status = 0;
  win_http *it = line->all;
  pthread_mutex_lock(&line->wire.sends);
  it->failed_to_send = 0;
  bool sent = what->size < 0x7fffffff && !WinHttpWebSocketSend(it->request, WINHTTP_WEB_SOCKET_UTF8_MESSAGE_BUFFER_TYPE, what->size ? what->at : 0, what->size) && !win_waits(it->sent, &it->failed_to_send, 0);
  /* The system may still read the text of one that was given up, so its line ends with it. */
  pthread_mutex_unlock(&line->wire.sends);
  if (sent) return true;
  if (must_stop()) keep(what), stop_here();
  say_why("the line broke");
  return false;
}
//// message_next
static T_Option_Text message_next(T_Messages from) {
  T_Connection line = from->from;
  still_open(&line->base);
  if (line->told) return mock_message(line);
  heard_status = 0;
  win_http *it = line->all;
  text *made = text_room(0);
  int why = 0;
  for (;;) {
    it->why = 0;
    DWORD none;
    WINHTTP_WEB_SOCKET_BUFFER_TYPE kind;
    /* The room is the line's own, since the system may use it after this task has stopped. */
    if (WinHttpWebSocketReceive(it->request, line->wire.room, sizeof line->wire.room, &none, &kind)) why = 56;
    else why = win_waits(it->heard, &it->why, 0);
    if (why || it->kind == WINHTTP_WEB_SOCKET_CLOSE_BUFFER_TYPE || made->size + (int64_t)it->size > 1 << 30) break;
    made = text_put(made, line->wire.room, it->size);
    if (it->kind == WINHTTP_WEB_SOCKET_UTF8_FRAGMENT_BUFFER_TYPE || it->kind == WINHTTP_WEB_SOCKET_BINARY_FRAGMENT_BUFFER_TYPE) continue;
    if (!is_text(made)) say_why("what it sent is not UTF-8 text");
    return (T_Option_Text){made, made};
  }
  drop(made);
  if (why < 0) stop_here();
  if (why || it->kind != WINHTTP_WEB_SOCKET_CLOSE_BUFFER_TYPE) say_why("the line broke");
  return (T_Option_Text){0};
}
//// tty_was
/* How the console was set before the program took it, on its way in and on its way out. */
static struct { DWORD in, out; } tty_was;
//// tty_take
/* Each key at once, in the codes that other terminals send, and codes for what is shown.
   A console tells of a new size among the keys.
   @spec SYS-015 */
static void tty_take(void) {
  SetConsoleMode(handle_of(0), ENABLE_VIRTUAL_TERMINAL_INPUT | ENABLE_WINDOW_INPUT | ENABLE_EXTENDED_FLAGS);
  SetConsoleMode(handle_of(tt_tty.out), ENABLE_PROCESSED_OUTPUT | ENABLE_WRAP_AT_EOL_OUTPUT | ENABLE_VIRTUAL_TERMINAL_PROCESSING | DISABLE_NEWLINE_AUTO_RETURN);
}
//// tty_give
static void tty_give(void) {
  FlushConsoleInputBuffer(handle_of(0));
  SetConsoleMode(handle_of(0), tty_was.in);
  SetConsoleMode(handle_of(tt_tty.out), tty_was.out);
}
//// tty_size
static void tty_size(int *columns, int *rows) {
  CONSOLE_SCREEN_BUFFER_INFO how;
  bool well = GetConsoleScreenBufferInfo(handle_of(tt_tty.out), &how);
  *columns = well ? how.srWindow.Right - how.srWindow.Left + 1 : 80, *rows = well ? how.srWindow.Bottom - how.srWindow.Top + 1 : 24;
}
//// tty_outs
/* The numbers that the C library has for where the program prints, and for what is held. */
static int tty_outs[3];
//// tty_hold
static bool tty_hold(void) {
  wchar_t folder[MAX_PATH + 1], path[MAX_PATH + 1];
  HANDLE own = GetCurrentProcess(), held, out;
  if (!GetConsoleMode(handle_of(0), &tty_was.in) || !GetConsoleMode(handle_of(1), &tty_was.out)) return false;
  if (!GetTempPathW(MAX_PATH + 1, folder) || !GetTempFileNameW(folder, L"lid", 0, path)) return false;
  held = CreateFileW(path, GENERIC_READ | GENERIC_WRITE, 0, 0, CREATE_ALWAYS, FILE_ATTRIBUTE_TEMPORARY | FILE_FLAG_DELETE_ON_CLOSE, 0);
  if (held == INVALID_HANDLE_VALUE) return false;
  if (!DuplicateHandle(own, handle_of(1), own, &out, 0, false, DUPLICATE_SAME_ACCESS)) return CloseHandle(held), false;
  tt_tty.out = (int)(intptr_t)out, tt_tty.holds_err = isatty(2);
  tty_outs[0] = _dup(1), tty_outs[1] = _dup(2), tty_outs[2] = _open_osfhandle((intptr_t)held, _O_BINARY);
  _dup2(tty_outs[2], 1);
  if (tt_tty.holds_err) fflush(stderr), _dup2(tty_outs[2], 2);
  return true;
}
//// tt_let_out
static void tt_let_out(void) {
  if (!__atomic_exchange_n(&tt_tty.holds, false, __ATOMIC_SEQ_CST)) return;
  char some[4096];
  _dup2(tty_outs[0], 1);
  if (tt_tty.holds_err) _dup2(tty_outs[1], 2);
  _lseek(tty_outs[2], 0, SEEK_SET);
  for (int size; (size = _read(tty_outs[2], some, sizeof some)) > 0;) _write(1, some, size);
  for (int i = 0; i < 3; i++) _close(tty_outs[i]);
  tty_taken = false;
}
//// tty_new_wake
/* A console can be waited on beside an event, but not beside a pipe or a socket. */
static bool tty_new_wake(int wake[2]) { return wake[0] = wake[1] = (int)(intptr_t)CreateEventW(0, false, false, 0); }
//// tty_wakes
static void tty_wakes(const int wake[2]) { SetEvent((HANDLE)(intptr_t)wake[0]); }
//// tty_end_wake
static void tty_end_wake(const int wake[2]) { CloseHandle((HANDLE)(intptr_t)wake[0]); }
//// tty_waits
static int tty_waits(const int wake[2], int most) {
  HANDLE all[] = {(HANDLE)(intptr_t)wake[0], handle_of(0)};
  DWORD which = WaitForMultipleObjects(2, all, false, most < 0 ? INFINITE : most);
  return which == WAIT_OBJECT_0 ? 2 : which == WAIT_OBJECT_0 + 1 ? 1 : which == WAIT_TIMEOUT ? 0 : -1;
}
//// tty_reads
/* The keys, as other terminals send them, in UTF-8. */
static ssize_t tty_reads(char *to, size_t size) {
  static wchar_t first;
  INPUT_RECORD some[256];
  DWORD count = 0;
  ssize_t made = 0;
  if (!ReadConsoleInputW(handle_of(0), some, size / 4 < 256 ? size / 4 : 256, &count)) return 0;
  for (DWORD i = 0; i < count; i++) {
    if (some[i].EventType == WINDOW_BUFFER_SIZE_EVENT && tt_now) tty_wakes(tt_now->wake);
    if (some[i].EventType != KEY_EVENT) continue;
    KEY_EVENT_RECORD *key = &some[i].Event.KeyEvent;
    wchar_t letter = key->uChar.UnicodeChar;
    /* A letter typed by its number comes when Alt is let go. */
    if (!key->bKeyDown && !(key->wVirtualKeyCode == VK_MENU && letter)) continue;
    if (!letter && key->wVirtualKeyCode && key->wVirtualKeyCode != VK_SPACE) continue;
    if (letter >= 0xd800 && letter < 0xdc00) {
      first = letter;
      continue;
    }
    wchar_t both[] = {first, letter};
    bool pair = first && letter >= 0xdc00 && letter < 0xe000;
    first = 0;
    made += WideCharToMultiByte(CP_UTF8, 0, pair ? both : both + 1, pair ? 2 : 1, to + made, (int)(size - made), 0, 0);
  }
  if (!made) return errno = EINTR, -1;
  return made;
}
//// tt_ended
/* The console says that it closes, or that Ctrl-Break was pressed.
   @spec SYS-014 */
static BOOL WINAPI tt_ended(DWORD which) {
  tt_put_back();
  tt_let_out();
  return false;
}
//// tty_broke
static LONG WINAPI tty_broke(EXCEPTION_POINTERS *how) {
  tt_put_back();
  tt_let_out();
  return EXCEPTION_CONTINUE_SEARCH;
}
//// tty_aborted
static void tty_aborted(int which) {
  tt_put_back();
  tt_let_out();
}
//// tty_watch
static void tty_watch(void) {
  SetConsoleCtrlHandler(tt_ended, true);
  SetUnhandledExceptionFilter(tty_broke);
  signal(SIGABRT, tty_aborted);
}
//// system_zones
/* What the system's own ICU library knows about places, which its updates keep right.
   @spec TIME-031 */
static struct {
  void *(*open)(const wchar_t *, int, const char *, int, int *);
  void (*close)(void *);
  void (*set)(void *, double, int *);
  int (*get)(const void *, int, int *);
  signed char (*next)(const void *, int, double *, int *);
  int (*known)(const wchar_t *, int, wchar_t *, int, signed char *, int *);
  int (*here)(wchar_t *, int, int *);
} system_zones;
//// has_system_zones
static bool has_system_zones(void) {
  static HMODULE all;
  if (system_zones.here) return true;
  static const char *const names[] = {"ucal_open", "ucal_close", "ucal_setMillis", "ucal_get", "ucal_getTimeZoneTransitionDate", "ucal_getCanonicalTimeZoneID", "ucal_getDefaultTimeZone"};
  if (!(all = LoadLibraryExW(L"icu.dll", 0, LOAD_LIBRARY_SEARCH_SYSTEM32))) return false;
  /* The last one says that all are there, since tasks may ask at the same time. */
  for (int i = 0; i < 7; i++) {
    void *found = (void *)GetProcAddress(all, names[i]);
    if (!found) return false;
    __atomic_store_n((void **)&system_zones + i, found, __ATOMIC_SEQ_CST);
  }
  return true;
}
//// zone_named
static T_Zone zone_named(const char *name) {
  int why = 0, more = 0;
  signed char known = 0;
  wchar_t same[72];
  if (!*name || strlen(name) > 70 || !has_system_zones()) return 0;
  wchar_t *wide = to_wide(name);
  system_zones.known(wide, -1, same, 72, &known, &why);
  void *all = why > 0 || !known ? 0 : system_zones.open(wide, -1, "en", 1, &why);
  free(wide);
  if (!all || why > 0) return 0;
  T_Zone made = zone_room(1 + 2 * (LAST_YEAR - 1800));
  made->count = 0;
  /* Moments are in milliseconds, and the first is long before any place had rules. */
  double at = -62135596800000.0, last = (LAST_YEAR - 1970) * 31556952000.0;
  for (int most = 2 * (LAST_YEAR - 1800); made->count <= most; more = 1) {
    system_zones.set(all, at, &why);
    int64_t gap = (system_zones.get(all, 15, &why) + system_zones.get(all, 16, &why)) / 1000;
    if (why > 0) break;
    if (!more || made->steps[made->count - 1].gap != gap) made->steps[made->count++] = (struct zone_step){more ? (int64_t)(at / 1000) : INT64_MIN, gap};
    if (!system_zones.next(all, 0, &at, &why) || at > last) break;
  }
  system_zones.close(all);
  if (why > 0) return drop(made), (T_Zone)0;
  snprintf(made->name, sizeof made->name, "%s", name);
  return made;
}
//// zone_here
static T_Zone zone_here(void) {
  wchar_t wide[72];
  int why = 0;
  if (!has_system_zones() || system_zones.here(wide, 72, &why) <= 0 || why > 0) return 0;
  char *name = from_wide(wide);
  T_Zone made = zone_named(name);
  free(name);
  return made;
}
//// typed_room
/* What was typed and is not read yet, in UTF-8. */
static struct { unsigned char at[8192]; DWORD at_most, next; HANDLE asks, comes; } typed_room;
//// take_typed
/* Waits for more to be typed. A console gives whole lines, in UTF-16, and Ctrl-Z at the
   start of one ends them. */
static void take_typed(void) {
  HANDLE from = GetStdHandle(STD_INPUT_HANDLE);
  DWORD size = 0, how;
  if (GetConsoleMode(from, &how)) {
    static wchar_t wide[sizeof typed_room.at / 4];
    if (!ReadConsoleW(from, wide, sizeof wide / 2, &size, 0) || (size && *wide == 26)) size = 0;
    if (size) size = WideCharToMultiByte(CP_UTF8, 0, wide, size, (char *)typed_room.at, sizeof typed_room.at, 0, 0);
  } else if (!ReadFile(from, typed_room.at, sizeof typed_room.at, &size, 0)) size = 0;
  typed_room.next = 0, typed_room.at_most = size;
}
//// takes_typed
/* Reads in a thread of its own, because a read cannot be given up. What comes after its
   task was stopped is there for the next one that asks. */
static void *takes_typed(void *unused) {
  for (;;) {
    WaitForSingleObject(typed_room.asks, INFINITE);
    take_typed();
    SetEvent(typed_room.comes);
  }
  return 0;
}
//// typed_letter
/* @spec TOG-011, SYS-015 */
static int typed_letter(void) {
  if (typed_room.next == typed_room.at_most) {
#ifdef TASKS
    static bool waits;
    if (!typed_room.asks) {
      pthread_t reads;
      typed_room.asks = CreateEventW(0, false, false, 0), typed_room.comes = CreateEventW(0, false, false, 0);
      if (pthread_create(&reads, 0, takes_typed, 0)) return EOF;
      pthread_detach(reads);
    }
    if (!waits) waits = true, SetEvent(typed_room.asks);
    do
      if (__atomic_load_n(&me->stop, __ATOMIC_RELAXED)) stop_here();
    while (WaitForSingleObject(typed_room.comes, 50) == WAIT_TIMEOUT);
    waits = false;
#else
    take_typed();
#endif
    if (!typed_room.at_most) return EOF;
  }
  return typed_room.at[typed_room.next++];
}
/* What stands above takes the place of all these. */
//// find_network
//// hear_body
//// curl_goes
//// curl_asks
//// curl_headers
//// end_line
//// tt_stirred
