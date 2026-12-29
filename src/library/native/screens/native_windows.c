//// WN_UNKNOWN
/* On Windows these show an app with WinUI 3, the system's own controls. They are used
   through tables of functions, as WebView2 is, and each number is a place in the table of
   its thing, as Microsoft's files describe them. They never change. Here stands what
   each thing is known by.
   docs/intent/native/native-design.md */
static const GUID
  WN_ELEMENT = {0xc3c01020, 0x320c, 0x5cf6, {0x9d, 0x24, 0xd3, 0x96, 0xbb, 0xfa, 0x4d, 0x8b}},
  WN_FRAME = {0xfe08f13d, 0xdc6a, 0x5495, {0xad, 0x44, 0xc2, 0xd8, 0xd2, 0x18, 0x63, 0xb0}},
  WN_THING = {0xe7beaee7, 0x160e, 0x50f7, {0x87, 0x89, 0xd6, 0x34, 0x63, 0xf9, 0x79, 0xfa}},
  WN_PANEL = {0x27a1b418, 0x56f3, 0x525e, {0xb8, 0x83, 0xce, 0xfe, 0xd9, 0x05, 0xee, 0xd3}},
  WN_BORDER = {0x1ca13b47, 0xff5c, 0x5abc, {0xa4, 0x11, 0xa1, 0x77, 0xdf, 0x94, 0x82, 0xa9}},
  WN_LETTERS = {0x1ac8d84f, 0x392c, 0x5c7e, {0x83, 0xf5, 0xa5, 0x3e, 0x3b, 0xf0, 0xab, 0xb0}},
  WN_CONTENT = {0x07e81761, 0x11b2, 0x52ae, {0x8f, 0x8b, 0x4d, 0x53, 0xd2, 0xb5, 0x90, 0x0a}},
  WN_FIELD = {0x873af7c2, 0xab89, 0x5d76, {0x8d, 0xbe, 0x3d, 0x63, 0x25, 0x66, 0x9d, 0xf5}},
  WN_SECRET = {0x6d3ccff7, 0xaaee, 0x5adc, {0x82, 0x98, 0x33, 0x30, 0x0f, 0xa1, 0x19, 0xda}},
  WN_SWITCH = {0x1b17eeb1, 0x74bf, 0x5a83, {0x81, 0x61, 0xa8, 0x6f, 0x0f, 0xdc, 0xdf, 0x24}},
  WN_RANGE = {0x540d6d61, 0x8fac, 0x5d5c, {0xb5, 0xb0, 0xe1, 0x72, 0xa7, 0xdd, 0xe1, 0x03}},
  WN_SLIDER = {0xf7418ecf, 0x7c35, 0x5216, {0x8b, 0xf1, 0xd8, 0x2d, 0x47, 0xcc, 0xe5, 0xdf}},
  WN_LIST = {0x8f7e2159, 0xe61d, 0x576f, {0x84, 0x76, 0xf8, 0x3f, 0xde, 0x3d, 0x68, 0x9e}},
  WN_ITEMS = {0xbf1ccb54, 0x83e2, 0x5b98, {0xac, 0xbc, 0x73, 0x6f, 0x87, 0x6c, 0x3d, 0x35}},
  WN_PICKER = {0xe3d9faa1, 0x0fd0, 0x5932, {0xa6, 0xdb, 0xff, 0x00, 0xc0, 0x03, 0xac, 0x21}},
  WN_PROGRESS = {0x87555c8c, 0x0aaf, 0x52c1, {0x83, 0x90, 0x0d, 0xb1, 0x7f, 0x40, 0x43, 0x8e}},
  WN_SCROLLER = {0x1dc28c2e, 0x996c, 0x5394, {0x89, 0xc3, 0x4d, 0xc6, 0x56, 0xb4, 0xad, 0x46}},
  WN_TABS = {0x7f4ad191, 0x55ea, 0x508e, {0xbf, 0x47, 0x70, 0x47, 0xd8, 0x67, 0x73, 0x70}},
  WN_TAB = {0x3cdba1f9, 0xa13a, 0x56a2, {0xb9, 0xa9, 0xf9, 0x54, 0x99, 0x8d, 0x36, 0x58}},
  WN_IMAGE = {0x220d3d8d, 0x66de, 0x53a1, {0xa2, 0x15, 0xba, 0x9c, 0x16, 0x55, 0x65, 0xab}},
  WN_PICTURED = {0x78a7b526, 0xe635, 0x59c6, {0x93, 0xa1, 0xd7, 0xe3, 0xc2, 0xfa, 0xc6, 0xd5}},
  WN_ICON = {0x18f69350, 0x279e, 0x50ea, {0x8d, 0x23, 0x13, 0x8e, 0x71, 0x7e, 0xd9, 0x39}},
  WN_SOURCE = {0x6c2038f6, 0xd6d5, 0x55e9, {0x9b, 0x9e, 0x08, 0x2f, 0x12, 0xdb, 0xff, 0x60}},
  WN_PRESSES = {0x65714269, 0x2473, 0x5327, {0xa6, 0x52, 0x0e, 0xa6, 0xbc, 0xe7, 0xf4, 0x03}},
  WN_KEY = {0xee357007, 0xa2d6, 0x5c75, {0x94, 0x31, 0x05, 0xfd, 0x66, 0xec, 0x79, 0x15}},
  WN_POINTER = {0x66e78a9a, 0x1bec, 0x5f92, {0xb1, 0xa1, 0xea, 0x63, 0x34, 0xee, 0x51, 0x1c}},
  WN_TAP = {0x73f74b8c, 0x3709, 0x547e, {0x8e, 0x0c, 0x51, 0xc0, 0x3c, 0x89, 0x12, 0x6a}},
  WN_RUN = {0x1f905239, 0x37cb, 0x590b, {0x91, 0x32, 0x3f, 0xfb, 0x77, 0x41, 0x90, 0x6e}},
  WN_LINK = {0xac09bd16, 0xcdfa, 0x54c2, {0x8d, 0x03, 0xa4, 0x74, 0x18, 0x15, 0x45, 0xb1}},
  WN_INLINE = {0x813d427a, 0x8980, 0x5a79, {0xa8, 0xfa, 0xf2, 0x79, 0x19, 0xcf, 0xb2, 0x4f}},
  WN_MARKER = {0xb756e861, 0x1d2b, 0x5f6f, {0x81, 0xfd, 0xc5, 0x1a, 0x5b, 0xc0, 0x68, 0xff}},
  WN_ORDER = {0x23050cb1, 0xdb88, 0x54ed, {0x90, 0x83, 0x5e, 0xcf, 0xb1, 0x25, 0x12, 0xfd}},
  WN_WINDOW = {0x61f0ec79, 0x5d52, 0x56b5, {0x86, 0xfb, 0x40, 0xfa, 0x4a, 0xf2, 0x88, 0xb0}},
  WN_APP = {0x06a8f4e7, 0x1146, 0x55af, {0x82, 0x0d, 0xeb, 0xd5, 0x56, 0x43, 0xb0, 0x21}},
  WN_STORY = {0x04d41bb3, 0x8721, 0x519e, {0x8e, 0x53, 0xfb, 0x8b, 0x34, 0x92, 0x03, 0x05}},
  WN_TIMELINE = {0xd0f9b330, 0xcc2a, 0x5b05, {0x97, 0x86, 0x2d, 0xa4, 0xc6, 0x58, 0x45, 0x81}},
  WN_PIXELS = {0x78c824a9, 0x0e43, 0x5f1e, {0x93, 0xbc, 0xd0, 0x46, 0xcc, 0xa8, 0x2b, 0x7e}},
  WN_LOOKS = {0x1b690975, 0xa710, 0x5783, {0xa6, 0xe1, 0x15, 0x83, 0x6f, 0x61, 0x86, 0xc2}},
  WN_STYLE = {0x65e1d164, 0x572f, 0x5b0e, {0xa8, 0x0f, 0x9c, 0x02, 0x44, 0x1f, 0xac, 0x49}},
  WN_TRANSFORM = {0x92a8dee5, 0x1413, 0x56b9, {0x8c, 0xca, 0x3c, 0x46, 0x91, 0x8f, 0xde, 0x1b}},
  WN_SHADOW = {0xcc12fd6a, 0x50aa, 0x5eb3, {0x9a, 0x0e, 0xb9, 0x38, 0xb4, 0x54, 0xc4, 0x39}},
  WN_BRUSH = {0x2de3cb83, 0x1329, 0x5679, {0x88, 0xf8, 0xc8, 0x22, 0xbc, 0x54, 0x42, 0xcb}},
  WN_GLYPH = {0x6eba5ed9, 0xd233, 0x5f5e, {0x91, 0xa8, 0xf5, 0x13, 0x42, 0x92, 0x65, 0x8a}},
  WN_KEYS = {0x76ea58b1, 0xe910, 0x5176, {0x91, 0x47, 0x69, 0x5c, 0xc9, 0x5e, 0x7d, 0xa2}},
  WN_SPAN = {0x91b93d4d, 0x4e28, 0x57b9, {0xbf, 0xfb, 0x35, 0x66, 0xc2, 0xa3, 0xc2, 0xa1}},
  WN_CANVASES = {0xc00d5e0f, 0x77e3, 0x5c59, {0x8f, 0xcd, 0x86, 0x76, 0x1f, 0x0c, 0x66, 0x07}},
  WN_NAMES = {0xb1e3e0f3, 0x112f, 0x5966, {0x87, 0xdc, 0x78, 0x62, 0xd4, 0xad, 0x50, 0xe5}},
  WN_HINTS = {0x5aa38adc, 0x9874, 0x5e0a, {0x8d, 0x8e, 0x15, 0x74, 0xef, 0xc0, 0xb8, 0x8f}},
  WN_READER = {0x82a4cd9e, 0x435e, 0x5aeb, {0x8c, 0x4f, 0x30, 0x0c, 0xec, 0xe4, 0x5c, 0xae}},
  WN_RENDERS = {0x12a4be6f, 0x6db1, 0x5165, {0xb6, 0x22, 0xd5, 0x7a, 0xb7, 0x82, 0x74, 0x5b}},
  WN_STORIES = {0xdd18519b, 0xd4e4, 0x597d, {0xa0, 0xb7, 0x65, 0x5e, 0xbd, 0xd3, 0x5e, 0xfa}},
  WN_BITMAPS = {0x26e861d9, 0xb080, 0x512b, {0x96, 0xc4, 0x80, 0x05, 0x0e, 0x7e, 0x08, 0xd1}},
  WN_WINDOWS = {0xf0441536, 0xafef, 0x5222, {0x91, 0x8f, 0x32, 0x4a, 0x9b, 0x2d, 0xec, 0x75}},
  WN_STARTS = {0x4e0d09f5, 0x4358, 0x512c, {0xa9, 0x87, 0x50, 0x3b, 0x52, 0x84, 0x8e, 0x95}},
  WN_APPS = {0x9fd96657, 0x5294, 0x5a65, {0xa1, 0xdb, 0x4f, 0xea, 0x14, 0x35, 0x97, 0xda}},
  WN_LAUNCHES = {0xa33e81ef, 0xc665, 0x503b, {0x88, 0x27, 0xd2, 0x7e, 0xf1, 0x72, 0x0a, 0x06}},
  WN_TYPES = {0xa96251f0, 0x2214, 0x5d53, {0x87, 0x46, 0xce, 0x99, 0xa2, 0x59, 0x3c, 0xd7}},
  WN_OBJECTS = {0xb32bdca4, 0x5e52, 0x5b27, {0xbc, 0x5d, 0xd6, 0x6a, 0x1a, 0x26, 0x8c, 0x2a}},
  WN_DAY = {0x5541d8a7, 0x497c, 0x5aa4, {0x86, 0xfc, 0x77, 0x13, 0xad, 0xbf, 0x2a, 0x2c}},
  WN_DOUBLE = {0x2f2d6c29, 0x5473, 0x5f3e, {0x92, 0xe7, 0x96, 0x57, 0x2b, 0xb9, 0x90, 0xe2}},
  WN_VALUES = {0x629bdbc8, 0xd932, 0x4ff4, {0x96, 0xb9, 0x8d, 0x96, 0xc5, 0xc1, 0xe8, 0x58}},
  WN_COLORS = {0x03021be4, 0x5254, 0x4781, {0x81, 0x94, 0x51, 0x68, 0xf7, 0xd0, 0x6d, 0x7b}},
  WN_BYTES = {0x905a0fef, 0xbc53, 0x11df, {0x8c, 0x49, 0x00, 0x1e, 0x4f, 0xc6, 0x86, 0xda}},
  WN_HANDLE = {0xeecdbf0e, 0xbae9, 0x4cb6, {0xa6, 0x8e, 0x95, 0x98, 0xe1, 0xcb, 0x57, 0xbb}},
  WN_CLOSING = {0x2a954d28, 0x7f8b, 0x5479, {0x8c, 0xe9, 0x90, 0x04, 0x24, 0xa0, 0x40, 0x9f}},
  WN_RECOLORED = {0x2dbdba9d, 0x20da, 0x519d, {0x90, 0x78, 0x09, 0xf8, 0x35, 0xbc, 0x5b, 0xc7}},
  WN_UNKNOWN = {0x00000000, 0x0000, 0x0000, {0xc0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46}},
  WN_OBJECT = {0xaf86e2e0, 0xb12d, 0x4c6a, {0x9c, 0x5a, 0xd7, 0xaa, 0x65, 0x10, 0x1e, 0x90}},
  WN_AGILE = {0x94ea2b94, 0xe9cc, 0x49e0, {0xc0, 0xff, 0xee, 0x64, 0xca, 0x8f, 0x5b, 0x90}};
//// WN
/* Calls what a thing has as one of these kinds. `types` begins with that of the thing. */
#define WN(it, kind, place, types, ...) ({ \
  void *as_ = wn_as(it, &(kind)); \
  HRESULT how_ = as_ ? ((HRESULT(STDMETHODCALLTYPE *) types)(*(void ***)as_)[place])(as_, ##__VA_ARGS__) : E_NOINTERFACE; \
  if (as_) WV_CALL(as_, WV_RELEASE)(as_); \
  how_; \
})
#define WN_LET(it) ({ if (it) WV_CALL(it, WV_RELEASE)(it), (it) = 0; })
//// wn_as
static void *wn_as(void *it, const GUID *kind) {
  void *as = 0;
  return it && SUCCEEDED(WV_CALL(it, WV_QUERY, const GUID *, void **)(it, kind, &as)) ? as : 0;
}
//// wn
typedef struct { float x, y; } wn_point;
typedef struct wn_view {
  /* What it is, and what in it holds others, with the row that they stand in. */
  void *ui, *inner, *rows, *skin, *label, *title, *box, *secret, *bar, *back, *scrim;
  /* The rows that it stands in itself. */
  void *in, *scrim_in;
  int kind, tone, many, on, at, x, y;
  bool lines, turned, shaded;
  double was_turn, was_scale, was_shown;
  wchar_t *longest;
  char **words;
} wn_view;
static struct {
  void *app, *provider, *reader, *canvases, *names, *hints, *values, *stories, *colors;
  void *window, *whole, *under, *over, *waits, *waits_in, *under_in, *over_in, *scratch, *said, *said_words;
  HWND frame, bell;
  own_window kept;
  int now[7];
  bool own;
  int64_t frames, before, each;
  _Atomic int done, ended;
  const char *why;
  HRESULT (WINAPI *string)(const wchar_t *, UINT32, void **), (WINAPI *let)(void *), (WINAPI *find)(void *, const GUID *, void **), (WINAPI *make)(void *, void **);
  const wchar_t *(WINAPI *raw)(void *, UINT32 *);
} wn;
//// wn_string
static void *wn_string(const char *words) {
  wchar_t *wide = to_wide(words);
  void *made = 0;
  wn.string(wide, (UINT32)wcslen(wide), &made);
  free(wide);
  return made;
}
//// wn_plain
/* The words that a call gave, as UTF-8, with a line's end as Lidra has it. */
static char *wn_plain(void *given) {
  char *made = from_wide(wn.raw(given, 0)), *to = made;
  for (char *at = made; *at; at++) *to++ = *at == '\r' ? at += at[1] == '\n', '\n' : *at;
  *to = 0;
  wn.let(given);
  return made;
}
//// wn_part
/* What a thing is made with, or a part of it that all share. */
static void *wn_part(const char *name, const GUID *kind) {
  void *called = wn_string(name), *made = 0;
  wn.find(called, kind, &made);
  wn.let(called);
  return made;
}
//// wn_load
/* Makes what these words describe, in the language that Microsoft's controls are
   described in, and gives it as one kind of thing. */
static void *wn_load(const char *words, const GUID *kind) {
  size_t first = strcspn(words, " />");
  text *all = text_put(text_room(strlen(words) + 200), words, first);
  all = text_say(all, " xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation' xmlns:x='http://schemas.microsoft.com/winfx/2006/xaml'");
  all = text_put(text_say(all, words + first), "", 1);
  void *called = wn_string(all->at), *made = 0, *as;
  drop(all);
  WV_CALL(wn.reader, 6, void *, void **)(wn.reader, called, &made);
  wn.let(called);
  as = wn_as(made, kind);
  if (made) WV_CALL(made, WV_RELEASE)(made);
  return as;
}
//// wn_why
static void wn_why(HRESULT how) {
  HRESULT (WINAPI *known)(void **) = (void *)GetProcAddress(GetModuleHandleW(L"combase"), "GetRestrictedErrorInfo");
  void *all = 0;
  wchar_t *first = 0, *second = 0, *third = 0;
  if (known) known(&all);
  if (all) WV_CALL(all, 3, wchar_t **, HRESULT *, wchar_t **, wchar_t **)(all, &first, &how, &second, &third);
  fprintf(stderr, "Windows says: %ls (%08lx)\n", second && *second ? second : first ? first : L"no more is known", (unsigned long)how);
}
//// wn_hearer
/* What the controls call back, with the element that it is about. */
typedef struct wn_hearer {
  const void *const *calls;
  _Atomic long count;
  int id, part;
  void (*does)(struct wn_hearer *, void *from, void *given);
} wn_hearer;
//// wn_hears
static ULONG STDMETHODCALLTYPE wn_keeps(wn_hearer *it) { return ++it->count; }
static ULONG STDMETHODCALLTYPE wn_lets(wn_hearer *it) {
  long left = --it->count;
  if (!left) free(it);
  return left;
}
/* The controls ask everything whether it is one of their own, so a hearer says only that
   any thread may call it, and that it hears what Windows itself asks for by name. */
static HRESULT STDMETHODCALLTYPE wn_hears_as(wn_hearer *it, const GUID *kind, void **to) {
  static const GUID *const own[] = {&WN_UNKNOWN, &WN_AGILE, &WN_CLOSING, &WN_RECOLORED};
  for (int i = 0; i < 4; i++)
    if (!memcmp(kind, own[i], sizeof *kind)) return wn_keeps(it), *to = it, S_OK;
  return *to = 0, E_NOINTERFACE;
}
static HRESULT STDMETHODCALLTYPE wn_hears_it(wn_hearer *it, void *from, void *given) { return it->does(it, from, given), S_OK; }
static const void *const wn_hearer_calls[] = {wn_hears_as, wn_keeps, wn_lets, wn_hears_it};
static wn_hearer *wn_hears(void (*does)(wn_hearer *, void *, void *), int id, int part) {
  wn_hearer *it = room_for(0, sizeof *it, 1, 0);
  *it = (wn_hearer){.calls = wn_hearer_calls, .count = 1, .id = id, .part = part, .does = does};
  return it;
}
static void wn_on(void *what, const GUID *kind, int place, void (*does)(wn_hearer *, void *, void *), int id, int part) {
  wn_hearer *it = wn_hears(does, id, part);
  int64_t mark;
  WN(what, *kind, place, (void *, void *, int64_t *), it, &mark);
  wn_lets(it);
}
//// wn_make
static wn_view *wn_of(nt_made *made) { return made->view; }
static char *wn_words(const text *words) { return words ? strndup(words->at, words->size) : strdup(""); }
/* A part of what was loaded, by the name it has there. */
static void *wn_named(void *whole, const char *name, const GUID *kind) {
  void *called = wn_string(name), *found = 0;
  WN(whole, WN_FRAME, 77, (void *, void *, void **), called, &found);
  wn.let(called);
  void *as = wn_as(found, kind);
  if (found) WV_CALL(found, WV_RELEASE)(found);
  return as;
}
static void wn_writes(void *to, const GUID *kind, int place, const char *words) {
  void *called = wn_string(words);
  WN(to, *kind, place, (void *, void *), called);
  wn.let(called);
}
static char *wn_reads(void *from, const GUID *kind, int place) {
  void *words = 0;
  WN(from, *kind, place, (void *, void **), &words);
  return wn_plain(words);
}
static void wn_name(void *what, const char *words) {
  void *thing = wn_as(what, &WN_THING), *called = wn_string(words);
  if (thing) WV_CALL(wn.names, 32, void *, void *)(wn.names, thing, called), WN_LET(thing);
  wn.let(called);
}
/* Words, or a number, as one of the things that a control may hold. */
static void *wn_boxed(const char *words) {
  void *called = wn_string(words), *made = 0;
  WV_CALL(wn.values, 18, void *, void **)(wn.values, called, &made);
  wn.let(called);
  return made;
}
static void *wn_size(double value) {
  void *made = 0;
  WV_CALL(wn.values, 15, double, void **)(wn.values, value, &made);
  void *as = wn_as(made, &WN_DOUBLE);
  WN_LET(made);
  return as;
}
static void *wn_rows(void *panel) {
  void *rows = 0;
  WN(panel, WN_PANEL, 6, (void *, void **), &rows);
  return rows;
}
static UINT32 wn_count(void *rows) {
  UINT32 count = 0;
  if (rows) WV_CALL(rows, 7, UINT32 *)(rows, &count);
  return count;
}
static void wn_adds(void *rows, void *what) { if (rows && what) WV_CALL(rows, 13, void *)(rows, what); }
static bool wn_place_of(void *rows, void *what, UINT32 *at) {
  bool found = false;
  if (rows && what) WV_CALL(rows, 9, void *, UINT32 *, bool *)(rows, what, at, &found);
  return found;
}
static void wn_out_of(void *rows, void *what) {
  UINT32 at;
  if (wn_place_of(rows, what, &at)) WV_CALL(rows, 12, UINT32)(rows, at);
}
static void wn_shows(void *what, bool on) { WN(what, WN_ELEMENT, 24, (void *, int), !on); }

/* ---- What the person does ---- */

static nt_made *wn_made(int id) {
  tt_el *el = tt_find(nt_now->win, id);
  return el ? el->made : 0;
}
static void wn_pressed(wn_hearer *it, void *from, void *given) { nt_pressed(it->id, 0); }
static void wn_linked(wn_hearer *it, void *from, void *given) { nt_linked(it->id, it->part); }
static void wn_goes_back(wn_hearer *it, void *from, void *given) { nt_back(); }
static void wn_switched(wn_hearer *it, void *from, void *given) {
  tt_el *el = tt_find(nt_now->win, it->id);
  bool on = false;
  if (!el || !el->made) return;
  WN(wn_of(el->made)->box, WN_SWITCH, 6, (void *, bool *), &on);
  if (on != (wn_of(el->made)->on == 1)) wn_of(el->made)->on = on, nt_pressed(it->id, 0);
}
static void wn_takes(int id, nt_made *made) {
  char *words = wn_reads(wn_of(made)->box, wn_of(made)->secret == wn_of(made)->box ? &WN_SECRET : &WN_FIELD, 6);
  nt_typed(id, words);
  free(words);
}
static void wn_typed(wn_hearer *it, void *from, void *given) {
  nt_made *made = wn_made(it->id);
  if (made && (wn_of(made)->secret == wn_of(made)->box) == it->part) wn_takes(it->id, made);
}
/* A field tells of its last letters later than of the key or the focus after them.
   @spec NATIVE-051 */
static void wn_focused(wn_hearer *it, void *from, void *given) {
  nt_made *made = wn_made(it->id);
  if (made && !it->part) wn_takes(it->id, made);
  nt_focused(it->id, it->part);
}
static int wn_key_of(void *given) {
  int key = 0;
  WN(given, WN_KEY, 6, (void *, int *), &key);
  return key;
}
static void wn_entered(wn_hearer *it, void *from, void *given) {
  nt_made *made = wn_made(it->id);
  if (made && wn_key_of(given) == VK_RETURN && !wn_of(made)->lines) wn_takes(it->id, made), nt_entered(it->id);
}
static void wn_slid(wn_hearer *it, void *from, void *given) {
  nt_made *made = wn_made(it->id);
  double value = 0;
  if (made && !wn_of(made)->at && SUCCEEDED(WN(wn_of(made)->box, WN_RANGE, 14, (void *, double *), &value))) nt_slid(it->id, value);
}
static void wn_picked(wn_hearer *it, void *from, void *given) {
  nt_made *made = wn_made(it->id);
  if (!made) return;
  wn_view *own = wn_of(made);
  int at = -1;
  WN(own->box, WN_LIST, 6, (void *, int *), &at);
  if (at < 0 || at >= own->many || at == own->on) return;
  nt_chose(it->id, own->words[at]);
}
/* A tab makes room for its name beside a picture only once it is on the screen. */
static void wn_later(int (*what)(void *), void *given);
static int wn_grown(void *given) { return nt_grown((int)(intptr_t)given), false; }
static void wn_loaded(wn_hearer *it, void *from, void *given) { wn_later(wn_grown, (void *)(intptr_t)it->id); }
static void wn_tabbed(wn_hearer *it, void *from, void *given) {
  nt_made *made = wn_made(it->id);
  void *tab = 0;
  if (!made) return;
  UINT32 at = 0;
  WN(wn_of(made)->box, WN_TABS, 7, (void *, void **), &tab);
  bool found = wn_place_of(wn_of(made)->rows, tab, &at);
  WN_LET(tab);
  if (found && (int)at != wn_of(made)->on) nt_linked(it->id, at);
}
/* A day stands as the middle of it here, so that no change of the clock makes it another. */
static void wn_dated(wn_hearer *it, void *from, void *given) {
  nt_made *made = wn_made(it->id);
  void *day = 0;
  int64_t moment = 0;
  if (!made || wn_of(made)->at) return;
  WN(wn_of(made)->box, WN_PICKER, 6, (void *, void **), &day);
  if (!day) return;
  WN(day, WN_DAY, 6, (void *, int64_t *), &moment);
  WN_LET(day);
  FILETIME file = {(DWORD)moment, (DWORD)(moment >> 32)};
  SYSTEMTIME there, here;
  char words[40];
  if (!FileTimeToSystemTime(&file, &there) || !SystemTimeToTzSpecificLocalTime(0, &there, &here)) return;
  snprintf(words, sizeof words, "%04d-%02d-%02d", here.wYear, here.wMonth, here.wDay);
  nt_chose(it->id, words);
}
static void wn_scrolled(wn_hearer *it, void *from, void *given) {
  nt_made *made = wn_made(it->id);
  double across = 0, down = 0;
  if (!made || wn_of(made)->at) return;
  WN(wn_of(made)->box, WN_SCROLLER, 40, (void *, double *), &across);
  WN(wn_of(made)->box, WN_SCROLLER, 45, (void *, double *), &down);
  if ((int)(across + 0.5) != made->aside || (int)(down + 0.5) != made->scroll) nt_scrolled(it->id, across + 0.5, down + 0.5);
}
static void wn_touched(wn_hearer *it, void *from, void *given) {
  nt_made *made = wn_made(it->id);
  wn_point at = {0};
  void *on = made ? wn_as(wn_of(made)->inner, &WN_ELEMENT) : 0;
  if (on && SUCCEEDED(WN(given, WN_TAP, 9, (void *, void *, wn_point *), on, &at))) nt_touched(it->id, at.x, at.y);
  WN_LET(on);
}
static void wn_moved(wn_hearer *it, void *from, void *given) {
  nt_made *made = wn_made(it->id);
  void *on = made ? wn_as(wn_of(made)->inner, &WN_ELEMENT) : 0, *spot = 0;
  wn_point at = {0};
  if (on && SUCCEEDED(WN(given, WN_POINTER, 11, (void *, void *, void **), on, &spot)) && spot) WV_CALL(spot, 10, wn_point *)(spot, &at), WN_LET(spot), nt_now->pointer = true, nt_now->pointer_x = at.x, nt_now->pointer_y = at.y;
  WN_LET(on);
}
static void wn_left(wn_hearer *it, void *from, void *given) { nt_now->pointer = false; }
static void wn_keyed(wn_hearer *it, void *from, void *given) {
  static const struct { int from, to; } names[] = {{VK_UP, TT_UP}, {VK_DOWN, TT_DOWN}, {VK_LEFT, TT_LEFT}, {VK_RIGHT, TT_RIGHT}, {VK_HOME, TT_HOME}, {VK_END, TT_LAST}, {VK_PRIOR, TT_PAGE_UP}, {VK_NEXT, TT_PAGE_DOWN}, {VK_DELETE, TT_DELETE}, {VK_BACK, TT_BACKSPACE}, {VK_RETURN, TT_ENTER}, {VK_TAB, TT_TAB}, {VK_ESCAPE, TT_ESCAPE}};
  int key = wn_key_of(given), known = key >= VK_F1 && key <= VK_F12 ? TT_F1 + key - VK_F1 : 0;
  bool shift = GetKeyState(VK_SHIFT) < 0, alt = GetKeyState(VK_MENU) < 0, control = GetKeyState(VK_CONTROL) < 0;
  /* Both together write a letter on many keyboards. */
  if (alt && control) return;
  for (int i = 0; i < 13; i++) known = names[i].from == key ? names[i].to : known;
  if (!known && key < 0xff) known = MapVirtualKeyW(key, MAPVK_VK_TO_CHAR) & 0x7fffffff;
  if (known >= 'A' && known <= 'Z') known += 32;
  bool took = known && nt_key(known, (shift ? TT_SHIFT : 0) | (alt ? TT_ALT : 0) | (control ? TT_CONTROL : 0));
  if (!took && (key == VK_ESCAPE || (key == VK_LEFT && alt))) took = nt_back();
  if (took) WN(given, WN_KEY, 9, (void *, bool), true);
}

/* ---- Views ---- */

#define WN_BOX(inside) "<Border RenderTransformOrigin='0.5,0.5'>" inside "</Border>"
#define WN_LABEL(of) "<" of ".Header><TextBlock x:Name='l'/></" of ".Header>"
static const char *wn_shape(int kind) {
  switch (kind) {
    case TT_WORDS: case TT_PROSE: return WN_BOX("<TextBlock x:Name='l' TextWrapping='Wrap'/>");
    case TT_READOUT: return WN_BOX("<StackPanel><TextBlock x:Name='l' TextWrapping='Wrap'/><TextBlock x:Name='t' TextWrapping='Wrap' Style='{StaticResource SubtitleTextBlockStyle}'/></StackPanel>");
    case TT_BUTTON: return "<Button RenderTransformOrigin='0.5,0.5'><TextBlock x:Name='l' TextWrapping='Wrap' TextAlignment='Center'/></Button>";
    case TT_MENU: return "<Button RenderTransformOrigin='0.5,0.5'><StackPanel Orientation='Horizontal'><TextBlock x:Name='l'/><FontIcon Glyph='&#xE70D;' FontSize='10' Margin='8,0,0,0'/></StackPanel></Button>";
    case TT_TILE: return "<Button RenderTransformOrigin='0.5,0.5'><Canvas x:Name='i'/></Button>";
    case TT_TOGGLE: return WN_BOX("<ToggleSwitch x:Name='f' MinWidth='0'><ToggleSwitch.OnContent><TextBlock x:Name='l'/></ToggleSwitch.OnContent><ToggleSwitch.OffContent><TextBlock x:Name='t'/></ToggleSwitch.OffContent></ToggleSwitch>");
    case TT_FIELD: return WN_BOX("<StackPanel><TextBlock x:Name='l' Margin='0,0,0,4'/><TextBox x:Name='f'/><PasswordBox x:Name='p' Visibility='Collapsed'/></StackPanel>");
    case TT_SLIDER: return WN_BOX("<Slider x:Name='f'>" WN_LABEL("Slider") "</Slider>");
    case TT_TABS: return WN_BOX("<SelectorBar x:Name='f'/>");
    case TT_CHOICE: return WN_BOX("<ComboBox x:Name='f' HorizontalAlignment='Stretch'>" WN_LABEL("ComboBox") "</ComboBox>");
    case TT_DAY: return WN_BOX("<CalendarDatePicker x:Name='f' HorizontalAlignment='Stretch'>" WN_LABEL("CalendarDatePicker") "</CalendarDatePicker>");
    case TT_PROGRESS: return WN_BOX("<StackPanel Spacing='8'><TextBlock x:Name='l'/><ProgressBar x:Name='f' Maximum='1'/></StackPanel>");
    case TT_PICTURE: return WN_BOX("<Image x:Name='f' Stretch='UniformToFill'/>");
    case TT_DRAWING: return "<UserControl RenderTransformOrigin='0.5,0.5'><Border x:Name='s'><Canvas x:Name='i' Background='Transparent'/></Border></UserControl>";
    case TT_PAGE: case TT_SHEET: case TT_SCROLL: case TT_FEED: case TT_POPUP: return WN_BOX(
      "<Grid><Grid.RowDefinitions><RowDefinition Height='Auto'/><RowDefinition Height='*'/></Grid.RowDefinitions>"
      "<StackPanel x:Name='b' Orientation='Horizontal' Height='56' Padding='16,0' Spacing='12' Visibility='Collapsed'>"
      "<Button x:Name='k' VerticalAlignment='Center' Background='Transparent' BorderThickness='0'><FontIcon x:Name='g' FontSize='16'/></Button>"
      "<TextBlock x:Name='t' VerticalAlignment='Center' Style='{StaticResource SubtitleTextBlockStyle}'/></StackPanel>"
      "<ScrollViewer x:Name='f' Grid.Row='1' HorizontalScrollMode='Disabled' HorizontalScrollBarVisibility='Disabled' VerticalScrollBarVisibility='Auto'><Canvas x:Name='i' HorizontalAlignment='Left' VerticalAlignment='Top'/></ScrollViewer></Grid>");
    default: return WN_BOX("<Canvas x:Name='i'/>");
  }
}
static void wn_make(nt_made *made) {
  wn_view *it = room_for(0, sizeof *it, 1, 0);
  *it = (wn_view){.kind = made->kind, .on = -1, .ui = wn_load(wn_shape(made->kind), &WN_ELEMENT)};
  made->view = it;
  int id = made->id;
  it->inner = wn_named(it->ui, "i", &WN_FRAME), it->label = wn_named(it->ui, "l", &WN_FRAME), it->title = wn_named(it->ui, "t", &WN_FRAME), it->box = wn_named(it->ui, "f", &WN_FRAME), it->secret = wn_named(it->ui, "p", &WN_FRAME);
  if (it->inner) it->rows = wn_rows(it->inner);
  it->skin = made->kind == TT_DRAWING ? wn_named(it->ui, "s", &WN_FRAME) : wn_as(it->ui, &WN_FRAME);
  switch (made->kind) {
    case TT_BUTTON: case TT_MENU: case TT_TILE: wn_on(it->ui, &WN_PRESSES, 14, wn_pressed, id, 0); break;
    case TT_TOGGLE: wn_on(it->box, &WN_SWITCH, 21, wn_switched, id, 0); break;
    case TT_FIELD:
      wn_on(it->box, &WN_FIELD, 58, wn_typed, id, 0), wn_on(it->secret, &WN_SECRET, 35, wn_typed, id, 1);
      for (int i = 0; i < 2; i++) {
        void *each = i ? it->secret : it->box;
        wn_on(each, &WN_ELEMENT, 132, wn_entered, id, 0), wn_on(each, &WN_ELEMENT, 134, wn_focused, id, 1), wn_on(each, &WN_ELEMENT, 136, wn_focused, id, 0);
      }
      break;
    case TT_SLIDER: wn_on(it->box, &WN_RANGE, 16, wn_slid, id, 0); break;
    case TT_CHOICE: {
      void *items = 0;
      WN(it->box, WN_ITEMS, 8, (void *, void **), &items);
      it->rows = wn_as(items, &WN_OBJECTS);
      WN_LET(items);
      wn_on(it->box, &WN_LIST, 16, wn_picked, id, 0);
      break;
    }
    case TT_TABS: WN(it->box, WN_TABS, 6, (void *, void **), &it->rows), wn_on(it->box, &WN_TABS, 9, wn_tabbed, id, 0), wn_on(it->ui, &WN_FRAME, 61, wn_loaded, id, 0); break;
    case TT_DAY: wn_on(it->box, &WN_PICKER, 44, wn_dated, id, 0); break;
    case TT_DRAWING: wn_on(it->inner, &WN_ELEMENT, 168, wn_touched, id, 0), wn_on(it->inner, &WN_ELEMENT, 154, wn_moved, id, 0), wn_on(it->inner, &WN_ELEMENT, 160, wn_left, id, 0); break;
    case TT_PAGE: case TT_SHEET: case TT_SCROLL: case TT_FEED: case TT_POPUP:
      wn_on(it->box, &WN_SCROLLER, 74, wn_scrolled, id, 0);
      it->bar = wn_named(it->ui, "b", &WN_FRAME), it->back = wn_named(it->ui, "k", &WN_FRAME);
      wn_on(it->back, &WN_PRESSES, 14, wn_goes_back, id, 0);
      wn_name(it->back, made->kind == TT_PAGE ? "Back" : "Close");
      void *sign = wn_named(it->ui, "g", &WN_FRAME);
      wn_writes(sign, &WN_GLYPH, 7, made->kind == TT_PAGE ? "\xee\x9c\xab" : "\xee\x9c\x91");
      WN_LET(sign);
      if (made->kind != TT_SHEET && made->kind != TT_POPUP) break;
      it->scrim = wn_load(made->kind == TT_SHEET ? "<Border Width='20000' Height='20000' Background='#66000000'/>" : "<Border Width='20000' Height='20000' Background='Transparent'/>", &WN_ELEMENT);
      wn_on(it->scrim, &WN_ELEMENT, 152, wn_goes_back, id, 0);
      break;
  }
  /* Only what stands in the window knows how large it is, so it waits there unseen. */
  wn_adds(it->in = wn.waits_in, it->ui);
}
static void wn_gone(nt_made *made) {
  wn_view *it = wn_of(made);
  for (int i = 0; i < made->count; i++) {
    wn_view *one = wn_of(made->in[i]);
    wn_out_of(one->in, one->ui), wn_out_of(one->scrim_in, one->scrim);
    one->in = one->scrim_in = 0;
  }
  wn_out_of(it->in, it->ui), wn_out_of(it->scrim_in, it->scrim);
  for (int i = 0; it->words && i < it->many; i++) free(it->words[i]);
  void *all[] = {it->rows, it->inner, it->label, it->title, it->secret, it->box, it->bar, it->back, it->scrim, it->skin, it->ui};
  for (int i = 0; i < 11; i++) WN_LET(all[i]);
  free(it->words), free(it->longest), free(it);
}
/* The longest stretch that may not be broken, which says how narrow a text can be. */
static void wn_longest(wn_view *it, const char *words, bool anew) {
  wchar_t *all = to_wide(words), *best = all;
  size_t most = 0, size = 0;
  for (wchar_t *at = all;; at++, size++) {
    bool ends = !*at || *at <= ' ' || *at >= 0x2e80;
    if (!ends) continue;
    size_t whole = *at >= 0x2e80 ? size + 1 : size;
    if (whole > most) most = whole, best = at - size;
    if (!*at) break;
    size = -1;
  }
  if (anew || !it->longest || wcslen(it->longest) < most) free(it->longest), it->longest = calloc(most + 1, sizeof *all), memcpy(it->longest, best, most * sizeof *all);
  free(all);
}
/* One more that can be chosen: a tab, or a line of a list. */
static void wn_offers(wn_view *it, const char *words) {
  it->at++;
  if (!words) {
    for (int i = 0; i < it->many; i++) free(it->words[i]);
    it->many = 0, it->on = -1;
    if (it->rows) WV_CALL(it->rows, 15)(it->rows);
  } else {
    it->words = room_for(it->words, sizeof(char *), it->many + 1, 0), it->words[it->many++] = strdup(words);
    /* A list gets the words alone and makes its lines itself. With lines made here, WinUI
       ended the app now and then when somebody chose quickly. @spec NATIVE-052 */
    void *one = it->kind == TT_TABS ? wn_load("<SelectorBarItem/>", &WN_TAB) : wn_boxed(words);
    if (it->kind == TT_TABS) wn_writes(one, &WN_TAB, 7, words);
    wn_adds(it->rows, one);
    WN_LET(one);
  }
  it->at--;
}
/* A day such as 2026-12-26, or none. */
static void wn_day(wn_view *it, const char *words) {
  int year, month, day;
  void *moment = 0, *as = 0;
  if (sscanf(words, "%d-%d-%d", &year, &month, &day) == 3) {
    SYSTEMTIME here = {.wYear = year, .wMonth = month, .wDay = day, .wHour = 12}, there;
    FILETIME file;
    if (TzSpecificLocalTimeToSystemTime(0, &here, &there) && SystemTimeToFileTime(&there, &file)) WV_CALL(wn.values, 21, int64_t, void **)(wn.values, (int64_t)file.dwHighDateTime << 32 | file.dwLowDateTime, &moment);
    as = wn_as(moment, &WN_DAY);
    WN_LET(moment);
  }
  it->at++;
  WN(it->box, WN_PICKER, 7, (void *, void *), as);
  it->at--;
  WN_LET(as);
}
static void wn_says(nt_made *made, char what, text *words) {
  wn_view *it = wn_of(made);
  char *said = wn_words(words);
  if (what == 'h') {
    void *thing = wn_as(it->ui, &WN_THING), *hint = words ? wn_boxed(said) : 0;
    WV_CALL(wn.hints, 14, void *, void *)(wn.hints, thing, hint);
    WN_LET(thing), WN_LET(hint);
  } else if (what == 'c') wn_offers(it, words ? said : 0);
  else if (what == 'd') wn_day(it, said);
  else if (what == 't') {
    if (it->box == it->secret) wn_writes(it->box, &WN_SECRET, 7, said);
    else {
      /* The cursor stays, or goes along with the end. */
      int at = 0;
      char *old = wn_reads(it->box, &WN_FIELD, 6);
      wchar_t *before = to_wide(old), *after = to_wide(said);
      WN(it->box, WN_FIELD, 12, (void *, int *), &at);
      bool end = at >= (int)wcslen(before);
      wn_writes(it->box, &WN_FIELD, 7, said);
      WN(it->box, WN_FIELD, 13, (void *, int), end || at > (int)wcslen(after) ? (int)wcslen(after) : at);
      free(old), free(before), free(after);
    }
  } else if (what == 'w') {
    if (it->kind == TT_PROSE) {
      void *parts = 0, *marks = 0;
      WN(it->label, WN_LETTERS, 28, (void *, void **), &parts), WN(it->label, WN_LETTERS, 62, (void *, void **), &marks);
      if (parts) WV_CALL(parts, 15)(parts);
      if (marks) WV_CALL(marks, 15)(marks);
      WN_LET(parts), WN_LET(marks);
      it->many = 0;
    } else wn_writes(it->title ? it->title : it->label, &WN_LETTERS, 27, said);
    wn_longest(it, said, true);
  } else {
    if (it->label) wn_writes(it->label, &WN_LETTERS, 27, said);
    if (it->kind == TT_TOGGLE) wn_writes(it->title, &WN_LETTERS, 27, said);
    if (it->kind != TT_WORDS && it->kind != TT_READOUT) wn_name(it->box ? it->box : it->ui, said);
    if (it->secret) wn_name(it->secret, said);
  }
  free(said);
}
/* Shows where a view is scrolled to, once it is laid out with all that it holds now. */
static void wn_scrolls(nt_made *made) {
  wn_view *it = wn_of(made);
  void *across = wn_size(made->aside), *down = wn_size(made->scroll);
  bool done;
  it->at++;
  WN(it->ui, WN_ELEMENT, 220, (void *));
  WN(it->box, WN_SCROLLER, 84, (void *, void *, void *, void *, bool, bool *), across, down, 0, true, &done);
  it->at--;
  WN_LET(across), WN_LET(down);
}
static void wn_number(nt_made *made, char what, double value) {
  wn_view *it = wn_of(made);
  it->at++;
  if (what == 'k') it->tone = value;
  else if (what == 'o' && it->kind == TT_TOGGLE) it->on = value, WN(it->box, WN_SWITCH, 7, (void *, bool), value != 0);
  else if (what == 'o' && it->kind == TT_CHOICE) it->on = value, WN(it->box, WN_LIST, 7, (void *, int), (int)value);
  else if (what == 'o' && it->kind == TT_TABS) {
    void *tab = 0;
    it->on = value;
    if (value >= 0 && value < it->many) WV_CALL(it->rows, 6, UINT32, void **)(it->rows, (UINT32)value, &tab);
    WN(it->box, WN_TABS, 8, (void *, void *), tab);
    WN_LET(tab);
  } else if (what == 'i') {
    static const char *const names[] = {"Default", "EmailSmtpAddress", "Number", "TelephoneNumber", "Url", "Password"};
    void *text = wn_named(it->ui, "f", &WN_FRAME);
    WN_LET(it->box);
    it->box = value == 5 ? it->secret : text;
    WV_CALL(it->box, WV_KEEP)(it->box);
    if (value == 5) wn_shows(text, false);
    wn_shows(it->box, true);
    char words[200];
    snprintf(words, sizeof words, "<InputScope><InputScope.Names><InputScopeName NameValue='%s'/></InputScope.Names></InputScope>", names[(int)value]);
    void *keys = value && value != 5 ? wn_load(words, &WN_KEYS) : 0;
    if (keys) WN(it->box, WN_FIELD, 29, (void *, void *), keys);
    WN_LET(keys), WN_LET(text);
  } else if (what == 'n' && it->box != it->secret) {
    it->lines = value > 1;
    WN(it->box, WN_FIELD, 19, (void *, bool), it->lines), WN(it->box, WN_FIELD, 23, (void *, int), it->lines ? 2 : 1);
    WN(it->box, WN_FRAME, 24, (void *, double), it->lines ? 12 + 20 * value : 32);
  } else if (what == 'a') WN(it->box, WN_RANGE, 7, (void *, double), value);
  else if (what == 'z') {
    double least = 0;
    WN(it->box, WN_RANGE, 6, (void *, double *), &least);
    double step = value - least >= 10 ? 1 : (value - least) / 100;
    WN(it->box, WN_RANGE, 9, (void *, double), value), WN(it->box, WN_SLIDER, 9, (void *, double), step), WN(it->box, WN_RANGE, 11, (void *, double), step), WN(it->box, WN_RANGE, 13, (void *, double), step * 10);
  } else if (what == 'v' && it->kind == TT_PROGRESS && value < 0) WN(it->box, WN_PROGRESS, 7, (void *, bool), true);
  else if (what == 'v') {
    if (it->kind == TT_PROGRESS) WN(it->box, WN_PROGRESS, 7, (void *, bool), false);
    WN(it->box, WN_RANGE, 15, (void *, double), value);
  } else if (what == 'b') wn_shows(it->back, value != 0);
  else if (what == 'd') {
    bool across = value > 0, down = value != 1;
    WN(it->box, WN_SCROLLER, 7, (void *, int), across), WN(it->box, WN_SCROLLER, 9, (void *, int), down), WN(it->box, WN_SCROLLER, 25, (void *, int), across), WN(it->box, WN_SCROLLER, 27, (void *, int), down);
  } else if (what == 'y' || what == 'x') wn_scrolls(made);
  it->at--;
}

/* ---- Looks ---- */

/* The colors of a paint. A color may have how much it shows in front. */
static text *wn_paint(text *to, uint32_t from, uint32_t end, double slant) {
  char some[400];
  double turn = (slant - 90) * 3.14159265358979 / 180, x = cos(turn), y = sin(turn), reach = (fabs(x) + fabs(y)) / 2;
  if (from == end) snprintf(some, sizeof some, "<SolidColorBrush Color='#%08X'/>", from);
  else snprintf(some, sizeof some, "<LinearGradientBrush StartPoint='%.4f,%.4f' EndPoint='%.4f,%.4f'><GradientStop Color='#%08X' Offset='0'/><GradientStop Color='#%08X' Offset='1'/></LinearGradientBrush>", 0.5 - x * reach, 0.5 - y * reach, 0.5 + x * reach, 0.5 + y * reach, from, end);
  return text_say(to, some);
}
#define WN_FULL(color) (0xff000000u | (uint32_t)(color))
static text *wn_sets(text *to, const char *name, const char *form, ...) {
  char some[200], value[100];
  va_list given;
  va_start(given, form);
  vsnprintf(value, sizeof value, form, given);
  va_end(given);
  snprintf(some, sizeof some, "<Setter Property='%s' Value='%s'/>", name, value);
  return text_say(to, some);
}
static text *wn_fills(text *to, const char *name, int from, int end, double slant) {
  to = text_say(text_say(text_say(to, "<Setter Property='"), name), "'><Setter.Value>");
  return text_say(wn_paint(to, WN_FULL(from), WN_FULL(end), slant), "</Setter.Value></Setter>");
}
static text *wn_letters(text *to, const nt_look *look) {
  if (look->letter) to = wn_sets(to, "FontSize", "%.1f", look->letter);
  if (look->weight) to = wn_sets(to, "FontWeight", "%d", look->weight);
  return to;
}
static text *wn_edges(text *to, const nt_look *look) {
  if (look->fill >= 0) to = wn_fills(to, "Background", look->fill, look->end, look->slant);
  if (look->edge >= 0) to = wn_sets(wn_fills(to, "BorderBrush", look->edge, look->edge, 0), "BorderThickness", "%d", look->line);
  if (look->corner > 0) to = wn_sets(to, "CornerRadius", "%.1f", look->corner);
  return to;
}
/* Gives a thing a style: whose it is, which one it begins with, and what it sets. */
static void wn_styles(void *what, const char *kind, const char *first, text *sets) {
  char begins[160];
  snprintf(begins, sizeof begins, "<Style TargetType='%s'%s%s%s>", kind, first ? " BasedOn='{StaticResource " : "", first ? first : "", first ? "}'" : "");
  text *all = text_put(text_say(text_put(text_say(text_room(200), begins), sets->at, sets->size), "</Style>"), "", 1);
  void *style = wn_load(all->at, &WN_STYLE);
  WN(what, WN_FRAME, 53, (void *, void *), style);
  WN_LET(style);
  drop(all), drop(sets);
}
/* A button that the app colors itself. The system's own has a color for each of its
   states, and this one lays some of its ink over the app's instead. */
#define WN_BUTTON "<Setter Property='Template'><Setter.Value><ControlTemplate TargetType='Button'>" \
  "<Grid x:Name='Whole' Background='{TemplateBinding Background}' BorderBrush='{TemplateBinding BorderBrush}' BorderThickness='{TemplateBinding BorderThickness}' CornerRadius='{TemplateBinding CornerRadius}'>" \
  "<VisualStateManager.VisualStateGroups><VisualStateGroup x:Name='CommonStates'><VisualState x:Name='Normal'/>" \
  "<VisualState x:Name='PointerOver'><VisualState.Setters><Setter Target='Veil.Opacity' Value='0.08'/></VisualState.Setters></VisualState>" \
  "<VisualState x:Name='Pressed'><VisualState.Setters><Setter Target='Veil.Opacity' Value='0.16'/></VisualState.Setters></VisualState>" \
  "<VisualState x:Name='Disabled'><VisualState.Setters><Setter Target='Whole.Opacity' Value='0.4'/></VisualState.Setters></VisualState>" \
  "</VisualStateGroup></VisualStateManager.VisualStateGroups>" \
  "<ContentPresenter x:Name='ContentPresenter' Content='{TemplateBinding Content}' Foreground='{TemplateBinding Foreground}' Padding='{TemplateBinding Padding}' HorizontalContentAlignment='{TemplateBinding HorizontalContentAlignment}' VerticalContentAlignment='{TemplateBinding VerticalContentAlignment}'/>" \
  "<Border x:Name='Veil' Background='{TemplateBinding Foreground}' Opacity='0' IsHitTestVisible='False'/>" \
  "</Grid></ControlTemplate></Setter.Value></Setter>"
static void wn_wears_button(wn_view *it, const nt_look *look) {
  nt_look now = *look;
  int role = it->tone == 1 ? 3 : it->tone == 3 ? 4 : -1;
  if (wn.own && role >= 0 && now.fill < 0) now.fill = now.end = wn.now[role], now.ink = contrast(wn.now[0], now.fill) > contrast(wn.now[5], now.fill) ? wn.now[0] : wn.now[5];
  bool tile = it->kind == TT_TILE, own = tile || now.fill >= 0 || now.edge >= 0 || now.ink >= 0 || it->tone > 1;
  text *sets = text_room(400);
  if (own) sets = text_say(sets, WN_BUTTON);
  /* What the app leaves open is as the system has it. */
  if (own && now.fill < 0) sets = wn_sets(sets, "Background", it->tone == 3 ? "{ThemeResource SystemFillColorCriticalBrush}" : it->tone == 2 || tile ? "Transparent" : "{ThemeResource ControlFillColorDefaultBrush}");
  if (own && now.ink < 0 && it->tone == 3) sets = wn_sets(sets, "Foreground", "{ThemeResource TextOnAccentFillColorPrimaryBrush}");
  if (own && now.edge < 0) sets = now.fill < 0 && !it->tone && !tile ? wn_sets(sets, "BorderBrush", "{ThemeResource ControlElevationBorderBrush}") : wn_sets(sets, "BorderThickness", "0");
  sets = wn_letters(wn_edges(sets, &now), &now);
  if (now.ink >= 0) sets = wn_fills(sets, "Foreground", now.ink, now.ink, 0);
  if (tile) sets = wn_sets(wn_sets(wn_sets(sets, "Padding", "0"), "HorizontalContentAlignment", "Stretch"), "VerticalContentAlignment", "Stretch");
  else if (now.across || now.down) sets = wn_sets(sets, "Padding", "%d,%d", now.across, now.down);
  wn_styles(it->ui, "Button", own || it->tone != 1 ? "DefaultButtonStyle" : "AccentButtonStyle", sets);
}
/* A box to type or choose in has a color of its own for each of its states, and takes
   the app's under their names. */
static void wn_wears_box(wn_view *it, const nt_look *look) {
  static const char *const states[] = {"", "PointerOver", "Focused", "Pressed"};
  const char *begins = it->kind == TT_FIELD ? "TextControl" : it->kind == TT_CHOICE ? "ComboBox" : "CalendarDatePicker";
  const char *kind = it->kind == TT_CHOICE ? "ComboBox" : it->kind == TT_DAY ? "CalendarDatePicker" : it->box == it->secret ? "PasswordBox" : "TextBox";
  const char *first = it->kind == TT_CHOICE ? "DefaultComboBoxStyle" : it->kind == TT_DAY ? 0 : it->box == it->secret ? "DefaultPasswordBoxStyle" : "DefaultTextBoxStyle";
  const struct { const char *name; int from, end; } each[] = {{"Background", look->fill, look->end}, {it->kind == TT_DAY ? "TextForeground" : "Foreground", look->ink, look->ink}, {"BorderBrush", look->edge, look->edge}};
  char name[120];
  text *all = text_say(text_room(800), "<ResourceDictionary>");
  for (int i = 0; i < 3; i++)
    for (int s = 0; s < 4 && each[i].from >= 0; s++) {
      /* Ink on what the system fills itself is the system's too. */
      if (i == 1 && look->fill < 0) continue;
      snprintf(name, sizeof name, " x:Key='%s%s%s'", begins, each[i].name, states[s]);
      text *one = wn_paint(text_room(200), WN_FULL(each[i].from), WN_FULL(each[i].end), i ? 0 : look->slant);
      size_t head = 0;
      while (one->at[head] != ' ') head++;
      all = text_put(text_say(text_put(all, one->at, head), name), one->at + head, one->size - head);
      drop(one);
    }
  all = text_put(text_say(all, "</ResourceDictionary>"), "", 1);
  void *colors = wn_load(all->at, &WN_LOOKS);
  drop(all);
  WN(it->ui, WN_FRAME, 8, (void *, void *), colors);
  WN_LET(colors);
  text *sets = wn_letters(text_room(100), look);
  if (look->corner > 0) sets = wn_sets(sets, "CornerRadius", "%.1f", look->corner);
  if (look->edge >= 0) sets = wn_sets(sets, "BorderThickness", "%d", look->line);
  if (look->across || look->down) sets = wn_sets(sets, "Padding", "%d,%d", look->across, look->down);
  if (sets->size) wn_styles(it->box, kind, first, sets);
  else drop(sets);
  /* The names are looked up only when the theme changes, so it does so for a moment. */
  int theme = 0;
  WN(it->ui, WN_FRAME, 60, (void *, int *), &theme);
  WN(it->ui, WN_FRAME, 58, (void *, int), theme == 0 ? 2 : 1), WN(it->ui, WN_FRAME, 58, (void *, int), 0);
}
/* Runs a movement: from here to where the thing already stands. */
static void wn_runs(void *what, const nt_look *look, const char *of, double from, double end) {
  if (fabs(from - end) < 0.0001) return;
  char some[200];
  snprintf(some, sizeof some, "<Storyboard FillBehavior='Stop'><DoubleAnimationUsingKeyFrames Storyboard.TargetProperty='%s'>", of);
  text *all = text_say(text_room(3000), some);
  for (int i = 0; i <= 40; i++) snprintf(some, sizeof some, "<LinearDoubleKeyFrame KeyTime='0:0:%.4f' Value='%.4f'/>", look->over * i / 40000.0, from + (end - from) * look->steps[i]), all = text_say(all, some);
  all = text_put(text_say(all, "</DoubleAnimationUsingKeyFrames></Storyboard>"), "", 1);
  void *story = wn_load(all->at, &WN_TIMELINE), *thing = wn_as(what, &WN_THING);
  drop(all);
  if (story && thing) WV_CALL(wn.stories, 12, void *, void *)(wn.stories, story, thing), WN(story, WN_STORY, 9, (void *));
  WN_LET(story), WN_LET(thing);
}
/* Turns, grows and shows a view as it should be, or runs there.
   @spec NATIVE-014 */
static void wn_turns(nt_made *made, const nt_look *look, double from_x, double from_y) {
  wn_view *it = wn_of(made);
  bool runs = look->over > 0 && made->put;
  if (!runs && !it->turned && !look->turn && look->scale == 1 && !from_x && !from_y) return;
  if (!it->turned) it->was_scale = 1;
  it->turned = true;
  char some[200];
  snprintf(some, sizeof some, "<CompositeTransform Rotation='%.3f' ScaleX='%.4f' ScaleY='%.4f'/>", look->turn, look->scale, look->scale);
  void *to = wn_load(some, &WN_TRANSFORM);
  WN(it->ui, WN_ELEMENT, 14, (void *, void *), to);
  WN_LET(to);
  if (runs) {
#define WN_ITS(name) "(UIElement.RenderTransform).(CompositeTransform." name ")"
    wn_runs(it->ui, look, WN_ITS("Rotation"), it->was_turn, look->turn);
    wn_runs(it->ui, look, WN_ITS("ScaleX"), it->was_scale, look->scale), wn_runs(it->ui, look, WN_ITS("ScaleY"), it->was_scale, look->scale);
    wn_runs(it->ui, look, WN_ITS("TranslateX"), from_x, 0), wn_runs(it->ui, look, WN_ITS("TranslateY"), from_y, 0);
  }
  it->was_turn = look->turn, it->was_scale = look->scale;
}
/* @spec NATIVE-010, NATIVE-011, NATIVE-012 */
static void wn_wear(nt_made *made, const nt_look *look) {
  if (made == &nt_now->root) {
    bool own = look->fill >= 0;
    text *paint = text_put(own ? wn_paint(text_room(300), WN_FULL(look->fill), WN_FULL(look->end), look->slant) : text_say(text_room(100), "<SolidColorBrush Color='Transparent'/>"), "", 1);
    void *brush = wn_load(paint->at, &WN_BRUSH);
    WN(wn.under, WN_PANEL, 8, (void *, void *), brush);
    WN_LET(brush);
    drop(paint);
    return;
  }
  wn_view *it = wn_of(made);
  bool button = it->kind == TT_BUTTON || it->kind == TT_MENU || it->kind == TT_TILE, box = it->kind == TT_FIELD || it->kind == TT_CHOICE || it->kind == TT_DAY;
  if (button) wn_wears_button(it, look);
  else if (box) wn_wears_box(it, look);
  else {
    text *sets = wn_edges(text_room(200), look);
    bool leaf = !it->rows || it->kind == TT_TABS || it->kind == TT_DRAWING;
    if (leaf && (look->across || look->down)) sets = wn_sets(sets, "Padding", "%d,%d", look->across, look->down);
    wn_styles(it->skin, "Border", 0, sets);
  }
  if (!button) {
    void *each[] = {it->label, it->title};
    for (int i = 0; i < 2; i++) {
      if (!each[i]) continue;
      text *sets = wn_letters(text_room(200), look);
      if (look->ink >= 0) sets = wn_fills(sets, "Foreground", look->ink, look->ink, 0);
      wn_styles(each[i], "TextBlock", i && it->kind != TT_TOGGLE ? "SubtitleTextBlockStyle" : 0, sets);
    }
  }
  /* What stands in a box is counted from its corner, and not from inside its edge. */
  if (it->inner && it->kind != TT_DRAWING) {
    void *first = 0;
    if (it->kind == TT_TILE) WV_CALL(it->inner, WV_KEEP)(it->inner), first = it->inner;
    else WN(it->ui, WN_BORDER, 18, (void *, void **), &first);
    typedef struct { double left, top, right, bottom; } wn_room;
    WN(first, WN_FRAME, 32, (void *, wn_room), (wn_room){-look->line, -look->line, -look->line, -look->line});
    WN_LET(first);
  }
  if (look->shade || it->shaded) {
    typedef struct { float x, y, z; } wn_height;
    void *shade = look->shade ? wn_load("<ThemeShadow/>", &WN_SHADOW) : 0;
    it->shaded = look->shade;
    WN(it->ui, WN_ELEMENT, 112, (void *, void *), shade), WN(it->ui, WN_ELEMENT, 90, (void *, wn_height), (wn_height){0, 0, look->shade == 2 ? 32 : look->shade ? 8 : 0});
    WN_LET(shade);
  }
  WN(it->ui, WN_ELEMENT, 10, (void *, double), look->shown);
  if (look->over > 0 && made->put) wn_runs(it->ui, look, "Opacity", it->was_shown, look->shown);
  it->was_shown = look->shown;
  wn_turns(made, look, 0, 0);
}
/* One stretch of a text, set after those before it. */
static void wn_phrase(nt_made *made, text *words, const nt_look *look, int link) {
  wn_view *it = wn_of(made);
  void *parts = 0, *run = wn_load("<Run/>", &WN_INLINE);
  char *said = wn_words(words);
  WN(it->label, WN_LETTERS, 28, (void *, void **), &parts);
  wn_writes(run, &WN_RUN, 7, said);
  text *all = text_say(text_room(300), "<Span>");
  if (look) {
    char some[80];
    drop(all), all = text_say(text_room(300), "<Span");
    if (look->ink >= 0) snprintf(some, sizeof some, " Foreground='#%06X'", look->ink), all = text_say(all, some);
    if (look->letter) snprintf(some, sizeof some, " FontSize='%.1f'", look->letter), all = text_say(all, some);
    if (look->weight) snprintf(some, sizeof some, " FontWeight='%d'", look->weight), all = text_say(all, some);
    all = text_say(all, ">");
  }
  all = text_put(text_say(all, link >= 0 ? "<Hyperlink/></Span>" : "</Span>"), "", 1);
  void *span = wn_load(all->at, &WN_INLINE), *in = 0;
  drop(all);
  WN(span, WN_SPAN, 6, (void *, void **), &in);
  if (link >= 0 && in) {
    void *press = 0, *inner = 0;
    WV_CALL(in, 6, UINT32, void **)(in, 0, &press);
    wn_on(press, &WN_LINK, 33, wn_linked, made->id, link);
    WN(press, WN_SPAN, 6, (void *, void **), &inner);
    wn_adds(inner, run);
    WN_LET(inner), WN_LET(press);
  } else wn_adds(in, run);
  wn_adds(parts, span);
  wchar_t *wide = to_wide(said);
  int size = (int)wcslen(wide);
  if (look && look->fill >= 0) {
    char some[160];
    typedef struct { int start, size; } wn_stretch;
    void *marks = 0, *mark, *ranges = 0;
    snprintf(some, sizeof some, "<TextHighlighter Background='#%06X' Foreground='#%06X'/>", look->fill, look->ink >= 0 ? look->ink : 0);
    mark = wn_load(some, &WN_MARKER);
    WN(it->label, WN_LETTERS, 62, (void *, void **), &marks);
    if (mark) WV_CALL(mark, 6, void **)(mark, &ranges);
    if (ranges) WV_CALL(ranges, 13, wn_stretch)(ranges, (wn_stretch){it->many, size});
    wn_adds(marks, mark);
    WN_LET(ranges), WN_LET(marks), WN_LET(mark);
  }
  it->many += size;
  wn_longest(it, said, false);
  free(wide), free(said);
  WN_LET(in), WN_LET(span), WN_LET(run), WN_LET(parts);
}
static void wn_order(nt_made *up, nt_made **in, int count) {
  void *rows = up == &nt_now->root ? wn.under_in : up == &nt_now->over_page ? wn.over_in : wn_of(up)->rows;
  if (!rows) return;
  int wanted = 0;
  void **all = room_for(0, sizeof(void *), 2 * count + 1, 0);
  for (int i = 0; i < count; i++) {
    wn_view *it = wn_of(in[i]);
    if (it->scrim) all[wanted++] = it->scrim;
    all[wanted++] = it->ui;
  }
  for (int at = (int)wn_count(rows) - 1; at >= 0; at--) {
    void *one = 0;
    bool kept = false;
    WV_CALL(rows, 6, UINT32, void **)(rows, at, &one);
    for (int i = 0; i < wanted && !kept; i++) kept = all[i] == one;
    WN_LET(one);
    if (!kept) WV_CALL(rows, 12, UINT32)(rows, at);
  }
  for (int i = 0, at = 0; i < count; i++) {
    wn_view *it = wn_of(in[i]);
    void *each[] = {it->scrim, it->ui}, **stands[] = {&it->scrim_in, &it->in};
    for (int e = 0; e < 2; e++) {
      UINT32 was;
      if (!each[e]) continue;
      if (wn_place_of(rows, each[e], &was)) {
        if (was != (UINT32)at) WN(rows, WN_ORDER, 6, (void *, UINT32, UINT32), was, at);
      } else {
        wn_out_of(*stands[e], each[e]);
        WV_CALL(rows, 11, UINT32, void *)(rows, at, each[e]);
        if (e && (in[i]->scroll || in[i]->aside)) wn_scrolls(in[i]);
      }
      *stands[e] = rows, at++;
    }
  }
  free(all);
}
static wn_point wn_measured(void *what, float wide) {
  wn_point size = {0};
  WN(what, WN_ELEMENT, 210, (void *, wn_point), (wn_point){wide, INFINITY});
  WN(what, WN_ELEMENT, 6, (void *, wn_point *), &size);
  return size;
}
/* @spec NATIVE-005 */
static int wn_room(nt_made *made, char what, int given) {
  if (what == 'b') return 56;
  wn_view *it = wn_of(made);
  const nt_look *look = &made->look;
  if (what == 'n' && it->longest) {
    bool large = it->kind == TT_READOUT;
    void *words = 0;
    wn.string(it->longest, (UINT32)wcslen(it->longest), &words);
    WN(wn.scratch, WN_LETTERS, 27, (void *, void *), words);
    wn.let(words);
    WN(wn.scratch, WN_LETTERS, 7, (void *, double), look->letter ? look->letter : large ? 20 : 14);
    WN(wn.scratch, WN_LETTERS, 11, (void *, uint16_t), look->weight ? look->weight : large ? 600 : 400);
    return (int)ceilf(wn_measured(wn.scratch, INFINITY).x) + 2 * (look->across + look->line);
  }
  WN(it->ui, WN_FRAME, 16, (void *, double), NAN), WN(it->ui, WN_FRAME, 18, (void *, double), NAN);
  wn_point size = wn_measured(it->ui, what == 't' ? given : INFINITY);
  if (made->put) WN(it->ui, WN_FRAME, 16, (void *, double), made->w), WN(it->ui, WN_FRAME, 18, (void *, double), made->h);
  return (int)ceilf(what == 't' ? size.y : size.x);
}
static void wn_place(nt_made *made) {
  wn_view *it = wn_of(made);
  double from_x = it->x - made->x, from_y = it->y - made->y;
  WV_CALL(wn.canvases, 8, void *, double)(wn.canvases, it->ui, made->x), WV_CALL(wn.canvases, 11, void *, double)(wn.canvases, it->ui, made->y);
  WN(it->ui, WN_FRAME, 16, (void *, double), tt_most(made->w, 0)), WN(it->ui, WN_FRAME, 18, (void *, double), tt_most(made->h, 0));
  if (it->bar) wn_shows(it->bar, made->first > 0);
  if (it->bar) WN(it->inner, WN_FRAME, 16, (void *, double), tt_most(made->wide, 0)), WN(it->inner, WN_FRAME, 18, (void *, double), tt_most(made->tall - made->first, 0));
  if (made->put && made->look.over > 0) wn_turns(made, &made->look, from_x, from_y);
  it->x = made->x, it->y = made->y;
}

/* ---- Drawings ---- */

/* The dots of a picture. Windows wants them turned around, and dimmed by what shows through. */
static void *wn_pixels(const unsigned char *at, int wide, int tall) {
  void *makes = wn_part("Microsoft.UI.Xaml.Media.Imaging.WriteableBitmap", &WN_BITMAPS), *made = 0, *dots = 0;
  unsigned char *to = 0;
  if (makes) WV_CALL(makes, 6, int, int, void **)(makes, wide, tall, &made), WN_LET(makes);
  WN(made, WN_PIXELS, 6, (void *, void **), &dots);
  WN(dots, WN_BYTES, 3, (void *, unsigned char **), &to);
  for (int64_t i = 0; to && i < (int64_t)wide * tall * 4; i += 4) {
    int shown = at[i + 3];
    for (int c = 0; c < 3; c++) to[i + 2 - c] = (at[i + c] * shown + 127) / 255;
    to[i + 3] = shown;
  }
  WN_LET(dots);
  WN(made, WN_PIXELS, 7, (void *));
  void *as = wn_as(made, &WN_SOURCE);
  WN_LET(made);
  return as;
}
/* The words of a description that stand between its marks. */
static text *wn_escaped(text *to, const text *words) {
  if (words->size && words->at[0] == '{') to = text_say(to, "{}");
  for (int64_t i = 0; i < words->size; i++) {
    unsigned char one = words->at[i];
    to = one == '<' ? text_say(to, "&lt;") : one == '&' ? text_say(to, "&amp;") : one == '\'' ? text_say(to, "&#39;") : one < ' ' ? text_say(to, " ") : text_put(to, words->at + i, 1);
  }
  return to;
}
/* @spec DRAW-001 */
static void wn_draw(nt_made *made, const nt_sketch *what) {
  static struct { int number; void *pixels; } *known;
  static int known_count;
  wn_view *it = wn_of(made);
  text *all = text_say(text_room(2000), "<Canvas>"), *path = text_room(400);
  double paint[3] = {0};
  int images = 0, shown[200];
  char some[400];
#define WN_SAY(...) (snprintf(some, sizeof some, __VA_ARGS__), some)
  for (const double *at = what->at, *end = at + what->count; at && at < end;)
    switch ((int)*at++) {
      case '(':
        all = text_say(all, WN_SAY("<Canvas><Canvas.RenderTransform><CompositeTransform CenterX='%.2f' CenterY='%.2f' TranslateX='%.2f' TranslateY='%.2f' Rotation='%.3f' ScaleX='%.4f' ScaleY='%.4f'/></Canvas.RenderTransform>", at[0], at[1], at[2], at[3], at[4], at[5], at[5]));
        at += 6;
        break;
      case ')': all = text_say(all, "</Canvas>"); break;
      case 'p': drop(path), path = text_room(400); break;
      case 'm': path = text_say(path, WN_SAY("M%.2f,%.2f ", at[0], at[1])), at += 2; break;
      case 'l': path = text_say(path, WN_SAY("L%.2f,%.2f ", at[0], at[1])), at += 2; break;
      case 'c': path = text_say(path, WN_SAY("C%.2f,%.2f %.2f,%.2f %.2f,%.2f ", at[0], at[1], at[2], at[3], at[4], at[5])), at += 6; break;
      case 'z': path = text_say(path, "Z "); break;
      case 'o': {
        double rx = at[2] / 2, ry = at[3] / 2, y = at[1] + ry;
        path = text_say(path, WN_SAY("M%.2f,%.2f A%.2f,%.2f 0 1 1 %.2f,%.2f A%.2f,%.2f 0 1 1 %.2f,%.2f Z ", at[0], y, rx, ry, at[0] + at[2], y, rx, ry, at[0], y));
        at += 4;
        break;
      }
      case 'r': {
        double r = fmin(at[4], fmin(at[2], at[3]) / 2), x = at[0], y = at[1], w = at[2], h = at[3];
        if (r <= 0) path = text_say(path, WN_SAY("M%.2f,%.2f h%.2f v%.2f h%.2f Z ", x, y, w, h, -w));
        else path = text_say(path, WN_SAY("M%.2f,%.2f h%.2f a%.2f,%.2f 0 0 1 %.2f,%.2f v%.2f a%.2f,%.2f 0 0 1 %.2f,%.2f h%.2f a%.2f,%.2f 0 0 1 %.2f,%.2f v%.2f a%.2f,%.2f 0 0 1 %.2f,%.2f Z ", x + r, y, w - 2 * r, r, r, r, r, h - 2 * r, r, r, -r, r, 2 * r - w, r, r, -r, -r, 2 * r - h, r, r, r, -r));
        at += 5;
        break;
      }
      case 'f': memcpy(paint, at, sizeof paint), at += 3; break;
      case 'g': case 's': {
        bool line = at[-1] == 's';
        all = text_put(text_say(all, "<Path Data='"), path->at, path->size);
        if (line) all = text_say(all, WN_SAY("' StrokeThickness='%.2f' StrokeStartLineCap='Round' StrokeEndLineCap='Round' StrokeLineJoin='Round'><Path.Stroke>", *at++));
        else all = text_say(all, "'><Path.Fill>");
        all = text_say(wn_paint(all, paint[0], paint[1], paint[2]), line ? "</Path.Stroke></Path>" : "</Path.Fill></Path>");
        break;
      }
      case 't': {
        /* Its place is that of the line the letters stand on, and it is anchored in a box
           wide enough for any words. */
        double size = at[4], left = at[3] == TT_MIDDLE ? at[1] - 5000 : at[3] == TT_END ? at[1] - 10000 : at[1];
        all = text_say(all, WN_SAY("<TextBlock Canvas.Left='%.2f' Canvas.Top='%.2f' Width='10000' TextAlignment='%s' FontSize='%.2f' FontWeight='%d' Text='", left, at[2] - size * 1.079, at[3] == TT_MIDDLE ? "Center" : at[3] == TT_END ? "Right" : "Left", size, at[5] ? (int)at[5] : 400));
        all = text_say(wn_escaped(all, what->words[(int)at[0]]), "'><TextBlock.Foreground>");
        all = text_say(wn_paint(all, paint[0], paint[1], paint[2]), "</TextBlock.Foreground></TextBlock>");
        at += 6;
        break;
      }
      case 'i':
        if (images < 200) all = text_say(all, WN_SAY("<Image x:Name='n%d' Canvas.Left='%.2f' Canvas.Top='%.2f' Width='%.2f' Height='%.2f' Stretch='Fill'/>", images, at[1], at[2], fmax(at[3], 0), fmax(at[4], 0))), shown[images++] = at[0];
        at += 5;
        break;
    }
  all = text_put(text_say(all, "</Canvas>"), "", 1);
  void *drawn = wn_load(all->at, &WN_ELEMENT);
  drop(all), drop(path);
  for (int i = 0; i < images; i++) {
    int at = 0;
    while (at < known_count && known[at].number != shown[i]) at++;
    if (at == known_count) {
      const tt_pixels its = packed_pixels(shown[i]);
      known = room_for(known, sizeof *known, ++known_count, 0);
      known[at].number = shown[i], known[at].pixels = its.w ? wn_pixels(its.at, its.w, its.h) : 0;
    }
    void *image = wn_named(drawn, WN_SAY("n%d", i), &WN_FRAME);
    WN(image, WN_IMAGE, 7, (void *, void *), known[at].pixels);
    WN_LET(image);
  }
  if (it->rows) WV_CALL(it->rows, 15)(it->rows);
  wn_adds(it->rows, drawn);
  WN_LET(drawn);
}
static void wn_picture(nt_made *made, const unsigned char *at, int wide, int tall) {
  wn_view *it = wn_of(made);
  if (!wide) return;
  void *pixels = wn_pixels(at, wide, tall);
  if (made->kind == TT_TABS) {
    /* It stands beside the name of the last tab. */
    void *icon = wn_load("<ImageIcon/>", &WN_ICON), *tab = 0;
    WN(icon, WN_PICTURED, 7, (void *, void *), pixels);
    if (it->many) WV_CALL(it->rows, 6, UINT32, void **)(it->rows, it->many - 1, &tab);
    if (tab) WV_CALL(tab, 9, void *)(tab, icon);
    WN_LET(tab), WN_LET(icon);
  } else WN(it->box, WN_IMAGE, 7, (void *, void *), pixels);
  WN_LET(pixels);
}

/* ---- The window ---- */

static void wn_say(text *words) {
  char *plain = wn_words(words);
  wn_writes(wn.said_words, &WN_LETTERS, 27, plain);
  wn_shows(wn.said, words);
  free(plain);
}
static void wn_ended(const char *words) {
  void *said = wn_load("<Grid Padding='24' Background='{ThemeResource SolidBackgroundFillColorBaseBrush}'><TextBlock x:Name='l' TextWrapping='Wrap' VerticalAlignment='Center' IsTextSelectionEnabled='True'/></Grid>", &WN_ELEMENT);
  void *label = wn_named(said, "l", &WN_FRAME);
  wn_writes(label, &WN_LETTERS, 27, words);
  WV_CALL(wn.window, 9, void *)(wn.window, said);
  WN_LET(label), WN_LET(said);
}
static void wn_title(text *words) {
  char *plain = wn_words(words);
  wn_writes(wn.window, &WN_WINDOW, 15, plain);
  free(plain);
}
/* The names under which the system's controls look up their accent, and the ink on it.
   @spec NATIVE-012 */
static void wn_theme(const int *now, bool own) {
  static const char *const fills[] = {"AccentButtonBackground", "ToggleSwitchFillOn", "SliderTrackValueFill", "SliderThumbBackground", "ProgressBarForeground", "SelectorBarItemPillFill", "TextControlBorderBrushFocused"}, *const states[] = {"", "PointerOver", "Pressed"};
  static bool was;
  bool same = !memcmp(wn.now, now, sizeof wn.now);
  memcpy(wn.now, now, sizeof wn.now), wn.own = own;
  if (!own && !was) return;
  if (own && was && same) return;
  was = own;
  text *all = text_say(text_room(3000), "<ResourceDictionary>");
  int ink = contrast(now[0], now[3]) > contrast(now[5], now[3]) ? now[0] : now[5];
  char some[200];
  for (int i = 0; own && i < 7; i++)
    for (int s = 0; s < 3; s++) snprintf(some, sizeof some, "<SolidColorBrush x:Key='%s%s' Color='#%06X' Opacity='%.1f'/>", fills[i], states[s], now[3], 1 - s * 0.1), all = text_say(all, some);
  for (int s = 0; own && s < 3; s++) snprintf(some, sizeof some, "<SolidColorBrush x:Key='AccentButtonForeground%s' Color='#%06X'/><SolidColorBrush x:Key='ToggleSwitchKnobFillOn%s' Color='#%06X'/>", states[s], ink, states[s], ink), all = text_say(all, some);
  all = text_put(text_say(all, "</ResourceDictionary>"), "", 1);
  void *colors = wn_load(all->at, &WN_LOOKS);
  drop(all);
  nt_remake();
  WN(wn.whole, WN_FRAME, 8, (void *, void *), colors);
  WN_LET(colors);
  snprintf(some, sizeof some, "<SolidColorBrush Color='#%06X'/>", now[0]);
  void *paper = own ? wn_load(some, &WN_BRUSH) : 0;
  WN(wn.whole, WN_PANEL, 8, (void *, void *), paper);
  WN_LET(paper);
  /* The rest of the system's colors are those that go with the app's paper. */
  WN(wn.whole, WN_FRAME, 58, (void *, int), !own ? 0 : contrast(now[0], 0) > contrast(now[0], 0xffffff) ? 1 : 2);
}
static void wn_frame(wn_hearer *it, void *from, void *given) {
  LARGE_INTEGER now, each;
  QueryPerformanceCounter(&now), QueryPerformanceFrequency(&each);
  if (wn.before) nt_ticked((double)(now.QuadPart - wn.before) / each.QuadPart);
  wn.before = now.QuadPart;
}
static void wn_frames(bool on) {
  void *renders = wn_part("Microsoft.UI.Xaml.Media.CompositionTarget", &WN_RENDERS);
  wn.before = 0;
  if (renders && on) {
    wn_hearer *it = wn_hears(wn_frame, 0, 0);
    WV_CALL(renders, 6, void *, int64_t *)(renders, it, &wn.frames);
    wn_lets(it);
  } else if (renders) WV_CALL(renders, 7, int64_t)(renders, wn.frames);
  WN_LET(renders);
}
static void wn_hides(bool on) {}
static void wn_later(int (*what)(void *), void *given) { PostMessageW(wn.bell, WM_APP, (WPARAM)what, (LPARAM)given); }
static void wn_sized(wn_hearer *it, void *from, void *given) {
  static const int none[4];
  double wide = 0, tall = 0;
  WN(wn.whole, WN_FRAME, 13, (void *, double *), &wide), WN(wn.whole, WN_FRAME, 14, (void *, double *), &tall);
  if (wide > 0 && tall > 0 && !nt_now->over) nt_roomed(wide, tall, none);
}
/* The colors that the person chose for Windows, where the app has none of its own. */
static int wn_recolors(void *unused) {
  int light[] = {0xf3f3f3, 0xfbfbfb, 0xeeeeee, 0x005fb8, 0xc42b1c, 0x1a1a1a, 0x5f5f5f}, dark[] = {0x202020, 0x2b2b2b, 0x1c1c1c, 0x60cdff, 0xff99a4, 0xffffff, 0xc5c5c5};
  struct { uint8_t shown, red, green, blue; } one = {0};
  bool is_dark = false;
  BOOL moves = true;
  if (wn.colors) {
    if (SUCCEEDED(WV_CALL(wn.colors, 6, int, void *)(wn.colors, 1, &one))) is_dark = one.red > 127;
    if (SUCCEEDED(WV_CALL(wn.colors, 6, int, void *)(wn.colors, 4, &one))) light[3] = one.red << 16 | one.green << 8 | one.blue;
    if (SUCCEEDED(WV_CALL(wn.colors, 6, int, void *)(wn.colors, 7, &one))) dark[3] = one.red << 16 | one.green << 8 | one.blue;
  }
  if (SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, &moves, 0)) nt_now->win->calm = !moves;
  nt_colored(light, dark, is_dark);
  return false;
}
static void wn_recolored(wn_hearer *it, void *from, void *given) { wn_later(wn_recolors, 0); }
/* @spec NATIVE-042 */
static void wn_closed(wn_hearer *it, void *from, void *given) {
  window_stays(wn.frame, &wn.kept);
  nt_closes();
}
/* Fills in the window, and shows it. */
static bool wn_shown(void) {
  void *makes = wn_part("Microsoft.UI.Xaml.Window", &WN_WINDOWS), *inner = 0, *content, *handle;
  if (makes) WV_CALL(makes, 6, void *, void **, void **)(makes, 0, &inner, &wn.window), WN_LET(makes);
  /* The outer one has the system's paper, which an app's own covers. @spec NATIVE-050 */
  content = wn_load("<Grid Background='{ThemeResource SolidBackgroundFillColorBaseBrush}'><Grid x:Name='a'><Canvas x:Name='w' Opacity='0' IsHitTestVisible='False' AutomationProperties.AccessibilityView='Raw'><TextBlock x:Name='m' AutomationProperties.AccessibilityView='Raw'/></Canvas><Canvas x:Name='u'/><Canvas x:Name='o'/>"
    "<Border x:Name='s' Visibility='Collapsed' HorizontalAlignment='Center' VerticalAlignment='Bottom' Margin='16' Padding='16,12' CornerRadius='8' Background='#323232'><TextBlock x:Name='l' Foreground='White' TextWrapping='Wrap' AutomationProperties.LiveSetting='Polite'/></Border></Grid></Grid>", &WN_ELEMENT);
  if (!wn.window || !content) return false;
  wn.whole = wn_named(content, "a", &WN_FRAME), wn.waits = wn_named(content, "w", &WN_FRAME), wn.under = wn_named(content, "u", &WN_FRAME), wn.over = wn_named(content, "o", &WN_FRAME), wn.scratch = wn_named(content, "m", &WN_FRAME), wn.said = wn_named(content, "s", &WN_FRAME), wn.said_words = wn_named(content, "l", &WN_FRAME);
  wn.waits_in = wn_rows(wn.waits), wn.under_in = wn_rows(wn.under), wn.over_in = wn_rows(wn.over);
  WV_CALL(wn.window, 9, void *)(wn.window, content);
  /* While nothing has the focus, keys reach only the outer one. */
  wn_on(content, &WN_ELEMENT, 132, wn_keyed, 0, 0);
  WN_LET(content);
  wn_title(wn.kept.name);
  wn_on(wn.whole, &WN_FRAME, 67, wn_sized, 0, 0), wn_on(wn.window, &WN_WINDOW, 20, wn_closed, 0, 0);
  handle = wn_as(wn.window, &WN_HANDLE);
  if (handle) WV_CALL(handle, 3, HWND *)(handle, &wn.frame), WN_LET(handle);
  window_kept(&wn.kept);
  bool widest = window_stands(wn.frame, &wn.kept);
  WV_CALL(wn.window, 26)(wn.window);
  if (widest) ShowWindow(wn.frame, SW_SHOWMAXIMIZED);
  SetForegroundWindow(wn.frame);
  if (wn.colors) {
    wn_hearer *it = wn_hears(wn_recolored, 0, 0);
    int64_t mark;
    WV_CALL(wn.colors, 7, void *, int64_t *)(wn.colors, it, &mark);
    wn_lets(it);
  }
  wn_recolors(0);
  return true;
}
//// wn_face
/* The program as an app of WinUI 3: a thing with two faces, one that is told when it has
   started, and one that knows the types of Microsoft's controls. */
typedef struct { const void *const *calls; } wn_face;
//// wn_begins
static wn_face wn_launches, wn_types;
static HRESULT STDMETHODCALLTYPE wn_face_as(void *it, const GUID *kind, void **to) {
  static const GUID *const own[] = {&WN_UNKNOWN, &WN_OBJECT, &WN_LAUNCHES, &WN_AGILE};
  for (int i = 0; i < 4; i++)
    if (!memcmp(kind, own[i], sizeof *kind)) return *to = &wn_launches, S_OK;
  if (!memcmp(kind, &WN_TYPES, sizeof *kind)) return *to = &wn_types, S_OK;
  *to = 0;
  return wn.app ? WV_CALL(wn.app, WV_QUERY, const GUID *, void **)(wn.app, kind, to) : E_NOINTERFACE;
}
static HRESULT STDMETHODCALLTYPE wn_face_kinds(void *it, ULONG *count, void **to) { return *count = 0, *to = 0, S_OK; }
static HRESULT STDMETHODCALLTYPE wn_face_name(void *it, void **to) { return *to = 0, S_OK; }
static HRESULT STDMETHODCALLTYPE wn_face_trust(void *it, int *to) { return *to = 0, S_OK; }
typedef struct { void *name; int kind; } wn_type;
static HRESULT STDMETHODCALLTYPE wn_type_of(void *it, wn_type which, void **to) { return *to = 0, wn.provider ? WV_CALL(wn.provider, 6, wn_type, void **)(wn.provider, which, to) : S_OK; }
static HRESULT STDMETHODCALLTYPE wn_type_named(void *it, void *name, void **to) { return *to = 0, wn.provider ? WV_CALL(wn.provider, 7, void *, void **)(wn.provider, name, to) : S_OK; }
static HRESULT STDMETHODCALLTYPE wn_type_names(void *it, UINT32 *count, void **to) { return *count = 0, *to = 0, S_OK; }
static HRESULT STDMETHODCALLTYPE wn_launched(void *it, void *given) {
  static const struct { void **to; const char *name; const GUID *kind; } parts[] = {
    {&wn.reader, "Microsoft.UI.Xaml.Markup.XamlReader", &WN_READER}, {&wn.canvases, "Microsoft.UI.Xaml.Controls.Canvas", &WN_CANVASES}, {&wn.names, "Microsoft.UI.Xaml.Automation.AutomationProperties", &WN_NAMES},
    {&wn.hints, "Microsoft.UI.Xaml.Controls.ToolTipService", &WN_HINTS}, {&wn.values, "Windows.Foundation.PropertyValue", &WN_VALUES}, {&wn.stories, "Microsoft.UI.Xaml.Media.Animation.Storyboard", &WN_STORIES}};
  bool well = true;
  (void)wn_make;
  for (int i = 0; i < 6; i++) well &= (*parts[i].to = wn_part(parts[i].name, parts[i].kind)) != 0;
  void *name = wn_string("Windows.UI.ViewManagement.UISettings"), *settings = 0;
  if (SUCCEEDED(wn.make(name, &settings))) wn.colors = wn_as(settings, &WN_COLORS), WN_LET(settings);
  wn.let(name);
  void *looks = well ? wn_load("<ResourceDictionary><ResourceDictionary.MergedDictionaries><XamlControlsResources/></ResourceDictionary.MergedDictionaries></ResourceDictionary>", &WN_LOOKS) : 0;
  if (looks) WN(wn.app, WN_APP, 7, (void *, void *), looks);
  well = looks && wn_shown();
  WN_LET(looks);
  if (!well) wn_why(E_FAIL);
  wn.done = well ? 1 : -1;
  return S_OK;
}
static const void *const wn_launch_calls[] = {wn_face_as, wv_count, wv_count, wn_face_kinds, wn_face_name, wn_face_trust, wn_launched}, *const wn_type_calls[] = {wn_face_as, wv_count, wv_count, wn_face_kinds, wn_face_name, wn_face_trust, wn_type_of, wn_type_named, wn_type_names};
static wn_face wn_launches = {wn_launch_calls}, wn_types = {wn_type_calls};
static void wn_begins(wn_hearer *it, void *given, void *unused) {
  void *makes = wn_part("Microsoft.UI.Xaml.Application", &WN_APPS), *app = 0, *types = 0;
  if (makes) WV_CALL(makes, 6, void *, void **, void **)(makes, &wn_launches, &wn.app, &app), WN_LET(makes);
  void *name = wn_string("Microsoft.UI.Xaml.XamlTypeInfo.XamlControlsXamlMetaDataProvider");
  if (SUCCEEDED(wn.make(name, &types))) wn.provider = wn_as(types, &WN_TYPES), WN_LET(types);
  wn.let(name);
}
//// wn_thread
/* Has the window from its start to the program's end. Microsoft's files stand beside the
   program, which names them in itself, so nothing has to be installed.
   @spec NATIVE-042, NATIVE-046 */
static void *wn_thread(void *unused) {
  HMODULE base = LoadLibraryW(L"combase");
  HRESULT (WINAPI *begin)(int) = (void *)GetProcAddress(base, "RoInitialize");
  wn.string = (void *)GetProcAddress(base, "WindowsCreateString"), wn.let = (void *)GetProcAddress(base, "WindowsDeleteString"), wn.raw = (void *)GetProcAddress(base, "WindowsGetStringRawBuffer");
  wn.find = (void *)GetProcAddress(base, "RoGetActivationFactory"), wn.make = (void *)GetProcAddress(base, "RoActivateInstance");
  if (begin) begin(0);
  void *starts = 0;
  if (!begin || !LoadLibraryW(L"Microsoft.WindowsAppRuntime.dll") || !(starts = wn_part("Microsoft.UI.Xaml.Application", &WN_STARTS))) {
    wn.why = "This program shows its screen with Microsoft's own controls, and their files are not beside it. Keep the program in the folder that it came in.\n", wn.done = -1;
    return 0;
  }
  HMODULE own = GetModuleHandleW(0);
  RegisterClassExW(&(WNDCLASSEXW){.cbSize = sizeof(WNDCLASSEXW), .lpfnWndProc = wv_bell, .hInstance = own, .lpszClassName = L"LidraBell"});
  wn.bell = CreateWindowExW(0, L"LidraBell", 0, 0, 0, 0, 0, 0, HWND_MESSAGE, 0, own, 0);
  WV_CALL(starts, 7, void *)(starts, wn_hears(wn_begins, 0, 0));
  if (!wn.done) wn.done = -1;
  wn.ended = 1;
  return 0;
}
//// wn_rests
static int wn_stops(void *unused) {
  if (wn.window) WV_CALL(wn.window, 27)(wn.window);
  return false;
}
/* The window closes before the program ends, so that nothing is taken down under it. */
static void wn_rests(void) {
  if (wn.done != 1) return;
  PostMessageW(wn.bell, WM_APP, (WPARAM)wn_stops, 0);
  for (int i = 0; i < 400 && !wn.ended; i++) poll(0, 0, 5);
}
//// open_phone
/* @spec NATIVE-042 */
static void open_phone(T_Crew crew, text *name, T_Option_Network net) {
  pthread_t made;
  if (layer != 5) fputs("This program is for a phone, and this system cannot show it.\n", stderr), exit(1);
  (void)nt_run, (void)wn_make;
  nt.make = wn_make, nt.gone = wn_gone, nt.words = wn_says, nt.number = wn_number, nt.phrase = wn_phrase, nt.wear = wn_wear, nt.order = wn_order, nt.room = wn_room, nt.place = wn_place;
  nt.draw = wn_draw, nt.picture = wn_picture, nt.say = wn_say, nt.title = wn_title, nt.theme = wn_theme, nt.frames = wn_frames, nt.hides = wn_hides, nt.later = wn_later, nt.ended = wn_ended;
  nt_run(crew);
  wn.kept.name = text_of(name->at, name->size);
  if (pthread_create(&made, 0, wn_thread, 0)) raised(&nowhere, "this program could not start another task, because the system allows no more");
  pthread_detach(made);
  while (!wn.done) poll(0, 0, 1);
  if (wn.done < 0) fputs(wn.why ? wn.why : "This program could not start Microsoft's own controls here.\n", stderr), exit(1);
  atexit(wn_rests);
  wv_leaves_console();
  crew->shut = close_phone;
  last_words = phone_last_words;
  nt_hear(nt_now, text_say(text_room(0), "{\"count\":0,\"what\":{\"Hello\":{\"address\":\"\"}}}"));
}
