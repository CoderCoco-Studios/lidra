//// shape_of_Random
/* The system's own source of chance, or a row that only looks random. */
struct Random { head head; bool mocked; uint64_t seed; };
//// real_random
static struct Random real_random;
//// end_Random
static void end_Random(head *it) { free(it); }
//// mock_random
static T_Random mock_random(int64_t seed) {
  T_Random made = make(sizeof *made, end_Random);
  made->mocked = true, made->seed = seed;
  return made;
}
//// next_of_row
/* The next number of a row that a seed decides, the same on every machine. */
static uint64_t next_of_row(uint64_t *seed) {
  uint64_t made = (*seed += 0x9e3779b97f4a7c15);
  made = (made ^ made >> 30) * 0xbf58476d1ce4e5b9;
  made = (made ^ made >> 27) * 0x94d049bb133111eb;
  return made ^ made >> 31;
}
//// random_fill
/* @spec OUT-031, OUT-062 */
static void random_fill(T_Random random, void *to, int64_t size) {
  if (random->mocked) {
    HOLD;
    for (int64_t at = 0; at < size; at += 8) {
      uint64_t next = next_of_row(&random->seed);
      memcpy((char *)to + at, &next, size - at < 8 ? size - at : 8);
    }
    LET_GO;
  } else system_random(to, size);
}
//// system_random
static void system_random(void *to, int64_t size) {
#ifdef _WIN32
  extern __declspec(dllimport) unsigned char __stdcall SystemFunction036(void *, unsigned long);
  for (int64_t at = 0; at < size; at += 1 << 20)
    if (!SystemFunction036((char *)to + at, size - at < 1 << 20 ? size - at : 1 << 20)) bug(running, "the system gives no random numbers", "");
#elif defined __linux__
  /* Older systems have no function for it, and still older ones only the file.
     @spec LINUX-021 */
  extern long syscall(long, ...);
#ifdef __x86_64__
  enum { GETRANDOM = 318 };
#else
  enum { GETRANDOM = 278 };
#endif
  int file = -1;
  for (int64_t at = 0; at < size;) {
    long got = file < 0 ? syscall(GETRANDOM, (char *)to + at, (size_t)(size - at), 0) : read(file, (char *)to + at, size - at);
    if (got > 0) at += got;
    else if (got < 0 && errno == EINTR) continue;
    else if (file >= 0 || (file = open("/dev/urandom", O_RDONLY | O_CLOEXEC)) < 0) {
      if (file >= 0) close(file);
      bug(running, "the system gives no random numbers", "");
    }
  }
  if (file >= 0) close(file);
#else
  extern int getentropy(void *, size_t);
  for (int64_t at = 0; at < size; at += 256)
    if (getentropy((char *)to + at, size - at < 256 ? size - at : 256)) bug(running, "the system gives no random numbers", "");
#endif
}
//// below_limit
/* Turns a number that is any at all into one below a limit, where each is as
   likely. The few numbers that would favor some are refused. No limit is 0. */
static bool below_limit(uint64_t any, uint64_t limit, uint64_t *to) {
  if (!limit) return *to = any, true;
  if (any < -limit % limit) return false;
  return *to = any % limit, true;
}
//// range_size
/* How many numbers a range holds, 0 for all there are. */
static uint64_t range_size(T_Range range, const site *at) {
  if (range.from > range.end || (range.from == range.end && !range.whole)) bug(at, at->code, " chooses from a range that holds nothing");
  return (uint64_t)range.end - (uint64_t)range.from + range.whole;
}
//// random_whole
static int64_t random_whole(T_Random random, T_Range range, const site *at) {
  uint64_t size = range_size(range, at), any, made;
  do random_fill(random, &any, sizeof any);
  while (!below_limit(any, size, &made));
  return (int64_t)((uint64_t)range.from + made);
}
//// random_bytes
static text *random_bytes(T_Random random, int64_t count, const site *at) {
  if (count < 0) bug(at, at->code, " asks for fewer than 0 bytes");
  text *made = text_room(count);
  random_fill(random, made->at, count);
  made->size = count;
  return made;
}
//// random_id
/* A UUID of the random kind. */
static text *random_id(T_Random random) {
  unsigned char any[16];
  char made[40], *at = made;
  random_fill(random, any, sizeof any);
  any[6] = (any[6] & 0x0f) | 0x40, any[8] = (any[8] & 0x3f) | 0x80;
  for (int i = 0; i < 16; i++) at += snprintf(at, 4, i == 4 || i == 6 || i == 8 || i == 10 ? "-%02x" : "%02x", any[i]);
  return text_of(made, 36);
}
//// dice_rolled
/* The number rolled, and the seed of the next dice.
   @spec OUT-032 */
static T_List_Int dice_rolled(int64_t seed, T_Range range, const site *at) {
  uint64_t size = range_size(range, at), row = seed, made;
  while (!below_limit(next_of_row(&row), size, &made)) {}
  T_List_Int rolled = list_add_Int(list_room_Int(2), (int64_t)((uint64_t)range.from + made));
  return list_add_Int(rolled, (int64_t)row);
}
//// must_stop
/* Whether this task is to stop as soon as it can. What it has started must be
   ended before `stop_here`. */
static bool must_stop(void) {
#ifdef TASKS
#ifdef __wasm__
  if (look_at_limits) look_at_limits();
#endif
  return __atomic_load_n(&me->stop, __ATOMIC_RELAXED) && !held;
#else
  return false;
#endif
}
//// not_inside
/* Ends a test that needs what WebAssembly has no place for. The tool builds no other
   program that does, and leaves such a test out.
   @spec WASM-012 */
static _Noreturn void not_inside(const char *what) { raised(&nowhere, "%s is not in a program that is WebAssembly", what); }
//// how_long
/* How long to wait for something outside before looking at whether to stop, in
   milliseconds. */
static int how_long(void) {
#ifdef TASKS
  return me->of ? 20 : -1;
#else
  return -1;
#endif
}
//// shape_of_Programs
/* The programs of this machine, or answers for a test. `only` narrows it to one,
   and `none` to not even that. */
struct Programs { head head; bool mocked, none; T_Map_Text_Ran answers; text *only; };
//// real_programs
static struct Programs real_programs;
//// end_Programs
static void end_Programs(head *it) {
  drop(((T_Programs)it)->answers);
  drop(((T_Programs)it)->only);
  free(it);
}
//// mock_programs
/* @spec OUT-062 */
static T_Programs mock_programs(T_Map_Text_Ran answers) {
  T_Programs made = make(sizeof *made, end_Programs);
  share_Map_Text_Ran(answers);
  made->mocked = true, made->none = false, made->answers = answers, made->only = 0;
  return made;
}
//// programs_only
/* @spec OUT-042 */
static T_Programs programs_only(T_Programs programs, text *name) {
  T_Programs made = make(sizeof *made, end_Programs);
  made->mocked = programs->mocked, made->answers = programs->answers;
  if (made->answers) keep(made->answers);
  made->none = programs->none || (programs->only && !text_same(programs->only, name));
  made->only = made->none ? programs->only : name;
  share_Text(made->only);
  keep(made->only);
  return made;
}
//// program_allowed
static bool program_allowed(T_Programs programs, text *name) {
  if (!programs->only || (!programs->none && text_same(programs->only, name))) return true;
  say_why(programs->none ? "nothing may be run here" : "only ");
  if (!programs->none) file_trouble = text_say(text_add(file_trouble, programs->only), " may be run here");
  return false;
}
//// program_answer
/* What a mock program did. */
static T_Ran program_answer(T_Programs programs, text *name, T_List_Text words) {
  text *line = text_of(name->at, name->size);
  for (int64_t i = 0; i < words->count; i++) line = text_add(text_say(line, " "), words->items[i]);
  T_Option_Ran found = map_get_Text_Ran(programs->answers, line);
  if (!found.has) {
    say_why("this mock Programs has no answer for ");
    file_trouble = text_add(file_trouble, line);
  }
  drop(line);
  return found.has ? found.value : 0;
}
//// new_pipe
/* A pipe that this program reads from. */
static bool new_pipe(int ends[2]) {
#ifdef __linux__
  return !pipe2(ends, O_CLOEXEC);
#else
  return !pipe(ends) && fcntl(ends[0], F_SETFD, FD_CLOEXEC) != -1 && fcntl(ends[1], F_SETFD, FD_CLOEXEC) != -1;
#endif
}
//// new_pipe_out
/* A pipe that this program writes to. Where the system can tell any thread that the
   other side has closed it, `hush_pipes` is not enough. */
static bool new_pipe_out(int ends[2]) {
  if (!new_pipe(ends)) return false;
#ifdef F_SETNOSIGPIPE
  fcntl(ends[1], F_SETNOSIGPIPE, 1);
#endif
  return true;
}
//// new_bell
/* Two ends of a line within this program, to wait on beside sockets. */
static bool new_bell(int ends[2]) { return new_pipe(ends); }
//// close_ends
static void close_ends(int *ends, int count) {
  for (int i = 0; i < count; i++)
    if (ends[i] >= 0) close(ends[i]), ends[i] = -1;
}
//// begin_program
/* Starts a program with these words, and no shell. What it is given stands in
   `to`: its input, output and complaints, or -1 for what this program has.
   Gives 0, or what went wrong. */
static int begin_program(text *name, T_List_Text words, const int to[3], pid_t *id) {
  extern char **environ;
  bool fits = name->size && !memchr(name->at, 0, name->size);
  char **given = room_for(0, sizeof(char *), words->count + 2, 0);
  given[0] = strndup(name->at, name->size);
  given[words->count + 1] = 0;
  for (int64_t i = 0; i < words->count; i++) {
    fits = fits && !memchr(words->items[i]->at, 0, words->items[i]->size);
    given[i + 1] = strndup(words->items[i]->at, words->items[i]->size);
  }
#ifdef _WIN32
  int why = fits ? start_program(given[0], given, to, 3, id) : EINVAL;
#else
  posix_spawn_file_actions_t moves;
  posix_spawnattr_t how;
  sigset_t none, plain;
  posix_spawn_file_actions_init(&moves);
  posix_spawnattr_init(&how);
  for (int i = 0; i < 3; i++)
    if (to[i] >= 0) posix_spawn_file_actions_adddup2(&moves, to[i], i);
  sigemptyset(&none);
  sigemptyset(&plain);
  sigaddset(&plain, SIGPIPE);
  posix_spawnattr_setsigmask(&how, &none);
  posix_spawnattr_setsigdefault(&how, &plain);
  posix_spawnattr_setflags(&how, POSIX_SPAWN_SETSIGMASK | POSIX_SPAWN_SETSIGDEF);
  fflush(stdout);
  int why = fits ? posix_spawnp(id, given[0], &moves, &how, given, environ) : EINVAL;
  posix_spawn_file_actions_destroy(&moves);
  posix_spawnattr_destroy(&how);
#endif
  for (int64_t i = 0; i <= words->count; i++) free(given[i]);
  free(given);
  return why;
}
//// quiet_write
/* Writes to a program that may have stopped reading, which is no reason for this
   one to end. */
static ssize_t quiet_write(int to, const char *at, size_t size) {
  sigset_t before = hush_pipes();
  ssize_t wrote = write(to, at, size);
  unhush_pipes(before);
  return wrote;
}
//// program_code_of
static int64_t program_code_of(int status) {
#ifdef _WIN32
  return (uint32_t)status;
#endif
  return WIFSIGNALED(status) ? 128 + WTERMSIG(status) : WEXITSTATUS(status);
}
//// say_not_started
static void say_not_started(int why) {
  if (why == ENOENT) say_why("there is no such program");
#ifdef _WIN32
  else if (why == EBADMSG) say_why("it is a file of commands, which cannot be given a word that holds a quote, a percent sign or a line break");
#endif
  else say_trouble(why);
}
//// real_program
/* Gives a program its input and takes what it prints, both at once, since either
   may wait for the other.
   @spec OUT-040, OUT-008 */
static T_Ran real_program(text *name, T_List_Text words, text *typed) {
  int ends[6] = {-1, -1, -1, -1, -1, -1};
  pid_t id;
  if (!new_pipe_out(ends) || !new_pipe(ends + 2) || !new_pipe(ends + 4)) return say_trouble(errno), close_ends(ends, 6), (T_Ran)0;
  int why = begin_program(name, words, (int[]){ends[0], ends[3], ends[5]}, &id);
  close_ends(ends, 1);
  close_ends(ends + 3, 1);
  close_ends(ends + 5, 1);
  if (why) return say_not_started(why), close_ends(ends, 6), (T_Ran)0;
  fcntl(ends[1], F_SETFL, O_NONBLOCK);
  int64_t sent = 0;
  text *told[2] = {text_room(0), text_room(0)};
  if (!typed->size) close_ends(ends + 1, 1);
  while (ends[2] >= 0 || ends[4] >= 0) {
    struct pollfd all[3] = {{ends[1], POLLOUT}, {ends[2], POLLIN}, {ends[4], POLLIN}};
    poll(all, 3, how_long());
    if (must_stop()) {
      kill(id, SIGKILL);
      waitpid(id, 0, 0);
      close_ends(ends, 6);
      drop(told[0]);
      drop(told[1]);
      return 0;
    }
    if (all[0].revents) {
      ssize_t wrote = quiet_write(ends[1], typed->at + sent, typed->size - sent);
      if (wrote > 0) sent += wrote;
      if (sent == typed->size || (wrote < 0 && errno != EAGAIN && errno != EINTR)) close_ends(ends + 1, 1);
    }
    for (int i = 0; i < 2; i++) {
      if (!all[i + 1].revents) continue;
      text *to = told[i] = text_open(told[i], 65536);
      ssize_t size = read(ends[2 + 2 * i], to->at + to->size, to->room - to->size);
      if (size > 0) to->size += size;
      else if (!size || (errno != EINTR && errno != EAGAIN)) close_ends(ends + 2 + 2 * i, 1);
    }
  }
  close_ends(ends + 1, 1);
  int status = 0;
  while (waitpid(id, &status, how_long() < 0 ? 0 : WNOHANG) <= 0) {
    if (must_stop()) kill(id, SIGKILL);
    if (how_long() > 0) poll(0, 0, 1);
  }
  if (!is_text(told[0]) || !is_text(told[1])) {
    say_why("what it printed is not UTF-8 text");
    drop(told[0]);
    drop(told[1]);
    return 0;
  }
  T_Ran made = make(sizeof *made, end_Ran);
  made->f0 = program_code_of(status), made->f1 = told[0], made->f2 = told[1];
  return made;
}
//// programs_run
static T_Option_Ran programs_run(T_Programs programs, text *name, T_List_Text words, text *typed) {
  if (!program_allowed(programs, name)) return (T_Option_Ran){0};
  T_Ran made = programs->mocked ? program_answer(programs, name, words) : real_program(name, words, typed);
  return (T_Option_Ran){made, made};
}
//// line_source
/* Lines that come from somewhere outside, a piece at a time. */
typedef struct { int from; int64_t at, size; char room[4096]; } line_source;
//// source_line
/* The next line without its end, or nothing after the last or when this task is
   to stop. */
static text *source_line(line_source *it) {
  text *line = text_room(80);
  for (bool any = false;; any = true) {
    if (it->at == it->size) {
      struct pollfd one = {it->from, POLLIN};
      while (!poll(&one, 1, how_long()) && !must_stop()) {}
      ssize_t size = must_stop() ? 0 : read(it->from, it->room, sizeof it->room);
      it->at = 0, it->size = size > 0 ? size : 0;
      if (size < 0 && errno == EINTR) continue;
      if (size <= 0) {
        if (line->size) return line;
        return drop(line), (text *)0;
      }
    }
    const char *start = it->room + it->at, *end = memchr(start, '\n', it->size - it->at);
    int64_t size = end ? end - start : it->size - it->at;
    line = text_put(line, start, size);
    it->at += size + (end != 0);
    if (!end) continue;
    if (line->size && line->at[line->size - 1] == '\r') line->size--;
    return line;
  }
}
//// shape_of_Running
/* A program that runs beside this one, or what a mock one printed. */
struct Running { openable base; text *name; T_Ran told; int64_t at; pid_t id; line_source lines; };
//// end_Running
static void end_Running(head *it) {
  drop(((T_Running)it)->name);
  drop(((T_Running)it)->told);
  free(it);
}
//// close_program
/* Asks a program to end, and after two seconds sees to it. */
static int close_program(openable *what) {
  T_Running it = (T_Running)what;
  if (it->told) return 0;
  close(it->lines.from);
  if (waitpid(it->id, 0, WNOHANG)) return 0;
  kill(it->id, SIGTERM);
  for (int i = 0; i < 200; i++) {
    poll(0, 0, i < 20 ? 1 : 10);
    if (waitpid(it->id, 0, WNOHANG)) return 0;
  }
  kill(it->id, SIGKILL);
  waitpid(it->id, 0, 0);
  return 0;
}
//// programs_start
/* @spec OUT-041 */
static T_Option_Running programs_start(T_Programs programs, text *name, T_List_Text words) {
  if (!program_allowed(programs, name)) return (T_Option_Running){0};
  T_Ran told = 0;
  int ends[2] = {-1, -1};
  pid_t id = 0;
  if (programs->mocked) {
    if (!(told = program_answer(programs, name, words))) return (T_Option_Running){0};
  } else {
    int nothing = open("/dev/null", O_RDONLY | O_CLOEXEC);
    int why = new_pipe(ends) ? begin_program(name, words, (int[]){nothing, ends[1], -1}, &id) : errno;
    close_ends(&nothing, 1);
    close_ends(ends + 1, 1);
    if (why) return say_not_started(why), close_ends(ends, 2), (T_Option_Running){0};
  }
  T_Running made = make(sizeof *made, end_Running);
  share_Text(name);
  keep(name);
  made->name = name, made->told = told, made->at = 0, made->id = id;
  made->lines.from = ends[0], made->lines.at = made->lines.size = 0;
  return (T_Option_Running){true, now_open(made, close_program)};
}
//// shape_of_Printed
struct Printed { head head; T_Running from; };
//// end_Printed
static void end_Printed(head *it) {
  drop(((T_Printed)it)->from);
  free(it);
}
//// running_lines
static T_Printed running_lines(T_Running from) {
  still_open(&from->base);
  T_Printed made = make(sizeof *made, end_Printed);
  made->from = from;
  return made;
}
//// printed_name
static text *printed_name(T_Printed lines) {
  keep(lines->from->name);
  return lines->from->name;
}
//// printed_next
static T_Option_Text printed_next(T_Printed lines) {
  T_Running from = lines->from;
  still_open(&from->base);
  text *line;
  if (from->told) {
    text *all = from->told->f1;
    if (from->at >= all->size) return (T_Option_Text){0};
    const char *start = all->at + from->at, *end = memchr(start, '\n', all->size - from->at);
    int64_t size = end ? end - start : all->size - from->at;
    from->at += size + 1;
    line = text_of(start, size);
  } else line = source_line(&from->lines);
  if (line && !is_text(line)) say_why("what it printed is not UTF-8 text");
  return (T_Option_Text){line, line};
}
