/* Runs a library for a program that sends messages on files 3 and up, and that the
   library may ask to run functions of the program. What goes to and fro starts with a
   size: of a call and of its answer, or below zero, of what the library asks and of the
   program's reply to that, which both start with the number of the asking.
   @spec GLUE-003, GLUE-005 */
#include <errno.h>
#include <pthread.h>
#include <string.h>
#include <unistd.h>

/* Someone who waits for a reply. */
typedef struct lidra_wait { int64_t number, size; char *reply; struct lidra_wait *next; } lidra_wait;
/* One way to the program: how many calls run on it, who waits, and whether anyone reads. */
static struct { int calls; bool read; lidra_wait *waits; } lidra_ways[4];
static _Thread_local int lidra_own = -1;
static pthread_mutex_t lidra_lock = PTHREAD_MUTEX_INITIALIZER;
static pthread_cond_t lidra_news = PTHREAD_COND_INITIALIZER;

static void lidra_move(int way, void *from, int64_t size, bool out) {
  for (char *at = from; size;) {
    ssize_t moved = out ? write(3 + way, at, size) : read(3 + way, at, size);
    if (moved < 0 && errno == EINTR) continue;
    /* The program has ended. */
    if (moved <= 0) exit(0);
    at += moved, size -= moved;
  }
}

/* Reads one message of a way with the lock held, and lets go of it meanwhile. A call
   is worked on here, and may come from inside another. */
static void lidra_hear(int way) {
  int64_t size, head[2];
  lidra_ways[way].read = true;
  pthread_mutex_unlock(&lidra_lock);
  lidra_move(way, &size, 8, false);
  char *message = malloc((size < 0 ? -size : size) + 8), *answer = 0;
  if (!message) abort();
  lidra_move(way, message, size < 0 ? -size : size, false);
  pthread_mutex_lock(&lidra_lock);
  lidra_ways[way].read = false;
  if (size < 0) {
    memcpy(head, message, 8);
    for (lidra_wait *it = lidra_ways[way].waits; it; it = it->next)
      if (it->number == head[0]) it->reply = message, it->size = -size;
    pthread_cond_broadcast(&lidra_news);
    return;
  }
  lidra_ways[way].calls++;
  pthread_cond_broadcast(&lidra_news);
  pthread_mutex_unlock(&lidra_lock);
  int before = lidra_own;
  lidra_own = way;
  lidra_entry(message, &answer, &size);
  lidra_own = before;
  fflush(stdout);
  free(message);
  pthread_mutex_lock(&lidra_lock);
  lidra_ways[way].calls--;
  lidra_move(way, &size, 8, true);
  lidra_move(way, answer, size, true);
  free(answer);
}

/* Has the program run a function. Asked from a thread of the library's own, that goes
   by any way with a call under way, and waits for one. */
void lidra_ask(const char *message, int64_t size, char **answer, int64_t *answered) {
  static int64_t numbers;
  pthread_mutex_lock(&lidra_lock);
  int way = lidra_own;
  while (way < 0) {
    for (int i = 0; i < 4 && way < 0; i++)
      if (lidra_ways[i].calls) way = i;
    if (way < 0) pthread_cond_wait(&lidra_news, &lidra_lock);
  }
  lidra_wait own = {++numbers, 0, 0, lidra_ways[way].waits};
  lidra_ways[way].waits = &own;
  lidra_move(way, (int64_t[]){-(size + 8), own.number}, 16, true);
  lidra_move(way, (char *)message, size, true);
  while (!own.reply) {
    if (lidra_ways[way].read) pthread_cond_wait(&lidra_news, &lidra_lock);
    else lidra_hear(way);
  }
  for (lidra_wait **it = &lidra_ways[way].waits; *it; it = &(*it)->next)
    if (*it == &own) {
      *it = own.next;
      break;
    }
  pthread_cond_broadcast(&lidra_news);
  pthread_mutex_unlock(&lidra_lock);
  *answered = own.size - 8;
  *answer = own.reply;
  /* What a C library cannot be told of ends it here, as nothing else could. */
  int64_t how = ((const int64_t *)message)[1], well = ((int64_t *)own.reply)[1];
  if (how == 2 ? well : how == 3 && well == 2) fflush(stdout), _exit(1);
  memmove(own.reply, own.reply + 8, *answered);
}

static void *lidra_listen(void *which) {
  int way = (int)(intptr_t)which;
  pthread_mutex_lock(&lidra_lock);
  for (;;) {
    if (lidra_ways[way].read) pthread_cond_wait(&lidra_news, &lidra_lock);
    else lidra_hear(way);
  }
}
int main(int count, char **words) {
  for (int i = 1; i < atoi(words[1]); i++) {
    pthread_t made;
    pthread_create(&made, 0, lidra_listen, (void *)(intptr_t)i);
  }
  lidra_listen(0);
}
