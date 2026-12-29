//// mock_store
/* The files of a mock `Files`, shared with every folder of it. A folder of its
   own has a name that ends in `/`. */
typedef struct { head head; T_Map_Text_Text files; bool full; } mock_store;
//// end_mock_store
static void end_mock_store(head *it) {
  drop(((mock_store *)it)->files);
  free(it);
}
//// shape_of_Files
/* Files as a whole, or those in one folder, or none, and why. */
struct Files { head head; head *store; text *folder; const char *none; };
//// real_files
static struct Files real_files;
//// end_Files
static void end_Files(head *it) {
  drop(((T_Files)it)->store);
  drop(((T_Files)it)->folder);
  free(it);
}
//// mock_files
static T_Files mock_files(T_Map_Text_Text files, bool full) {
  mock_store *store = make(sizeof *store, end_mock_store);
  store->files = map_empty_Text_Text();
  store->full = full;
  share(store, 0);
  share_Map_Text_Text(files);
  T_Files made = make(sizeof *made, end_Files);
  made->store = &store->head, made->folder = 0, made->none = 0;
  for (int64_t i = 0; i < files->used; i++) {
    if (!files->entries[i].live) continue;
    keep(files->entries[i].value);
    store->files = map_put_Text_Text(store->files, tidy_path(0, files->entries[i].key), files->entries[i].value);
  }
  drop(files);
  return made;
}
//// tidy_path
/* A path without `.`, `..` and doubled slashes, inside a folder if there is one.
   Nothing when it leads out of that folder.
   @spec STR-051 */
static text *tidy_path(text *folder, text *name) {
  bool from_top = name->size && is_slash(name->at[0]);
  int64_t before = 0;
#ifdef _WIN32
  /* `C:` and `//machine` come before the first name. */
  if (name->size > 1 && name->at[1] == ':' && (name->size == 2 || is_slash(name->at[2]))) from_top = true, before = 2;
  else if (name->size > 2 && from_top && is_slash(name->at[1]) && !is_slash(name->at[2])) before = 1;
#endif
  if (folder && from_top) return 0;
  text *made = folder ? text_add(text_room(folder->size + name->size + 1), folder) : text_room(name->size + 1);
  made = text_put(made, before == 1 ? "/" : name->at, before);
  if (from_top) made = text_say(made, "/");
  int64_t least = made->size;
  for (int64_t at = before; at < name->size;) {
    int64_t end = at;
    while (end < name->size && !is_slash(name->at[end])) end++;
    int64_t size = end - at;
    const char *part = name->at + at;
    at = end + 1;
    if (!size || (size == 1 && part[0] == '.')) continue;
    if (size == 2 && part[0] == '.' && part[1] == '.') {
      if (made->size > least) {
        while (made->size > least && made->at[made->size - 1] != '/') made->size--;
        if (made->size > least) made->size--;
        continue;
      }
      if (folder) {
        drop(made);
        return 0;
      }
      if (from_top) continue;
      made = text_say(made, made->size ? "/.." : "..");
      least = made->size;
      continue;
    }
    if (made->size && made->at[made->size - 1] != '/') made = text_say(made, "/");
    made = text_put(made, part, size);
  }
  return made;
}
//// is_slash
static inline bool is_slash(char letter) {
#ifdef _WIN32
  if (letter == '\\') return true;
#endif
  return letter == '/';
}
//// file_trouble
/* What went wrong with the last file, if it was more than not being there. */
#ifndef LIDRA_CALLED
static _Thread_local text *file_trouble;
#endif
//// file_problem
static T_Option_Text file_problem(void) {
  text *what = file_trouble;
  file_trouble = 0;
  return what ? (T_Option_Text){true, what} : (T_Option_Text){0};
}
//// say_trouble
/* Keeps the system's words for what went wrong. */
static void say_trouble(int why) {
  file_trouble = text_say(text_room(0), strerror(why));
  if (file_trouble->at[0] >= 'A' && file_trouble->at[0] <= 'Z') file_trouble->at[0] += 'a' - 'A';
}
//// say_why
static void say_why(const char *why) {
#ifndef LIDRA_CALLED
  drop(file_trouble);
#endif
  file_trouble = text_say(text_room(0), why);
}
//// files_inside
static T_Files files_inside(T_Files files, text *folder) {
  T_Files made = make(sizeof *made, end_Files);
  made->store = files->store;
  if (files->store) keep(files->store);
  text *whole = files->none ? 0 : tidy_path(files->folder, folder);
  made->none = files->none ? files->none : whole ? 0 : "it is outside its folder";
  if (whole) share_Text(whole);
  made->folder = whole;
  drop(files);
  drop(folder);
  return made;
}
//// files_of_app
/* Where the system keeps what an app saves for the person who runs it.
   @spec OUT-024 */
static T_Files files_of_app(T_Files files, text *name) {
  T_Files made = make(sizeof *made, end_Files);
  made->store = files->store, made->folder = 0, made->none = files->none;
  if (files->store) keep(files->store);
  bool fits = name->size && name->at[0] != '.' && !memchr(name->at, 0, name->size);
  for (int64_t i = 0; i < name->size; i++) fits = fits && !is_slash(name->at[i]) && name->at[i] != ':';
  if (!fits) made->none = "that is not a name an app can have";
  if (files->folder) made->none = "what apps save is outside its folder";
  if (!made->none) {
    text *base = text_room(64);
#if defined(_WIN32)
    const char *home = getenv("APPDATA"), *inside = "";
#elif defined(__APPLE__)
    const char *home = getenv("HOME"), *inside = "/Library/Application Support";
#else
    const char *home = getenv("XDG_DATA_HOME"), *inside = "";
    if (!home || home[0] != '/') home = getenv("HOME"), inside = "/.local/share";
#endif
    if (files->store) base = text_say(base, "apps");
    else if (home && *home) base = text_say(text_say(base, home), inside);
    else made->none = "the system names no folder for what apps save";
    base = text_add(text_say(base, "/"), name);
    share_Text(base);
    made->folder = base;
  }
  drop(files);
  drop(name);
  return made;
}
//// full_path
/* Where a file is, or nothing when it is outside the folder it must be in. */
static text *full_path(T_Files files, text *name) {
  if (files->none) return say_why(files->none), (text *)0;
  text *path = tidy_path(files->folder, name);
  if (path && memchr(path->at, 0, path->size)) return drop(path), say_why("no file has such a name"), (text *)0;
  /* The system wants a name that ends in 0, and calls this folder `.`. */
  if (path && !files->store) path = text_put(path->size ? path : text_say(path, "."), "", 1), path->size--;
#ifdef _WIN32
  const char *why = path && !files->store ? no_such_name(path->at) : 0;
  if (why) return drop(path), say_why(why), (text *)0;
#endif
  if (path && (files->store || !files->folder || stays_inside(files->folder, path))) return path;
  drop(path);
  say_why("it is outside the folder ");
  file_trouble = files->folder->size ? text_add(file_trouble, files->folder) : text_say(file_trouble, ".");
  return 0;
}
//// stays_inside
/* Whether a path is still in its folder once every link in it is followed. What
   is not there cannot lead anywhere.
   @spec OUT-023 */
static bool stays_inside(text *folder, text *path) {
  text *start = text_put(text_add(text_room(folder->size + 2), folder), "", 1);
  char *top = realpath(start->size > 1 ? start->at : ".", 0);
  drop(start);
  if (!top) return true;
  char *part = strdup(path->at), *whole;
  /* The nearest folder that is there says where the rest would go. */
  while (!(whole = realpath(part, 0))) {
    struct stat link;
    /* A link to what is not there yet would be followed when it is written. */
    if (!lstat(part, &link) && S_ISLNK(link.st_mode)) break;
    char *slash = strrchr(part, '/');
    if (slash == part) part[1] = 0;
    else if (slash) *slash = 0;
    else strcpy(part, ".");
  }
  free(part);
  size_t size = strlen(top);
  bool stays = whole && strncmp(whole, top, size) == 0 && (top[size - 1] == '/' || !whole[size] || whole[size] == '/');
  free(top);
  free(whole);
  return stays;
}
//// store_of
static mock_store *store_of(T_Files files) { return (mock_store *)files->store; }
//// store_is_folder
/* Whether a mock folder is there: it was made, or something is in it. */
static bool store_is_folder(mock_store *store, text *path) {
  if (!path->size) return true;
  for (int64_t i = 0; i < store->files->used; i++) {
    text *name = store->files->entries[i].key;
    if (store->files->entries[i].live && starts(name, path->at, path->size) && name->size > path->size && name->at[path->size] == '/') return true;
  }
  return false;
}
//// store_set
/* Puts a file in the store. It keeps both texts. */
static void store_set(mock_store *store, text *path, text *what) {
  share_Text(path);
  share_Text(what);
  keep(path);
  keep(what);
  store->files = map_put_Text_Text(store->files, path, what);
}
//// store_put
/* @spec OUT-061 */
static void store_put(mock_store *store, text *path, text *what) {
  if (store->full) say_trouble(ENOSPC);
  else if (store_is_folder(store, path)) say_trouble(EISDIR);
  else store_set(store, path, what);
}
//// store_set_folder
/* Makes a folder of the mock path that ends at `size`. */
static void store_set_folder(mock_store *store, text *path, int64_t size) {
  text *folder = text_say(text_of(path->at, size), "/"), *none = text_room(0);
  store_set(store, folder, none);
  drop(folder);
  drop(none);
}
//// files_bytes
static T_Option_Bytes files_bytes(T_Files files, text *name) {
  text *path = full_path(files, name);
  if (!path) return (T_Option_Bytes){0};
  if (files->store) {
    HOLD;
    T_Option_Text found = map_get_Text_Text(store_of(files)->files, path);
    if (!found.has && store_is_folder(store_of(files), path)) say_trouble(EISDIR);
    LET_GO;
    drop(path);
    return (T_Option_Bytes){found.has, found.value};
  }
  FILE *file = fopen(path->at, "rb");
  drop(path);
  if (!file) {
    if (errno != ENOENT && errno != ENOTDIR) say_trouble(errno);
    return (T_Option_Bytes){0};
  }
  text *made = text_room(0);
  for (;;) {
    made = text_open(made, 65536);
    size_t size = fread(made->at + made->size, 1, made->room - made->size, file);
    if (!size) break;
    made->size += size;
  }
  int why = ferror(file) ? errno : 0;
  fclose(file);
  if (!why) return (T_Option_Bytes){true, made};
  say_trouble(why);
  drop(made);
  return (T_Option_Bytes){0};
}
//// files_read
static T_Option_Text files_read(T_Files files, text *name) {
  T_Option_Bytes made = files_bytes(files, name);
  if (made.has && !is_text(made.value)) {
    drop(made.value);
    say_why("it is not UTF-8 text");
    return (T_Option_Text){0};
  }
  return (T_Option_Text){made.has, made.value};
}
//// make_folders
/* Makes a folder, and those around it that are not there. Gives 0, or the
   system's number for what went wrong. */
static int make_folders(char *path) {
  struct stat there;
  if (!*path) return 0;
  if (!stat(path, &there)) return S_ISDIR(there.st_mode) ? 0 : ENOTDIR;
  for (char *at = path + 1;; at++) {
    if (*at && !is_slash(*at)) continue;
    char slash = *at;
    *at = 0;
    int why = 0;
    if (stat(path, &there)) {
      why = mkdir(path, 0777) && errno != EEXIST ? errno : 0;
    } else if (!S_ISDIR(there.st_mode)) why = ENOTDIR;
    *at = slash;
    if (why || !slash) return why;
  }
}
//// make_folder_of
/* Makes the folder that a file goes in. */
static int make_folder_of(const char *path) {
  char *folder = strdup(path), *end = folder + strlen(folder);
  while (end > folder && !is_slash(*end)) end--;
  *end = 0;
  int why = make_folders(folder);
  free(folder);
  return why;
}
//// open_making
/* Opens a file to write, and makes its folder if that is not there. */
static FILE *open_making(const char *path, const char *how) {
  FILE *file = fopen(path, how);
  if (file || errno != ENOENT) return file;
  int why = make_folder_of(path);
  return why ? errno = why, (FILE *)0 : fopen(path, how);
}
//// new_file
/* A file being written beside the one it will take the place of. */
typedef struct { FILE *file; char *to, *beside; } new_file;
//// begin_file
/* @spec OUT-021 */
static bool begin_file(new_file *it, const char *path) {
  struct stat old;
  bool there = !stat(path, &old);
  *it = (new_file){0};
  /* What is no plain file, such as a printer, is written to as it is. */
  if (there && !S_ISREG(old.st_mode)) return it->file = fopen(path, "wb");
  /* A link stays, and what it leads to is replaced. */
  if (there && access(path, W_OK)) return false;
  if (there) it->to = realpath(path, 0);
  if (!it->to) it->to = strdup(path);
  size_t room = strlen(it->to) + 64;
  it->beside = room_for(0, 1, room, 0);
  static int64_t made;
  snprintf(it->beside, room, "%s.new-%lld-%lld", it->to, (long long)getpid(), (long long)__atomic_fetch_add(&made, 1, __ATOMIC_RELAXED));
  it->file = open_making(it->beside, "wb");
  /* The folder takes no new file, but the old file may still be changed. */
  if (!it->file && there && errno == EACCES) free(it->beside), it->beside = 0, it->file = fopen(it->to, "wb");
#ifndef _WIN32
  if (it->file && it->beside && there && fchmod(fileno(it->file), old.st_mode & 07777)) {}
#endif
  return it->file;
}
//// moved
static bool moved(const char *from, const char *to) { return !rename(from, to); }
//// end_file
/* Puts the new file in place if all went well. Gives 0, or what went wrong. */
static int end_file(new_file *it, int why) {
  if (it->file) {
    if (!why && fflush(it->file)) why = errno;
#ifdef _WIN32
    if (!why && it->beside && _commit(_fileno(it->file))) why = errno;
#else
    if (!why && it->beside && fsync(fileno(it->file))) why = errno;
#endif
    if (fclose(it->file) && !why) why = errno;
    if (it->beside) {
      if (!why && !moved(it->beside, it->to)) why = errno;
      if (why) remove(it->beside);
    }
  }
  free(it->to);
  free(it->beside);
  return why;
}
//// files_write
static void files_write(T_Files files, text *name, text *what) {
  text *path = full_path(files, name);
  if (!path) return;
  if (files->store) {
    HOLD;
    store_put(store_of(files), path, what);
    LET_GO;
  } else {
    new_file made;
    int why = begin_file(&made, path->at) ? 0 : errno;
    if (!why && fwrite(what->at, 1, what->size, made.file) != (size_t)what->size) why = errno;
    why = end_file(&made, why);
    if (why) say_trouble(why);
  }
  drop(path);
}
//// files_exists
static bool files_exists(T_Files files, text *name) {
  text *path = full_path(files, name);
  if (!path) return false;
  bool there;
  if (files->store) {
    HOLD;
    there = map_contains_Text_Text(store_of(files)->files, path) || store_is_folder(store_of(files), path);
    LET_GO;
  } else {
    struct stat found;
    there = !stat(path->at, &found);
  }
  drop(path);
  return there;
}
//// files_about
/* A file's size, when it changed, and 1 if it is a folder. */
static T_List_Decimal files_about(T_Files files, text *name) {
  T_List_Decimal made = list_room_Decimal(3);
  text *path = full_path(files, name);
  if (!path) return made;
  decimal changed = decimal_of(946728000);
  int64_t size = 0;
  bool folder = false, there;
  if (files->store) {
    HOLD;
    T_Option_Text found = map_get_Text_Text(store_of(files)->files, path);
    folder = !found.has && store_is_folder(store_of(files), path);
    LET_GO;
    there = found.has || folder;
    if (found.has) size = found.value->size, drop(found.value);
  } else {
    struct stat found;
    there = !stat(path->at, &found);
    if (!there && errno != ENOENT && errno != ENOTDIR) say_trouble(errno);
    if (there) {
      folder = S_ISDIR(found.st_mode), size = folder ? 0 : found.st_size;
      int64_t part = 0;
#if defined(__APPLE__)
      part = found.st_mtimespec.tv_nsec;
#else
      part = found.st_mtim.tv_nsec;
#endif
      changed = add(decimal_of(found.st_mtime), tidy(part, part ? -9 : 0, 0), 0);
    }
  }
  drop(path);
  if (!there) return made;
  made = list_add_Decimal(made, decimal_of(size));
  made = list_add_Decimal(made, changed);
  return list_add_Decimal(made, decimal_of(folder));
}
//// files_list
/* The names in a folder, or nothing when it is not there. */
static T_Option_List_Text files_list(T_Files files, text *name) {
  text *path = full_path(files, name);
  if (!path) return (T_Option_List_Text){0};
  T_List_Text names = list_room_Text(0);
  bool there;
  if (files->store) {
    mock_store *store = store_of(files);
    T_Map_Text_Text seen = map_empty_Text_Text();
    int64_t from = path->size ? path->size + 1 : 0;
    HOLD;
    there = store_is_folder(store, path);
    if (!there && map_contains_Text_Text(store->files, path)) say_trouble(ENOTDIR);
    for (int64_t i = 0; there && i < store->files->used; i++) {
      text *key = store->files->entries[i].key;
      if (!store->files->entries[i].live || key->size <= from || !starts(key, path->at, path->size) || (from && key->at[from - 1] != '/')) continue;
      const char *slash = memchr(key->at + from, '/', key->size - from);
      text *one = text_of(key->at + from, slash ? slash - key->at - from : key->size - from);
      if (map_contains_Text_Text(seen, one)) {
        drop(one);
        continue;
      }
      keep(one);
      keep(one);
      names = list_add_Text(names, one);
      seen = map_put_Text_Text(seen, one, one);
    }
    LET_GO;
    drop(seen);
  } else {
    DIR *folder = opendir(path->at);
    there = folder;
    if (!folder && errno != ENOENT) say_trouble(errno);
    for (struct dirent *one; folder && (one = readdir(folder));)
      if (strcmp(one->d_name, ".") && strcmp(one->d_name, "..")) names = list_add_Text(names, readable(one->d_name, strlen(one->d_name)));
    if (folder) closedir(folder);
  }
  drop(path);
  if (there) return (T_Option_List_Text){true, names};
  drop(names);
  return (T_Option_List_Text){0};
}
//// files_make_folder
static void files_make_folder(T_Files files, text *name) {
  text *path = full_path(files, name);
  if (!path) return;
  if (files->store) {
    mock_store *store = store_of(files);
    HOLD;
    if (map_contains_Text_Text(store->files, path)) say_trouble(ENOTDIR);
    else if (store->full) say_trouble(ENOSPC);
    else if (!store_is_folder(store, path)) store_set_folder(store, path, path->size);
    LET_GO;
  } else {
    int why = make_folders(path->at);
    if (why) say_trouble(why);
  }
  drop(path);
}
//// store_remove
/* Forgets a mock file or folder, with what is in it if `all`. */
static bool store_remove(mock_store *store, text *path, bool all) {
  int64_t around = path->size;
  while (around && path->at[around - 1] != '/') around--;
  if (map_contains_Text_Text(store->files, path)) store->files = map_remove_Text_Text(store->files, path);
  else if (!path->size || !store_is_folder(store, path)) return false;
  else {
    text *folder = text_say(text_of(path->at, path->size), "/");
    for (int64_t i = 0; i < store->files->used; i++) {
      text *key = store->files->entries[i].key;
      if (!store->files->entries[i].live || !starts(key, folder->at, folder->size)) continue;
      if (!all && key->size > folder->size) return say_trouble(ENOTEMPTY), drop(folder), true;
      keep(key);
      store->files = map_remove_Text_Text(store->files, key);
      drop(key);
    }
    drop(folder);
  }
  /* The folder around it stays, even when this was all it held. */
  if (around > 1) store_set_folder(store, path, around - 1);
  return true;
}
//// remove_tree
/* Removes a file, or a folder with all in it, following no link. */
static int remove_tree(const char *path) {
  struct stat found;
  if (lstat(path, &found)) return errno;
  if (!S_ISDIR(found.st_mode)) return remove(path) ? errno : 0;
  DIR *folder = opendir(path);
  if (!folder) return errno;
  int why = 0;
  for (struct dirent *one; !why && (one = readdir(folder));) {
    if (!strcmp(one->d_name, ".") || !strcmp(one->d_name, "..")) continue;
    size_t room = strlen(path) + strlen(one->d_name) + 2;
    char *inside = room_for(0, 1, room, 0);
    snprintf(inside, room, "%s/%s", path, one->d_name);
    why = remove_tree(inside);
    free(inside);
  }
  closedir(folder);
  return why ? why : rmdir(path) ? errno : 0;
}
//// files_remove
/* Gives whether anything was there.
   @spec OUT-022 */
static bool files_remove(T_Files files, text *name, bool all) {
  if (all && !files->folder && !files->none) return say_why("only a Files made by inside or of_app can remove all of a folder"), true;
  text *path = full_path(files, name);
  if (!path) return true;
  bool there;
  if (files->store) {
    HOLD;
    there = store_remove(store_of(files), path, all);
    LET_GO;
  } else {
    struct stat found;
    int why;
    if (all) why = remove_tree(path->at);
    else if (!lstat(path->at, &found) && S_ISDIR(found.st_mode)) why = rmdir(path->at) ? errno : 0;
    else why = remove(path->at) ? errno : 0;
    there = why != ENOENT && why != ENOTDIR;
    if (there && why) say_trouble(why);
  }
  drop(path);
  return there;
}
//// trouble_there
/* Whether the trouble is with where something goes, not where it comes from. */
static _Thread_local bool trouble_there;
//// file_problem_there
static bool file_problem_there(void) { return trouble_there; }
//// copy_file
static int copy_file(const char *from, const char *to) {
  struct stat old;
  trouble_there = false;
  FILE *file = fopen(from, "rb");
  if (!file) return errno;
  if (stat(from, &old) || S_ISDIR(old.st_mode)) return fclose(file), EISDIR;
  new_file made;
  trouble_there = true;
  int why = begin_file(&made, to) ? 0 : errno;
#ifndef _WIN32
  if (!why && made.beside && fchmod(fileno(made.file), old.st_mode & 07777)) {}
#endif
  char part[65536];
  size_t size;
  while (!why && (size = fread(part, 1, sizeof part, file)))
    if (fwrite(part, 1, size, made.file) != size) why = errno;
  if (!why && ferror(file)) why = errno, trouble_there = false;
  fclose(file);
  return end_file(&made, why);
}
//// move_file
static int move_file(const char *from, const char *to) {
  trouble_there = true;
  if (moved(from, to)) return 0;
  int why = errno;
  if (why == ENOENT && !(why = make_folder_of(to))) why = moved(from, to) ? 0 : errno;
  /* Another disk takes a copy. */
  if (why == EXDEV && !(why = copy_file(from, to))) trouble_there = false, why = remove(from) ? errno : 0;
  return why;
}
//// store_move_folder
static void store_move_folder(mock_store *store, text *from, text *to) {
  T_Map_Text_Text old = store->files;
  store->files = map_empty_Text_Text();
  for (int64_t i = 0; i < old->used; i++) {
    text *key = old->entries[i].key;
    if (!old->entries[i].live) continue;
    bool inside = starts(key, from->at, from->size) && key->at[from->size] == '/';
    if (!inside) store_set(store, key, old->entries[i].value);
    else {
      text *moved = text_put(text_of(to->at, to->size), key->at + from->size, key->size - from->size);
      store_set(store, moved, old->entries[i].value);
      drop(moved);
    }
  }
  drop(old);
}
//// store_carry
static bool store_carry(mock_store *store, text *from, text *to, bool moves) {
  T_Option_Text found = map_get_Text_Text(store->files, from);
  if (!found.has) {
    if (!from->size || !store_is_folder(store, from)) return false;
    if (!moves) say_trouble(EISDIR);
    else if (store_is_folder(store, to)) trouble_there = true, say_trouble(ENOTEMPTY);
    else store_move_folder(store, from, to);
    return true;
  }
  if (!text_same(from, to)) {
    trouble_there = true;
    if (store->full && !moves) say_trouble(ENOSPC);
    else if (store_is_folder(store, to)) say_trouble(EISDIR);
    else {
      store_set(store, to, found.value);
      if (moves) store_remove(store, from, false);
    }
  }
  drop(found.value);
  return true;
}
//// same_file
static bool same_file(struct stat *one, struct stat *other) {
#ifdef _WIN32
  return one->disk == other->disk && one->place == other->place && one->place;
#else
  return one->st_dev == other->st_dev && one->st_ino == other->st_ino && one->st_ino;
#endif
}
//// files_carry
/* Copies or moves a file. Gives whether it was there. */
static bool files_carry(T_Files files, text *name, text *new_name, bool moves) {
  trouble_there = false;
  text *from = full_path(files, name);
  if (!from) return true;
  text *to = full_path(files, new_name);
  if (!to) return trouble_there = true, drop(from), true;
  bool there = true;
  if (files->store) {
    HOLD;
    there = store_carry(store_of(files), from, to, moves);
    LET_GO;
  } else {
    struct stat found, other;
    int why = stat(from->at, &found) ? errno : 0;
    there = why != ENOENT && why != ENOTDIR;
    bool same = !why && !stat(to->at, &other) && same_file(&found, &other);
    if (!why && !same) why = moves ? move_file(from->at, to->at) : copy_file(from->at, to->at);
    if (there && why) say_trouble(why);
  }
  drop(from);
  drop(to);
  return there;
}
