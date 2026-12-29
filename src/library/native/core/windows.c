#define _GNU_SOURCE
#ifdef _WIN32
/* What the rest of the runtime asks of a system, as Windows does it. Names and
   words are UTF-8 on this side and UTF-16 on the other. A pipe, a program and a
   socket are each the system's own number, which fits an `int`; 0, 1 and 2 are
   what this program was given.
   @spec SYS-003 */
#define WIN32_LEAN_AND_MEAN
#define _WIN32_WINNT 0x0A00
#include <winsock2.h>
#include <ws2tcpip.h>
#include <windows.h>
#include <shellapi.h>
#include <direct.h>
#include <errno.h>
#include <fcntl.h>
#include <io.h>
#include <process.h>
#include <pthread.h>
#include <signal.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>
#undef near
#undef far
#undef small
#undef interface
#undef min
#undef max
#undef environ
#define O_CLOEXEC 0
#define O_NONBLOCK 0
#define F_SETFL 4
#define F_SETFD 2
#define FD_CLOEXEC 1

/* The number that C has for what went wrong. */
static int why_failed(unsigned long why) {
  switch (why) {
  case ERROR_SUCCESS: return 0;
  case ERROR_FILE_NOT_FOUND: case ERROR_INVALID_DRIVE: case ERROR_BAD_NETPATH: case ERROR_BAD_NET_NAME: case ERROR_INVALID_NAME: return ENOENT;
  case ERROR_PATH_NOT_FOUND: return ENOENT;
  case ERROR_DIRECTORY: return ENOTDIR;
  case ERROR_ACCESS_DENIED: case ERROR_SHARING_VIOLATION: case ERROR_LOCK_VIOLATION: case ERROR_WRITE_PROTECT: return EACCES;
  case ERROR_FILE_EXISTS: case ERROR_ALREADY_EXISTS: return EEXIST;
  case ERROR_NOT_SAME_DEVICE: return EXDEV;
  case ERROR_DIR_NOT_EMPTY: return ENOTEMPTY;
  case ERROR_DISK_FULL: case ERROR_HANDLE_DISK_FULL: return ENOSPC;
  case ERROR_TOO_MANY_OPEN_FILES: return EMFILE;
  case ERROR_BROKEN_PIPE: case ERROR_NO_DATA: case ERROR_PIPE_NOT_CONNECTED: return EPIPE;
  case ERROR_NOT_ENOUGH_MEMORY: case ERROR_OUTOFMEMORY: return ENOMEM;
  case ERROR_FILENAME_EXCED_RANGE: return ENAMETOOLONG;
  case ERROR_BAD_EXE_FORMAT: return ENOEXEC;
  }
  return EIO;
}
static int fails(void) { return errno = why_failed(GetLastError()), -1; }

static void *room_here(size_t size) {
  void *made = malloc(size);
  if (!made) abort();
  return made;
}
static wchar_t *to_wide(const char *from) {
  int size = MultiByteToWideChar(CP_UTF8, 0, from, -1, 0, 0);
  wchar_t *made = room_here(size * sizeof(wchar_t));
  MultiByteToWideChar(CP_UTF8, 0, from, -1, made, size);
  return made;
}
static char *from_wide(const wchar_t *from) {
  int size = WideCharToMultiByte(CP_UTF8, 0, from, -1, 0, 0, 0, 0);
  char *made = room_here(size);
  WideCharToMultiByte(CP_UTF8, 0, from, -1, made, size, 0, 0);
  return made;
}

/* A path for the system, which takes a long one only when it is whole.
   @spec SYS-018 */
static wchar_t *to_wide_path(const char *path) {
  wchar_t *made = to_wide(path);
  for (wchar_t *at = made; *at; at++)
    if (*at == L'/') *at = L'\\';
  if (made[0] == L'\\' && made[1] == L'\\' && made[2] == L'?') return made;
  if (made[0] && made[1] == L':' && !made[2]) {
    wchar_t top[] = {made[0], L':', L'\\', 0};
    return free(made), _wcsdup(top);
  }
  if (wcslen(made) < 200) {
    /* Where this program is may be long too. */
    if (made[0] == L'\\' || (made[0] && made[1] == L':') || GetCurrentDirectoryW(0, 0) + wcslen(made) < 240) return made;
  }
  DWORD size = GetFullPathNameW(made, 0, 0, 0);
  if (!size) return made;
  wchar_t *whole = room_here((size + 9) * sizeof(wchar_t));
  bool shared = made[0] == L'\\' && made[1] == L'\\';
  int before = shared ? 6 : 4;
  GetFullPathNameW(made, size, whole + before, 0);
  memcpy(whole, shared ? L"\\\\?\\UN" : L"\\\\?\\", before * sizeof(wchar_t));
  if (shared) whole[6] = L'C';
  free(made);
  return whole;
}

/* What is wrong with a name that no file here can have, or 0.
   @spec SYS-016 */
static const char *no_such_name(const char *path) {
  if (((path[0] | 32) >= 'a' && (path[0] | 32) <= 'z') && path[1] == ':' && (!path[2] || strchr("/\\", path[2]))) path += 2;
  for (const char *end; *path; path = *end ? end + 1 : end) {
    size_t size = strcspn(path, "/\\");
    end = path + size;
    if (!size || (size == 1 && path[0] == '.') || (size == 2 && !strncmp(path, "..", 2))) continue;
    for (const char *at = path; at < end; at++)
      if ((unsigned char)*at < ' ' || strchr("<>:\"|?*", *at)) return "Windows allows no such letter in a file's name";
    if (end[-1] == '.' || end[-1] == ' ') return "on Windows, a file's name cannot end in a dot or a space";
    static const char *taken[] = {"con", "prn", "aux", "nul", "conin$", "conout$"};
    size_t stem = strcspn(path, "./\\");
    while (stem && path[stem - 1] == ' ') stem--;
    bool own = stem == 4 && (!strncasecmp(path, "com", 3) || !strncasecmp(path, "lpt", 3)) && path[3] >= '1' && path[3] <= '9';
    for (int i = 0; i < 6; i++) own |= stem == strlen(taken[i]) && !strncasecmp(path, taken[i], stem);
    if (own) return "Windows keeps this name for itself";
  }
  return 0;
}

#ifndef S_IFLNK
#define S_IFLNK 0120000
#endif
#define S_ISLNK(mode) (((mode) & S_IFMT) == S_IFLNK)
struct lidra_stat { int st_mode; int64_t st_size, st_mtime; struct timespec st_mtim; uint64_t disk, place; };

/* Whether a name leads somewhere else, by any kind of link that Windows has. */
static bool is_link(const wchar_t *path) {
  WIN32_FIND_DATAW found;
  HANDLE all = FindFirstFileW(path, &found);
  if (all == INVALID_HANDLE_VALUE) return false;
  FindClose(all);
  return (found.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT) && IsReparseTagNameSurrogate(found.dwReserved0);
}
static int look_at_file(const char *path, struct lidra_stat *to, bool follows) {
  wchar_t *wide = to_wide_path(path);
  DWORD how = FILE_FLAG_BACKUP_SEMANTICS | (follows ? 0 : FILE_FLAG_OPEN_REPARSE_POINT);
  HANDLE file = CreateFileW(wide, FILE_READ_ATTRIBUTES, 7, 0, OPEN_EXISTING, how, 0);
  bool link = !follows && is_link(wide);
  free(wide);
  if (file == INVALID_HANDLE_VALUE) return fails();
  BY_HANDLE_FILE_INFORMATION found = {0};
  DWORD kind = GetFileType(file);
  if (kind == FILE_TYPE_DISK && !GetFileInformationByHandle(file, &found)) return fails(), CloseHandle(file), -1;
  CloseHandle(file);
  bool folder = found.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY;
  int64_t since = (int64_t)((uint64_t)found.ftLastWriteTime.dwHighDateTime << 32 | found.ftLastWriteTime.dwLowDateTime) - 116444736000000000;
  *to = (struct lidra_stat){.st_mode = (link ? S_IFLNK : kind != FILE_TYPE_DISK ? S_IFCHR : folder ? S_IFDIR : S_IFREG) | (found.dwFileAttributes & FILE_ATTRIBUTE_READONLY ? 0444 : 0666)};
  to->st_size = (int64_t)found.nFileSizeHigh << 32 | found.nFileSizeLow;
  to->st_mtim.tv_nsec = (since % 10000000 + 10000000) % 10000000 * 100;
  to->st_mtime = to->st_mtim.tv_sec = (since - to->st_mtim.tv_nsec / 100) / 10000000;
  to->disk = found.dwVolumeSerialNumber, to->place = (uint64_t)found.nFileIndexHigh << 32 | found.nFileIndexLow;
  return 0;
}
static int lidra_stat(const char *path, struct lidra_stat *to) { return look_at_file(path, to, true); }
static int lidra_lstat(const char *path, struct lidra_stat *to) { return look_at_file(path, to, false); }

/* Where a path leads once every link in it is followed, with `/` between names. */
static char *lidra_realpath(const char *path, char *unused) {
  wchar_t *wide = to_wide_path(path);
  HANDLE file = CreateFileW(wide, 0, 7, 0, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, 0);
  free(wide);
  if (file == INVALID_HANDLE_VALUE) return fails(), (char *)0;
  DWORD size = GetFinalPathNameByHandleW(file, 0, 0, 0);
  wide = room_here((size + 1) * sizeof(wchar_t));
  DWORD wrote = size ? GetFinalPathNameByHandleW(file, wide, size + 1, 0) : 0;
  if (!wrote || wrote > size) return fails(), CloseHandle(file), free(wide), (char *)0;
  CloseHandle(file);
  char *made = from_wide(wide);
  free(wide);
  for (char *at = made; *at; at++)
    if (*at == '\\') *at = '/';
  if (!strncmp(made, "//?/UNC/", 8)) memmove(made + 1, made + 7, strlen(made + 7) + 1);
  else if (!strncmp(made, "//?/", 4)) memmove(made, made + 4, strlen(made + 4) + 1);
  return made;
}

static FILE *lidra_fopen(const char *path, const char *how) {
  wchar_t *wide = to_wide_path(path), *mode = to_wide(how);
  FILE *file = _wfopen(wide, mode);
  /* C calls a folder a file that may not be opened. */
  int why = errno;
  DWORD kind = file ? 0 : GetFileAttributesW(wide);
  if (!file && kind != INVALID_FILE_ATTRIBUTES && (kind & FILE_ATTRIBUTE_DIRECTORY)) why = EISDIR;
  free(wide), free(mode);
  errno = why;
  return file;
}
static int lidra_mkdir(const char *path) {
  wchar_t *wide = to_wide_path(path);
  bool made = CreateDirectoryW(wide, 0);
  free(wide);
  return made ? 0 : fails();
}
static int lidra_rmdir(const char *path) {
  wchar_t *wide = to_wide_path(path);
  bool gone = RemoveDirectoryW(wide);
  free(wide);
  return gone ? 0 : fails();
}
/* Removes a file or a link, also one that may only be read. */
static int lidra_remove(const char *path) {
  wchar_t *wide = to_wide_path(path);
  DWORD kind = GetFileAttributesW(wide);
  if (kind != INVALID_FILE_ATTRIBUTES && (kind & FILE_ATTRIBUTE_READONLY)) SetFileAttributesW(wide, kind & ~FILE_ATTRIBUTE_READONLY);
  bool gone = kind != INVALID_FILE_ATTRIBUTES && (kind & FILE_ATTRIBUTE_DIRECTORY) ? RemoveDirectoryW(wide) : DeleteFileW(wide);
  free(wide);
  return gone ? 0 : fails();
}
/* Puts a file in the place of another. A program that looks for viruses may have
   either open for a moment. */
static int lidra_rename(const char *from, const char *to) {
  wchar_t *one = to_wide_path(from), *other = to_wide_path(to);
  bool moved = false;
  for (int turn = 0; turn < 10 && !(moved = MoveFileExW(one, other, MOVEFILE_REPLACE_EXISTING)); turn++) {
    DWORD why = GetLastError();
    if (why != ERROR_ACCESS_DENIED && why != ERROR_SHARING_VIOLATION) break;
    DWORD kind = GetFileAttributesW(other);
    if (kind != INVALID_FILE_ATTRIBUTES && (kind & FILE_ATTRIBUTE_DIRECTORY)) break;
    Sleep(10);
    SetLastError(why);
  }
  if (!moved) fails();
  free(one), free(other);
  return moved ? 0 : -1;
}
static int lidra_access(const char *path, int how) {
  struct lidra_stat found;
  if (lidra_stat(path, &found)) return -1;
  return (how & 2) && !(found.st_mode & 0200) ? errno = EACCES, -1 : 0;
}

struct lidra_dirent { char d_name[1024]; };
typedef struct { HANDLE all; WIN32_FIND_DATAW next; bool has; struct lidra_dirent now; } lidra_dir;
static lidra_dir *lidra_opendir(const char *path) {
  struct lidra_stat found;
  if (lidra_stat(path, &found)) return 0;
  if (!S_ISDIR(found.st_mode)) return errno = ENOTDIR, (lidra_dir *)0;
  size_t size = strlen(path);
  char *every = room_here(size + 3);
  sprintf(every, "%s/*", path);
  wchar_t *wide = to_wide_path(every);
  free(every);
  lidra_dir *made = calloc(1, sizeof *made);
  made->all = FindFirstFileExW(wide, FindExInfoBasic, &made->next, FindExSearchNameMatch, 0, FIND_FIRST_EX_LARGE_FETCH);
  free(wide);
  if (made->all == INVALID_HANDLE_VALUE) return fails(), free(made), (lidra_dir *)0;
  made->has = true;
  return made;
}
static struct lidra_dirent *lidra_readdir(lidra_dir *it) {
  if (!it->has) return 0;
  WideCharToMultiByte(CP_UTF8, 0, it->next.cFileName, -1, it->now.d_name, sizeof it->now.d_name, 0, 0);
  it->has = FindNextFileW(it->all, &it->next);
  return &it->now;
}
static int lidra_closedir(lidra_dir *it) { return FindClose(it->all), free(it), 0; }

/* A setting of the environment. What was given out stays there. */
static char *lidra_getenv(const char *name) {
  static struct given { char *name, *value; struct given *next; } *all;
  static pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
  wchar_t *wide = to_wide(name), *value = 0;
  SetLastError(0);
  DWORD size = GetEnvironmentVariableW(wide, 0, 0);
  if (size || GetLastError() != ERROR_ENVVAR_NOT_FOUND) {
    value = room_here((size + 1) * sizeof(wchar_t));
    value[0] = 0;
    GetEnvironmentVariableW(wide, value, size + 1);
  }
  free(wide);
  if (!value) return 0;
  char *said = from_wide(value);
  free(value);
  pthread_mutex_lock(&lock);
  struct given *it = all;
  while (it && (strcmp(it->name, name) || strcmp(it->value, said))) it = it->next;
  if (it) free(said);
  else it = room_here(sizeof *it), *it = (struct given){strdup(name), said, all}, all = it;
  pthread_mutex_unlock(&lock);
  return it->value;
}

/* The words that this program was started with. */
static char **words_given(void) {
  int count = 0;
  wchar_t **all = CommandLineToArgvW(GetCommandLineW(), &count);
  char **made = calloc(count + 1, sizeof *made);
  for (int i = 0; i < count; i++) made[i] = from_wide(all[i]);
  LocalFree(all);
  return made;
}

/* Sees that a console shows UTF-8, and gives it back as it was.
   @spec SYS-015 */
static UINT console_letters;
static void console_back(void) { SetConsoleOutputCP(console_letters); }
static void console_shows_all(void) {
  DWORD how;
  console_letters = GetConsoleOutputCP();
  if (!console_letters || console_letters == CP_UTF8) return;
  if (!GetConsoleMode(GetStdHandle(STD_OUTPUT_HANDLE), &how) && !GetConsoleMode(GetStdHandle(STD_ERROR_HANDLE), &how)) return;
  if (SetConsoleOutputCP(CP_UTF8)) atexit(console_back);
}

/* Threads whose stack is only set aside, and takes memory where it is used. The
   library's own take all of it at once.
   @spec SYS-010 */
typedef struct { void *(*run)(void *); void *given; } thread_start;
static unsigned __stdcall thread_begins(void *given) {
  thread_start it = *(thread_start *)given;
  free(given);
  it.run(it.given);
  return 0;
}
static int lidra_thread(pthread_t *made, const pthread_attr_t *how, void *(*run)(void *), void *given) {
  size_t size = 0;
  int apart = PTHREAD_CREATE_JOINABLE;
  if (how) pthread_attr_getstacksize(how, &size), pthread_attr_getdetachstate(how, &apart);
  thread_start *it = room_here(sizeof *it);
  *it = (thread_start){run, given};
  uintptr_t thread = _beginthreadex(0, size ? size : 8 << 20, thread_begins, it, STACK_SIZE_PARAM_IS_A_RESERVATION, 0);
  if (!thread) return free(it), EAGAIN;
  if (apart == PTHREAD_CREATE_DETACHED) CloseHandle((HANDLE)thread);
  *made = (pthread_t)thread;
  return 0;
}
static int lidra_thread_join(pthread_t it, void **unused) { return WaitForSingleObject((HANDLE)it, INFINITE), CloseHandle((HANDLE)it), 0; }
static int lidra_thread_detach(pthread_t it) { return CloseHandle((HANDLE)it), 0; }

/* Pipes and sockets. */
static HANDLE handle_of(int it) { return it >= 0 && it <= 2 ? GetStdHandle(it == 0 ? STD_INPUT_HANDLE : it == 1 ? STD_OUTPUT_HANDLE : STD_ERROR_HANDLE) : (HANDLE)(intptr_t)it; }
/* Whether it is a console, which no other device passes for. */
static bool lidra_isatty(int it) {
  DWORD how;
  return GetConsoleMode(handle_of(it), &how);
}
static bool is_socket(int it) {
  int kind, size = sizeof kind;
  return it > 2 && !getsockopt((SOCKET)it, SOL_SOCKET, SO_TYPE, (char *)&kind, &size);
}
static int socket_fails(void) {
  int why = WSAGetLastError();
  errno = why == WSAEWOULDBLOCK ? EAGAIN : why == WSAEADDRINUSE || why == WSAEACCES ? EADDRINUSE : why == WSAEMFILE ? EMFILE : why == WSAECONNRESET || why == WSAECONNABORTED || why == WSAESHUTDOWN ? EPIPE : why == WSAEINTR ? EINTR : EIO;
  return -1;
}
static void need_sockets(void) {
  static pthread_once_t once = PTHREAD_ONCE_INIT;
  extern void sockets_begin(void);
  pthread_once(&once, sockets_begin);
}
void sockets_begin(void) {
  WSADATA about;
  WSAStartup(MAKEWORD(2, 2), &about);
}
/* No socket makes its caller wait: `poll` does. */
static int own_socket(SOCKET made) {
  u_long yes = 1;
  if (made == INVALID_SOCKET) return socket_fails();
  ioctlsocket(made, FIONBIO, &yes);
  SetHandleInformation((HANDLE)made, HANDLE_FLAG_INHERIT, 0);
  return (int)made;
}
static int lidra_socket(int kind, int how, int protocol) {
  need_sockets();
  int made = own_socket(socket(kind, how, protocol)), yes = 1;
  /* Otherwise another program could listen on the same port. */
  if (made >= 0) setsockopt((SOCKET)made, SOL_SOCKET, SO_EXCLUSIVEADDRUSE, (char *)&yes, sizeof yes);
  return made;
}
static int lidra_accept(int line, void *unused, void *none) { return own_socket(accept((SOCKET)line, 0, 0)); }
static int lidra_bind(int line, const struct sockaddr *where, int size) { return bind((SOCKET)line, where, size) ? socket_fails() : 0; }
static int lidra_listen(int line, int most) { return listen((SOCKET)line, most) ? socket_fails() : 0; }
static int lidra_setsockopt(int line, int level, int name, const void *value, int size) { return name == SO_REUSEADDR ? 0 : setsockopt((SOCKET)line, level, name, value, size); }
static int lidra_shutdown(int line, int how) { return shutdown((SOCKET)line, how) ? socket_fails() : 0; }
static ssize_t lidra_recv(int line, void *to, size_t size, int unused) {
  int some = recv((SOCKET)line, to, size > 1 << 30 ? 1 << 30 : size, 0);
  return some < 0 ? socket_fails() : some;
}
static ssize_t lidra_send(int line, const void *from, size_t size, int unused) {
  int some = send((SOCKET)line, from, size > 1 << 30 ? 1 << 30 : size, 0);
  return some < 0 ? socket_fails() : some;
}
#define MSG_DONTWAIT 0
#define SHUT_WR SD_SEND
#define SHUT_RDWR SD_BOTH

/* Which pipes give up rather than wait. */
static unsigned char pipe_hurries[1 << 16];
static void hurry(int it, bool on) {
  if (it > 2 && it >> 2 < (int)sizeof pipe_hurries) pipe_hurries[it >> 2] = on;
}
static bool hurries(int it) { return it > 2 && it >> 2 < (int)sizeof pipe_hurries && pipe_hurries[it >> 2]; }
static int lidra_fcntl(int it, int what, ...) { return what == F_SETFL && !is_socket(it) ? hurry(it, true), 0 : 0; }

/* A pipe, of which this program waits on one end. The other goes to a program,
   which may know only the plain kind. */
static bool pipe_of(int ends[2], bool reads, bool writes) {
  static _Atomic long made;
  wchar_t name[80];
  _snwprintf(name, 80, L"\\\\.\\pipe\\lidra-%lu-%ld-%llx", GetCurrentProcessId(), ++made, (unsigned long long)__builtin_ia32_rdtsc());
  DWORD way = (reads ? PIPE_ACCESS_INBOUND | FILE_FLAG_OVERLAPPED : 0) | (writes ? PIPE_ACCESS_OUTBOUND : 0);
  HANDLE ours = CreateNamedPipeW(name, way | FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_REJECT_REMOTE_CLIENTS, 1, 65536, 65536, 0, 0);
  if (ours == INVALID_HANDLE_VALUE) return fails(), false;
  HANDLE theirs = CreateFileW(name, (reads ? GENERIC_WRITE | FILE_READ_ATTRIBUTES : 0) | (writes ? GENERIC_READ | FILE_WRITE_ATTRIBUTES : 0), 0, 0, OPEN_EXISTING, 0, 0);
  if (theirs == INVALID_HANDLE_VALUE) return fails(), CloseHandle(ours), false;
  ends[0] = (int)(intptr_t)(reads ? ours : theirs), ends[1] = (int)(intptr_t)(reads ? theirs : ours);
  hurry(ends[0], false), hurry(ends[1], false);
  return true;
}
/* Two ends of one line, both of which `poll` can wait on beside other sockets. */
static bool bell_of(int ends[2]) {
  struct sockaddr_in where = {.sin_family = AF_INET, .sin_addr.s_addr = htonl(INADDR_LOOPBACK)}, who, same;
  int size = sizeof where, other = sizeof who, more = sizeof same;
  need_sockets();
  SOCKET door = socket(AF_INET, SOCK_STREAM, 0), one = socket(AF_INET, SOCK_STREAM, 0), two = INVALID_SOCKET;
  bool well = !bind(door, (struct sockaddr *)&where, sizeof where) && !listen(door, 1) && !getsockname(door, (struct sockaddr *)&where, &size) && !connect(one, (struct sockaddr *)&where, sizeof where);
  /* Only this program's own line may come in. */
  while (well && (two = accept(door, (struct sockaddr *)&who, &other)) != INVALID_SOCKET) {
    if (!getsockname(one, (struct sockaddr *)&same, &more) && same.sin_port == who.sin_port) break;
    closesocket(two), two = INVALID_SOCKET;
  }
  closesocket(door);
  if (two == INVALID_SOCKET) return socket_fails(), closesocket(one), false;
  ends[0] = own_socket(two), ends[1] = own_socket(one);
  return true;
}
static ssize_t lidra_read(int from, void *to, size_t size) {
  if (is_socket(from)) return lidra_recv(from, to, size, 0);
  HANDLE it = handle_of(from);
  DWORD some = 0, there = 0;
  if (hurries(from)) {
    if (!PeekNamedPipe(it, 0, 0, 0, &there, 0)) return GetLastError() == ERROR_BROKEN_PIPE ? 0 : fails();
    if (!there) return errno = EAGAIN, -1;
  }
  OVERLAPPED turn = {.hEvent = CreateEventW(0, true, false, 0)};
  bool pipe = GetFileType(it) == FILE_TYPE_PIPE, well = ReadFile(it, to, size > 1 << 30 ? 1 << 30 : size, &some, pipe ? &turn : 0);
  if (!well && GetLastError() == ERROR_IO_PENDING) well = GetOverlappedResult(it, &turn, &some, true);
  DWORD why = well ? 0 : GetLastError();
  CloseHandle(turn.hEvent);
  if (well) return some;
  return why == ERROR_BROKEN_PIPE || why == ERROR_HANDLE_EOF ? 0 : (errno = why_failed(why), -1);
}
static ssize_t lidra_write(int to, const void *from, size_t size) {
  if (is_socket(to)) return lidra_send(to, from, size, 0);
  HANDLE it = handle_of(to);
  DWORD some = 0;
  if (hurries(to)) {
    /* A little at a time, since a pipe with too little room may take nothing. */
    DWORD how = PIPE_NOWAIT;
    SetNamedPipeHandleState(it, &how, 0, 0);
    if (size > 4096) size = 4096;
  }
  if (!WriteFile(it, from, size > 1 << 30 ? 1 << 30 : size, &some, 0)) return fails();
  if (some || !size) return some;
  Sleep(1);
  return errno = EAGAIN, -1;
}
static int lidra_close(int it) {
  if (it <= 2) return 0;
  if (is_socket(it)) return closesocket((SOCKET)it), 0;
  hurry(it, false);
  return CloseHandle((HANDLE)(intptr_t)it) ? 0 : fails();
}
static HANDLE same_as(int it) {
  HANDLE made, own = GetCurrentProcess();
  return DuplicateHandle(own, handle_of(it), own, &made, 0, false, DUPLICATE_SAME_ACCESS) ? made : 0;
}
static int lidra_dup(int it) {
  HANDLE made = same_as(it);
  return made ? (int)(intptr_t)made : fails();
}
/* Only the first three ways have a number of C's own too, by which `printf` goes. */
static int lidra_dup2(int it, int to) {
  if (it <= 2) return _dup2(it, to) ? -1 : to;
  HANDLE made = same_as(it);
  if (!made) return fails();
  int own = _open_osfhandle((intptr_t)made, 0);
  if (own < 0) return CloseHandle(made), -1;
  int wrong = _dup2(own, to);
  _close(own);
  return wrong ? -1 : to;
}
static int lidra_open(const char *path, int how, ...) {
  wchar_t *wide = strcmp(path, "/dev/null") ? to_wide_path(path) : _wcsdup(L"NUL");
  DWORD way = how & O_RDWR ? GENERIC_READ | GENERIC_WRITE : how & O_APPEND ? FILE_APPEND_DATA : how & O_WRONLY ? GENERIC_WRITE : GENERIC_READ;
  HANDLE made = CreateFileW(wide, way, 7, 0, how & O_CREAT ? how & O_TRUNC ? CREATE_ALWAYS : OPEN_ALWAYS : OPEN_EXISTING, 0, 0);
  free(wide);
  return made == INVALID_HANDLE_VALUE ? fails() : (int)(intptr_t)made;
}

/* Waits until one of these can be used. They are all sockets, or all pipes. */
static int lidra_poll(struct pollfd *all, int count, int most) {
  HANDLE waits[8];
  OVERLAPPED turns[8] = {0};
  int live = 0, ready = 0, sockets = 0;
  for (int i = 0; i < count; i++) {
    all[i].revents = 0;
    if ((int)all[i].fd >= 0) live++, sockets += is_socket((int)all[i].fd);
  }
  if (!live) return Sleep(most < 0 ? INFINITE : most), 0;
  if (sockets) {
    for (int i = 0; i < count; i++)
      if ((int)all[i].fd < 0) all[i].fd = INVALID_SOCKET;
    ready = WSAPoll(all, count, most);
    return ready < 0 ? socket_fails() : ready;
  }
  /* Asking for no bytes ends once there are some to read. */
  bool asked[8] = {0};
  if (count > 8) count = 8;
  for (int i = 0; i < count; i++) {
    int it = (int)all[i].fd;
    if (it < 0) continue;
    if (all[i].events & POLLOUT) {
      all[i].revents = POLLOUT, ready++;
      continue;
    }
    DWORD there = 0, none;
    if (!PeekNamedPipe(handle_of(it), 0, 0, 0, &there, 0)) all[i].revents = POLLHUP, ready++;
    else if (there) all[i].revents = POLLIN & all[i].events, ready++;
    else {
      turns[i].hEvent = CreateEventW(0, true, false, 0);
      asked[i] = true;
      static char nothing;
      if (ReadFile(handle_of(it), &nothing, 0, &none, &turns[i]) || GetLastError() != ERROR_IO_PENDING) SetEvent(turns[i].hEvent);
    }
  }
  live = 0;
  for (int i = 0; i < count; i++)
    if (asked[i]) waits[live++] = turns[i].hEvent;
  /* An input that takes no more is asked again soon. */
  if (live) WaitForMultipleObjects(live, waits, false, ready ? 0 : most < 0 ? INFINITE : most);
  for (int i = 0; i < count; i++) {
    if (!asked[i]) continue;
    int it = (int)all[i].fd;
    DWORD there = 0;
    CancelIoEx(handle_of(it), &turns[i]);
    GetOverlappedResult(handle_of(it), &turns[i], &there, true);
    CloseHandle(turns[i].hEvent);
    if (!PeekNamedPipe(handle_of(it), 0, 0, 0, &there, 0)) all[i].revents = POLLHUP, ready++;
    else if (there) all[i].revents = POLLIN & all[i].events, ready++;
  }
  return ready;
}

/* Other programs. The number of one is what the system knows it by here. */
#define SIGKILL 9
typedef int sigset_t;
#define WNOHANG 1
/* Windows ends a program that goes wrong with a code of its own, which is told here as
   the signal that other systems stop it with. */
#define WIFSIGNALED(status) (((unsigned)(status) & 0xf0000000u) == 0xc0000000u)
#define WTERMSIG(status) ((unsigned)(status) == 0xc0000094u ? SIGFPE : (unsigned)(status) == 0xc000001du ? SIGILL : SIGSEGV)
#define WEXITSTATUS(status) (status)

/* What ends every program that this one started, once this one ends in any way.
   @spec SYS-012 */
static HANDLE all_started;
static void make_all_started(void) {
  JOBOBJECT_EXTENDED_LIMIT_INFORMATION how = {.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE};
  all_started = CreateJobObjectW(0, 0);
  SetInformationJobObject(all_started, JobObjectExtendedLimitInformation, &how, sizeof how);
  /* One that goes wrong ends, with no window that asks someone to close it. */
  SetErrorMode(GetErrorMode() | SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX);
}

/* Adds a word to a line so that the program reads it exactly as given.
   @spec SYS-013 */
static wchar_t *add_word(wchar_t *to, const wchar_t *word) {
  *to++ = L'"';
  for (;; word++) {
    size_t slashes = 0;
    while (*word == L'\\') word++, slashes++;
    /* Before a quote, and only there, a slash stands for itself when it is doubled. */
    if (!*word || *word == L'"') slashes *= 2;
    while (slashes--) *to++ = L'\\';
    if (!*word) break;
    if (*word == L'"') *to++ = L'\\';
    *to++ = *word;
  }
  *to++ = L'"';
  return to;
}
static bool ends_in(const wchar_t *name, const wchar_t *end) {
  size_t size = wcslen(name), last = wcslen(end);
  return size > last && !_wcsicmp(name + size - last, end);
}
static bool is_program(const wchar_t *path) {
  DWORD kind = GetFileAttributesW(path);
  return kind != INVALID_FILE_ATTRIBUTES && !(kind & FILE_ATTRIBUTE_DIRECTORY);
}
/* Finds a program as a shell does, but never in the folder one happens to be in. */
static wchar_t *find_program(const char *name) {
  static const wchar_t *ends[] = {L"", L".com", L".exe", L".bat", L".cmd"};
  wchar_t *wide = to_wide(name);
  for (wchar_t *at = wide; *at; at++)
    if (*at == L'/') *at = L'\\';
  bool whole = wcschr(wide, L'\\') || (wide[0] && wide[1] == L':');
  bool known = false;
  for (int i = 1; i < 5; i++) known |= ends_in(wide, ends[i]);
  const char *path = whole ? "" : lidra_getenv("PATH");
  wchar_t *all = to_wide(path ? path : ""), *found = 0;
  for (wchar_t *at = all, *end; !found; at = end + 1) {
    end = at + wcscspn(at, L";");
    size_t size = end - at;
    if (whole || size) {
      wchar_t *one = room_here((size + wcslen(wide) + 8) * sizeof(wchar_t));
      for (int i = known ? 0 : 1; i < (known ? 1 : 5) && !found; i++) {
        _swprintf(one, whole ? L"%.*s%s%s" : L"%.*s\\%s%s", (int)size, at, wide, ends[i]);
        if (is_program(one)) found = _wcsdup(one);
      }
      /* A helper beside a program has no such end, but is one all the same. */
      if (whole && !found && is_program(wide)) found = _wcsdup(wide);
      free(one);
    }
    if (!*end) break;
  }
  free(all), free(wide);
  return found;
}
/* Starts a program whose files 0, 1 and so on are these, where -1 is what this
   program has. Gives 0, or what went wrong: `EBADMSG` for a word that a file of
   commands would read in another way. */
static int start_program(const char *name, char *const given[], const int *files, int count, pid_t *id) {
  static pthread_once_t once = PTHREAD_ONCE_INIT;
  pthread_once(&once, make_all_started);
  wchar_t *path = find_program(name);
  if (!path) return ENOENT;
  bool commands = ends_in(path, L".bat") || ends_in(path, L".cmd");
  size_t size = 3;
  for (int i = 0; given[i]; i++) {
    size += 2 * strlen(given[i]) + 3;
    if (commands && i && strpbrk(given[i], "\"%\r\n")) return free(path), EBADMSG;
  }
  /* Only the system's shell can run a file of commands, and takes off the outer quotes. */
  static const wchar_t shell[] = L"cmd.exe /e:ON /v:OFF /d /c \"";
  if (commands && wcschr(path, L'%')) return free(path), EBADMSG;
  if (commands) size += wcslen(shell) + 2 * wcslen(path) + 4;
  wchar_t *line = room_here(size * sizeof(wchar_t)), *to = line;
  if (commands) to = wcscpy(line, shell) + wcslen(shell);
  for (int i = 0; given[i]; i++) {
    wchar_t *word = i || !commands ? to_wide(given[i]) : _wcsdup(path);
    if (i) *to++ = L' ';
    to = add_word(to, word);
    free(word);
  }
  if (commands) {
    *to++ = L'"';
    path = realloc(path, (MAX_PATH + 10) * sizeof(wchar_t));
    if (!path) abort();
    wcscpy(path + GetSystemDirectoryW(path, MAX_PATH), L"\\cmd.exe");
  }
  *to = 0;
  /* Only these are handed on, and the ones past the first three as C hands them on. */
  HANDLE handed[16];
  unsigned char more[4 + 16 * 9] = {0};
  *(int *)more = count;
  STARTUPINFOEXW how = {.StartupInfo = {.cb = sizeof how, .dwFlags = STARTF_USESTDHANDLES}};
  int many = 0;
  for (int i = 0; i < count; i++) {
    HANDLE one = INVALID_HANDLE_VALUE, from = handle_of(files[i] < 0 ? i : files[i]);
    if (from && from != INVALID_HANDLE_VALUE && DuplicateHandle(GetCurrentProcess(), from, GetCurrentProcess(), &one, 0, true, DUPLICATE_SAME_ACCESS)) handed[many++] = one;
    DWORD kind = one == INVALID_HANDLE_VALUE ? 0 : GetFileType(one);
    more[4 + i] = kind ? 1 | (kind == FILE_TYPE_PIPE ? 8 : kind == FILE_TYPE_CHAR ? 64 : 0) : 0;
    memcpy(more + 4 + count + i * sizeof(HANDLE), &one, sizeof one);
    if (i == 0) how.StartupInfo.hStdInput = one;
    if (i == 1) how.StartupInfo.hStdOutput = one;
    if (i == 2) how.StartupInfo.hStdError = one;
  }
  if (count > 3) how.StartupInfo.cbReserved2 = 4 + count * 9, how.StartupInfo.lpReserved2 = more;
  SIZE_T room = 0;
  InitializeProcThreadAttributeList(0, 1, 0, &room);
  how.lpAttributeList = room_here(room);
  InitializeProcThreadAttributeList(how.lpAttributeList, 1, 0, &room);
  if (many) UpdateProcThreadAttribute(how.lpAttributeList, 0, PROC_THREAD_ATTRIBUTE_HANDLE_LIST, handed, many * sizeof *handed, 0, 0);
  PROCESS_INFORMATION made;
  fflush(stdout);
  bool well = CreateProcessW(path, line, 0, 0, true, EXTENDED_STARTUPINFO_PRESENT | CREATE_SUSPENDED | CREATE_NEW_PROCESS_GROUP, 0, 0, &how.StartupInfo, &made);
  int why = well ? 0 : why_failed(GetLastError());
  if (well) {
    AssignProcessToJobObject(all_started, made.hProcess);
    ResumeThread(made.hThread);
    CloseHandle(made.hThread);
    *id = (pid_t)(intptr_t)made.hProcess;
  }
  for (int i = 0; i < many; i++) CloseHandle(handed[i]);
  DeleteProcThreadAttributeList(how.lpAttributeList);
  free(how.lpAttributeList), free(line), free(path);
  return why;
}
static pid_t lidra_waitpid(pid_t id, int *status, int how) {
  HANDLE it = (HANDLE)(intptr_t)id;
  DWORD said = WaitForSingleObject(it, how & WNOHANG ? 0 : INFINITE), code = 0;
  if (said == WAIT_TIMEOUT) return 0;
  if (said != WAIT_OBJECT_0) return fails();
  GetExitCodeProcess(it, &code);
  CloseHandle(it);
  if (status) *status = (int)code;
  return id;
}
/* Asks a program to end, or ends it. */
static int lidra_kill(pid_t id, int how) {
  HANDLE it = (HANDLE)(intptr_t)id;
  if (how == SIGTERM && GenerateConsoleCtrlEvent(CTRL_BREAK_EVENT, GetProcessId(it))) return 0;
  return TerminateProcess(it, 128 + how) ? 0 : fails();
}

static void *lidra_memmem(const void *all, size_t size, const void *part, size_t many) {
  for (const char *at = all; size >= many; at++, size--)
    if (!memcmp(at, part, many)) return (void *)at;
  return 0;
}
static char *lidra_strndup(const char *from, size_t most) {
  size_t size = strnlen(from, most);
  char *made = room_here(size + 1);
  memcpy(made, from, size), made[size] = 0;
  return made;
}
/* The size of stack that the linker was told, as the program's own file says it. */
static size_t linked_stack(void) {
  extern IMAGE_DOS_HEADER __ImageBase;
  return ((IMAGE_NT_HEADERS *)((char *)&__ImageBase + __ImageBase.e_lfanew))->OptionalHeader.SizeOfStackReserve;
}
static struct tm *gmtime_r(const time_t *when, struct tm *to) { return gmtime_s(to, when) ? 0 : to; }
static long processors(void) { return GetActiveProcessorCount(ALL_PROCESSOR_GROUPS); }

#define DIR lidra_dir
#define _SC_NPROCESSORS_ONLN 0
#define accept lidra_accept
#define access lidra_access
#define bind lidra_bind
#define close lidra_close
#define closedir lidra_closedir
#define dirent lidra_dirent
#define dup lidra_dup
#define dup2 lidra_dup2
#define fcntl lidra_fcntl
#define fopen lidra_fopen
#define getenv lidra_getenv
#undef isatty
#define isatty lidra_isatty
#define kill lidra_kill
#define listen lidra_listen
#define lstat lidra_lstat
#define memmem lidra_memmem
#define mkdir(path, how) lidra_mkdir(path)
#define open lidra_open
#define opendir lidra_opendir
#define poll lidra_poll
#define pthread_create lidra_thread
#define pthread_detach lidra_thread_detach
#define pthread_join lidra_thread_join
#define read lidra_read
#define readdir lidra_readdir
#define realpath lidra_realpath
#define recv lidra_recv
#define remove lidra_remove
#define rename lidra_rename
#define rmdir lidra_rmdir
#define send lidra_send
#define setsockopt lidra_setsockopt
#define shutdown lidra_shutdown
#define socket lidra_socket
#undef stat
#define stat lidra_stat
#define strndup lidra_strndup
#define sysconf(what) processors()
#define waitpid lidra_waitpid
#define write lidra_write
#endif
