/* Goes before the C that Porffor makes of JavaScript libraries: what that takes for
   granted and WASI does not have, and what the JavaScript in `compiled.mjs` calls.
   docs/intent/webjs/webjs-design.md */
#include <sys/mman.h>
#include "host.h"
#define _setjmp setjmp
#define _longjmp longjmp
#define tzset() ((void)0)
#define EHOSTDOWN 1001
#define ENODATA 1002
#define ESHUTDOWN 1003
#define ESOCKTNOSUPPORT 1004
struct winsize { unsigned short ws_row, ws_col, ws_xpixel, ws_ypixel; };
#define TIOCGWINSZ 1
#define getppid() 1
#define getuid() 0
#define getgid() 0
#define geteuid() 0
#define getegid() 0
#define madvise(...) 0
#undef MAP_NORESERVE
#define umask(...) 0
/* A promise that fails and that nobody asks about ends nothing. */
#define PORF_IGNORE_UNHANDLED_REJECTIONS

/* New memory of WebAssembly is zero already. The C library would write all of it once more. */
static void *lidra_js_room(size_t size) {
  size_t before = __builtin_wasm_memory_grow(0, (size + 65535) / 65536);
  return before == (size_t)-1 ? MAP_FAILED : (void *)(before * 65536);
}
#define mmap(where, size, ...) lidra_js_room(size)

/* Whether no library runs, and whether its memory should be looked through then. */
static bool lidra_js_between, lidra_js_full;
struct lidra_js_value { double value; uint64_t type; };
static struct lidra_js_value lidra_js_lend(double number, double value, uint64_t type);
static void lidra_js_said(double how, double value, uint64_t type);
static double lidra_js_number;
