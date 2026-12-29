//// far_waiting
/* A call that waits for its answer, which may be asked to run a function of the
   program meanwhile: which one, what it is given, and the number of the asking.
   `lost` is the last error from one, `from` whose it is, and `ended_by` the one that
   ended the call. */
typedef struct far_waiting {
  int64_t number, asked, losses, ended_by;
  text *answer, *given;
  closure *run, *from;
  error *lost;
  bool failed, ended, runs;
  struct far_waiting *next;
#ifdef LIDRA_CALLED
  struct call *of;
#endif
} far_waiting;
//// far_lent
/* A function of the program that a library has, which any task may run, and the job of a
   screen that gave it. */
typedef struct far_lent {
  int64_t number;
  closure *run;
  struct far_lent *next;
  int64_t job;
  struct block *block;
  void *hears;
#ifdef LIDRA_CALLED
  /* The call that lent it. A big list that Python keeps longer has none. */
  struct call *of;
  bool wide;
#endif
} far_lent;
//// far_facts
/* What a program knows of an engine before it runs. */
typedef struct {
  /* The language, the engine's name, and where to get it. */
  const char *key, *title, *install;
  /* The commands that may start it, and what its helper's file is called. */
  const char *commands[3], *helper;
  const char *needs, *root, *access, *libraries;
  bool exactly;
  /* Adds what it is started with before the helper, and gives how many there are. */
  int (*starts)(void *engine, const char *folder, const char **given, int count);
} far_facts;
//// far_engine
/* A program that runs the libraries of one language, such as Node: what the build
   says of it, the one that was found, the pipes to it, which of the ones started so
   far it is, and what is not sent yet. While it waits for functions of the program
   it hears only what comes `back`.
   @spec JS-010, PY-010 */
typedef struct far_engine {
  const far_facts *is;
  bool looked, found, fits;
  char path[4096], said[40];
  far_version version;
  pthread_mutex_t lock;
  pthread_cond_t news;
  pid_t id;
  int to, from, back, heeding;
  int64_t born, numbers, seen;
  bool led, leaves;
  /* Whether it has one way in, for what goes `back` too. */
  bool single;
  text *unsent, *answers, *part;
  far_waiting *waiting;
  far_lent *lent, *gone;
  char why[80];
} far_engine;
//// far_engines
/* The engines that the program has, made ready when one is first looked for. A task has
   room for as many. */
static far_engine far_engines[4];
//// far_at
static far_engine *far_at(int which) {
  static pthread_mutex_t begins = PTHREAD_MUTEX_INITIALIZER;
  static bool begun;
  if (!__atomic_load_n(&begun, __ATOMIC_ACQUIRE)) {
    pthread_mutex_lock(&begins);
    for (int i = 0; i < far_count && !begun; i++) {
      far_engines[i].is = &far_all[i];
      pthread_mutex_init(&far_engines[i].lock, 0);
      pthread_cond_init(&far_engines[i].news, 0);
    }
    __atomic_store_n(&begun, true, __ATOMIC_RELEASE);
    pthread_mutex_unlock(&begins);
  }
  return &far_engines[which];
}
//// far_engine_for
/* The engine of a language. */
static far_engine *far_engine_for(text *key) {
  for (int i = 0; i < far_count; i++)
    if (strlen(far_at(i)->is->key) == (size_t)key->size && !memcmp(far_at(i)->is->key, key->at, key->size)) return far_at(i);
  abort();
}
//// far_births
/* Every engine that starts has a number of its own. */
static _Atomic int64_t far_births;
//// far_lends
/* So has every function lent. */
static _Atomic int64_t far_lends;
//// far_version
/* A version as far as it is written, such as 22.13. */
typedef struct { int parts[3], count; } far_version;
//// far_read_version
static far_version far_read_version(const char *from) {
  far_version made = {{0}};
  while (*from && (*from < '0' || *from > '9')) from++;
  while (made.count < 3 && *from >= '0' && *from <= '9') {
    made.parts[made.count++] = strtol(from, (char **)&from, 10);
    if (*from != '.') break;
    from++;
  }
  return made;
}
//// far_compare
/* Below 0, 0 or above it, looking only at the parts that `wanted` has. */
static int far_compare(far_version found, far_version wanted) {
  for (int i = 0; i < wanted.count; i++)
    if (found.parts[i] != wanted.parts[i]) return found.parts[i] < wanted.parts[i] ? -1 : 1;
  return 0;
}
//// far_ask_version
/* What a program at a path says its version is. */
static bool far_ask_version(const char *path, char *said, int room) {
  int ends[2];
  pid_t id;
  char *given[] = {(char *)path, "--version", 0};
  if (!new_pipe(ends)) return false;
  int nothing = open("/dev/null", O_RDWR | O_CLOEXEC);
  int why = far_spawn(path, given, (int[]){nothing, ends[1], nothing}, 3, &id);
  close(nothing);
  close(ends[1]);
  int size = 0;
  for (ssize_t more; !why && size < room - 1 && ((more = read(ends[0], said + size, room - 1 - size)) > 0 || (more < 0 && errno == EINTR));) size += more > 0 ? more : 0;
  close(ends[0]);
  if (why) return false;
  waitpid(id, 0, 0);
  while (size && is_space(said[size - 1])) size--;
  said[size] = 0;
  return size > 1;
}
//// far_spawn
/* Starts a program whose files 0, 1 and so on are these. */
static int far_spawn(const char *path, char *const given[], const int *files, int count, pid_t *id) {
#ifdef _WIN32
  return start_program(path, given, files, count, id);
#else
  extern char **environ;
  posix_spawn_file_actions_t moves;
  posix_spawnattr_t how;
  sigset_t none, plain;
  posix_spawn_file_actions_init(&moves);
  posix_spawnattr_init(&how);
  /* Moved out of the way first, so that none is written over before its turn. */
  int apart[8];
  for (int i = 0; i < count; i++) {
    apart[i] = fcntl(files[i], F_DUPFD_CLOEXEC, 10);
    posix_spawn_file_actions_adddup2(&moves, apart[i], i);
  }
  sigemptyset(&none);
  sigemptyset(&plain);
  sigaddset(&plain, SIGPIPE);
  posix_spawnattr_setsigmask(&how, &none);
  posix_spawnattr_setsigdefault(&how, &plain);
  posix_spawnattr_setflags(&how, POSIX_SPAWN_SETSIGMASK | POSIX_SPAWN_SETSIGDEF);
  int why = posix_spawn(id, path, &moves, &how, given, environ);
  for (int i = 0; i < count; i++) close(apart[i]);
  posix_spawn_file_actions_destroy(&moves);
  posix_spawnattr_destroy(&how);
  return why;
#endif
}
//// far_look
/* Finds the engine: the first on the path that fits what the program needs, or else
   the first there is.
   @spec PKG-026 */
static void far_look(far_engine *it) {
  if (it->looked) return;
  it->looked = true;
  far_version wanted = far_read_version(it->is->needs);
  const char *path = getenv("PATH");
#ifdef _WIN32
  const char between = ';', ends[] = ".exe";
#else
  const char between = ':', ends[] = "";
#endif
  for (const char *at = path ? path : "/usr/local/bin:/usr/bin:/bin", *end; !it->fits; at = end + 1) {
    end = strchr(at, between);
    if (!end) end = at + strlen(at);
    for (int i = 0; i < 3 && it->is->commands[i] && !it->fits; i++) {
      char whole[4096], said[40];
      int size = snprintf(whole, sizeof whole, "%.*s/%s%s", (int)(end - at), at, it->is->commands[i], ends);
      if (end == at || size >= (int)sizeof whole || access(whole, X_OK) || !far_ask_version(whole, said, sizeof said)) continue;
      far_version found = far_read_version(said);
      int than = far_compare(found, wanted);
      bool fits = it->is->exactly ? !than : than >= 0;
      if (!found.count || (!fits && it->found)) continue;
      strcpy(it->path, whole);
      strcpy(it->said, said + strcspn(said, "0123456789"));
      it->said[strcspn(it->said, " \t\r\n")] = 0;
      it->version = found, it->found = true, it->fits = fits;
    }
    if (!*end) break;
  }
}
//// far_need
/* Checks for an engine before `main` begins, and starts it in the background.
   @spec PKG-023, PKG-024, PKG-025, LIB-015 */
static void far_need(int which) {
  far_engine *it = far_at(which);
#ifdef __wasm__
  return;
#endif
  far_look(it);
  if (!it->found) fprintf(stderr, "%s needs %s%s %s%s, and found none.\nInstall it from %s.\n", far_program, it->is->exactly ? "exactly " : "", it->is->title, it->is->needs, it->is->exactly ? "" : " or newer", it->is->install);
  else if (!it->fits && it->is->exactly) fprintf(stderr, "%s needs exactly %s %s, and found %s.\nInstall it from %s.\n", far_program, it->is->title, it->is->needs, it->said, it->is->install);
  else {
    if (!it->fits) fprintf(stderr, "warning: %s needs %s %s or newer, and found %s. It starts anyway.\n", far_program, it->is->title, it->is->needs, it->said);
    pthread_mutex_lock(&it->lock);
    far_start(it);
    pthread_mutex_unlock(&it->lock);
    return;
  }
  exit(1);
}
//// far_folder
/* Where the libraries are: beside the program if they came with it, or where they
   were when it was built. */
static const char *far_folder(far_engine *it, char beside[4096]) {
#ifdef LIDRA_CALLED
  const char *files = call_files(it->why);
  return files ? snprintf(beside, 4096, "%s/%s", files, it->is->root), beside : 0;
#endif
  int size = own_path(beside, 4000);
  if (size > 0) {
    int more = snprintf(beside + size, 4096 - size, ".%s", it->is->key);
    snprintf(beside + size + more, 4096 - size - more, "/%s", it->is->helper);
    if (!access(beside, R_OK)) return beside[size + more] = 0, beside;
  }
  return it->is->root;
}
//// own_path
/* Where this program is, without the end that Windows gives its name. Gives its size,
   or 0 where nothing says.
   @spec CLIB-024, SYS-001 */
static int own_path(char *room, int most) {
#ifdef __linux__
  ssize_t size = readlink("/proc/self/exe", room, most);
  return size > 0 && size < most ? size : 0;
#elif defined __APPLE__
  extern int _NSGetExecutablePath(char *, uint32_t *);
  uint32_t given = most;
  char *whole = _NSGetExecutablePath(room, &given) ? 0 : realpath(room, 0);
  int size = whole ? snprintf(room, most, "%s", whole) : 0;
  free(whole);
  return size < most ? size : 0;
#elif defined _WIN32
  wchar_t wide[4096];
  DWORD count = GetModuleFileNameW(0, wide, 4096);
  if (!count || count == 4096) return 0;
  if (count > 4 && !_wcsicmp(wide + count - 4, L".exe")) wide[count - 4] = 0;
  int size = WideCharToMultiByte(CP_UTF8, 0, wide, -1, room, most, 0, 0) - 1;
  return size > 0 ? size : 0;
#else
  return 0;
#endif
}
//// js_starts
/* @spec JS-020 */
static int js_starts(void *engine, const char *folder, const char **given, int count) {
  far_engine *it = engine;
  static char reads[4200];
  if (strstr(it->is->access, "everything")) return count;
  far_version at = it->version;
  bool plain = far_compare(at, (far_version){{22, 13}, 2}) >= 0 && far_compare(at, (far_version){{23}, 1}) != 0;
  if (!plain && far_compare(at, (far_version){{20}, 1}) < 0) {
    fprintf(stderr, "warning: Node %s cannot hold its libraries back, so they may reach anything.\n", it->said);
    return count;
  }
  snprintf(reads, sizeof reads, "--allow-fs-read=%s", folder);
  given[count++] = plain ? "--permission" : "--experimental-permission";
  if (strstr(it->is->access, "Files")) given[count++] = "--allow-fs-read=*", given[count++] = "--allow-fs-write=*";
  else given[count++] = reads;
  if (strstr(it->is->access, "Programs")) given[count++] = "--allow-child-process";
  if (strstr(it->is->access, "Network") && far_compare(at, (far_version){{25}, 1}) >= 0) given[count++] = "--allow-net";
  if (!plain) given[count++] = "--no-warnings";
  return count;
}
//// python_starts
/* Python starts apart from the packages and settings of the machine, and prints at once.
   @spec PY-011 */
static int python_starts(void *engine, const char *folder, const char **given, int count) {
  (void)engine, (void)folder;
  given[count++] = "-ISBu";
  given[count++] = "-Xutf8";
  return count;
}
//// java_starts
/* The helper is a jar, and one that reads a library with native code in it is told that
   this is fine. @spec JAVA-010 */
static int java_starts(void *engine, const char *folder, const char **given, int count) {
  far_engine *it = engine;
  (void)folder;
  given[count++] = "-Dfile.encoding=UTF-8";
  given[count++] = "-Djava.awt.headless=true";
  if (it->version.parts[0] >= 22) given[count++] = "--enable-native-access=ALL-UNNAMED";
#ifdef _WIN32
  /* What it prints ends lines as everywhere else. */
  given[count++] = "-Dline.separator=\n";
#endif
  given[count++] = "-jar";
#ifdef _WIN32
  /* Java can open no file by its number there, and has only what every program has. */
  it->single = true;
#endif
  return count;
}
//// far_start
/* Starts the engine, which loads the libraries by itself. Does not wait for it.
   @spec JS-015, JS-020, LIB-015 */
static bool far_start(far_engine *it) {
  if (it->id) return true;
#ifdef LIDRA_CALLED
  /* It may have been installed since. */
  if (!it->fits) it->looked = it->found = false;
#endif
  far_look(it);
  it->why[0] = 0;
  if (!it->found) return snprintf(it->why, sizeof it->why, "there is no %s on this machine. Install it from %s", it->is->title, it->is->install), false;
#ifdef LIDRA_CALLED
  /* A program finds this out before it begins.
     @spec CARRIED-002 */
  if (!it->fits && it->is->exactly) return snprintf(it->why, sizeof it->why, "it needs exactly %s %s, and found %s", it->is->title, it->is->needs, it->said), false;
#endif
  char beside[4096], helper[4200], born[24];
  const char *folder = far_folder(it, beside);
  if (!folder) return false;
  static bool ends;
  if (!__atomic_exchange_n(&ends, true, __ATOMIC_SEQ_CST)) {
    atexit(far_end);
#if defined LIDRA_CALLED && !defined __wasm__
    pthread_atfork(0, 0, far_forked);
#endif
  }
  int in[2] = {-1, -1}, out[2] = {-1, -1}, back[2] = {-1, -1};
  if (!new_pipe_out(in) || !new_pipe(out) || !new_pipe_out(back)) return close_ends(in, 2), close_ends(out, 2), close_ends(back, 2), snprintf(it->why, sizeof it->why, "there is no room for %s", it->is->title), false;
  snprintf(helper, sizeof helper, "%s/%s", folder, it->is->helper);
  snprintf(born, sizeof born, "%lld", (long long)(it->born = ++far_births));
  const char *given[16] = {it->path};
  int count = it->is->starts(it, folder, given, 1);
  given[count++] = helper;
  given[count++] = born;
  given[count++] = it->is->libraries;
  given[count++] = it->is->access;
  /* Python looks at the program's own big lists, and writes its own from this place on. */
  int wide = *it->is->key == 'p' ? wide_file() : -1;
  char theirs[24];
  snprintf(theirs, sizeof theirs, "%lld", (long long)(WIDE_THEIRS + it->born % 65536 * WIDE_EACH));
  if (wide >= 0) given[count++] = theirs;
  int nothing = open("/dev/null", O_RDONLY | O_CLOEXEC);
  const int ways[] = {nothing, 2, 2, in[0], out[1], back[0], wide}, few[] = {in[0], out[1], 2};
  int why = far_spawn(it->path, (char *const *)given, it->single ? few : ways, it->single ? 3 : wide < 0 ? 6 : 7, &it->id);
  close(nothing);
  close(in[0]);
  close(out[1]);
  close(back[0]);
  if (why) {
    close(in[1]), close(out[0]), close(back[1]), it->id = 0;
    return snprintf(it->why, sizeof it->why, "%s could not be started: %s", it->is->title, strerror(why)), false;
  }
  it->to = in[1], it->from = out[0], it->back = back[1], it->heeding = 0;
  fcntl(it->to, F_SETFL, O_NONBLOCK);
  fcntl(it->from, F_SETFL, O_NONBLOCK);
  fcntl(it->back, F_SETFL, O_NONBLOCK);
  LASTS((it->unsent = text_room(256), it->answers = text_room(256), it->part = text_room(256)));
  it->leaves = false;
  return true;
}
//// far_forked
/* A copy of the program that `fork` made has none of the engines.
   @spec CARRIED-007 */
static void far_forked(void) {
  for (int i = 0; i < far_count; i++) {
    far_engine *at = far_at(i);
    pthread_mutex_init(&at->lock, 0);
    if (at->id) close(at->to), close(at->from), close(at->back);
    at->id = 0, at->led = false, at->waiting = 0, at->lent = at->gone = 0;
  }
}
//// far_stopped
/* The engine has ended, so nothing that waits for it gets an answer.
   @spec LIB-002, LIB-003 */
static void far_stopped(far_engine *at) {
  int status = 0;
  close(at->to);
  close(at->from);
  close(at->back);
  if (waitpid(at->id, &status, 0) == at->id && WIFSIGNALED(status)) snprintf(at->why, sizeof at->why, "%s was stopped by signal %d", at->is->title, WTERMSIG(status));
  else snprintf(at->why, sizeof at->why, "%s stopped with exit code %d", at->is->title, WEXITSTATUS(status));
  at->id = 0;
  drop(at->unsent);
  drop(at->answers);
  drop(at->part);
  at->unsent = at->answers = at->part = 0;
  while (at->lent) far_let_go(at, &at->lent);
  for (far_waiting *it = at->waiting; it; it = it->next) it->ended = true;
  at->waiting = 0;
}
//// far_let_go
/* No library has this function any more. What it holds may be a library's, so it
   goes only once nobody has the lock. */
static void far_let_go(far_engine *at, far_lent **from) {
  far_lent *it = *from;
  *from = it->next;
  it->next = at->gone;
  at->gone = it;
}
//// far_send
/* Sends what it can without waiting. */
static void far_send(far_engine *at) { far_send_on(at->to, at->unsent), far_send_on(at->back, at->answers); }
//// far_send_on
static void far_send_on(int to, text *unsent) {
  while (unsent->size) {
    ssize_t sent = quiet_write(to, unsent->at, unsent->size);
    if (sent < 0 && errno == EINTR) continue;
    if (sent <= 0) return;
    memmove(unsent->at, unsent->at + sent, unsent->size -= sent);
  }
}
//// far_line
/* One line from an engine, which starts with a number:
   - of a call, `ok` or `no`, and a value or what went wrong. After `me` comes the
     number of the program's own error that ended it, before what went wrong
   - of a call, `fn`, the numbers of the asking and of the function to run, and what
     that is given
   - of a function that no library has any more, and `un`
   - 0, `saw`, and what came back where the types are not sure */
static void far_line(far_engine *at, const char *line, const char *end) {
  char *rest;
  int64_t number = strtoll(line, &rest, 10);
  at->seen++;
  if (rest[1] == 's') {
    int to = open(getenv("LIDRA_SAW"), O_WRONLY | O_CREAT | O_APPEND | O_CLOEXEC, 0644);
    /* In one piece, since other programs may write there too. */
    text *said = text_put(text_of(rest + 5, end - rest - 5), "\n", 1);
    if (to >= 0) (void)!write(to, said->at, said->size), close(to);
    drop(said);
    return;
  }
  if (rest[1] == 'u') {
    for (far_lent **it = &at->lent; *it; it = &(*it)->next)
      if ((*it)->number == number) return far_let_go(at, it);
    return;
  }
  if (rest[1] == 'f') {
    bool waits = false;
    int64_t asked = strtoll(rest + 3, &rest, 10), wanted = strtoll(rest, &rest, 10);
    at->heeding++;
    for (far_waiting *it = at->waiting; it; it = it->next) {
      if (it->number != number) continue;
      for (far_lent *lent = at->lent; lent; lent = lent->next)
        if (lent->number == wanted) keep(it->run = lent->run);
      it->asked = asked;
      it->given = text_of(rest + 1, end - rest - 1);
      waits = true;
    }
    if (!waits) far_refuse(at, asked);
    return;
  }
  for (far_waiting **it = &at->waiting; *it; it = &(*it)->next) {
    if ((*it)->number != number) continue;
    far_waiting *found = *it;
    *it = found->next;
    found->failed = rest[1] != 'o';
    if (rest[1] == 'm') found->ended_by = strtoll(rest + 3, &rest, 10), rest -= 3;
    found->answer = text_of(rest + 4, end - rest - 4);
    found->ended = true;
    return;
  }
}
//// far_refuse
/* Tells an engine that a call which asked for a function is over. */
static void far_refuse(far_engine *at, int64_t asked) {
  char line[96];
  snprintf(line, sizeof line, "{\"back\":%lld,\"lost\":0,\"said\":\"the program stopped\"}\n", (long long)asked);
  at->answers = text_say(at->answers, line);
  far_send(at);
  at->heeding--;
}
//// far_take_lines
/* Reads what has come. Gives false once the engine has ended. */
static bool far_take_lines(far_engine *at) {
  for (;;) {
    at->part = text_open(at->part, 65536);
    int64_t from = at->part->size;
    ssize_t size = read(at->from, at->part->at + from, at->part->room - from);
    if (size < 0 && errno == EINTR) continue;
    if (size < 0 && errno == EAGAIN) return true;
    if (size <= 0) return false;
    at->part->size += size;
    char *start = at->part->at, *end = at->part->at + at->part->size, *line;
    for (char *look = start + from; (line = memchr(look, '\n', end - look)); look = start = line + 1) *line = 0, far_line(at, start, line);
    memmove(at->part->at, start, at->part->size = end - start);
  }
}
//// far_wait
/* Waits until a call has ended. One of the tasks that wait reads for them all.
   Gives false if this task is to stop first.
   @spec IMP-040 */
static bool far_wait(far_engine *at, far_waiting *call) {
  while (!call->ended) {
    if (must_stop()) return false;
    if (call->given) {
      far_run(at, call);
      continue;
    }
    if (at->led) {
      struct timespec until;
      clock_gettime(CLOCK_REALTIME, &until);
      until.tv_nsec += 20000000;
      if (until.tv_nsec >= 1000000000) until.tv_nsec -= 1000000000, until.tv_sec++;
      pthread_cond_timedwait(&at->news, &at->lock, &until);
      continue;
    }
    at->led = true;
    struct pollfd all[3] = {{at->from, POLLIN}, {at->unsent->size ? at->to : -1, POLLOUT}, {at->answers->size ? at->back : -1, POLLOUT}};
    pthread_mutex_unlock(&at->lock);
    int came = poll(all, 3, how_long());
    pthread_mutex_lock(&at->lock);
    at->led = false;
    if (came > 0) {
      far_send(at);
      bool there;
      LASTS(there = far_take_lines(at));
      if (!there) far_stopped(at);
    }
    pthread_cond_broadcast(&at->news);
  }
  return true;
}
//// far_own
/* A text that came for this call, whoever read it. */
static text *far_own(text *it) {
#ifdef LIDRA_CALLED
  if (!it) return 0;
  text *made = text_of(it->at, it->size);
  return drop(it), made;
#else
  return it;
#endif
}
//// far_run
/* Runs a function of the program that this call's library asks for, and sends what
   it gives.
   @spec IMP-030, IMP-031 */
static void far_run(far_engine *at, far_waiting *call) {
  text *given = far_own(call->given), *made = 0;
  closure *run = call->run;
  int64_t asked = call->asked, born = at->born;
  error *why = 0;
  call->given = 0, call->run = 0, call->runs = true;
  pthread_mutex_unlock(&at->lock);
  if (run) {
    far_inside(at, 1);
    made = ((text *(*)(closure *, text *))run->code)(run, given);
    far_inside(at, -1);
    why = failed, failed = 0;
    drop(run);
  } else drop(given);
  text *line = text_say(text_add_int(text_say(text_room(64), "{\"back\":"), asked), ",");
  if (made && !why) line = text_add(text_say(line, "\"value\":"), made), drop(made);
  else {
    text *said = why ? why->kind->words(why) : text_say(text_room(0), "the program no longer has this function");
    if (call->lost) drop(call->lost);
    call->lost = why, call->from = run;
    line = text_say(text_add_int(text_say(line, "\"lost\":"), ++call->losses), ",\"said\":");
    line = json_quote(line, said);
    drop(said);
  }
  line = text_say(line, "}\n");
  fflush(stdout);
  pthread_mutex_lock(&at->lock);
  call->runs = false;
  if (at->id && at->born == born) {
    text **to = at->single ? &at->unsent : &at->answers;
    LASTS(*to = text_add(*to, line));
    far_send(at);
    at->heeding--;
  }
  drop(line);
}
//// far_inside
/* Notes that this task starts or ends running a function for a library of an engine.
   Gives whether it, or one that waits for it, runs any. */
static bool far_inside(far_engine *at, int more) {
  int which = at - far_engines;
#ifdef LIDRA_CALLED
  /* A function of the caller's may have made this call. */
#ifdef TASKS
  task *mine = me;
  me->lends[which] += more;
  for (struct call *call = this_call; call; mine = call->by_task, call = call->by)
    for (task *it = mine; it; it = it->of ? it->of->by : 0)
      if (it->lends[which]) return true;
#else
  this_call->lends[which] += more;
  for (struct call *call = this_call; call; call = call->by)
    if (call->lends[which]) return true;
#endif
  return false;
#elif defined TASKS
  me->lends[which] += more;
  for (task *it = me; it; it = it->of ? it->of->by : 0)
    if (it->lends[which]) return true;
  return false;
#else
  static int lends[4];
  return (lends[which] += more) > 0;
#endif
}
//// far_queue
/* Puts a call on its way. */
static void far_queue(far_engine *at, far_waiting *call, text *line) {
  call->number = ++at->numbers;
  call->next = at->waiting;
  at->waiting = call;
  char start[48];
  snprintf(start, sizeof start, "{\"id\":%lld,\"inside\":%s,", (long long)call->number, far_inside(at, 0) ? "true" : "false");
  text **unsent = at->heeding && !at->single ? &at->answers : &at->unsent;
  LASTS(*unsent = text_say(text_add(text_say(*unsent, start), line), "}\n"));
  far_send(at);
}
//// far_forget
/* Nobody waits for this call any more. The engine is stopped, since whatever it is
   doing would hold up every call after it. The next call starts it anew. */
static void far_forget(far_engine *at, far_waiting *call) {
  for (far_waiting **it = &at->waiting; *it; it = &(*it)->next)
    if (*it == call) {
      *it = call->next;
      break;
    }
  if (!at->id) return;
  kill(at->id, SIGKILL);
  /* Whoever reads from it now finds that out. @spec LIB-002 */
  if (!at->led) far_stopped(at);
}
//// far_failure
#ifndef LIDRA_CALLED
static _Thread_local text *far_failure;
#endif
//// far_fault
static text *far_fault(void) {
  text *made = far_failure;
  return far_failure = 0, made;
}
//// far_lost
/* The program's own error that ended the last call of this thread, and the function
   that it came from. */
#ifndef LIDRA_CALLED
static _Thread_local struct { error *why; closure *from; } far_lost;
#endif
//// far_passed
/* Gives back the error of this function if that is what ended the last call.
   @spec IMP-031 */
static void far_passed(closure *run) {
  if (far_lost.why && far_lost.from == run) failed = far_lost.why, far_lost.why = 0;
}
//// far_lend
/* Lets libraries call a function of the program, until they let go of it. `takes`
   has a letter for each thing it is given: `h` for one that stays in the library.
   @spec IMP-030, IMP-032, JS-012 */
static text *far_lend(closure *run, text *takes, text *runs) {
  far_engine *at = far_engine_for(runs);
  far_lent *made = malloc(sizeof *made);
  if (!made) abort();
  share_Function(run);
  keep(run);
  made->run = run;
  made->job = 0, made->block = 0, made->hears = 0;
#ifdef TASKS
  for (task *it = me; it->of; it = it->of->by)
    if (it->number) made->job = it->number, made->block = it->of;
#endif
#ifdef LIDRA_CALLED
  made->of = this_call, made->wide = false, this_call->forgets[FORGET_FAR] = far_forget_all;
#endif
  pthread_mutex_lock(&at->lock);
  made->number = ++far_lends;
  made->next = at->lent;
  at->lent = made;
  pthread_mutex_unlock(&at->lock);
  text *line = text_add_int(text_say(text_room(48), "{\"$call\":["), made->number);
  return text_say(json_quote(text_say(line, ","), takes), "]}");
}
//// far_unwide
/* Reads a value from what stands for it, and goes on where it was. */
static bool far_unwide(json_from *from, text *written, bool (*take)(json_from *, void *), void *to) {
  json_from only = *from;
  only.at = written->at, only.end = written->at + written->size;
  bool fine = take(&only, to);
  drop(written);
  return fine;
}
//// far_wide
/* Writes a big list, or bytes, as where Python finds it, which has it until it says
   otherwise. What is not in memory that Python sees is copied there. `kind` is what numpy
   calls such a number. Gives nothing where there is no such memory.
   @spec PY-016, PY-018, PY-019 */
static text *far_wide(text *to, head *whole, const void *items, int64_t count, int64_t each, const char *kind) {
  int64_t place = whole ? wide_place(whole) : -1;
  if (place < 0) {
    whole = wide_new(WIDE_HEAD + count * each);
    if (!whole) return 0;
    *whole = (head){1, far_end_wide};
    memcpy((char *)whole + WIDE_HEAD, items, count * each);
    place = wide_place(whole);
  } else keep(whole);
  share(whole, 0);
  far_lent *made;
  LASTS(made = malloc(sizeof *made));
  if (!made) abort();
  made->run = (closure *)whole;
#ifdef LIDRA_CALLED
  made->of = this_call, made->wide = true, this_call->forgets[FORGET_FAR] = far_forget_all;
#endif
  for (int i = 0; i < far_count; i++) {
    far_engine *at = far_at(i);
    if (*at->is->key != 'p') continue;
    pthread_mutex_lock(&at->lock);
    made->number = ++far_lends;
    made->next = at->lent;
    at->lent = made;
    pthread_mutex_unlock(&at->lock);
  }
  char said[120];
  return text_put(to, said, snprintf(said, sizeof said, "{\"$wide\":[%lld,%lld,\"%s\",%lld]}", (long long)place, (long long)count, kind, (long long)made->number));
}
//// far_end_wide
static void far_end_wide(head *it) { wide_free(it); }
//// far_take_wide
/* The memory that Python wrote a list to, where it says so, and what is in it. The
   caller has it then. Reads nothing where the value is written out.
   @spec PY-019 */
static head *far_take_wide(json_from *from, int64_t *count, char kind[3]) {
  static const char mark[] = "{\"$wide\":[";
  if (from->names < 3 || json_next(from) != '{' || from->end - from->at < (int64_t)sizeof mark || memcmp(from->at, mark, sizeof mark - 1)) return 0;
  char *rest;
  int64_t place = strtoll(from->at + sizeof mark - 1, &rest, 10);
  *count = strtoll(rest + 1, &rest, 10);
  memcpy(kind, rest + 2, 2), kind[2] = 0;
  from->at = rest + 7;
  int64_t size = WIDE_HEAD + *count * (kind[1] - '0');
  head *made = wide_at(place, size + 4095 & ~INT64_C(4095), 0);
  if (!made) bug(running, "this program ran out of memory", "");
  return *made = (head){1, far_end_wide}, made;
}
//// far_wide_whole
/* A number of a list of whole numbers of any size. */
static int64_t far_wide_whole(const char *items, const char *kind, int64_t at) {
  switch (*kind + kind[1]) {
  case 'i' + '1': return ((int8_t *)items)[at];
  case 'i' + '2': return ((int16_t *)items)[at];
  case 'i' + '4': return ((int32_t *)items)[at];
  case 'u' + '1': return ((uint8_t *)items)[at];
  case 'u' + '2': return ((uint16_t *)items)[at];
  case 'u' + '4': return ((uint32_t *)items)[at];
  }
  return ((int64_t *)items)[at];
}
//// far_wide_text
/* The same list as Python would have written it out, for a type that asks for other
   things than numbers of its kind. */
static text *far_wide_text(head *whole, int64_t count, const char *kind) {
  if (*kind == 'b') return drop(whole), text_say(text_room(8), "\"\"");
  const char *items = (char *)whole + WIDE_HEAD;
  json_to how = {false, 3, 0, 0};
  text *made = text_say(text_room(count * 8), "[");
  for (int64_t i = 0; i < count; i++) {
    if (i) made = text_say(made, ",");
    if (*kind == 'f') made = json_number(made, kind[1] == '4' ? ((float *)items)[i] : ((double *)items)[i], kind[1] == '4', &how);
    else if (*kind == 'u' && kind[1] == '8') made = text_add_uint(made, ((uint64_t *)items)[i]);
    else made = text_add_int(made, far_wide_whole(items, kind, i));
  }
  drop(whole);
  return text_say(made, "]");
}
//// far_part
/* One of the things that a library gave to a function, as JSON. */
static text *far_part(text *given, int64_t place) {
  const char *at = given->at, *end = at + given->size, *stop;
  while ((stop = memchr(at, '\t', end - at)) && place--) at = stop + 1;
  return text_of(at, (stop ? stop : end) - at);
}
//// far_call_back
/* Calls a function that the program lent to a library, for the mock of it. */
static text *far_call_back(text *which, text *given) {
  int64_t number = 0;
  for (int64_t i = 0; i < which->size && which->at[i] != ','; i++)
    if (which->at[i] >= '0' && which->at[i] <= '9') number = number * 10 + which->at[i] - '0';
  closure *run = 0;
  for (int i = 0; i < far_count && !run; i++) {
    far_engine *at = far_at(i);
    pthread_mutex_lock(&at->lock);
    for (far_lent *it = at->lent; it; it = it->next)
      if (it->number == number) keep(run = it->run);
    pthread_mutex_unlock(&at->lock);
  }
  if (!run) abort();
  text *made = ((text *(*)(closure *, text *))run->code)(run, given);
  if (failed) test_failed();
  drop(run);
  return made;
}
//// far_any
/* What a mock or a Go library gave here, as JSON, or an empty text if this is in a
   library that an engine runs. */
static text *far_any(T_Held held) {
  if (held->born == -2) return keep(held->freed), held->freed;
  if (held->born != -1 || !held->number) return text_room(0);
  text *made = stand_anys.at[held->number - 1];
  return keep(made), made;
}
//// far_ask
/* Has a library do something, and waits for its answer: a value, or nothing if it
   failed.
   @spec IMP-040, LIB-002 */
static T_Option_Text far_ask(text *runs, text *library, text *name, text *rest) {
  far_engine *at = far_engine_for(runs);
  if (!strcmp(at->is->key, "browser")) return far_beyond(at, library, name, rest);
#ifdef __wasm__
  not_inside(at->is->title);
#endif
  text *line = json_quote(text_say(text_room(rest->size + 80), "\"lib\":"), library);
  line = text_add(text_say(json_quote(text_say(line, ",\"name\":"), name), ","), rest);
#ifdef LIDRA_CALLED
  /* A bug may leave this function while the engine still knows the call, which is let go
     of when the package's call ends. */
  far_waiting *call = malloc(sizeof *call);
  if (!call) abort();
  *call = (far_waiting){0};
  call->of = this_call, this_call->forgets[FORGET_FAR] = far_forget_all;
#else
  far_waiting here = {0}, *call = &here;
#endif
  fflush(stdout);
  pthread_mutex_lock(&at->lock);
  bool there = far_start(at);
  if (there) {
    far_queue(at, call, line);
    if (!far_wait(at, call)) far_forget(at, call);
  }
  char why[sizeof at->why];
  strcpy(why, at->why);
  far_lent *gone = far_gone(at);
  pthread_mutex_unlock(&at->lock);
  call->answer = far_own(call->answer), call->given = far_own(call->given);
  for (far_lent *next; gone; gone = next) next = gone->next, far_unlent(gone);
  drop(line);
  if (far_lost.why) drop(far_lost.why), far_lost.why = 0;
  if (call->lost && call->ended_by == call->losses) far_lost.why = call->lost, far_lost.from = call->from;
  else if (call->lost) drop(call->lost);
  if (call->given) drop(call->given);
  if (call->run) drop(call->run);
  text *answer = call->answer;
  bool fine = answer && !call->failed;
#ifdef LIDRA_CALLED
  free(call);
#endif
  if (fine) return (T_Option_Text){true, answer};
  drop(far_failure);
  far_failure = answer;
  if (far_failure) return (T_Option_Text){0};
  text *said = text_say(text_room(120), why);
  if (there) said = text_add(text_say(text_add(text_say(said, " while "), library), " ran "), name);
  far_failure = text_say(json_quoted(text_say(text_room(160), "{\"name\":\"\",\"code\":\"\",\"trace\":\"\",\"about\":\"\",\"kinds\":\"\",\"said\":"), said), "}");
  return (T_Option_Text){0};
}
//// far_asking
/* A call as a line, for libraries that run beside the program and not in an engine of
   their own. */
static text *far_asking(far_engine *at, text *library, text *name, text *rest) {
  text *line = json_quote(text_say(text_room(rest->size + 80), far_inside(at, 0) ? "{\"inside\":true,\"lib\":" : "{\"lib\":"), library);
  return text_say(text_add(text_say(json_quote(text_say(line, ",\"name\":"), name), ","), rest), "}");
}
//// far_lent_for
/* The function of the program with this number, if it still has it. */
static closure *far_lent_for(far_engine *at, int64_t number) {
  for (far_lent *it = at->lent; it; it = it->next)
    if (it->number == number) return keep(it->run), it->run;
  return 0;
}
//// far_gave
/* What such a function gave, as a line for the library that called it. */
static text *far_gave(far_waiting *call, closure *run, text *given, text *made) {
  error *why = failed;
  failed = 0;
  if (run) drop(run);
  else drop(given);
  text *line = text_say(text_room(64), "{\"");
  if (made && !why) line = text_add(text_say(line, "value\":"), made), drop(made);
  else {
    text *said = why ? why->kind->words(why) : text_say(text_room(0), "the program no longer has this function");
    if (call->lost) drop(call->lost);
    call->lost = why, call->from = run;
    line = json_quote(text_say(text_add_int(text_say(line, "lost\":"), ++call->losses), ",\"said\":"), said);
    drop(said);
  }
  return text_say(line, "}");
}
//// far_dropped
/* No library has the function with this number any more. */
static void far_dropped(far_engine *at, int64_t number) {
  for (far_lent **it = &at->lent; *it; it = &(*it)->next) {
    if ((*it)->number != number) continue;
    far_lent *gone = *it;
    *it = gone->next;
    far_unlent(gone);
    return;
  }
}
//// far_outcome
/* What a call gives that is over: 0 for well, 3 for badly, and 4 and more where the
   program's own error with that number less 4 ended it. */
static T_Option_Text far_outcome(far_waiting *call, int how, text *answer) {
  if (far_lost.why) drop(far_lost.why), far_lost.why = 0;
  if (call->lost && how - 4 == call->losses) far_lost.why = call->lost, far_lost.from = call->from;
  else if (call->lost) drop(call->lost);
  if (!how) return (T_Option_Text){true, answer};
  drop(far_failure);
  far_failure = answer;
  return (T_Option_Text){0};
}
//// far_unlent
/* Lets go of what no library has any more. */
static void far_unlent(far_lent *it) {
#if defined LIDRA_CALLED && defined SHARES && defined __linux__
  if (!it->of) wide_keep(it->run, -1);
  else drop(it->run);
#else
  drop(it->run);
#endif
  free(it);
}
//// far_gone
/* What this call may let go of: in a package what it lent itself. */
static far_lent *far_gone(far_engine *at) {
  far_lent *mine = at->gone;
#ifdef LIDRA_CALLED
  mine = 0;
  for (far_lent *one, **it = &at->gone; (one = *it);) {
    if (one->of == this_call || !one->of) *it = one->next, one->next = mine, mine = one;
    else it = &one->next;
  }
#else
  at->gone = 0;
#endif
  return mine;
}
//// far_forget_all
/* Ends what a call has under way and lent, before its memory goes.
   @spec CARRIED-006 */
static void far_forget_all(void) {
#ifdef LIDRA_CALLED
  for (int i = 0; i < far_count; i++) {
    far_engine *at = far_at(i);
    pthread_mutex_lock(&at->lock);
    for (far_waiting *one, **it = &at->waiting; (one = *it);) {
      if (one->of != this_call) {
        it = &one->next;
        continue;
      }
      *it = one->next;
      if (at->id && (one->given || one->runs)) LASTS(far_refuse(at, one->asked));
      if (one->given) drop(one->given);
    }
    for (far_lent *one, **it = &at->lent; (one = *it);) {
      if (one->of == this_call && !one->wide) {
        *it = one->next;
        continue;
      }
#if defined SHARES && defined __linux__
      if (one->of == this_call) one->of = 0, wide_keep(one->run, 1);
#endif
      it = &one->next;
    }
    for (far_lent *next, *one = far_gone(at); one; one = next) {
      next = one->next;
      /* The rest is the call's own memory. */
      if (one->wide && one->of) free(one);
      else if (one->wide) far_unlent(one);
    }
    pthread_mutex_unlock(&at->lock);
  }
#endif
}
//// far_end
/* @spec LIB-016 */
static void far_end(void) {
  for (int i = 0; i < far_count; i++) {
    far_end_one(far_at(i));
#ifdef LIDRA_CALLED
    /* The program may go on to end other things, which may call again. */
    if (!far_at(i)->waiting) far_at(i)->id = 0, pthread_mutex_unlock(&far_at(i)->lock);
#endif
  }
}
//// far_end_one
static void far_end_one(far_engine *at) {
  pthread_mutex_lock(&at->lock);
  if (!at->id) return;
  if (at->leaves) {
    far_send(at);
    close(at->to);
    for (int i = 0; i < 100; i++) {
      if (waitpid(at->id, 0, WNOHANG)) return;
      poll(0, 0, i < 50 ? 1 : 10);
    }
  }
  kill(at->id, SIGKILL);
  waitpid(at->id, 0, 0);
}
//// far_home
/* The language of the engine that has something, or of the first if it is gone. */
static text *far_home(T_Held held) {
  const char *key = far_at(0)->is->key;
  for (int i = 0; i < far_count; i++)
    if (far_at(i)->born == held->born) key = far_at(i)->is->key;
  return text_of(key, strlen(key));
}
//// shape_of_Held
/* Something that stays in a library: its number there, which engine made it, and
   what frees it. Where that is -2, nothing holds it, and `freed` is the value as JSON.
   @spec IMP-023 */
struct Held {
  head head;
  int64_t number, born;
  text *freed;
#ifdef LIDRA_CALLED
  struct Held *next, **at;
#endif
};
//// far_forget_held
/* Lets go of what a call still holds in libraries.
   @spec CALLED-044 */
static void far_forget_held(void) {
#ifdef LIDRA_CALLED
  for (T_Held it = this_call->far_held; it; it = it->next)
    for (int i = 0; i < far_count; i++) far_drop(far_at(i), it);
#endif
}
//// end_Held
/* @spec IMP-025 */
static void end_Held(head *it) {
  T_Held held = (T_Held)it;
#ifdef LIDRA_CALLED
  call_locks();
  *held->at = held->next;
  if (held->next) held->next->at = held->at;
  call_unlocks();
#endif
  for (int i = 0; i < far_count; i++) far_drop(far_at(i), held);
  drop(held->freed);
  free(it);
}
//// far_drop
/* Tells an engine that nobody holds this any more, if it is one of its own. */
static void far_drop(far_engine *at, T_Held held) {
  if (!strcmp(at->is->key, "browser")) return far_beyond_drop(at, held);
  pthread_mutex_lock(&at->lock);
  if (at->id && at->born == held->born) {
    char start[48];
    snprintf(start, sizeof start, "{\"drop\":%lld,\"free\":", (long long)held->number);
    LASTS(at->unsent = text_say(json_quote(text_say(at->unsent, start), held->freed), "}\n"));
    at->leaves |= held->freed->size > 0;
    far_send(at);
  }
  pthread_mutex_unlock(&at->lock);
}
//// far_made
static T_Held far_made(int64_t number, int64_t born, text *freed) {
  T_Held made = make(sizeof *made, end_Held);
  share_Text(freed);
  keep(freed);
  made->number = number, made->born = born, made->freed = freed;
#ifdef LIDRA_CALLED
  call_locks();
  struct Held **all = &this_call->far_held;
  made->next = *all, made->at = all;
  if (*all) (*all)->at = &made->next;
  *all = made;
  call_unlocks();
  this_call->forgets[FORGET_FAR_HELD] = far_forget_held;
#endif
  return made;
}
//// far_held
static text *far_held(T_Held held) {
  if (held->born == -2) return keep(held->freed), held->freed;
  char made[64];
  return text_of(made, snprintf(made, sizeof made, "{\"$held\":[%lld,%lld]}", (long long)held->number, (long long)held->born));
}
//// far_take_held
/* Reads something that stays in the library: its number, its engine's, and what
   frees it. */
static bool far_take_held(json_from *from, T_Held *to) {
  int64_t numbers[2] = {0};
  text *word;
  const char *start = (json_next(from), from->at), *what = "something that stays in the library";
  if (json_next(from) != '{') return json_wrong(from, what);
  if (!json_open(from, '{', what) || !json_key(from, &word)) return false;
  bool fits = json_is(word, "$held");
  drop(word);
  if (!fits) return from->at = start, json_wrong(from, what);
  if (!json_open(from, '[', what)) return false;
  for (int i = 0; i < 2 && json_more(from, ']', i) > 0; i++) {
    bool minus;
    uint64_t n;
    if (!json_whole(from, 9, INT64_MAX, &minus, &n)) return false;
    numbers[i] = minus ? -(int64_t)n : (int64_t)n;
  }
  if (json_more(from, ']', 2) > 0) {
    if (!json_letters(from, &word)) return false;
    json_more(from, ']', 3);
  } else word = text_room(0);
  json_more(from, '}', 1);
  *to = far_made(numbers[0], numbers[1], word);
  return drop(word), true;
}
