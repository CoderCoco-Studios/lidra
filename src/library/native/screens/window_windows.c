//// gtk
/* On Windows these take the place of what shows a window through GTK. The page is drawn
   by WebView2, which comes with Edge. One thread has the window, and what other threads
   want of it goes through `gtk.later`, as on Linux.
   docs/intent/window/window-design.md */
static struct {
  unsigned (*later)(int (*)(void *), void *);
  void (*evaluate)(void *, const char *, ssize_t, const char *, const char *, void *, void *, void *);
  char *(*words)(void *);
  void (*free)(void *);
} gtk;
//// WV_CALL
/* WebView2 is used through tables of functions, and each number below is a place in the
   table of its thing, as WebView2.h has them. They never change. */
#define WV_CALL(it, place, ...) ((HRESULT(STDMETHODCALLTYPE *)(void *, ##__VA_ARGS__))(*(void ***)(it))[place])
enum {
  WV_RELEASE = 2, WV_QUERY = 0, WV_KEEP = 1,
  WV_MAKE_CONTROLLER = 3, WV_MAKE_RESPONSE = 4,
  WV_BOUNDS = 6, WV_MOVED = 23, WV_FOCUS = 12, WV_CLOSE = 24, WV_VIEW = 25,
  WV_SETTINGS = 3, WV_NAVIGATE = 5, WV_ON_NAVIGATES = 7, WV_ADD_SCRIPT = 27, WV_EXECUTE = 29, WV_ON_MESSAGE = 34, WV_ON_NEW_WINDOW = 44, WV_ON_TITLE = 46, WV_TITLE = 48, WV_ON_ASKS = 55, WV_ASKS_FOR = 57,
  WV_STATUS_BAR = 10, WV_DEV_TOOLS = 12, WV_ZOOM = 18, WV_BROWSER_KEYS = 24,
  WV_MESSAGE_WORDS = 5, WV_ADDRESS = 3, WV_CANCEL = 8, WV_HANDLED = 6, WV_REQUEST = 3, WV_ANSWER = 5, WV_HEADERS = 9, WV_HEADER = 3
};
#define WV_HOME L"http://lidra.localhost/"
//// web_view
static struct {
  void *environment, *controller, *view;
  /* Has the calls of other threads, also while the person drags the window's edge. */
  HWND bell;
  void (STDAPICALLTYPE *free)(void *);
  void *(STDAPICALLTYPE *stream)(const BYTE *, UINT);
} web_view;
//// wv_hearer
/* What WebView2 calls back: a table with three calls that everything there has, and one
   of its own. Each stands for the whole program, so none is counted or freed. */
typedef struct { const void *const *calls; const GUID *kind; } wv_hearer;
//// wv_query
static HRESULT STDMETHODCALLTYPE wv_query(wv_hearer *it, const GUID *kind, void **to) {
  static const GUID any = {0, 0, 0, {0xc0, 0, 0, 0, 0, 0, 0, 0x46}};
  bool is = !memcmp(kind, &any, sizeof any) || !memcmp(kind, it->kind, sizeof any);
  *to = is ? it : 0;
  return is ? S_OK : E_NOINTERFACE;
}
//// wv_count
static ULONG STDMETHODCALLTYPE wv_count(void *it) { return 1; }
//// WV_HEARER
#define WV_HEARER(name, call, ...) \
  static const GUID name##_kind = __VA_ARGS__; \
  static const void *const name##_calls[] = {wv_query, wv_count, wv_count, call}; \
  static wv_hearer name = {name##_calls, &name##_kind}
//// wv_options
/* How the browser is started: an app of its own may play sound without being pressed
   first. The version is the oldest that has all that is used here. */
static HRESULT wv_gives(LPWSTR *to, const wchar_t *words) {
  size_t size = (wcslen(words) + 1) * sizeof *words;
  static void *(STDAPICALLTYPE *room)(SIZE_T);
  if (!room) room = (void *)GetProcAddress(GetModuleHandleW(L"ole32"), "CoTaskMemAlloc");
  if (!(*to = room(size))) return E_OUTOFMEMORY;
  memcpy(*to, words, size);
  return S_OK;
}
static HRESULT STDMETHODCALLTYPE wv_words(void *it, LPWSTR *to) { return wv_gives(to, L"--autoplay-policy=no-user-gesture-required"); }
static HRESULT STDMETHODCALLTYPE wv_language(void *it, LPWSTR *to) { return *to = 0, S_OK; }
static HRESULT STDMETHODCALLTYPE wv_version(void *it, LPWSTR *to) { return wv_gives(to, L"104.0.1293.44"); }
static HRESULT STDMETHODCALLTYPE wv_signs(void *it, BOOL *to) { return *to = false, S_OK; }
static HRESULT STDMETHODCALLTYPE wv_takes_none(void *it, void *what) { return S_OK; }
static const GUID wv_options_kind = {0x2fde08a8, 0x1e9a, 0x4766, {0x8c, 0x05, 0x95, 0xa9, 0xce, 0xb9, 0xd1, 0xc5}};
static const void *const wv_options_calls[] = {wv_query, wv_count, wv_count, wv_words, wv_takes_none, wv_language, wv_takes_none, wv_version, wv_takes_none, wv_signs, wv_takes_none};
static wv_hearer wv_options = {wv_options_calls, &wv_options_kind};
//// wv_find
/* Gives the library that holds the web view, or nothing. Windows notes where Edge has put
   the one for other programs, and a folder can also bring its own.
   @spec WINDOW-003, WINDOW-004, WINDOW-005 */
static HMODULE wv_find(bool *brought) {
  wchar_t place[MAX_PATH + 60] = {0};
  static const wchar_t *const notes[] = {L"SOFTWARE\\WOW6432Node\\Microsoft\\EdgeUpdate\\ClientState\\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}", L"SOFTWARE\\Microsoft\\EdgeUpdate\\ClientState\\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"};
  DWORD size = GetEnvironmentVariableW(L"WEBVIEW2_BROWSER_EXECUTABLE_FOLDER", place, MAX_PATH);
  *brought = size > 0 && size < MAX_PATH;
  bool found = *brought;
  for (int at = 0; !found && at < 4; at++) {
    size = MAX_PATH * sizeof *place;
    found = !RegGetValueW(at % 2 ? HKEY_CURRENT_USER : HKEY_LOCAL_MACHINE, notes[at / 2], L"EBWebView", RRF_RT_REG_SZ, 0, place, &size) && *place;
  }
  if (!found) return 0;
#if defined(__aarch64__)
  wcscat(place, L"\\EBWebView\\arm64\\EmbeddedBrowserWebView.dll");
#else
  wcscat(place, L"\\EBWebView\\x64\\EmbeddedBrowserWebView.dll");
#endif
  return LoadLibraryExW(place, 0, LOAD_WITH_ALTERED_SEARCH_PATH);
}
//// wv_folder
/* The folder of the person's own where Lidra keeps things for a window. */
static bool wv_folder(char *to, size_t size, const char *rest) {
  char *home = getenv("LOCALAPPDATA");
  if (!home || !*home || strlen(home) + strlen(rest) + 20 > size) return false;
  snprintf(to, size, "%s/lidra", home);
  mkdir(to, 0700);
  snprintf(to, size, "%s/lidra/%s", home, rest);
  return true;
}
//// find_gtk
/* Whether there is a web view shows only once it starts, in `gtk_thread`. */
static const char *find_gtk(void) { return 0; }
//// wv_made
static int wv_settled;
static HRESULT STDMETHODCALLTYPE wv_made_it(void *it, HRESULT how, void *environment) {
  if (SUCCEEDED(how) && environment) WV_CALL(environment, WV_KEEP)(environment), web_view.environment = environment;
  wv_settled = web_view.environment ? 1 : -1;
  return S_OK;
}
WV_HEARER(wv_made, wv_made_it, {0x4e8a3389, 0xc9d8, 0x4bd2, {0xb6, 0xb5, 0x12, 0x4f, 0xee, 0x6c, 0xc1, 0x4d}});
//// wv_starts
/* Starts the web view, and gives why there is none, or nothing.
   @spec WINDOW-002, WINDOW-003 */
static const char *wv_starts(void) {
  static const char *const none = "This program shows its window through WebView2, which is not on this system, so it opens in the browser. For a window, get the Evergreen Runtime from https://developer.microsoft.com/microsoft-edge/webview2\n";
  bool brought;
  HMODULE library = wv_find(&brought), ole = LoadLibraryW(L"ole32"), shell = LoadLibraryW(L"shlwapi");
  if (!library || !ole || !shell) return none;
  HRESULT (STDAPICALLTYPE *make)(bool, int, PCWSTR, void *, void *) = (void *)GetProcAddress(library, "CreateWebViewEnvironmentWithOptionsInternal");
  HRESULT (STDAPICALLTYPE *begin)(void *, DWORD) = (void *)GetProcAddress(ole, "CoInitializeEx");
  web_view.free = (void *)GetProcAddress(ole, "CoTaskMemFree");
  web_view.stream = (void *)GetProcAddress(shell, "SHCreateMemStream");
  if (!make || !begin || !web_view.free || !web_view.stream) return none;
  begin(0, 2);
  char folder[1100];
  wchar_t *place = wv_folder(folder, sizeof folder, "webview") ? to_wide_path(folder) : 0;
  HRESULT how = make(true, brought, place, &wv_options, &wv_made);
  free(place);
  MSG said;
  while (SUCCEEDED(how) && !wv_settled && GetMessageW(&said, 0, 0, 0) > 0) TranslateMessage(&said), DispatchMessageW(&said);
  return wv_settled > 0 ? 0 : "This program shows its window through WebView2, which did not start here, so it opens in the browser.\n";
}
//// wv_later
static unsigned wv_later(int (*what)(void *), void *given) { return PostMessageW(web_view.bell, WM_APP, (WPARAM)what, (LPARAM)given); }
//// wv_evaluate
static void wv_evaluate(void *view, const char *code, ssize_t size, const char *a, const char *b, void *c, void *d, void *e) {
  if (!web_view.view) return;
  char *whole = strndup(code, size < 0 ? strlen(code) : size);
  wchar_t *wide = to_wide(whole);
  WV_CALL(web_view.view, WV_EXECUTE, LPCWSTR, void *)(web_view.view, wide, 0);
  free(wide), free(whole);
}
//// wv_text
/* The words that a call of WebView2 gives, as UTF-8. Whoever asks frees them. */
static char *wv_text(void *from, int place) {
  LPWSTR words = 0;
  if (FAILED(WV_CALL(from, place, LPWSTR *)(from, &words)) || !words) return from_wide(L"");
  char *made = from_wide(words);
  web_view.free(words);
  return made;
}
//// wv_message
static char *wv_message(void *from) { return wv_text(from, WV_MESSAGE_WORDS); }
//// gtk_thread
/* Has the window from its start to the program's end. */
static void *gtk_thread(void *given) {
  gtk_start *start = given;
  /* Sizes are the screen's own, also where the person has everything drawn larger. */
  void *(WINAPI *sharp)(void *) = (void *)GetProcAddress(GetModuleHandleW(L"user32"), "SetThreadDpiAwarenessContext");
  if (sharp) sharp((void *)-4);
  gtk.later = wv_later, gtk.evaluate = wv_evaluate, gtk.words = wv_message, gtk.free = free;
  HMODULE own = GetModuleHandleW(0);
  RegisterClassExW(&(WNDCLASSEXW){.cbSize = sizeof(WNDCLASSEXW), .lpfnWndProc = wv_bell, .hInstance = own, .lpszClassName = L"LidraBell"});
  RegisterClassExW(&(WNDCLASSEXW){.cbSize = sizeof(WNDCLASSEXW), .lpfnWndProc = wv_frame, .hInstance = own, .lpszClassName = L"Lidra", .hCursor = LoadCursorW(0, (LPCWSTR)IDC_ARROW), .hIcon = LoadIconW(0, (LPCWSTR)IDI_APPLICATION), .hbrBackground = (HBRUSH)(COLOR_WINDOW + 1)});
  web_view.bell = CreateWindowExW(0, L"LidraBell", 0, 0, 0, 0, 0, 0, HWND_MESSAGE, 0, own, 0);
  const char *why = wv_starts();
  if (!why) wv_leaves_console();
  pthread_mutex_lock(&start->guards);
  start->why = why, start->done = why ? -1 : 1;
  pthread_cond_signal(&start->wake);
  pthread_mutex_unlock(&start->guards);
  MSG said;
  while (!why && GetMessageW(&said, 0, 0, 0) > 0) TranslateMessage(&said), DispatchMessageW(&said);
  return 0;
}
//// wv_leaves_console
/* A program that was started by its icon got a console of its own, which nobody asked for.
   What it prints from then on goes nowhere.
   @spec WINDOW-007 */
static void wv_leaves_console(void) {
  DWORD all[2];
  if (GetConsoleProcessList(all, 2) != 1) return;
  static const DWORD ways[] = {STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE};
  for (int i = 0; i < 3; i++) {
    DWORD how;
    if (!GetConsoleMode(GetStdHandle(ways[i]), &how)) continue;
    int none = _wopen(L"NUL", _O_RDWR | _O_BINARY);
    if (none >= 0) _dup2(none, i), _close(none), SetStdHandle(ways[i], (HANDLE)_get_osfhandle(i));
  }
  FreeConsole();
}
//// wv_bell
static LRESULT CALLBACK wv_bell(HWND it, UINT what, WPARAM first, LPARAM second) {
  if (what != WM_APP) return DefWindowProcW(it, what, first, second);
  ((int (*)(void *))first)((void *)second);
  return 0;
}
//// wv_frame
/* @spec WINDOW-021, WINDOW-023 */
static LRESULT CALLBACK wv_frame(HWND frame, UINT what, WPARAM first, LPARAM second) {
  own_window *it = (own_window *)GetWindowLongPtrW(frame, GWLP_USERDATA);
  void *has = web_view.controller;
  switch (what) {
    case WM_SIZE:
      if (has) wv_fills(frame);
      return 0;
    case WM_MOVE:
      if (has) WV_CALL(has, WV_MOVED)(has);
      return 0;
    case WM_SETFOCUS:
      if (has) WV_CALL(has, WV_FOCUS, int)(has, 0);
      return 0;
    case WM_DPICHANGED: {
      const RECT *to = (const RECT *)second;
      SetWindowPos(frame, 0, to->left, to->top, to->right - to->left, to->bottom - to->top, SWP_NOZORDER | SWP_NOACTIVATE);
      return 0;
    }
    case WM_ENDSESSION:
      if (!first) return 0;
    case WM_CLOSE:
      if (it) window_closes(frame, it);
      DestroyWindow(frame);
      return 0;
    case WM_DESTROY:
      web_view.controller = web_view.view = 0;
      if (has) WV_CALL(has, WV_CLOSE)(has), WV_CALL(has, WV_RELEASE)(has);
      return 0;
  }
  return DefWindowProcW(frame, what, first, second);
}
//// wv_fills
static void wv_fills(HWND frame) {
  RECT room;
  GetClientRect(frame, &room);
  WV_CALL(web_view.controller, WV_BOUNDS, RECT)(web_view.controller, room);
}
//// window_kept
static void window_kept(own_window *it) {
  char name[300];
  int size = 0;
  for (int64_t i = 0; i < it->name->size && size < 200; i++) name[size++] = strchr("<>:\"/\\|?*", it->name->at[i]) || (unsigned char)it->name->at[i] < 32 ? '_' : it->name->at[i];
  snprintf(name + size, sizeof name - size, ".window");
  if (!wv_folder(it->kept, sizeof it->kept, name)) *it->kept = 0;
}
//// window_stands
/* Puts a window where it stood, or as large as there is room for the first time, and
   says whether it fills the screen.
   @spec WINDOW-021, NATIVE-042 */
static bool window_stands(HWND frame, own_window *it) {
  WINDOWPLACEMENT place = {.length = sizeof place, .showCmd = SW_SHOWNORMAL};
  RECT *stood = &place.rcNormalPosition;
  int widest = 0;
  FILE *kept = *it->kept ? fopen(it->kept, "r") : 0;
  bool known = kept && fscanf(kept, "%ld %ld %ld %ld %d", &stood->left, &stood->top, &stood->right, &stood->bottom, &widest) == 5 && stood->right - stood->left >= 100 && stood->bottom - stood->top >= 100;
  if (kept) fclose(kept);
  /* Windows itself brings back a window that would stand on a screen that has gone. */
  if (known) place.showCmd = widest ? SW_SHOWMAXIMIZED : SW_SHOWNORMAL, SetWindowPlacement(frame, &place);
  else {
    UINT (WINAPI *dots)(HWND) = (void *)GetProcAddress(GetModuleHandleW(L"user32"), "GetDpiForWindow");
    int per = dots ? dots(frame) : 96;
    MONITORINFO screen = {.cbSize = sizeof screen};
    GetMonitorInfoW(MonitorFromWindow(frame, MONITOR_DEFAULTTONEAREST), &screen);
    RECT most = screen.rcWork, now;
    GetWindowRect(frame, &now);
    int wide = MulDiv(1000, per, 96), tall = MulDiv(700, per, 96), across = now.left, down = now.top;
    if (wide > most.right - most.left) wide = most.right - most.left;
    if (tall > most.bottom - most.top) tall = most.bottom - most.top;
    if (across + wide > most.right) across = most.right - wide;
    if (down + tall > most.bottom) down = most.bottom - tall;
    SetWindowPos(frame, 0, across, down, wide, tall, SWP_NOZORDER);
    ShowWindow(frame, SW_SHOWNORMAL);
  }
  return known && widest;
}
//// make_window
/* @spec WINDOW-011, WINDOW-020, WINDOW-021, WINDOW-026 */
static int make_window(void *given) {
  own_window *it = given;
  if (it->left) return false;
  char *name = strndup(it->name->at, it->name->size);
  wchar_t *title = to_wide(name);
  HWND frame = CreateWindowExW(0, L"Lidra", title, WS_OVERLAPPEDWINDOW, CW_USEDEFAULT, CW_USEDEFAULT, CW_USEDEFAULT, CW_USEDEFAULT, 0, 0, GetModuleHandleW(0), 0);
  free(title), free(name);
  it->frame = frame;
  SetWindowLongPtrW(frame, GWLP_USERDATA, (LONG_PTR)it);
  window_kept(it);
  window_stands(frame, it);
  SetForegroundWindow(frame);
  if (FAILED(WV_CALL(web_view.environment, WV_MAKE_CONTROLLER, HWND, void *)(web_view.environment, frame, &wv_ready))) wv_lost(it);
  return false;
}
//// wv_lost
/* The web view did not come after all, so the person sees why. */
static void wv_lost(own_window *it) {
  MessageBoxW(it->frame, L"WebView2, which shows this program's window, did not start.", L"Lidra", MB_OK | MB_ICONERROR);
  SendMessageW(it->frame, WM_CLOSE, 0, 0);
}
//// wv_ready
/* The web view stands in the window: it is told what to report, and then shows the page. */
static HRESULT STDMETHODCALLTYPE wv_ready_it(void *unused, HRESULT how, void *controller) {
  own_window *it = windowed;
  void *view = 0, *settings = 0, *more = 0;
  if (it->closed) {
    if (controller) WV_CALL(controller, WV_CLOSE)(controller);
    return S_OK;
  }
  if (FAILED(how) || !controller || FAILED(WV_CALL(controller, WV_VIEW, void **)(controller, &view))) return wv_lost(it), S_OK;
  WV_CALL(controller, WV_KEEP)(controller);
  web_view.controller = controller, web_view.view = it->view = view;
  wv_fills(it->frame);
  static const GUID keys = {0xfdb5ab74, 0xaf33, 0x4854, {0x84, 0xf0, 0x0a, 0x63, 0x1d, 0xeb, 0x5e, 0xba}};
  if (SUCCEEDED(WV_CALL(view, WV_SETTINGS, void **)(view, &settings))) {
    WV_CALL(settings, WV_DEV_TOOLS, BOOL)(settings, false);
    WV_CALL(settings, WV_STATUS_BAR, BOOL)(settings, false);
    if (SUCCEEDED(WV_CALL(settings, WV_QUERY, const GUID *, void **)(settings, &keys, &more))) WV_CALL(more, WV_BROWSER_KEYS, BOOL)(more, false), WV_CALL(more, WV_RELEASE)(more);
    WV_CALL(settings, WV_RELEASE)(settings);
  }
  int64_t mark;
  WV_CALL(view, WV_ON_MESSAGE, void *, void *)(view, &wv_hears, &mark);
  WV_CALL(view, WV_ON_NAVIGATES, void *, void *)(view, &wv_goes, &mark);
  WV_CALL(view, WV_ON_NEW_WINDOW, void *, void *)(view, &wv_opens, &mark);
  WV_CALL(view, WV_ON_TITLE, void *, void *)(view, &wv_titled, &mark);
  WV_CALL(view, WV_ON_ASKS, void *, void *)(view, &wv_asks, &mark);
  WV_CALL(view, WV_ASKS_FOR, LPCWSTR, int)(view, WV_HOME L"*", 0);
  /* The page finds its line to the program made. */
  static const wchar_t *const line =
    L"globalThis.lidra = { readyState: 1, send(words) { chrome.webview.postMessage(words); }, close() {} };\n"
    L"addEventListener('DOMContentLoaded', () => lidra.onopen());\n"
    L"addEventListener('keydown', (event) => { if (event.altKey && event.key === 'ArrowLeft') event.preventDefault(), history.back(); });\n"
    /* The web view's own menu is for text. Its Back and Reload are a browser's. */
    L"addEventListener('contextmenu', (event) => { if (!event.target.matches?.('input, textarea') && String(getSelection()) === '') event.preventDefault(); });\n";
  if (FAILED(WV_CALL(view, WV_ADD_SCRIPT, LPCWSTR, void *)(view, line, &wv_scripted))) wv_lost(it);
  return S_OK;
}
WV_HEARER(wv_ready, wv_ready_it, {0x6c4819f3, 0xc9b7, 0x4260, {0x81, 0x27, 0xc9, 0xf5, 0xbd, 0xe7, 0xf6, 0x8c}});
//// wv_scripted
static HRESULT STDMETHODCALLTYPE wv_scripted_it(void *unused, HRESULT how, LPCWSTR id) {
  if (!web_view.view) return S_OK;
  WV_CALL(web_view.view, WV_NAVIGATE, LPCWSTR)(web_view.view, WV_HOME L"#");
  WV_CALL(web_view.controller, WV_FOCUS, int)(web_view.controller, 0);
  return S_OK;
}
WV_HEARER(wv_scripted, wv_scripted_it, {0xb99369f3, 0x9b11, 0x47b5, {0xbc, 0x6f, 0x8e, 0x78, 0x95, 0xfc, 0xea, 0x17}});
//// wv_hears
static HRESULT STDMETHODCALLTYPE wv_hears_it(void *unused, void *view, void *given) { return window_hears(0, given, windowed), S_OK; }
WV_HEARER(wv_hears, wv_hears_it, {0x57213f19, 0x00e6, 0x49fa, {0x8e, 0x07, 0x89, 0x8e, 0xa0, 0x1e, 0xcb, 0xd2}});
//// wv_titled
/* @spec WINDOW-020 */
static HRESULT STDMETHODCALLTYPE wv_titled_it(void *unused, void *view, void *none) {
  LPWSTR title = 0;
  if (windowed->closed || FAILED(WV_CALL(view, WV_TITLE, LPWSTR *)(view, &title)) || !title) return S_OK;
  /* Until a Page gives it a title, the page is called by its address. */
  if (*title && !wcsstr(title, L"lidra.localhost")) SetWindowTextW(windowed->frame, title);
  web_view.free(title);
  return S_OK;
}
WV_HEARER(wv_titled, wv_titled_it, {0xf5f2b923, 0x953e, 0x4042, {0x9f, 0x95, 0xf3, 0xa1, 0x18, 0xe1, 0xaf, 0xd4}});
//// wv_goes
/* Nothing but the program's own page is ever shown.
   @spec WINDOW-011 */
static HRESULT STDMETHODCALLTYPE wv_goes_it(void *unused, void *view, void *given) {
  char *to = wv_text(given, WV_ADDRESS);
  if (strncmp(to, "http://lidra.localhost/", 23)) WV_CALL(given, WV_CANCEL, BOOL)(given, true);
  free(to);
  return S_OK;
}
WV_HEARER(wv_goes, wv_goes_it, {0x9adbe429, 0xf36d, 0x432b, {0x9d, 0xdc, 0xf8, 0x88, 0x1f, 0xbd, 0x76, 0xe3}});
//// wv_opens
static HRESULT STDMETHODCALLTYPE wv_opens_it(void *unused, void *view, void *given) { return WV_CALL(given, WV_HANDLED, BOOL)(given, true), S_OK; }
WV_HEARER(wv_opens, wv_opens_it, {0xd4c185fe, 0xc81c, 0x4989, {0x97, 0xaf, 0x2d, 0x3f, 0xa7, 0xab, 0x56, 0x51}});
//// wv_asks
/* Answers the page itself, so that no server and no network has a part in it.
   @spec WINDOW-010, WINDOW-011 */
static HRESULT STDMETHODCALLTYPE wv_asks_it(void *unused, void *view, void *given) {
  void *request = 0, *headers = 0, *answer = 0;
  if (FAILED(WV_CALL(given, WV_REQUEST, void **)(given, &request))) return S_OK;
  char *path = wv_text(request, WV_ADDRESS), *range = 0;
  if (SUCCEEDED(WV_CALL(request, WV_HEADERS, void **)(request, &headers))) {
    LPWSTR words = 0;
    if (SUCCEEDED(WV_CALL(headers, WV_HEADER, LPCWSTR, LPWSTR *)(headers, L"Range", &words)) && words) range = from_wide(words), web_view.free(words);
    WV_CALL(headers, WV_RELEASE)(headers);
  }
  path[strcspn(path, "?#")] = 0;
  window_part part = window_part_of(path + 22, range, "'self'");
  char says[2600];
  snprintf(says, sizeof says, "Content-Type: %s\r\nContent-Security-Policy: %s\r\nX-Content-Type-Options: nosniff\r\nCache-Control: no-store\r\nContent-Length: %lld%s%s%s", part.kind, part.policy, (long long)part.body->size, part.whole ? "" : "\r\nAccept-Ranges: bytes", *part.range ? "\r\nContent-Range: " : "", part.range);
  wchar_t *wide = to_wide(says);
  void *stream = web_view.stream((const BYTE *)part.body->at, (UINT)part.body->size);
  const wchar_t *reason = part.status == 200 ? L"OK" : part.status == 206 ? L"Partial Content" : L"Not Found";
  if (SUCCEEDED(WV_CALL(web_view.environment, WV_MAKE_RESPONSE, void *, int, LPCWSTR, LPCWSTR, void **)(web_view.environment, stream, part.status, reason, wide, &answer))) WV_CALL(given, WV_ANSWER, void *)(given, answer), WV_CALL(answer, WV_RELEASE)(answer);
  if (stream) WV_CALL(stream, WV_RELEASE)(stream);
  WV_CALL(request, WV_RELEASE)(request);
  free(wide), free(path), free(range), drop(part.body);
  return S_OK;
}
WV_HEARER(wv_asks, wv_asks_it, {0xab00b74c, 0x15f1, 0x4646, {0x80, 0xe8, 0xe7, 0x63, 0x41, 0xd2, 0x5d, 0x71}});
//// window_stays
/* Keeps where a window stands. */
static void window_stays(HWND frame, own_window *it) {
  WINDOWPLACEMENT place = {.length = sizeof place};
  if (*it->kept && GetWindowPlacement(frame, &place)) {
    const RECT *stood = &place.rcNormalPosition;
    FILE *kept = fopen(it->kept, "w");
    if (kept) fprintf(kept, "%ld %ld %ld %ld %d\n", stood->left, stood->top, stood->right, stood->bottom, place.showCmd == SW_SHOWMAXIMIZED), fclose(kept);
  }
}
//// window_closes
/* Keeps where the window stood, and ends the program.
   @spec WINDOW-021, WINDOW-023 */
static int window_closes(void *frame, void *given) {
  own_window *it = given;
  if (it->closed) return false;
  window_stays(frame, it);
  it->closed = true;
  if (it->over) return false;
  pthread_mutex_lock(&turns);
  if (!it->over) it->crew->listens = false, wake_crew(&it->crew->jobs);
  pthread_mutex_unlock(&turns);
  return false;
}
//// window_leaves
static int window_leaves(void *given) {
  own_window *it = given;
  if (it->frame && !it->closed) it->closed = true, DestroyWindow(it->frame);
  return false;
}
/* What stands above takes the place of all these. */
//// window_titled
//// window_goes
//// window_file
