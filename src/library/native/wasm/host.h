/* What a program built for WebAssembly has in place of what only a system of its own
   gives: threads, `setjmp`, and a few names for files. */
#pragma once
#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif
#include <errno.h>
#include <limits.h>
#include <poll.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>

/* `setjmp.c` has the other half. */
typedef struct { void *in; unsigned label; struct { void *to; int value; } given; char more[32]; } jmp_buf[1];
int setjmp(jmp_buf) __attribute__((returns_twice));
_Noreturn void longjmp(jmp_buf, int);

#ifdef LIDRA_ALONE
/* One thread, so nobody else can hold a lock. */
typedef struct { char none; } pthread_mutex_t, pthread_rwlock_t, pthread_cond_t, pthread_attr_t, pthread_t;
#define PTHREAD_MUTEX_INITIALIZER {0}
#define PTHREAD_COND_INITIALIZER {0}
#define PTHREAD_RWLOCK_INITIALIZER {0}
#define pthread_mutex_init(it, how) ((void)(it), 0)
#define pthread_mutex_destroy(it) ((void)(it), 0)
#define pthread_mutex_lock(it) ((void)(it), 0)
#define pthread_mutex_unlock(it) ((void)(it), 0)
#define pthread_rwlock_init(it, how) ((void)(it), 0)
#define pthread_rwlock_destroy(it) ((void)(it), 0)
#define pthread_rwlock_rdlock(it) ((void)(it), 0)
#define pthread_rwlock_wrlock(it) ((void)(it), 0)
#define pthread_rwlock_unlock(it) ((void)(it), 0)
#define pthread_cond_init(it, how) ((void)(it), 0)
#define pthread_cond_destroy(it) ((void)(it), 0)
#define pthread_cond_signal(it) ((void)(it), 0)
#define pthread_cond_broadcast(it) ((void)(it), 0)
#define pthread_cond_wait(it, lock) ((void)(it), abort())
#define pthread_cond_timedwait(it, lock, until) ((void)(until), abort())
#define pthread_attr_init(it) ((void)(it))
#define pthread_attr_destroy(it) ((void)(it))
#define pthread_attr_setstacksize(it, size) ((void)(it))
#define pthread_attr_setdetachstate(it, how) ((void)(it))
#define pthread_create(to, how, run, given) EAGAIN
#define pthread_join(it, to) ((void)(it))
#else
#include "tasks.h"
#endif

/* Other programs and doors for others, which there are none of. A program that needs
   them is refused before it is built, so only its tests come near, which use mock ones. */
#include <fcntl.h>
#include <signal.h>
typedef struct { char none; } posix_spawn_file_actions_t, posix_spawnattr_t;
#define posix_spawn_file_actions_init(it) ((void)(it))
#define posix_spawn_file_actions_destroy(it) ((void)(it))
#define posix_spawn_file_actions_adddup2(it, from, to) ((void)(it))
#define posix_spawnattr_init(it) ((void)(it))
#define posix_spawnattr_destroy(it) ((void)(it))
#define posix_spawnattr_setsigmask(it, set) ((void)(it))
#define posix_spawnattr_setsigdefault(it, set) ((void)(it))
#define posix_spawnattr_setflags(it, flags) ((void)(it))
#define posix_spawn(id, path, moves, how, words, environ) ENOSYS
#define posix_spawnp(id, path, moves, how, words, environ) ENOSYS
#define waitpid(id, status, how) (errno = ECHILD, -1)
#define kill(id, what) (errno = ESRCH, -1)
#define pipe(ends) (errno = ENOSYS, -1)
#define dup(file) (errno = ENOSYS, -1)
#define dup2(file, to) (errno = ENOSYS, -1)
#define socketpair(family, kind, how, ends) (errno = ENOSYS, -1)
#define F_DUPFD_CLOEXEC 0
#define socket(family, kind, how) (errno = ENOSYS, -1)
#define bind(line, where, size) (errno = ENOSYS, -1)
#define listen(line, count) (errno = ENOSYS, -1)
#define sigemptyset(set) ((void)(set))
#define sigaddset(set, what) ((void)(set))
#define sigpending(set) ((void)(set))
#define sigismember(set, what) 0
#define pthread_sigmask(how, set, before) ((void)(set))
#define sigwait(set, which) ((void)(which))
#define WNOHANG 1
#define WIFSIGNALED(status) false
#define WIFEXITED(status) true
#define WEXITSTATUS(status) (status)
#define WTERMSIG(status) (status)

/* Every name that a host gives is already without links, and a host lets nothing out of
   its folders. This takes out `.` and `..`, counts from the folder that the program is
   in, and fails for what is not there. */
static inline char *lidra_real_path(const char *path) {
  struct stat there;
  if (stat(path, &there)) return 0;
  size_t size = 0;
  char *made = malloc(strlen(path) + 2);
  if (!made) return 0;
  made[size++] = '/';
  while (*path) {
    size_t part = strcspn(path, "/");
    if (part == 2 && !memcmp(path, "..", 2) && size > 1) {
      while (size > 1 && made[size - 1] != '/') size--;
      if (size > 1) size--;
    } else if (part && !(part < 3 && !memcmp(path, "..", part))) {
      if (size > 1) made[size++] = '/';
      memcpy(made + size, path, part);
      size += part;
    }
    path += part;
    while (*path == '/') path++;
  }
  made[size] = 0;
  return made;
}
#define realpath(path, to) lidra_real_path(path)
#define fchmod(file, mode) ((void)(file), 0)
#define getpid() 1
