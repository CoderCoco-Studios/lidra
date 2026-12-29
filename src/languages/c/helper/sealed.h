/* A library that was compiled to WebAssembly and is part of this program. */
#include <setjmp.h>
#include <stdbool.h>
#include <stdint.h>
#include "wasm-rt.h"
#ifdef __wasm__
#include "host.h"
#define _setjmp setjmp
#elif defined _WIN32
/* Without a frame, a jump back unwinds nothing on its way. */
#define _setjmp(room) _setjmp(room, 0)
#endif

enum { lidra_most_files = 256 };

/* What a sealed library has of the world. */
struct w2c_wasi__snapshot__preview1 {
  wasm_rt_memory_t *memory;
  const char *name, *access;
  bool (*stop)(void);
  char *why;
  jmp_buf out;
  /* Files by the library's numbers, each one more than the system's. */
  int files[lidra_most_files];
  /* The answer to a call that the library gave up on, with its own words. */
  char *said;
  int64_t size;
  /* Runs a function of the program for the library, how many of them run now, and
     the answer of the last until the library has taken it. */
  void (*ask)(const char *message, int64_t size, char **answer, int64_t *answered);
  int asking;
  char *reply;
  int64_t replied;
  /* How a call from inside such a function ended the library, if one did. */
  char ended[160];
  /* Whether the library said that it waits for itself. */
  bool stuck;
};
/* What it has of Lidra needs no more than its world. */
struct w2c_lidra;
typedef struct w2c_wasi__snapshot__preview1 lidra_world;

typedef struct {
  void *it;
  void (*make)(void *it, lidra_world *world);
  void (*end)(void *it);
  uint32_t (*room)(void *it, uint32_t size);
  void (*drop)(void *it, uint32_t at);
  void (*call)(void *it, uint32_t message, uint32_t answer, uint32_t size);
  wasm_rt_memory_t *memory;
  lidra_world world;
  bool there;
} lidra_library;

void lidra_sealed(lidra_library *library, const char *name, const char *message, int64_t size, char **answer, int64_t *answered, const char *access, bool (*stop)(void), char why[160]);
/* The same while the library waits for a function of the program. */
void lidra_again(lidra_library *library, const char *name, const char *message, int64_t size, char **answer, int64_t *answered, const char *access, bool (*stop)(void), char why[160]);
void lidra_work(lidra_library *library, const char *message, int64_t size, char **answer, int64_t *answered);
void lidra_floor_here(void);
extern _Thread_local lidra_world *lidra_now;
extern _Thread_local char *lidra_floor;
extern _Thread_local int lidra_left;
