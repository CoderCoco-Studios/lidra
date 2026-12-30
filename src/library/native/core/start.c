/* How a program on Linux starts, and what a compiler's own library has, for programs that are
   linked where neither is installed. */
#if defined LIDRA_HELD && defined __linux__
/* What is to run before `main`. Before glibc 2.34 only the program itself knew of it. musl and
   a static program do this themselves, and a static one has its own `_start` too. */
typedef void begins(int, char **, char **);
extern begins *const __init_array_start[] __attribute__((weak, visibility("hidden"))), *const __init_array_end[] __attribute__((weak, visibility("hidden")));
__attribute__((used, visibility("hidden"))) void lidra_begins(int count, char **words, char **settings) {
  for (begins *const *at = __init_array_start; at < __init_array_end; at++) (*at)(count, words, settings);
}
#ifdef __GLIBC__
/* glibc has these by their own names only since 2.33.
   @spec LINUX-021 */
#ifdef __x86_64__
#define STAT_KIND 1
#else
#define STAT_KIND 0
#endif
extern int __xstat(int, const char *, struct stat *), __lxstat(int, const char *, struct stat *), __fxstat(int, int, struct stat *);
int stat(const char *path, struct stat *to) { return __xstat(STAT_KIND, path, to); }
int lstat(const char *path, struct stat *to) { return __lxstat(STAT_KIND, path, to); }
int fstat(int file, struct stat *to) { return __fxstat(STAT_KIND, file, to); }
#endif
#ifdef __x86_64__
__asm__(".weak _start\n.type _start, @function\n_start:\n  xorl %ebp, %ebp\n  movq %rdx, %r9\n  popq %rsi\n  movq %rsp, %rdx\n  andq $-16, %rsp\n"
        "  pushq %rax\n  pushq %rsp\n  xorl %r8d, %r8d\n  leaq lidra_begins(%rip), %rcx\n  leaq main(%rip), %rdi\n  callq *__libc_start_main@GOTPCREL(%rip)\n  hlt\n");
#else
__asm__(".weak _start\n.type _start, %function\n_start:\n  mov x29, #0\n  mov x30, #0\n  mov x5, x0\n  ldr x1, [sp]\n  add x2, sp, #8\n  mov x6, sp\n"
        "  adrp x0, main\n  add x0, x0, :lo12:main\n  adrp x3, lidra_begins\n  add x3, x3, :lo12:lidra_begins\n  mov x4, #0\n  bl __libc_start_main\n  bl abort\n");
#endif
extern int __cxa_atexit(void (*does)(void *), void *with, void *of);
__attribute__((visibility("hidden"))) void *__dso_handle = 0;
__attribute__((weak)) int atexit(void (*does)(void)) { return __cxa_atexit((void (*)(void *))does, 0, 0); }

/* (high * 2^64 + low) / by, where high is less than by. */
static inline uint64_t divided(uint64_t high, uint64_t low, uint64_t by, uint64_t *left) {
#ifdef __x86_64__
  uint64_t times;
  __asm__("divq %4" : "=a"(times), "=d"(*left) : "a"(low), "d"(high), "r"(by) : "cc");
  return times;
#else
  /* Two digits of 32 bits, each guessed from the first digit of `by` and then put right. */
  int up = __builtin_clzll(by);
  by <<= up;
  uint64_t top = by >> 32, rest = (uint32_t)by, times = 0;
  if (up) high = high << up | low >> (64 - up), low <<= up;
  for (int at = 32; at >= 0; at -= 32) {
    uint64_t next = (uint32_t)(low >> at), digit = high / top, over = high % top;
    while (digit >> 32 || digit * rest > (over << 32 | next)) {
      digit--, over += top;
      if (over >> 32) break;
    }
    high = (high << 32 | next) - digit * by;
    times = times << 32 | digit;
  }
  *left = high >> up;
  return times;
#endif
}

typedef unsigned __int128 u128;
typedef __int128 i128;

static u128 parted(u128 n, u128 by, u128 *left) {
  uint64_t high = n >> 64, low = n, by_high = by >> 64, by_low = by, over;
  if (!by_high) {
    uint64_t first = 0;
    if (high >= by_low) first = high / by_low, high %= by_low;
    uint64_t last = divided(high, low, by_low, &over);
    *left = over;
    return (u128)first << 64 | last;
  }
  if (n < by) return *left = n, 0;
  /* Guessed from the first 64 bits of each, which is at most one too many. */
  int up = __builtin_clzll(by_high);
  u128 half = n >> 1;
  uint64_t first = by << up >> 64, times = divided(half >> 64, half, first, &over);
  times = times >> (63 - up);
  if (times) times--;
  n -= by * times;
  if (n >= by) times++, n -= by;
  *left = n;
  return times;
}

u128 __udivti3(u128 n, u128 by) { u128 left; return parted(n, by, &left); }
u128 __umodti3(u128 n, u128 by) { u128 left; return parted(n, by, &left), left; }
i128 __divti3(i128 n, i128 by) {
  u128 left, times = parted(n < 0 ? 0 - (u128)n : (u128)n, by < 0 ? 0 - (u128)by : (u128)by, &left);
  return (n < 0) != (by < 0) ? 0 - times : times;
}
i128 __modti3(i128 n, i128 by) {
  u128 left;
  parted(n < 0 ? 0 - (u128)n : (u128)n, by < 0 ? 0 - (u128)by : (u128)by, &left);
  return n < 0 ? 0 - left : left;
}
#endif
