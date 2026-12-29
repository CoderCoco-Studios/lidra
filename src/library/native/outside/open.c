//// close_now
/* Closes something, and notes what went wrong. */
static void close_now(void *what) {
  openable *it = what, **at = &opened;
  while (*at && *at != it) at = &(*at)->below;
  bool listed = *at;
  if (listed) *at = it->below;
  if (!it->closed) {
    it->closed = true;
    int why = it->close(it);
    if (why) say_trouble(why);
  }
  if (listed) drop(it);
}
//// still_open
/* @spec FLOW-057 */
static void still_open(openable *it) {
  if (it->closed) bug(caller, caller->code, " uses something after the with that opened it has closed it");
}
//// now_open
/* Puts something new on the list of what is open, which holds it too. */
static void *now_open(void *what, int (*close)(openable *)) {
  openable *it = what;
  it->close = close;
  it->closed = false;
  it->below = opened;
  opened = it;
  keep(it);
  return it;
}
//// open_file
/* A file being read, or the text of a mock one. */
typedef struct { openable base; text *name, *whole; FILE *file; int64_t at; } open_file;
//// shape_of_Reader
struct Reader { open_file it; };
//// end_Reader
static void end_Reader(head *it) {
  drop(((open_file *)it)->name);
  drop(((open_file *)it)->whole);
  free(it);
}
//// close_reading
static int close_reading(openable *it) {
  if (((open_file *)it)->file) fclose(((open_file *)it)->file);
  return 0;
}
//// files_open
static T_Option_Reader files_open(T_Files files, text *name) {
  text *path = full_path(files, name);
  if (!path) return (T_Option_Reader){0};
  text *whole = 0;
  FILE *file = 0;
  if (files->store) {
    HOLD;
    T_Option_Text found = map_get_Text_Text(((mock_store *)files->store)->files, path);
    LET_GO;
    whole = found.has ? found.value : 0;
  } else {
    file = fopen(path->at, "rb");
    if (!file && errno != ENOENT && errno != ENOTDIR) say_trouble(errno);
  }
  drop(path);
  if (!file && !whole) return (T_Option_Reader){0};
  T_Reader made = make(sizeof *made, end_Reader);
  share_Text(name);
  keep(name);
  made->it = (open_file){made->it.base, name, whole, file, 0};
  return (T_Option_Reader){true, now_open(made, close_reading)};
}
//// shape_of_Lines
struct Lines { head head; T_Reader from; };
//// end_Lines
static void end_Lines(head *it) {
  drop(((T_Lines)it)->from);
  free(it);
}
//// reader_lines
static T_Lines reader_lines(T_Reader from) {
  still_open(&from->it.base);
  T_Lines made = make(sizeof *made, end_Lines);
  made->from = from;
  return made;
}
//// lines_name
static text *lines_name(T_Lines lines) {
  return reader_name(lines->from);
}
//// lines_next
/* The next line without its end, or nothing after the last.
   @spec FLOW-034 */
static T_Option_Text lines_next(T_Lines lines) {
  open_file *from = &lines->from->it;
  still_open(&from->base);
  text *line;
  bool ended;
  if (from->whole) {
    text *whole = from->whole;
    if (from->at >= whole->size) return (T_Option_Text){0};
    const char *start = whole->at + from->at, *end = memchr(start, '\n', whole->size - from->at);
    int64_t size = end ? end - start : whole->size - from->at;
    from->at += size + 1;
    line = text_of(start, size);
    ended = end;
  } else {
    line = text_room(80);
    int letter;
    while ((letter = getc(from->file)) != EOF && letter != '\n') {
      if (line->size == line->room) line = text_open(line, 1);
      line->at[line->size++] = letter;
    }
    if (ferror(from->file)) say_trouble(errno);
    if (letter == EOF && !line->size) {
      drop(line);
      return (T_Option_Text){0};
    }
    ended = letter == '\n';
  }
  if (ended && line->size && line->at[line->size - 1] == '\r') line->size--;
  if (!is_text(line)) file_trouble = text_say(text_room(0), "it is not UTF-8 text");
  return (T_Option_Text){true, line};
}
//// shape_of_Writer
/* A file being written. A mock one gets its text when it is closed. */
struct Writer { openable base; text *name, *path, *whole; FILE *file; head *store; };
//// end_Writer
static void end_Writer(head *it) {
  T_Writer file = (T_Writer)it;
  drop(file->name);
  drop(file->path);
  drop(file->whole);
  drop(file->store);
  free(file);
}
//// writer_name
static text *writer_name(T_Writer file) {
  keep(file->name);
  return file->name;
}
//// close_writing
static int close_writing(openable *it) {
  T_Writer file = (T_Writer)it;
  if (file->file) return fclose(file->file) ? errno : 0;
  mock_store *store = (mock_store *)file->store;
  if (store->full) return ENOSPC;
  HOLD;
  store_put(store, file->path, file->whole);
  LET_GO;
  return 0;
}
//// files_create
/* Opens a file to write from its start, or to add to its end. */
static T_Option_Writer files_create(T_Files files, text *name, bool adds) {
  text *path = full_path(files, name);
  if (!path) return (T_Option_Writer){0};
  FILE *file = 0;
  text *whole = text_room(0);
  if (files->store) {
    mock_store *store = store_of(files);
    HOLD;
    T_Option_Text old = map_get_Text_Text(store->files, path);
    bool folder = store_is_folder(store, path);
    if (folder) say_trouble(EISDIR);
    else if (old.has && adds) whole = text_add(whole, old.value);
    else store_set(store, path, whole), drop(whole), whole = text_room(0);
    LET_GO;
    if (old.has) drop(old.value);
    if (folder) return drop(path), drop(whole), (T_Option_Writer){0};
    keep(store);
  } else if (!(file = open_making(path->at, adds ? "ab" : "wb"))) {
    say_trouble(errno);
    drop(path);
    drop(whole);
    return (T_Option_Writer){0};
  }
  T_Writer made = make(sizeof *made, end_Writer);
  share_Text(name);
  keep(name);
  made->name = name, made->path = path, made->whole = whole, made->file = file, made->store = files->store;
  return (T_Option_Writer){true, now_open(made, close_writing)};
}
//// files_create_new
/* Opens a new file to write, or gives nothing when one is there.
   @spec OUT-026 */
static T_Option_Writer files_create_new(T_Files files, text *name) {
  if (!files->store) {
    text *path = full_path(files, name);
    if (!path) return (T_Option_Writer){0};
    /* `x` lets the system look and make in one step. */
    FILE *file = open_making(path->at, "wbx");
    if (!file) {
      if (errno != EEXIST) say_trouble(errno);
      drop(path);
      return (T_Option_Writer){0};
    }
    T_Writer made = make(sizeof *made, end_Writer);
    share_Text(name);
    keep(name);
    made->name = name, made->path = path, made->whole = text_room(0), made->file = file, made->store = 0;
    return (T_Option_Writer){true, now_open(made, close_writing)};
  }
  if (files_exists(files, name) || file_trouble) return (T_Option_Writer){0};
  return files_create(files, name, false);
}
//// disk_has
/* Waits until the disk has what was written to a file.
   @spec OUT-029 */
static void disk_has(FILE *file) {
  if (fflush(file)) return say_trouble(errno);
#ifdef _WIN32
  if (_commit(_fileno(file))) say_trouble(errno);
#else
#ifdef F_FULLFSYNC
  /* On a Mac, `fsync` alone leaves it in the disk's own memory. */
  if (fcntl(fileno(file), F_FULLFSYNC) != -1) return;
#endif
  /* What is no plain file, such as a pipe, has no disk to wait for. */
  if (fsync(fileno(file)) && errno != EINVAL && errno != ENOTSUP) say_trouble(errno);
#endif
}
//// writer_keep
static void writer_keep(T_Writer file) {
  still_open(&file->base);
  if (file->file) disk_has(file->file);
}
//// file_seek
#ifdef _WIN32
#define file_seek _fseeki64
#define file_tell _ftelli64
#else
#define file_seek fseeko
#define file_tell ftello
#endif
//// reader_read
/* The next bytes, or fewer at the end.
   @spec OUT-027 */
static text *reader_read(T_Reader reader, int64_t count) {
  open_file *from = &reader->it;
  still_open(&from->base);
  if (count < 0) bug(caller, caller->code, " reads fewer than 0 bytes");
  if (from->whole) {
    int64_t left = from->whole->size - from->at;
    if (count > left) count = left < 0 ? 0 : left;
    text *made = text_of(from->whole->at + (count ? from->at : 0), count);
    from->at += count;
    return made;
  }
  text *made = text_room(0);
  while (made->size < count) {
    int64_t next = count - made->size;
    if (next > 65536) next = 65536;
    made = text_open(made, next);
    size_t size = fread(made->at + made->size, 1, next, from->file);
    made->size += size;
    if (size < (size_t)next) break;
  }
  if (ferror(from->file)) say_trouble(errno), clearerr(from->file);
  return made;
}
//// reader_go_to
static void reader_go_to(T_Reader reader, int64_t place) {
  open_file *from = &reader->it;
  still_open(&from->base);
  if (place < 0) bug(caller, caller->code, " goes to a place before the first byte, which is 0");
  if (from->whole) from->at = place;
  else if (file_seek(from->file, place, SEEK_SET)) say_trouble(errno);
}
//// reader_place
static int64_t reader_place(T_Reader reader) {
  open_file *from = &reader->it;
  still_open(&from->base);
  if (from->whole) return from->at;
  int64_t place = file_tell(from->file);
  return place < 0 ? 0 : place;
}
//// reader_size
static int64_t reader_size(T_Reader reader) {
  open_file *from = &reader->it;
  still_open(&from->base);
  if (from->whole) return from->whole->size;
  int64_t place = file_tell(from->file);
  if (place < 0 || file_seek(from->file, 0, SEEK_END)) return 0;
  int64_t size = file_tell(from->file);
  file_seek(from->file, place, SEEK_SET);
  return size;
}
//// reader_name
static text *reader_name(T_Reader reader) {
  keep(reader->it.name);
  return reader->it.name;
}
//// shape_of_Editor
/* A file being changed where it is, which is read as any other. A mock one is put back when it
   is closed. */
struct Editor { open_file read; text *path; head *store; };
//// end_Editor
static void end_Editor(head *it) {
  drop(((T_Editor)it)->path);
  drop(((T_Editor)it)->store);
  end_Reader(it);
}
//// close_editing
static int close_editing(openable *it) {
  T_Editor file = (T_Editor)it;
  if (file->read.file) return fclose(file->read.file) ? errno : 0;
  mock_store *store = (mock_store *)file->store;
  if (store->full) return ENOSPC;
  HOLD;
  store_put(store, file->path, file->read.whole);
  LET_GO;
  return 0;
}
//// files_edit
/* @spec OUT-025 */
static T_Option_Editor files_edit(T_Files files, text *name) {
  text *path = full_path(files, name);
  if (!path) return (T_Option_Editor){0};
  text *whole = 0;
  FILE *file = 0;
  if (files->store) {
    HOLD;
    T_Option_Text found = map_get_Text_Text(store_of(files)->files, path);
    LET_GO;
    whole = found.has ? found.value : 0;
  } else {
    file = fopen(path->at, "r+b");
    if (!file && errno != ENOENT && errno != ENOTDIR) say_trouble(errno);
  }
  if (!file && !whole) return drop(path), (T_Option_Editor){0};
  T_Editor made = make(sizeof *made, end_Editor);
  share_Text(name);
  keep(name);
  if (files->store) keep(files->store);
  made->read = (open_file){made->read.base, name, whole, file, 0};
  made->path = path, made->store = files->store;
  return (T_Option_Editor){true, now_open(made, close_editing)};
}
//// editor_lines
static T_Lines editor_lines(T_Editor file) { return reader_lines((T_Reader)file); }
//// editor_read
static text *editor_read(T_Editor file, int64_t count) { return reader_read((T_Reader)file, count); }
//// editor_go_to
static void editor_go_to(T_Editor file, int64_t place) { reader_go_to((T_Reader)file, place); }
//// editor_place
static int64_t editor_place(T_Editor file) { return reader_place((T_Reader)file); }
//// editor_size
static int64_t editor_size(T_Editor file) { return reader_size((T_Reader)file); }
//// editor_name
static text *editor_name(T_Editor file) { return reader_name((T_Reader)file); }
//// editor_write
/* Writes over what is at its place.
   @spec OUT-028 */
static void editor_write(T_Editor file, text *what) {
  open_file *it = &file->read;
  still_open(&it->base);
  if (!what->size) return;
  if (it->file) {
    /* C asks for a move between reading and writing. */
    if (file_seek(it->file, 0, SEEK_CUR) || fwrite(what->at, 1, what->size, it->file) != (size_t)what->size || file_seek(it->file, 0, SEEK_CUR)) say_trouble(errno), clearerr(it->file);
    return;
  }
  int64_t end = it->at + what->size, more = end > it->whole->size ? end - it->whole->size : 0;
  keep(what);
  it->whole = text_open(it->whole, more);
  memset(it->whole->at + it->whole->size, 0, more);
  it->whole->size += more;
  memcpy(it->whole->at + it->at, what->at, what->size);
  drop(what);
  it->at = end;
}
//// editor_cut
static void editor_cut(T_Editor file, int64_t at) {
  open_file *it = &file->read;
  still_open(&it->base);
  if (at < 0) bug(caller, caller->code, " cuts at a place before the first byte, which is 0");
  if (at < editor_size(file)) {
    if (it->file) {
#ifdef _WIN32
      int why = fflush(it->file) ? errno : _chsize_s(_fileno(it->file), at);
#else
      int why = fflush(it->file) || ftruncate(fileno(it->file), at) ? errno : 0;
#endif
      if (why) return say_trouble(why);
    } else it->whole = text_open(it->whole, 0), it->whole->size = at;
  }
  if (editor_place(file) > at) editor_go_to(file, at);
}
//// editor_keep
static void editor_keep(T_Editor file) {
  still_open(&file->read.base);
  if (file->read.file) disk_has(file->read.file);
}
//// writer_write
static void writer_write(T_Writer file, text *what) {
  still_open(&file->base);
  writer_put(file, what->at, what->size);
}
//// writer_put
/* Gives whether it was written, and notes what went wrong. */
static bool writer_put(T_Writer file, const char *at, int64_t size) {
  if (!file->file) {
    HOLD;
    file->whole = text_put(file->whole, at, size);
    LET_GO;
  } else if (fwrite(at, 1, size, file->file) != (size_t)size) return say_trouble(errno), false;
  return true;
}
//// is_text
static bool is_text(text *what) {
  int step;
  for (int64_t at = 0; at < what->size; at += step)
    if (!(step = character((const unsigned char *)what->at + at, what->size - at))) return false;
  return true;
}
