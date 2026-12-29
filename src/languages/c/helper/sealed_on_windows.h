/* What a sealed library's host needs of a system, as Windows has it.
   @spec SYS-019 */
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <winioctl.h>
#include <io.h>
#include <wchar.h>

#ifndef EDQUOT
#define EDQUOT -1
#endif
#define O_CLOEXEC _O_NOINHERIT
#define O_DIRECTORY 0x1000000
#define O_NOFOLLOW 0x2000000
#define O_NONBLOCK 0
#define O_SYNC 0
#define AT_FDCWD -100
#define AT_SYMLINK_NOFOLLOW 1
#define AT_SYMLINK_FOLLOW 2
#define AT_REMOVEDIR 4
#define UTIME_NOW -1l
#define UTIME_OMIT -2l
#define S_IFLNK 0xa000
#define S_ISLNK(mode) (((mode) & S_IFMT) == S_IFLNK)
#define S_ISSOCK(mode) 0

static int went_wrong(void) {
  static const struct { DWORD theirs; int ours; } all[] = {
    {ERROR_FILE_NOT_FOUND, ENOENT}, {ERROR_PATH_NOT_FOUND, ENOENT}, {ERROR_INVALID_NAME, ENOENT}, {ERROR_BAD_PATHNAME, ENOENT}, {ERROR_ACCESS_DENIED, EACCES}, {ERROR_SHARING_VIOLATION, EBUSY}, {ERROR_LOCK_VIOLATION, EBUSY}, {ERROR_FILE_EXISTS, EEXIST}, {ERROR_ALREADY_EXISTS, EEXIST}, {ERROR_DIR_NOT_EMPTY, ENOTEMPTY}, {ERROR_DIRECTORY, ENOTDIR}, {ERROR_DISK_FULL, ENOSPC}, {ERROR_HANDLE_DISK_FULL, ENOSPC}, {ERROR_INVALID_HANDLE, EBADF}, {ERROR_NOT_SAME_DEVICE, EXDEV}, {ERROR_INVALID_PARAMETER, EINVAL}, {ERROR_NOT_A_REPARSE_POINT, EINVAL}, {ERROR_FILENAME_EXCED_RANGE, ENAMETOOLONG}, {ERROR_TOO_MANY_OPEN_FILES, EMFILE}, {ERROR_NOT_ENOUGH_MEMORY, ENOMEM}, {ERROR_PRIVILEGE_NOT_HELD, EPERM}, {ERROR_WRITE_PROTECT, EROFS}, {ERROR_BROKEN_PIPE, EPIPE}, {ERROR_NOT_SUPPORTED, ENOTSUP},
  };
  DWORD why = GetLastError();
  errno = EIO;
  for (size_t i = 0; i < sizeof all / sizeof *all; i++)
    if (all[i].theirs == why) errno = all[i].ours;
  return -1;
}
static HANDLE handle_of(int own) { return own < 0 ? INVALID_HANDLE_VALUE : (HANDLE)_get_osfhandle(own); }

/* A path in one of the library's folders, as Windows wants it, however long. */
typedef struct { wchar_t at[4 + 32768]; } wide;
static _Thread_local wide wides[2];
static wchar_t *wide_of(int from, const char *of, int which) {
  wchar_t *to = wides[which].at;
  static _Thread_local wchar_t part[32768], whole[32768];
  int start = 0;
  bool alone = of[0] == '/' || of[0] == '\\' || of[0] && of[1] == ':';
  if (from != AT_FDCWD && !alone) {
    DWORD size = GetFinalPathNameByHandleW(handle_of(from), part, 32000, 0);
    if (!size || size >= 32000) return went_wrong(), NULL;
    /* It starts with what turns off `.` and `..`, which are resolved below. */
    if (!wcsncmp(part, L"\\\\?\\UNC\\", 8)) memmove(part + 2, part + 8, (size - 7) * 2), size -= 6, part[1] = L'\\';
    else if (!wcsncmp(part, L"\\\\?\\", 4)) memmove(part, part + 4, (size - 3) * 2), size -= 4;
    start = size;
    part[start++] = L'\\';
  }
  if (!MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, of, -1, part + start, 32768 - start)) return errno = EILSEQ, NULL;
  DWORD size = GetFullPathNameW(part, 32768, whole, 0);
  if (!size || size >= 32000) return errno = ENAMETOOLONG, NULL;
  if (size < 240 || !wcsncmp(whole, L"\\\\", 2)) return wcscpy(to, whole);
  return wcscat(wcscpy(to, L"\\\\?\\"), whole);
}

static int openat(int from, const char *of, int mode, ...) {
  wchar_t *path = wide_of(from, of, 0);
  if (!path) return -1;
  int how = mode & (O_RDONLY | O_WRONLY | O_RDWR);
  DWORD wants = how == O_RDWR ? GENERIC_READ | GENERIC_WRITE : how == O_WRONLY ? GENERIC_WRITE : GENERIC_READ;
  if (mode & O_APPEND) wants = wants & ~GENERIC_WRITE | FILE_APPEND_DATA | FILE_WRITE_ATTRIBUTES | SYNCHRONIZE;
  DWORD makes = mode & O_CREAT ? mode & O_EXCL ? CREATE_NEW : OPEN_ALWAYS : OPEN_EXISTING;
  DWORD is = GetFileAttributesW(path);
  bool folder = is != INVALID_FILE_ATTRIBUTES && is & FILE_ATTRIBUTE_DIRECTORY;
  if (folder && how != O_RDONLY) return errno = EISDIR, -1;
  if (mode & O_DIRECTORY && is != INVALID_FILE_ATTRIBUTES && !folder) return errno = ENOTDIR, -1;
  if (mode & O_NOFOLLOW && is != INVALID_FILE_ATTRIBUTES && is & FILE_ATTRIBUTE_REPARSE_POINT) return errno = ELOOP, -1;
  HANDLE made = CreateFileW(path, wants, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, 0, makes, FILE_ATTRIBUTE_NORMAL | FILE_FLAG_BACKUP_SEMANTICS, 0);
  if (made == INVALID_HANDLE_VALUE) return went_wrong();
  if (mode & O_TRUNC && how != O_RDONLY && !SetEndOfFile(made)) return went_wrong(), CloseHandle(made), -1;
  int own = _open_osfhandle((intptr_t)made, _O_BINARY | (mode & O_APPEND) | (how == O_RDONLY ? _O_RDONLY : 0));
  if (own < 0) CloseHandle(made);
  return own;
}

/* What is known of a file. */
struct lidra_about { u64 st_dev, st_ino, st_nlink; int64_t st_size; int st_mode; struct timespec st_atim, st_mtim, st_ctim; };
static struct timespec time_of(FILETIME it) {
  int64_t all = (int64_t)((u64)it.dwHighDateTime << 32 | it.dwLowDateTime) - 116444736000000000;
  return (struct timespec){all / 10000000, all % 10000000 * 100};
}
static int about_handle(HANDLE it, struct lidra_about *to) {
  memset(to, 0, sizeof *to);
  if (GetFileType(it) != FILE_TYPE_DISK) return to->st_mode = S_IFCHR, to->st_nlink = 1, 0;
  BY_HANDLE_FILE_INFORMATION all;
  if (!GetFileInformationByHandle(it, &all)) return went_wrong();
  to->st_dev = all.dwVolumeSerialNumber, to->st_ino = (u64)all.nFileIndexHigh << 32 | all.nFileIndexLow, to->st_nlink = all.nNumberOfLinks;
  to->st_size = (u64)all.nFileSizeHigh << 32 | all.nFileSizeLow;
  to->st_atim = time_of(all.ftLastAccessTime), to->st_mtim = time_of(all.ftLastWriteTime), to->st_ctim = to->st_mtim;
  to->st_mode = all.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY ? S_IFDIR : S_IFREG;
  FILE_ATTRIBUTE_TAG_INFO tag;
  if (all.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT && GetFileInformationByHandleEx(it, FileAttributeTagInfo, &tag, sizeof tag) && (tag.ReparseTag == IO_REPARSE_TAG_SYMLINK || tag.ReparseTag == IO_REPARSE_TAG_MOUNT_POINT)) to->st_mode = S_IFLNK;
  return 0;
}
/* Has a file by its path, only to learn or change what is known of it. */
static HANDLE known_at(int from, const char *of, int how, DWORD wants) {
  wchar_t *path = wide_of(from, of, 0);
  if (!path) return INVALID_HANDLE_VALUE;
  HANDLE it = CreateFileW(path, wants, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, 0, OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS | (how & AT_SYMLINK_NOFOLLOW ? FILE_FLAG_OPEN_REPARSE_POINT : 0), 0);
  if (it == INVALID_HANDLE_VALUE) went_wrong();
  return it;
}
static int lidra_fstat(int own, struct lidra_about *to) { return about_handle(handle_of(own), to); }
static int fstatat(int from, const char *of, struct lidra_about *to, int how) {
  HANDLE it = known_at(from, of, how, FILE_READ_ATTRIBUTES);
  if (it == INVALID_HANDLE_VALUE) return -1;
  int made = about_handle(it, to);
  return CloseHandle(it), made;
}
#define stat lidra_about
#define fstat lidra_fstat

static int set_times(HANDLE it, const struct timespec to[2]) {
  FILETIME all[2], *given[2];
  for (int i = 0; i < 2; i++) {
    u64 made = ((u64)to[i].tv_sec * 10000000) + to[i].tv_nsec / 100 + 116444736000000000;
    all[i] = (FILETIME){(DWORD)made, (DWORD)(made >> 32)};
    if (to[i].tv_nsec == UTIME_NOW) GetSystemTimeAsFileTime(&all[i]);
    given[i] = to[i].tv_nsec == UTIME_OMIT ? 0 : &all[i];
  }
  return SetFileTime(it, 0, given[0], given[1]) ? 0 : went_wrong();
}
static int futimens(int own, const struct timespec to[2]) { return set_times(handle_of(own), to); }
static int utimensat(int from, const char *of, const struct timespec to[2], int how) {
  HANDLE it = known_at(from, of, how, FILE_WRITE_ATTRIBUTES);
  if (it == INVALID_HANDLE_VALUE) return -1;
  int made = set_times(it, to);
  return CloseHandle(it), made;
}

/* Reads or writes at a place, and leaves the file where it was. */
static ssize_t moved_at(int own, void *place, size_t size, int64_t from, bool out) {
  HANDLE it = handle_of(own);
  int64_t was = _lseeki64(own, 0, SEEK_CUR);
  OVERLAPPED there = {.Offset = (DWORD)from, .OffsetHigh = (DWORD)(from >> 32)};
  DWORD moved = 0;
  bool well = out ? WriteFile(it, place, size, &moved, &there) : ReadFile(it, place, size, &moved, &there);
  if (!well && GetLastError() == ERROR_HANDLE_EOF) well = true;
  if (!well) went_wrong();
  int why = errno;
  if (was >= 0) _lseeki64(own, was, SEEK_SET);
  return errno = why, well ? moved : -1;
}
#define pread(own, place, size, from) moved_at(own, place, size, from, false)
#define pwrite(own, place, size, from) moved_at(own, place, size, from, true)
#define lseek _lseeki64
#define off_t int64_t
#define ftruncate(own, size) (_chsize_s(own, size) ? -1 : 0)
#define fsync _commit
enum { F_GETFL, F_SETFL };
/* A file here is as it was opened. */
static int fcntl(int own, int what, ...) { return handle_of(own) == INVALID_HANDLE_VALUE ? (errno = EBADF, -1) : 0; }

static int mkdirat(int from, const char *of, int mode) {
  wchar_t *path = wide_of(from, of, 0);
  return path ? CreateDirectoryW(path, 0) ? 0 : went_wrong() : -1;
}
static int unlinkat(int from, const char *of, int how) {
  wchar_t *path = wide_of(from, of, 0);
  if (!path) return -1;
  if (how & AT_REMOVEDIR) return RemoveDirectoryW(path) ? 0 : went_wrong();
  DWORD is = GetFileAttributesW(path);
  if (is != INVALID_FILE_ATTRIBUTES && is & FILE_ATTRIBUTE_DIRECTORY) return is & FILE_ATTRIBUTE_REPARSE_POINT ? RemoveDirectoryW(path) ? 0 : went_wrong() : (errno = EISDIR, -1);
  return DeleteFileW(path) ? 0 : went_wrong();
}
static int renameat(int from, const char *of, int into, const char *to) {
  wchar_t *path = wide_of(from, of, 0), *new = wide_of(into, to, 1);
  return path && new ? MoveFileExW(path, new, MOVEFILE_REPLACE_EXISTING) ? 0 : went_wrong() : -1;
}
static int linkat(int from, const char *of, int into, const char *to, int how) {
  wchar_t *path = wide_of(from, of, 0), *new = wide_of(into, to, 1);
  return path && new ? CreateHardLinkW(new, path, 0) ? 0 : went_wrong() : -1;
}
/* Windows makes one only for those whom its owner allows it. */
static int symlinkat(const char *to, int into, const char *of) {
  wchar_t *new = wide_of(into, of, 0), words[4096];
  if (!new) return -1;
  if (!MultiByteToWideChar(CP_UTF8, 0, to, -1, words, 4096)) return errno = ENAMETOOLONG, -1;
  for (wchar_t *at = words; *at; at++)
    if (*at == L'/') *at = L'\\';
  return CreateSymbolicLinkW(new, words, SYMBOLIC_LINK_FLAG_ALLOW_UNPRIVILEGED_CREATE) ? 0 : went_wrong();
}
static ssize_t readlinkat(int from, const char *of, char *to, size_t room) {
  HANDLE it = known_at(from, of, AT_SYMLINK_NOFOLLOW, 0);
  if (it == INVALID_HANDLE_VALUE) return -1;
  _Alignas(8) static _Thread_local u8 all[16384];
  DWORD size = 0;
  bool well = DeviceIoControl(it, FSCTL_GET_REPARSE_POINT, 0, 0, all, sizeof all, &size, 0);
  if (!well) went_wrong();
  CloseHandle(it);
  if (!well) return -1;
  /* A tag, two sizes, and where the target is and where the name that people see. */
  u32 tag;
  u16 name[2];
  memcpy(&tag, all, 4), memcpy(name, all + 12, 4);
  if (tag != IO_REPARSE_TAG_SYMLINK && tag != IO_REPARSE_TAG_MOUNT_POINT) return errno = EINVAL, -1;
  wchar_t *words = (wchar_t *)(all + (tag == IO_REPARSE_TAG_SYMLINK ? 20 : 16)) + name[0] / 2;
  char made[4 * 4096];
  int count = WideCharToMultiByte(CP_UTF8, 0, words, name[1] / 2, made, sizeof made, 0, 0);
  if (count <= 0) return went_wrong();
  if ((size_t)count > room) count = room;
  return memcpy(to, made, count), count;
}

/* What a folder holds. */
enum { DT_REG = 8, DT_DIR = 4, DT_LNK = 10 };
typedef struct { HANDLE it; bool first; int own; WIN32_FIND_DATAW next; struct lidra_entry { char d_name[1024]; u64 d_ino; int d_type; } now; } lidra_folder;
static lidra_folder *fdopendir(int own) {
  wchar_t *path = wide_of(own, "*", 0);
  if (!path) return 0;
  lidra_folder *made = calloc(1, sizeof *made);
  if (!made) abort();
  made->it = FindFirstFileW(path, &made->next), made->first = true, made->own = own;
  if (made->it == INVALID_HANDLE_VALUE) return went_wrong(), free(made), (lidra_folder *)0;
  return made;
}
static struct lidra_entry *next_entry(lidra_folder *all) {
  if (!all->first && !FindNextFileW(all->it, &all->next)) return 0;
  all->first = false;
  WideCharToMultiByte(CP_UTF8, 0, all->next.cFileName, -1, all->now.d_name, sizeof all->now.d_name, 0, 0);
  DWORD is = all->next.dwFileAttributes;
  all->now.d_type = is & FILE_ATTRIBUTE_REPARSE_POINT && all->next.dwReserved0 == IO_REPARSE_TAG_SYMLINK ? DT_LNK : is & FILE_ATTRIBUTE_DIRECTORY ? DT_DIR : DT_REG;
  return &all->now;
}
static void end_folder(lidra_folder *all) { FindClose(all->it), close(all->own), free(all); }
#define DIR lidra_folder
#define dirent lidra_entry
#define readdir next_entry
#define rewinddir(all) (void)(all)
#define closedir end_folder

BOOLEAN NTAPI SystemFunction036(void *, ULONG);
static int getentropy(void *to, size_t size) { return SystemFunction036(to, size) ? 0 : (errno = EIO, -1); }
/* Paths are UTF-8 with `/`, as a library that was made elsewhere takes them. */
static char *lidra_getcwd(char *to, size_t room) {
  wchar_t *path = wide_of(AT_FDCWD, ".", 0);
  if (!path || !WideCharToMultiByte(CP_UTF8, 0, path, -1, to, room, 0, 0)) return 0;
  for (char *at = to; *at; at++)
    if (*at == '\\') *at = '/';
  return to;
}
#define getcwd lidra_getcwd
#define open(of, ...) openat(AT_FDCWD, of, __VA_ARGS__)
