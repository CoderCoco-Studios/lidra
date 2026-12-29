/* Threads as tasks that take turns: each is a call that its host suspends while it
   waits, so only one runs at any moment, and it goes on until it waits itself.
   `turns.js` is the host's half.
   @spec WASM-022 */
#pragma once
#include <stddef.h>

#define FROM_HOST(name) __attribute__((import_module("lidra"), import_name(name)))
/* Waits until something wakes this address, or for so many milliseconds if that is not
   below 0. Gives 1 when the time was up. */
FROM_HOST("wait") int lidra_wait(const void *at, double most);
FROM_HOST("wake") void lidra_wake(const void *at, int every);
FROM_HOST("begin") void lidra_begin(void *it, char *top);
/* What the host hands over: how large it is, and the bytes. */
FROM_HOST("size") int lidra_size(void);
FROM_HOST("take") void lidra_take(char *to);
/* The page: draws what it is shown, and gives the next thing that the person did. */
FROM_HOST("open") void lidra_open(const char *name, int size, const char *allows, int many);
FROM_HOST("show") void lidra_show(const char *at, int size);
FROM_HOST("next") int lidra_next(void);
/* Requests, and lines that stay open. Each has a number, and news. */
FROM_HOST("ask") int lidra_ask(const char *where, int size, const char *method, int letters, const char *headers, int many, const char *body, int bytes, int stays);
FROM_HOST("connect") int lidra_connect(const char *where, int size);
FROM_HOST("news") int lidra_news(int of, double most);
FROM_HOST("say") int lidra_say(int of, const char *at, int size);
FROM_HOST("leave") void lidra_leave(int of);
/* JavaScript libraries: a call, its answer if that comes later, one that nobody waits for
   any more, what a function of the program gives, the next such function that no library
   has any more, and a value that the program lets go of. */
FROM_HOST("call") int lidra_call(void *it, const char *line, int size);
FROM_HOST("later") int lidra_later(void *it, double most);
FROM_HOST("forget") void lidra_forget(void *it);
FROM_HOST("back") void lidra_back(const char *line, int size);
FROM_HOST("gone") int lidra_gone(void);
FROM_HOST("drop") void lidra_drop(int number, const char *freed, int size);
#ifdef LIDRA_APART
/* A runtime that is built before its programs is told as it is linked which of these
   they have. */
#define FROM_PROGRAM(name)
#else
#define FROM_PROGRAM(name) __attribute__((export_name(name)))
#endif
/* Whether a library runs a function of the program now. Nothing can wait then: the host
   ends whatever tries to.
   @spec WEBJS-012 */
extern bool lidra_inside;
#define CANNOT_WAIT do { if (lidra_inside) lidra_wait(0, 0); } while (0)

/* Every value of a thread stands in one place, which the host keeps for each task. */
#undef _Thread_local
#define _Thread_local __attribute__((section("lidra_own")))

typedef struct { int held; } pthread_mutex_t;
typedef struct { int readers, writes; } pthread_rwlock_t;
typedef struct { int none; } pthread_cond_t;
typedef int pthread_attr_t;
typedef struct lidra_thread { void *(*run)(void *); void *given; bool over, alone; char *room; } *pthread_t;
#define PTHREAD_MUTEX_INITIALIZER {0}
#define PTHREAD_COND_INITIALIZER {0}
#define PTHREAD_RWLOCK_INITIALIZER {0}
#define PTHREAD_CREATE_DETACHED 1

/* How far the calls of a task may go: its own room, which is less than the program's. */
enum { LIDRA_ROOM = 1 << 20 };
char *lidra_room_end(void);

int pthread_create(pthread_t *to, const pthread_attr_t *how, void *(*run)(void *), void *given);
int pthread_detach(pthread_t it);
int pthread_join(pthread_t it, void **gave);

static inline int pthread_mutex_init(pthread_mutex_t *it, const void *how) { return it->held = 0; }
static inline int pthread_mutex_destroy(pthread_mutex_t *it) { return 0; }
static inline int pthread_mutex_lock(pthread_mutex_t *it) {
  while (it->held) lidra_wait(it, -1);
  it->held = 1;
  return 0;
}
static inline int pthread_mutex_unlock(pthread_mutex_t *it) {
  it->held = 0;
  lidra_wake(it, 0);
  return 0;
}
static inline int pthread_rwlock_init(pthread_rwlock_t *it, const void *how) { return it->readers = it->writes = 0; }
static inline int pthread_rwlock_destroy(pthread_rwlock_t *it) { return 0; }
static inline int pthread_rwlock_rdlock(pthread_rwlock_t *it) {
  while (it->writes) lidra_wait(it, -1);
  it->readers++;
  return 0;
}
static inline int pthread_rwlock_wrlock(pthread_rwlock_t *it) {
  while (it->writes || it->readers) lidra_wait(it, -1);
  it->writes = 1;
  return 0;
}
static inline int pthread_rwlock_unlock(pthread_rwlock_t *it) {
  if (it->writes) it->writes = 0;
  else it->readers--;
  lidra_wake(it, 1);
  return 0;
}
static inline int pthread_cond_init(pthread_cond_t *it, const void *how) { return it->none = 0; }
static inline int pthread_cond_destroy(pthread_cond_t *it) { return 0; }
static inline int pthread_cond_signal(pthread_cond_t *it) { return lidra_wake(it, 0), 0; }
static inline int pthread_cond_broadcast(pthread_cond_t *it) { return lidra_wake(it, 1), 0; }
static inline int pthread_cond_wait(pthread_cond_t *it, pthread_mutex_t *lock) {
  pthread_mutex_unlock(lock);
  lidra_wait(it, -1);
  return pthread_mutex_lock(lock);
}
static inline int pthread_cond_clockwait(pthread_cond_t *it, pthread_mutex_t *lock, clockid_t clock, const struct timespec *until) {
  struct timespec now;
  clock_gettime(clock, &now);
  double left = (until->tv_sec - now.tv_sec) * 1e3 + (until->tv_nsec - now.tv_nsec) / 1e6;
  pthread_mutex_unlock(lock);
  int late = lidra_wait(it, left > 0 ? left : 0);
  pthread_mutex_lock(lock);
  return late ? ETIMEDOUT : 0;
}
static inline int pthread_cond_timedwait(pthread_cond_t *it, pthread_mutex_t *lock, const struct timespec *until) { return pthread_cond_clockwait(it, lock, CLOCK_REALTIME, until); }
#define pthread_attr_init(it) ((void)(it))
#define pthread_attr_destroy(it) ((void)(it))
#define pthread_attr_setstacksize(it, size) ((void)(it))
#define pthread_attr_setdetachstate(it, how) ((void)(it))
