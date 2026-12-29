/* Lets a sealed library run functions of the program, which may call that library again
   while it waits. Only a program that needs this has it.
   @spec GLUE-003, GLUE-010 */
#include "sealed.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

struct w2c_lidra;

__attribute__((noreturn)) static void leave(const char *how) {
  snprintf(lidra_now->why, 160, "%s", how);
  longjmp(lidra_now->out, 1);
}

static void *at(uint32_t place, uint64_t size) {
  if (place + size > lidra_now->memory->size) leave("!it reached outside its memory");
  return lidra_now->memory->data + place;
}

/* Has the program run a function, and gives the size of its answer. The message says
   which one, and then whether the library can be told of a failure, and 2 more if it
   cannot end a call itself: then that is done here. */
uint32_t w2c_lidra_call(struct w2c_lidra *it, uint32_t from, uint32_t size) {
  lidra_world *world = lidra_now;
  char *message = malloc(size + 8), *answer = 0;
  int64_t answered = 0;
  if (!message) abort();
  memcpy(message, at(from, size), size);
  world->asking++;
  lidra_now = 0;
  world->ask(message, size, &answer, &answered);
  lidra_now = world;
  world->asking--;
  int64_t how = ((int64_t *)message)[1], well = *(int64_t *)answer;
  bool ends = how == 2 ? well : how == 3 && well == 2;
  free(message);
  if (world->ended[0] || ends) {
    free(answer);
    leave(world->ended[0] ? world->ended : "it was stopped by a function of the program");
  }
  world->reply = answer, world->replied = answered;
  return answered;
}

void w2c_lidra_reply(struct w2c_lidra *it, uint32_t to) {
  memcpy(at(to, lidra_now->replied), lidra_now->reply, lidra_now->replied);
  free(lidra_now->reply);
  lidra_now->reply = 0;
}

void lidra_again(lidra_library *library, const char *name, const char *message, int64_t size, char **answer, int64_t *answered, const char *access, bool (*stop)(void), char why[160]) {
  lidra_world *world = &library->world, *before = lidra_now;
  *answer = 0, *why = 0;
  /* What it was doing is still under way, so it starts afresh only after that. */
  if (world->ended[0]) {
    memcpy(why, world->ended, 160);
    return;
  }
  lidra_floor_here();
  char *whys = world->why;
  bool (*stops)(void) = world->stop;
  jmp_buf out;
  memcpy(&out, &world->out, sizeof out);
  world->why = why, world->stop = stop, world->said = 0;
  lidra_now = world;
  uint32_t deep = wasm_rt_call_stack_depth;
  if (_setjmp(world->out)) {
    wasm_rt_call_stack_depth = deep;
    if (world->said) *answer = world->said, *answered = world->size, world->said = 0, strcpy(why, "?");
    snprintf(world->ended, 160, "%s stopped in a call from inside", name);
  } else lidra_work(library, message, size, answer, answered);
  memcpy(&world->out, &out, sizeof out);
  world->why = whys, world->stop = stops;
  lidra_now = before;
}
