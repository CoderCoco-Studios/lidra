/* Runs libraries that were compiled to WebAssembly and are part of this program.
   Each has memory of its own. What it wants of the system it asks for here, by the
   names that WASI gives, and gets only what its import's access lines list. */
#define _GNU_SOURCE
#define _WIN32_WINNT 0x0a00
#include "sealed.h"
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>
#ifdef __wasm__
#include <sys/random.h>
/* Its host counts no time for one program alone. */
#define CLOCK_PROCESS_CPUTIME_ID CLOCK_MONOTONIC
#define CLOCK_THREAD_CPUTIME_ID CLOCK_MONOTONIC
#elif defined _WIN32
#include <pthread.h>
#else
#include <pthread.h>
#include <signal.h>
#include <sys/mman.h>
#include <sys/random.h>
#endif

typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef uint64_t u64;

#ifdef _WIN32
#include "sealed_on_windows.h"
#else
#include <dirent.h>
#endif

_Thread_local char *lidra_floor;
_Thread_local int lidra_left;
_Thread_local lidra_world *lidra_now;
#define now lidra_now

enum { ticks = 1 << 20 };

/* ---- Ending a call ---- */

__attribute__((noreturn)) static void leave(void) { longjmp(now->out, 1); }

#define LEAVE(...) (snprintf(now->why, 160, __VA_ARGS__), leave())

void lidra_look(void) {
  lidra_left = ticks;
  if (now->stop && now->stop()) LEAVE("%s was stopped", now->name);
}

__attribute__((noreturn)) static void answer_with(const char *name, const char *words, u32 size);
__attribute__((noreturn)) void lidra_trapped(wasm_rt_trap_t code) {
  /* @spec GLUE-013 */
  if (now->stuck) answer_with("Deadlock", "it waits for something that cannot come", 39);
  const char *what = "went wrong";
  switch (code) {
    case WASM_RT_TRAP_OOB: what = "reached outside its memory"; break;
    case WASM_RT_TRAP_UNREACHABLE: what = "gave up"; break;
    case WASM_RT_TRAP_DIV_BY_ZERO: what = "divided by zero"; break;
    case WASM_RT_TRAP_INT_OVERFLOW: what = "made a number too big"; break;
    case WASM_RT_TRAP_INVALID_CONVERSION: what = "made a whole number of what is none"; break;
    case WASM_RT_TRAP_CALL_INDIRECT: what = "called what is no such function"; break;
#if !WASM_RT_MERGED_OOB_AND_EXHAUSTION_TRAPS
    case WASM_RT_TRAP_EXHAUSTION: what = "called itself without end"; break;
#endif
    default: break;
  }
  LEAVE("%s %s", now->name, what);
}

/* Elsewhere each address is checked by itself. */
#if !defined __wasm__ && !defined _WIN32 && !defined LIDRA_PACKED
#define IS_WATCHED
/* The 8 GB from the start of a library's memory are its own, and all but the part
   that it asked for cannot be touched. */
#define REACH ((uint64_t)8 << 30)

static struct sigaction before[2];
static void outside(int which, siginfo_t *about, void *context) {
  uint8_t *at = about->si_addr;
  if (now && now->memory && at >= now->memory->data && at < now->memory->data + REACH) lidra_trapped(WASM_RT_TRAP_OOB);
  /* It is a fault of the program, which now ends as it would have. */
  sigaction(which, &before[which == SIGBUS], 0);
}
static void listen(void) {
  struct sigaction ours = {.sa_sigaction = outside, .sa_flags = SA_SIGINFO | SA_NODEFER | SA_ONSTACK};
  sigaction(SIGSEGV, &ours, &before[0]);
  sigaction(SIGBUS, &ours, &before[1]);
}
#endif

/* ---- Calling ---- */

static char *floor_here(void) {
#ifdef __wasm__
  return 0;
#elif defined _WIN32
  ULONG_PTR low, high;
  GetCurrentThreadStackLimits(&low, &high);
  return (char *)low + (256 << 10);
#elif defined __APPLE__
  return (char *)pthread_get_stackaddr_np(pthread_self()) - pthread_get_stacksize_np(pthread_self()) + (256 << 10);
#else
  pthread_attr_t about;
  void *start = 0;
  size_t size = 0;
  if (!pthread_getattr_np(pthread_self(), &about)) pthread_attr_getstack(&about, &start, &size), pthread_attr_destroy(&about);
  return (char *)start + (256 << 10);
#endif
}
void lidra_floor_here(void) {
  if (!lidra_floor) lidra_floor = floor_here();
}

/* Has the memory of a library where a wrong address is noticed. */
static void ready(void) {
#ifdef IS_WATCHED
  static pthread_once_t once = PTHREAD_ONCE_INIT;
  pthread_once(&once, listen);
#endif
}
static bool has_room(void) {
#ifdef IS_WATCHED
  void *room = mmap(0, REACH, PROT_NONE, MAP_ANONYMOUS | MAP_PRIVATE | MAP_NORESERVE, -1, 0);
  if (room == MAP_FAILED) return false;
  munmap(room, REACH);
#endif
  return true;
}

static void close_all(lidra_world *world) {
  for (int i = 0; i < lidra_most_files; i++)
    if (world->files[i] > 0) close(world->files[i] - 1);
  memset(world->files, 0, sizeof world->files);
}

static void *at(u32 place, u64 size) {
  if (place + size > now->memory->size) lidra_trapped(WASM_RT_TRAP_OOB);
  return now->memory->data + place;
}

/* Has a library work on a message. Gives no answer if that went wrong, and then `why`
   says how, starting with a `!` if it says all there is to say. If it is a `?`, the
   answer has the library's own words for how it ended.
   @spec LIB-002, LIB-003, LIB-010, LIB-022 */
void lidra_sealed(lidra_library *library, const char *name, const char *message, int64_t size, char **answer, int64_t *answered, const char *access, bool (*stop)(void), char why[160]) {
  ready();
  lidra_floor_here();
  uint32_t deep = wasm_rt_call_stack_depth;
  lidra_world *world = now = &library->world;
  world->name = name, world->access = access, world->stop = stop, world->why = why;
  *answer = 0, *why = 0, world->said = 0, world->asking = 0, world->ended[0] = 0, world->stuck = false;
  lidra_left = ticks;
  if (_setjmp(world->out)) {
    wasm_rt_call_stack_depth = deep;
    if (world->said) *answer = world->said, *answered = world->size, strcpy(why, "?");
    if (library->there) library->end(library->it), library->there = false;
    close_all(world);
    world->memory = 0, now = 0;
    return;
  }
  if (!library->there) {
    if (!has_room()) LEAVE("%s found no room for its memory", name);
    world->memory = library->memory;
    library->make(library->it, world);
    library->there = true;
  }
  lidra_work(library, message, size, answer, answered);
  now = 0;
}

/* Gives a library that is ready a message, and takes its answer. */
void lidra_work(lidra_library *library, const char *message, int64_t size, char **answer, int64_t *answered) {
  const char *name = now->name;
  if (size > (int64_t)3 << 30) LEAVE("%s has no room for so much", name);
  u32 place = library->room(library->it, (u32)size + 16);
  if (!place) LEAVE("%s has no room for so much", name);
  u32 back = place + ((u32)size + 7 & ~7u);
  memcpy(at(place, size), message, size);
  library->call(library->it, place, back, back + 8);
  u32 from;
  memcpy(&from, at(back, 4), 4);
  memcpy(answered, at(back + 8, 8), 8);
  void *made = at(from, *answered);
  *answer = malloc(*answered + 1);
  if (!*answer) abort();
  memcpy(*answer, made, *answered);
  library->drop(library->it, from);
  library->drop(library->it, place);
}

/* ---- What a library may ask for ---- */

typedef lidra_world W;
#define WASI(name) w2c_wasi__snapshot__preview1_##name
#define PUT(place, type, value) memcpy(at(place, sizeof(type)), &(type){value}, sizeof(type))

/* Ends a call with a name of at most 8 letters for what went wrong, and words. */
__attribute__((noreturn)) static void answer_with(const char *name, const char *words, u32 size) {
  int64_t whole = (size + 7) & ~7ll;
  int64_t head[4] = {1, strlen(name), 0, 0};
  memcpy(&head[2], name, strlen(name));
  now->size = sizeof head + 8 + whole;
  now->said = calloc(1, now->size + 1);
  if (!now->said) abort();
  memcpy(now->said, head, sizeof head);
  memcpy(now->said + sizeof head, &(int64_t){size}, 8);
  memcpy(now->said + sizeof head + 8, words, size);
  leave();
}
/* A Rust library tells what it panics about, and does not go on.
   @spec RUST-010 */
void w2c_lidra_panicked(struct w2c_lidra *it, u32 words, u32 size) { answer_with("Panic", at(words, size), size); }

/* @spec LIB-014 */
static bool reaches_files(void) { return strstr(now->access, "Files") || strstr(now->access, "everything"); }
static void needs_files(void) {
  if (!reaches_files()) LEAVE("!%s may not reach files here. Its import needs: access Files", now->name);
}

static u32 fault(void) {
  static const struct { int ours; u8 theirs; } all[] = {
    {E2BIG, 1}, {EACCES, 2}, {EAGAIN, 6}, {EBADF, 8}, {EBUSY, 10}, {EDQUOT, 19}, {EEXIST, 20}, {EFBIG, 22}, {EINTR, 27}, {EINVAL, 28}, {EIO, 29}, {EISDIR, 31}, {ELOOP, 32}, {EMFILE, 33}, {EMLINK, 34}, {ENAMETOOLONG, 37}, {ENFILE, 41}, {ENODEV, 43}, {ENOENT, 44}, {ENOMEM, 48}, {ENOSPC, 51}, {ENOSYS, 52}, {ENOTDIR, 54}, {ENOTEMPTY, 55}, {ENOTSUP, 58}, {ENOTTY, 59}, {ENXIO, 60}, {EOVERFLOW, 61}, {EPERM, 63}, {EPIPE, 64}, {EROFS, 69}, {ESPIPE, 70}, {ETXTBSY, 74}, {EXDEV, 75},
  };
  for (size_t i = 0; i < sizeof all / sizeof *all; i++)
    if (all[i].ours == errno) return all[i].theirs;
  return 29;
}
enum { bad_file = 8, is_wrong = 28, no_more = 33, is_missing = 52 };
#define TRY(what) ((what) < 0 ? fault() : 0)

/* The first files are what C starts with, and the folders that paths start from. */
enum { root = 3, here = 4, first = 5 };
static int file(u32 it) { return it < lidra_most_files ? now->files[it] - 1 : -1; }
static int folder(u32 it) {
  needs_files();
  if (it == here) return AT_FDCWD;
  if (it != root) return file(it);
  static int opened = -1;
  if (opened < 0) opened = open("/", O_RDONLY | O_DIRECTORY | O_CLOEXEC);
  return opened;
}
#define FILE_OF(it) \
  int own = file(it); \
  if (own < 0) return bad_file

typedef struct { char at[PATH_MAX]; } path;
static path path_at(u32 place, u32 size) {
  path made;
  if (size >= sizeof made.at) size = sizeof made.at - 1;
  memcpy(made.at, at(place, size), size);
  made.at[size] = 0;
  if (!size) strcpy(made.at, ".");
  return made;
}

u32 WASI(args_get)(W *w, u32 a, u32 b) { return 0; }
u32 WASI(args_sizes_get)(W *w, u32 count, u32 size) { return PUT(count, u32, 0), PUT(size, u32, 0), 0; }
/* The folder that the program runs in, which Go has no other way to learn, is all that
   a library is told. */
static const char *stands_in(void) {
  static _Thread_local char made[PATH_MAX + 4] = "PWD=";
  return reaches_files() && getcwd(made + 4, PATH_MAX) ? made : 0;
}
u32 WASI(environ_get)(W *w, u32 list, u32 room) {
  const char *it = stands_in();
  if (it) PUT(list, u32, room), strcpy(at(room, strlen(it) + 1), it);
  return 0;
}
u32 WASI(environ_sizes_get)(W *w, u32 count, u32 size) {
  const char *it = stands_in();
  return PUT(count, u32, it != 0), PUT(size, u32, it ? strlen(it) + 1 : 0), 0;
}

static clockid_t clock_of(u32 it) { return it == 0 ? CLOCK_REALTIME : it == 1 ? CLOCK_MONOTONIC : it == 2 ? CLOCK_PROCESS_CPUTIME_ID : CLOCK_THREAD_CPUTIME_ID; }
static u64 nanoseconds(struct timespec it) { return (u64)it.tv_sec * 1000000000 + it.tv_nsec; }
u32 WASI(clock_res_get)(W *w, u32 which, u32 out) {
  struct timespec it;
  if (clock_getres(clock_of(which), &it)) return is_wrong;
  return PUT(out, u64, nanoseconds(it)), 0;
}
u32 WASI(clock_time_get)(W *w, u32 which, u64 how, u32 out) {
  struct timespec it;
  if (clock_gettime(clock_of(which), &it)) return is_wrong;
  return PUT(out, u64, nanoseconds(it)), 0;
}
u32 WASI(random_get)(W *w, u32 place, u32 size) {
  for (u32 done = 0; done < size; done += 256)
    if (getentropy((char *)at(place, size) + done, size - done < 256 ? size - done : 256)) return fault();
  return 0;
}
u32 WASI(sched_yield)(W *w) { return 0; }
void WASI(proc_exit)(W *w, u32 code) {
  LEAVE("%s ended itself with exit code %u", now->name, code);
}
u32 WASI(proc_raise)(W *w, u32 which) { LEAVE("%s gave up", now->name); }

/* Waits, and ends the call when it is to stop. */
u32 WASI(poll_oneoff)(W *w, u32 asked, u32 out, u32 count, u32 told) {
  if (!count) return is_wrong;
  u64 least = UINT64_MAX;
  bool ready = false;
  for (u32 i = 0; i < count; i++) {
    const u8 *it = at(asked + 48 * i, 48);
    if (it[8]) {
      ready = true;
      continue;
    }
    u32 which;
    u64 until;
    u16 how;
    memcpy(&which, it + 16, 4), memcpy(&until, it + 24, 8), memcpy(&how, it + 40, 2);
    if (how & 1) {
      struct timespec is;
      clock_gettime(clock_of(which), &is);
      until = until > nanoseconds(is) ? until - nanoseconds(is) : 0;
    }
    if (until < least) least = until;
  }
  struct timespec from, is;
  clock_gettime(CLOCK_MONOTONIC, &from);
  for (u64 gone = 0; !ready && gone < least;) {
    u64 rest = least - gone;
    if (rest > 10000000) rest = 10000000;
    nanosleep(&(struct timespec){0, rest}, 0);
    lidra_look();
    clock_gettime(CLOCK_MONOTONIC, &is);
    gone = nanoseconds(is) - nanoseconds(from);
  }
  u32 made = 0;
  for (u32 i = 0; i < count; i++) {
    const u8 *it = at(asked + 48 * i, 48);
    u64 due = 0;
    if (!it[8]) memcpy(&due, it + 24, 8);
    if (it[8] ? !ready : ready || (due != least && count > 1 && due > least)) continue;
    u8 event[32] = {0};
    memcpy(event, it, 8);
    event[10] = it[8];
    memcpy(at(out + 32 * made++, 32), event, 32);
  }
  return PUT(told, u32, made), 0;
}

/* ---- Files ---- */

static u8 kind_of(mode_t mode) { return S_ISREG(mode) ? 4 : S_ISDIR(mode) ? 3 : S_ISLNK(mode) ? 7 : S_ISCHR(mode) ? 2 : S_ISBLK(mode) ? 1 : S_ISSOCK(mode) ? 6 : 0; }
#ifdef __APPLE__
#define st_atim st_atimespec
#define st_mtim st_mtimespec
#define st_ctim st_ctimespec
#endif
static void put_about(u32 out, const struct stat *it) {
  u64 all[8] = {it->st_dev, it->st_ino, 0, it->st_nlink, it->st_size, nanoseconds(it->st_atim), nanoseconds(it->st_mtim), nanoseconds(it->st_ctim)};
  *(u8 *)&all[2] = kind_of(it->st_mode);
  memcpy(at(out, sizeof all), all, sizeof all);
}
static void times(struct timespec to[2], u64 used, u64 changed, u32 how) {
  to[0] = (struct timespec){used / 1000000000, how & 2 ? UTIME_NOW : how & 1 ? used % 1000000000 : UTIME_OMIT};
  to[1] = (struct timespec){changed / 1000000000, how & 8 ? UTIME_NOW : how & 4 ? changed % 1000000000 : UTIME_OMIT};
}

/* Moves bytes between a file and the pieces that a library lists. */
static u32 move(int own, u32 list, u32 count, int64_t from, u32 told, bool out) {
  u64 all = 0;
  for (u32 i = 0; i < count; i++) {
    u32 piece[2];
    memcpy(piece, at(list + 8 * i, 8), 8);
    void *place = at(piece[0], piece[1]);
    if (!piece[1]) continue;
    /* Go says so when nothing in it can go on, and then ends. */
    if (out && own == 2 && piece[1] >= 24 && !memcmp(place, "all goroutines are aslee", 24)) now->stuck = true;
    ssize_t moved = out ? from < 0 ? write(own, place, piece[1]) : pwrite(own, place, piece[1], from + all) : from < 0 ? read(own, place, piece[1]) : pread(own, place, piece[1], from + all);
    if (moved < 0 && errno == EINTR) {
      i--;
      continue;
    }
    if (moved < 0 && !all) return fault();
    if (moved > 0) all += moved;
    if (moved < (ssize_t)piece[1]) break;
  }
  return PUT(told, u32, (u32)all), 0;
}
u32 WASI(fd_write)(W *w, u32 it, u32 list, u32 count, u32 told) {
  /* What it prints goes to the program's errors, since its output is its own. */
  int own = it == 1 || it == 2 ? 2 : file(it);
  return own < 0 ? bad_file : move(own, list, count, -1, told, true);
}
u32 WASI(fd_read)(W *w, u32 it, u32 list, u32 count, u32 told) {
  if (!it) return PUT(told, u32, 0), 0;
  FILE_OF(it);
  return move(own, list, count, -1, told, false);
}
u32 WASI(fd_pwrite)(W *w, u32 it, u32 list, u32 count, u64 from, u32 told) {
  FILE_OF(it);
  return move(own, list, count, from, told, true);
}
u32 WASI(fd_pread)(W *w, u32 it, u32 list, u32 count, u64 from, u32 told) {
  FILE_OF(it);
  return move(own, list, count, from, told, false);
}
u32 WASI(fd_close)(W *w, u32 it) {
  if (it < first) return 0;
  FILE_OF(it);
  now->files[it] = 0;
  return TRY(close(own));
}
u32 WASI(fd_seek)(W *w, u32 it, u64 by, u32 how, u32 told) {
  if (it < root) return 70;
  FILE_OF(it);
  off_t made = lseek(own, (int64_t)by, how == 0 ? SEEK_SET : how == 1 ? SEEK_CUR : SEEK_END);
  return made < 0 ? fault() : (PUT(told, u64, made), 0);
}
u32 WASI(fd_tell)(W *w, u32 it, u32 told) { return WASI(fd_seek)(w, it, 0, 1, told); }
u32 WASI(fd_sync)(W *w, u32 it) {
  FILE_OF(it);
  return TRY(fsync(own));
}
u32 WASI(fd_datasync)(W *w, u32 it) { return WASI(fd_sync)(w, it); }
u32 WASI(fd_advise)(W *w, u32 it, u64 from, u64 size, u32 how) { return 0; }
u32 WASI(fd_allocate)(W *w, u32 it, u64 from, u64 size) {
  FILE_OF(it);
  struct stat about;
  if (fstat(own, &about)) return fault();
  return (u64)about.st_size >= from + size ? 0 : TRY(ftruncate(own, from + size));
}
u32 WASI(fd_fdstat_get)(W *w, u32 it, u32 out) {
  u64 all[3] = {0, ~0ull, ~0ull};
  u8 *head = (u8 *)all;
  if (it < root) head[0] = 2;
  else if (it < first) head[0] = 3;
  else {
    FILE_OF(it);
    struct stat about;
    int how = fcntl(own, F_GETFL);
    if (how < 0 || fstat(own, &about)) return fault();
    head[0] = kind_of(about.st_mode);
    head[2] = (how & O_APPEND ? 1 : 0) | (how & O_NONBLOCK ? 4 : 0);
  }
  /* What cannot seek counts as a terminal for C. */
  if (it < root) all[1] = ~(u64)(4 | 32);
  memcpy(at(out, sizeof all), all, sizeof all);
  return 0;
}
u32 WASI(fd_fdstat_set_flags)(W *w, u32 it, u32 how) {
  FILE_OF(it);
  return TRY(fcntl(own, F_SETFL, (how & 1 ? O_APPEND : 0) | (how & 4 ? O_NONBLOCK : 0)));
}
u32 WASI(fd_fdstat_set_rights)(W *w, u32 it, u64 rights, u64 more) { return 0; }
u32 WASI(fd_filestat_get)(W *w, u32 it, u32 out) {
  struct stat about = {0};
  if (it < root) about.st_mode = S_IFCHR;
  else if (it < first) {
    if (fstatat(folder(it), ".", &about, 0)) return fault();
  } else {
    FILE_OF(it);
    if (fstat(own, &about)) return fault();
  }
  return put_about(out, &about), 0;
}
u32 WASI(fd_filestat_set_size)(W *w, u32 it, u64 size) {
  FILE_OF(it);
  return TRY(ftruncate(own, size));
}
u32 WASI(fd_filestat_set_times)(W *w, u32 it, u64 used, u64 changed, u32 how) {
  FILE_OF(it);
  struct timespec to[2];
  times(to, used, changed, how);
  return TRY(futimens(own, to));
}
u32 WASI(fd_prestat_get)(W *w, u32 it, u32 out) {
  if (it != root && it != here) return bad_file;
  return PUT(out, u32, 0), PUT(out + 4, u32, 1), 0;
}
u32 WASI(fd_prestat_dir_name)(W *w, u32 it, u32 place, u32 size) {
  if (!size) return is_wrong;
  return PUT(place, char, it == root ? '/' : '.'), 0;
}
u32 WASI(fd_renumber)(W *w, u32 it, u32 to) {
  FILE_OF(it);
  if (to < first || to >= lidra_most_files) return bad_file;
  if (now->files[to]) close(now->files[to] - 1);
  now->files[to] = own + 1, now->files[it] = 0;
  return 0;
}
u32 WASI(fd_readdir)(W *w, u32 it, u32 place, u32 size, u64 from, u32 told) {
  int own = it < first ? openat(folder(it), ".", O_RDONLY | O_DIRECTORY | O_CLOEXEC) : openat(file(it), ".", O_RDONLY | O_DIRECTORY | O_CLOEXEC);
  if (own < 0) return bad_file;
  DIR *all = fdopendir(own);
  if (!all) return close(own), fault();
  rewinddir(all);
  u32 used = 0;
  u64 next = 0;
  u8 *to = at(place, size);
  for (struct dirent *entry; used < size && (entry = readdir(all));) {
    if (next++ < from) continue;
    u32 length = strlen(entry->d_name);
    u8 head[24] = {0};
    memcpy(head, &next, 8), memcpy(head + 8, &(u64){entry->d_ino}, 8), memcpy(head + 16, &length, 4);
    head[20] = entry->d_type == DT_DIR ? 3 : entry->d_type == DT_REG ? 4 : entry->d_type == DT_LNK ? 7 : 0;
    /* The last one may be cut, which tells the library that there is more. */
    u32 part = size - used < 24 ? size - used : 24;
    memcpy(to + used, head, part), used += part;
    part = size - used < length ? size - used : length;
    memcpy(to + used, entry->d_name, part), used += part;
  }
  closedir(all);
  return PUT(told, u32, used), 0;
}
u32 WASI(path_open)(W *w, u32 in, u32 follow, u32 place, u32 size, u32 how, u64 rights, u64 more, u32 flags, u32 out) {
  int from = folder(in);
  path of = path_at(place, size);
  bool reads = rights & 2, writes = rights & 64;
  int mode = writes ? reads ? O_RDWR : O_WRONLY : O_RDONLY;
  mode |= (how & 1 ? O_CREAT : 0) | (how & 2 ? O_DIRECTORY : 0) | (how & 4 ? O_EXCL : 0) | (how & 8 ? O_TRUNC : 0);
  mode |= (flags & 1 ? O_APPEND : 0) | (flags & 4 ? O_NONBLOCK : 0) | (flags & 26 ? O_SYNC : 0) | (follow & 1 ? 0 : O_NOFOLLOW) | O_CLOEXEC;
  u32 it = first;
  while (it < lidra_most_files && now->files[it]) it++;
  if (it == lidra_most_files) return no_more;
  int own = openat(from, of.at, mode, 0666);
  if (own < 0) return fault();
  now->files[it] = own + 1;
  return PUT(out, u32, it), 0;
}
u32 WASI(path_create_directory)(W *w, u32 in, u32 place, u32 size) { return TRY(mkdirat(folder(in), path_at(place, size).at, 0777)); }
u32 WASI(path_remove_directory)(W *w, u32 in, u32 place, u32 size) { return TRY(unlinkat(folder(in), path_at(place, size).at, AT_REMOVEDIR)); }
u32 WASI(path_unlink_file)(W *w, u32 in, u32 place, u32 size) { return TRY(unlinkat(folder(in), path_at(place, size).at, 0)); }
u32 WASI(path_rename)(W *w, u32 in, u32 place, u32 size, u32 to, u32 new, u32 newer) { return TRY(renameat(folder(in), path_at(place, size).at, folder(to), path_at(new, newer).at)); }
u32 WASI(path_link)(W *w, u32 in, u32 follow, u32 place, u32 size, u32 to, u32 new, u32 newer) { return TRY(linkat(folder(in), path_at(place, size).at, folder(to), path_at(new, newer).at, follow & 1 ? AT_SYMLINK_FOLLOW : 0)); }
u32 WASI(path_symlink)(W *w, u32 place, u32 size, u32 in, u32 new, u32 newer) { return TRY(symlinkat(path_at(place, size).at, folder(in), path_at(new, newer).at)); }
u32 WASI(path_readlink)(W *w, u32 in, u32 place, u32 size, u32 to, u32 room, u32 told) {
  ssize_t made = readlinkat(folder(in), path_at(place, size).at, at(to, room), room);
  return made < 0 ? fault() : (PUT(told, u32, made), 0);
}
u32 WASI(path_filestat_get)(W *w, u32 in, u32 follow, u32 place, u32 size, u32 out) {
  struct stat about;
  if (fstatat(folder(in), path_at(place, size).at, &about, follow & 1 ? 0 : AT_SYMLINK_NOFOLLOW)) return fault();
  return put_about(out, &about), 0;
}
u32 WASI(path_filestat_set_times)(W *w, u32 in, u32 follow, u32 place, u32 size, u64 used, u64 changed, u32 how) {
  struct timespec to[2];
  times(to, used, changed, how);
  return TRY(utimensat(folder(in), path_at(place, size).at, to, follow & 1 ? 0 : AT_SYMLINK_NOFOLLOW));
}

/* A sealed library has no way to open a socket. */
u32 WASI(sock_accept)(W *w, u32 it, u32 how, u32 out) { return is_missing; }
u32 WASI(sock_recv)(W *w, u32 it, u32 list, u32 count, u32 how, u32 told, u32 flags) { return is_missing; }
u32 WASI(sock_send)(W *w, u32 it, u32 list, u32 count, u32 how, u32 told) { return is_missing; }
u32 WASI(sock_shutdown)(W *w, u32 it, u32 how) { return is_missing; }
