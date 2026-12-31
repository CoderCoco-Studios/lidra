/* What gives a static program its memory: mimalloc, and for large blocks the system itself,
   which makes one longer by moving its pages where a copy would take long.
   docs/intent/linux/linux-design.md
   @spec LINUX-013 */
#define _GNU_SOURCE
#include "src/static.c"
#include <errno.h>
#include <stdint.h>
#include <string.h>
#include <sys/mman.h>

/* A large block starts so far into its first page, after its size. mimalloc has such
   places too, and knows its own. */
enum { LARGE = 1 << 20, HEAD = 32, PAGE = 4096 };

static inline size_t *large_head(const void *it) {
  if (((uintptr_t)it & (PAGE - 1)) != HEAD || mi_is_in_heap_region(it)) return 0;
  return (size_t *)((char *)it - HEAD);
}
static size_t with_head(size_t size) { return (size + HEAD + 65535) & ~(size_t)65535; }
static void *no_room(void) { return errno = ENOMEM, (void *)0; }

static void *large(size_t size) {
  if (size > PTRDIFF_MAX - 131072) return no_room();
  size_t *head = mmap(0, with_head(size), PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
  if (head == MAP_FAILED) return no_room();
  *head = with_head(size);
  return (char *)head + HEAD;
}

void *malloc(size_t size) { return size < LARGE ? mi_malloc(size) : large(size); }

void free(void *it) {
  size_t *head = large_head(it);
  if (!head) return mi_free(it);
  int before = errno;
  munmap(head, *head);
  errno = before;
}

void *calloc(size_t count, size_t each) {
  size_t size;
  if (__builtin_mul_overflow(count, each, &size)) return no_room();
  return size < LARGE ? mi_calloc(count, each) : large(size);
}

size_t malloc_usable_size(void *it) {
  size_t *head = large_head(it);
  return head ? *head - HEAD : mi_usable_size(it);
}

void *realloc(void *old, size_t size) {
  size_t *head = old ? large_head(old) : 0;
  if (!head && size < LARGE) return mi_realloc(old, size);
  if (head && size >= LARGE) {
    if (size > PTRDIFF_MAX - 131072) return no_room();
    size_t *moved = mremap(head, *head, with_head(size), MREMAP_MAYMOVE);
    if (moved == MAP_FAILED) return no_room();
    *moved = with_head(size);
    return (char *)moved + HEAD;
  }
  void *made = malloc(size);
  if (!made || !old) return made;
  size_t had = malloc_usable_size(old);
  memcpy(made, old, had < size ? had : size);
  free(old);
  return made;
}

void *memalign(size_t to, size_t size) { return mi_memalign(to, size); }
void *aligned_alloc(size_t to, size_t size) { return mi_aligned_alloc(to, size); }
int posix_memalign(void **made, size_t to, size_t size) { return mi_posix_memalign(made, to, size); }
