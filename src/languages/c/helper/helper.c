
/* Runs the library for a program that sends messages on files 3 and up. */
#include <pthread.h>
#include <unistd.h>
#include <errno.h>

static bool lidra_move(int way, char *at, int64_t size, bool out) {
  while (size) {
    ssize_t moved = out ? write(way, at, size) : read(way, at, size);
    if (moved < 0 && errno == EINTR) continue;
    if (moved <= 0) return false;
    at += moved, size -= moved;
  }
  return true;
}
#ifdef LIDRA_WATCH
/* What watches this helper sees threads, and not the program that calls. A call that
   begins after another has ended comes after it. Two under way at once do not, and a
   call waits a little so that others begin before it does anything. */
static pthread_mutex_t lidra_seen = PTHREAD_MUTEX_INITIALIZER;
static void lidra_note(void) { pthread_mutex_lock(&lidra_seen), pthread_mutex_unlock(&lidra_seen); }
#else
static void lidra_note(void) {}
#endif
static void *lidra_work(void *which) {
  int way = (int)(intptr_t)which;
  int64_t size;
  while (lidra_move(way, (char *)&size, 8, false)) {
    char *message = malloc(size + 8), *answer = 0;
    if (!message || !lidra_move(way, message, size, false)) break;
    lidra_note();
#ifdef LIDRA_WATCH
    usleep(5000);
#endif
    lidra_entry(message, &answer, &size);
    lidra_note();
    fflush(stdout);
    if (!lidra_move(way, (char *)&size, 8, true) || !lidra_move(way, answer, size, true)) break;
    free(message);
    free(answer);
  }
  /* The program has ended. */
  exit(0);
}
int main(int count, char **words) {
  for (int i = 1; i < atoi(words[1]); i++) {
    pthread_t made;
    pthread_create(&made, 0, lidra_work, (void *)(intptr_t)(3 + i));
  }
  lidra_work((void *)(intptr_t)3);
}
