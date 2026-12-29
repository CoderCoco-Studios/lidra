/* What the host calls to run a task, and where its values and calls stand. */
#include "host.h"

extern char __start_lidra_own[], __stop_lidra_own[];
#define FOR_HOST(name) FROM_PROGRAM(name)

bool lidra_inside;

/* The end of the room for the calls of the task that runs, and 0 for the program
   itself, whose room ends where the memory begins. */
static _Thread_local char *ends;
char *lidra_room_end(void) { return ends; }

FOR_HOST("lidra_own_start") char *lidra_own_start(void) { return __start_lidra_own; }
FOR_HOST("lidra_own_end") char *lidra_own_end(void) { return __stop_lidra_own; }

int pthread_create(pthread_t *to, const pthread_attr_t *how, void *(*run)(void *), void *given) {
  pthread_t it = malloc(sizeof *it);
  char *room = malloc(LIDRA_ROOM);
  if (!it || !room) return free(it), free(room), EAGAIN;
  *it = (struct lidra_thread){.run = run, .given = given, .room = room};
  *to = it;
  lidra_begin(it, (char *)((uintptr_t)(room + LIDRA_ROOM) & ~(uintptr_t)15));
  return 0;
}

FOR_HOST("lidra_run") void lidra_run(pthread_t it) {
  ends = it->room;
  it->run(it->given);
}

/* The host has left the task's room, so it can go. */
FOR_HOST("lidra_over") void lidra_over(pthread_t it) {
  free(it->room);
  it->over = true;
  if (it->alone) free(it);
  else lidra_wake(it, 1);
}

int pthread_detach(pthread_t it) {
  if (it->over) free(it);
  else it->alone = true;
  return 0;
}

int pthread_join(pthread_t it, void **gave) {
  while (!it->over) lidra_wait(it, -1);
  free(it);
  return 0;
}
