#pragma once
/* Threads as tasks that take turns: each is a call that the page suspends (JSPI). */
#include <time.h>
#include <errno.h>
#include <signal.h>
#include <stdlib.h>
#include <string.h>
#undef _Thread_local
#define _Thread_local __attribute__((section("lidra_own")))
extern char __start_lidra_own[], __stop_lidra_own[];
typedef struct { int held; } pthread_mutex_t; typedef struct { int n; } pthread_cond_t; typedef struct {int n;} pthread_rwlock_t; typedef int pthread_attr_t, pthread_mutexattr_t, pthread_condattr_t;
typedef struct lidra_task { void *(*run)(void *); void *given; int over; char *own; char *stack; } *pthread_t;
#define PTHREAD_MUTEX_INITIALIZER {0}
#define PTHREAD_COND_INITIALIZER {0}
#define PTHREAD_RWLOCK_INITIALIZER {0}
#define IN(n) __attribute__((import_module("lidra"), import_name(n)))
IN("wait") int lidra_wait(void *at, double ms);
IN("wake") void lidra_wake(void *at, int all);
IN("spawn") void lidra_spawn(pthread_t it);
static inline int lidra_rest(void *at, double ms) {
  size_t size = __stop_lidra_own - __start_lidra_own; char *own = malloc(size), *sp;
  memcpy(own, __start_lidra_own, size);
  __asm__ volatile("global.get __stack_pointer\nlocal.set %0" : "=r"(sp));
  int it = lidra_wait(at, ms);
  __asm__ volatile("local.get %0\nglobal.set __stack_pointer" : : "r"(sp));
  memcpy(__start_lidra_own, own, size); free(own); return it;
}
static inline int pthread_mutex_lock(pthread_mutex_t *m) { while (m->held) lidra_rest(m, -1); m->held = 1; return 0; }
static inline int pthread_mutex_unlock(pthread_mutex_t *m) { m->held = 0; lidra_wake(m, 0); return 0; }
#define pthread_mutex_init(m,a) ((m)->held = 0)
#define pthread_mutex_destroy(m) (void)(m)
#define pthread_rwlock_unlock(m) (void)(m)
#define pthread_rwlock_init(m,a) (void)(m)
#define pthread_cond_signal(c) lidra_wake(c, 0)
#define pthread_cond_broadcast(c) lidra_wake(c, 1)
#define pthread_cond_init(m,a) (void)(m)
#define pthread_cond_destroy(m) (void)(m)
static inline int pthread_cond_wait(pthread_cond_t *c, pthread_mutex_t *m) { m->held = 0; lidra_wake(m, 0); lidra_rest(c, -1); return pthread_mutex_lock(m); }
static inline int pthread_cond_timedwait(pthread_cond_t *c, pthread_mutex_t *m, const struct timespec *t) { struct timespec n; clock_gettime(CLOCK_REALTIME, &n); double ms = (t->tv_sec - n.tv_sec) * 1e3 + (t->tv_nsec - n.tv_nsec) / 1e6; m->held = 0; lidra_wake(m, 0); int late = lidra_rest(c, ms < 0 ? 0 : ms); pthread_mutex_lock(m); return late ? ETIMEDOUT : 0; }
static inline int pthread_cond_clockwait(pthread_cond_t *c, pthread_mutex_t *m, clockid_t k, const struct timespec *t) { struct timespec n; clock_gettime(k, &n); double ms = (t->tv_sec - n.tv_sec) * 1e3 + (t->tv_nsec - n.tv_nsec) / 1e6; m->held = 0; lidra_wake(m, 0); int late = lidra_rest(c, ms < 0 ? 0 : ms); pthread_mutex_lock(m); return late ? ETIMEDOUT : 0; }
#define pthread_attr_init(a) (void)(a)
#define pthread_attr_destroy(a) (void)(a)
#define pthread_attr_setstacksize(a,n) (void)(a)
#define pthread_attr_setdetachstate(a,n) (void)(a)
static inline int pthread_create(pthread_t *to, const void *a, void *(*run)(void *), void *given) {
  pthread_t it = *to = calloc(1, sizeof *it); it->run = run; it->given = given;
  size_t size = __stop_lidra_own - __start_lidra_own; static char *fresh; if (!fresh) { fresh = calloc(1, size + 1); extern void lidra_fresh(char *); lidra_fresh(fresh); }
  it->own = malloc(size); memcpy(it->own, fresh, size); it->stack = malloc(1 << 20); lidra_spawn(it); return 0;
}
static inline int pthread_join(pthread_t it, void **r) { while (!it->over) lidra_rest(it, -1); return 0; }
#define pthread_detach(...) 0
#define pthread_self() 0
