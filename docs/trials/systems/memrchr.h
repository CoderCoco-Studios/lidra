/* What macOS lacks, put before the C that Lidra writes: -include memrchr.h */
#include <string.h>
static void *memrchr(const void *s, int c, size_t n) { const unsigned char *p = s; while (n--) if (p[n] == (unsigned char)c) return (void *)(p + n); return 0; }
