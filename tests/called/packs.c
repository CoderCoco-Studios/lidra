/* A program that uses a package which brings a C library along. */
#include "packs.h"
#ifdef MORE
#include "more.h"
#endif
#include <pthread.h>
#include <signal.h>
#include <stdio.h>
#include <sys/resource.h>

static void told(const char *what, packs_error *error) {
  printf("%s: %s%s\n", what, error ? error->message : "worked", error && error->kind == PACKS_BUG ? " [bug]" : "");
  packs_free(error);
}
static int open_now(void) {
  int32_t n = -1;
  packs_free(packs_open(&n));
  return n;
}
/* The library can be called again from here, while its box is open. */
static int32_t doubled(void *with, int32_t size) {
  int32_t inner = 0;
  if (with && size) packs_free(packs_fits(size - 1, doubled, with, &inner));
  if (with && open_now() < 1) return 99;
  return size + inner;
}
static void *many(void *wrong) {
  for (int i = 0; i < 2000; i++) {
    int32_t n = 0;
    packs_error *error = packs_fits(i % 20, doubled, 0, &n);
    if (i % 20 > 10 ? !error || error->kind != PACKS_BUG : error || n != i % 20) *(int *)wrong += 1;
    packs_free(error);
    packs_text *words;
    if (packs_words(i, &words)) *(int *)wrong += 1;
    else packs_free(words);
    
  }
  return 0;
}
int main(void) {
  struct sigaction before, after;
  sigaction(SIGSEGV, 0, &before);
  packs_text *words;
  told("words", packs_words(42, &words));
  printf("%s\n", words->at);
  packs_free(words);
  int32_t n = 0;
  told("fits", packs_fits(4, doubled, 0, &n));
  printf("%d, %d open\n", n, open_now());
  told("too big", packs_fits(11, doubled, 0, &n));
  printf("%d open\n", open_now());
  told("inside itself", packs_fits(3, doubled, &n, &n));
  printf("%d, %d open\n", n, open_now());
  told("broken", packs_broken());
  told("endless", packs_endless(&n));
  told("after", packs_fits(5, doubled, 0, &n));
  int64_t size = 0;
  told("size of", packs_size_of(packs_text_of("box.h"), &size));
  printf("%lld\n", (long long)size);
  int wrong = 0;
  pthread_t all[4];
  many(&wrong);
  struct rusage first, last;
  getrusage(RUSAGE_SELF, &first);
  for (int i = 0; i < 4; i++) pthread_create(&all[i], 0, many, &wrong);
  for (int i = 0; i < 4; i++) pthread_join(all[i], 0);
  for (int i = 0; i < 5; i++) many(&wrong);
  getrusage(RUSAGE_SELF, &last);
  printf("wrong: %d, %d open\n", wrong, open_now());
  printf("more memory: %d\n", last.ru_maxrss > first.ru_maxrss + 8000);
  sigaction(SIGSEGV, 0, &after);
#ifdef MORE
  /* Another package in this program has a copy of the same library. */
  int32_t more = -1;
  told("more", (packs_error *)more_filled(&more));
  printf("%d, %d open\n", more, open_now());
#endif
  printf("signals: %d\n", before.sa_handler != after.sa_handler);
  return 0;
}
