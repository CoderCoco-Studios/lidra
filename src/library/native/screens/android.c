//// ak
/* What an app on Android has in place of a computer's: views that Java makes, and the
   phone's own network. Java is src/android/Lidra.java.
   @spec NATIVE-001, PHONE-002 */
/* What Java does, with what it is given and gives back. Words are UTF-8 bytes, since
   Java's own form of a text damages emoji. */
#define AK_CALLS(X) \
  X(make, "(II)Llidra/Box;") X(gone, "(Llidra/Box;)V") X(words, "(Llidra/Box;C[B)V") X(number, "(Llidra/Box;CD)V") \
  X(phrase, "(Llidra/Box;[B[I[DI)V") X(wear, "(Llidra/Box;[I[D[D)V") X(order, "(Llidra/Box;[Llidra/Box;)V") \
  X(room, "(Llidra/Box;CI)I") X(place, "(Llidra/Box;IIIIII)V") X(draw, "(Llidra/Box;[D[[B[[B[D)V") \
  X(picture, "(Llidra/Box;[III)V") X(say, "([B)V") X(title, "([B)V") X(theme, "([IZ)V") X(frames, "(Z)V") X(hides, "(Z)V") \
  X(ended, "([B)V") X(leave, "()V") X(ask, "([B[B[B[BI)I") X(news, "(II)I") X(part, "(I)[B") X(forget, "(I)V")
static struct {
  JavaVM *vm;
  /* The thread that the phone draws on, and the class of its calls. */
  JNIEnv *ui;
  jclass calls, box, bytes;
  int wakes[2];
#define X(name, form) jmethodID name;
  AK_CALLS(X)
#undef X
} ak;
//// ak_met
/* Ends the program with what Java says went wrong, which is a fault in Lidra. */
static void ak_met(JNIEnv *env) {
  if (!(*env)->ExceptionCheck(env)) return;
  (*env)->ExceptionDescribe(env);
  (*env)->FatalError(env, "Lidra's part in Java met an exception");
}
//// ak_bytes
static jbyteArray ak_bytes(JNIEnv *env, const char *at, int64_t size) {
  jbyteArray made = (*env)->NewByteArray(env, size);
  (*env)->SetByteArrayRegion(env, made, 0, size, (const jbyte *)at);
  return made;
}
//// ak_open
#define AK_IN JNIEnv *env = ak.ui; (*env)->PushLocalFrame(env, 16)
#define AK_OUT ak_met(env); (*env)->PopLocalFrame(env, 0)
#define AK_TEXT(words) ((words) ? ak_bytes(env, (words)->at, (words)->size) : 0)
static void ak_make(nt_made *made) {
  AK_IN;
  made->view = (*env)->NewGlobalRef(env, (*env)->CallStaticObjectMethod(env, ak.calls, ak.make, made->id, made->kind));
  AK_OUT;
}
static void ak_gone(nt_made *made) {
  AK_IN;
  (*env)->CallStaticVoidMethod(env, ak.calls, ak.gone, made->view);
  AK_OUT;
  (*env)->DeleteGlobalRef(env, made->view);
}
static void ak_says(nt_made *made, char what, text *words) {
  AK_IN;
  (*env)->CallStaticVoidMethod(env, ak.calls, ak.words, made->view, (jchar)what, AK_TEXT(words));
  AK_OUT;
}
static void ak_number(nt_made *made, char what, double value) {
  AK_IN;
  (*env)->CallStaticVoidMethod(env, ak.calls, ak.number, made->view, (jchar)what, value);
  AK_OUT;
}
static jintArray ak_ints(JNIEnv *env, const nt_look *look) {
  jint all[] = {look->fill, look->end, look->ink, look->edge, look->line, look->weight, look->shade, look->face, look->across, look->down, look->over};
  jintArray made = (*env)->NewIntArray(env, 11);
  (*env)->SetIntArrayRegion(env, made, 0, 11, all);
  return made;
}
static jdoubleArray ak_doubles(JNIEnv *env, const double *at, int count) {
  jdoubleArray made = (*env)->NewDoubleArray(env, count);
  (*env)->SetDoubleArrayRegion(env, made, 0, count, at);
  return made;
}
static jdoubleArray ak_sizes(JNIEnv *env, const nt_look *look) {
  double all[] = {look->slant, look->corner, look->letter, look->shown, look->turn, look->scale};
  return ak_doubles(env, all, 6);
}
static void ak_phrase(nt_made *made, text *words, const nt_look *look, int link) {
  AK_IN;
  (*env)->CallStaticVoidMethod(env, ak.calls, ak.phrase, made->view, AK_TEXT(words), look ? ak_ints(env, look) : 0, look ? ak_sizes(env, look) : 0, link);
  AK_OUT;
}
static void ak_wear(nt_made *made, const nt_look *look) {
  AK_IN;
  (*env)->CallStaticVoidMethod(env, ak.calls, ak.wear, made->view, ak_ints(env, look), ak_sizes(env, look), look->over ? ak_doubles(env, look->steps, 41) : 0);
  AK_OUT;
}
static void ak_order(nt_made *up, nt_made **in, int count) {
  AK_IN;
  jobjectArray all = (*env)->NewObjectArray(env, count, ak.box, 0);
  for (int i = 0; i < count; i++) (*env)->SetObjectArrayElement(env, all, i, in[i]->view);
  (*env)->CallStaticVoidMethod(env, ak.calls, ak.order, up->view, all);
  AK_OUT;
}
static int ak_room(nt_made *made, char what, int given) {
  AK_IN;
  int room = (*env)->CallStaticIntMethod(env, ak.calls, ak.room, made ? made->view : 0, (jchar)what, given);
  AK_OUT;
  return room;
}
static void ak_place(nt_made *made) {
  AK_IN;
  (*env)->CallStaticVoidMethod(env, ak.calls, ak.place, made->view, made->x, made->y, made->w, made->h, made->wide, made->tall);
  AK_OUT;
}
static void ak_draw(nt_made *made, const nt_sketch *what) {
  AK_IN;
  jobjectArray words = (*env)->NewObjectArray(env, what->word_count, ak.bytes, 0), labels = (*env)->NewObjectArray(env, what->spot_count, ak.bytes, 0);
  for (int i = 0; i < what->word_count; i++) {
    jbyteArray one = AK_TEXT(what->words[i]);
    (*env)->SetObjectArrayElement(env, words, i, one), (*env)->DeleteLocalRef(env, one);
  }
  jdoubleArray places = (*env)->NewDoubleArray(env, what->spot_count * 5);
  for (int i = 0; i < what->spot_count; i++) {
    const nt_spot *spot = &what->spots[i];
    double at[] = {spot->left, spot->top, spot->right, spot->bottom, spot->press};
    jbyteArray one = AK_TEXT(spot->label);
    (*env)->SetObjectArrayElement(env, labels, i, one), (*env)->DeleteLocalRef(env, one);
    (*env)->SetDoubleArrayRegion(env, places, i * 5, 5, at);
  }
  (*env)->CallStaticVoidMethod(env, ak.calls, ak.draw, made->view, ak_doubles(env, what->at, what->count), words, labels, places);
  AK_OUT;
}
static void ak_picture(nt_made *made, const unsigned char *at, int wide, int tall) {
  AK_IN;
  jintArray colors = (*env)->NewIntArray(env, wide * tall);
  jint *to = (*env)->GetIntArrayElements(env, colors, 0);
  for (int64_t i = 0; i < (int64_t)wide * tall; i++) to[i] = (jint)((uint32_t)at[i * 4 + 3] << 24 | at[i * 4] << 16 | at[i * 4 + 1] << 8 | at[i * 4 + 2]);
  (*env)->ReleaseIntArrayElements(env, colors, to, 0);
  (*env)->CallStaticVoidMethod(env, ak.calls, ak.picture, made->view, colors, wide, tall);
  AK_OUT;
}
static void ak_say(text *words) {
  AK_IN;
  (*env)->CallStaticVoidMethod(env, ak.calls, ak.say, AK_TEXT(words));
  AK_OUT;
}
static void ak_title(text *words) {
  AK_IN;
  (*env)->CallStaticVoidMethod(env, ak.calls, ak.title, AK_TEXT(words));
  AK_OUT;
}
static void ak_theme(const int *now, bool own) {
  AK_IN;
  jintArray colors = (*env)->NewIntArray(env, 7);
  (*env)->SetIntArrayRegion(env, colors, 0, 7, now);
  (*env)->CallStaticVoidMethod(env, ak.calls, ak.theme, colors, (jboolean)own);
  AK_OUT;
}
static void ak_frames(bool on) {
  AK_IN;
  (*env)->CallStaticVoidMethod(env, ak.calls, ak.frames, (jboolean)on);
  AK_OUT;
}
static void ak_hides(bool on) {
  AK_IN;
  (*env)->CallStaticVoidMethod(env, ak.calls, ak.hides, (jboolean)on);
  AK_OUT;
}
static void ak_ended(const char *words) {
  AK_IN;
  (*env)->CallStaticVoidMethod(env, ak.calls, ak.ended, ak_bytes(env, words, strlen(words)));
  AK_OUT;
}
static int ak_leaves(void *unused) {
  AK_IN;
  (*env)->CallStaticVoidMethod(env, ak.calls, ak.leave);
  AK_OUT;
  return false;
}
/* Has the phone's thread do something soon. The pipe keeps the order. */
typedef struct { int (*what)(void *); void *given; } ak_turn;
static void ak_later(int (*what)(void *), void *given) {
  ak_turn turn = {what, given};
  while (write(ak.wakes[1], &turn, sizeof turn) < 0 && errno == EINTR);
}
static int ak_wakes(int from, int unused, void *given) {
  ak_turn turn;
  if (read(from, &turn, sizeof turn) == sizeof turn) turn.what(turn.given);
  return 1;
}
static void ak_open(void) {
  nt.make = ak_make, nt.gone = ak_gone, nt.words = ak_says, nt.number = ak_number, nt.phrase = ak_phrase, nt.wear = ak_wear, nt.order = ak_order, nt.room = ak_room, nt.place = ak_place;
  nt.draw = ak_draw, nt.picture = ak_picture, nt.say = ak_say, nt.title = ak_title, nt.theme = ak_theme, nt.frames = ak_frames, nt.hides = ak_hides, nt.later = ak_later, nt.ended = ak_ended;
  (void)nt_run, (void)ak_met;
}
//// ak_calls
/* What Java tells the program: each is called on the phone's own thread. */
#define AK(name, ...) JNIEXPORT void JNICALL Java_lidra_Program_##name(JNIEnv *env, jclass class, ##__VA_ARGS__)
#define AK_NOW if (!nt_now || !nt_now->shows) return
static char *ak_words(JNIEnv *env, jbyteArray from) {
  int size = (*env)->GetArrayLength(env, from);
  char *made = room_for(0, 1, size + 1, 0);
  (*env)->GetByteArrayRegion(env, from, 0, size, (jbyte *)made);
  made[size] = 0;
  return made;
}
AK(pressed, jint id) { AK_NOW; nt_pressed(id, 0); }
AK(linked, jint id, jint link) { AK_NOW; nt_linked(id, link); }
AK(chose, jint id, jbyteArray given) {
  AK_NOW;
  char *words = ak_words(env, given);
  nt_chose(id, words);
  free(words);
}
AK(typed, jint id, jbyteArray given) {
  AK_NOW;
  char *words = ak_words(env, given);
  nt_typed(id, words);
  free(words);
}
AK(entered, jint id) { AK_NOW; nt_entered(id); }
AK(focused, jint id, jboolean on) { AK_NOW; nt_focused(id, on); }
AK(held, jint id, jboolean on) { AK_NOW; nt_held(id, on); }
AK(slid, jint id, jdouble value) { AK_NOW; nt_slid(id, value); }
AK(scrolled, jint id, jint across, jint down) { AK_NOW; nt_scrolled(id, across, down); }
AK(touched, jint id, jdouble x, jdouble y) { AK_NOW; nt_touched(id, x, y); }
AK(pointed, jboolean on, jdouble x, jdouble y) {
  AK_NOW;
  nt_now->pointer = on;
  if (on) nt_now->pointer_x = x, nt_now->pointer_y = y;
}
AK(ticked, jdouble passed) { AK_NOW; nt_ticked(passed); }
JNIEXPORT jboolean JNICALL Java_lidra_Program_back(JNIEnv *env, jclass class) { return nt_now && nt_now->shows && !nt_now->over && nt_back(); }
AK(closes) {
  if (nt_now) nt_closes();
}
static int ak_tells(void *);
static int ak_shows(void *name) {
  AK_IN;
  nt_made *whole[] = {&nt_now->root, &nt_now->over_page};
  for (int i = 0; i < 2; i++) whole[i]->view = (*env)->NewGlobalRef(env, (*env)->CallStaticObjectMethod(env, ak.calls, ak.make, whole[i]->id, TT_ROOT));
  AK_OUT;
  if (name) ak_title(name), drop(name);
  return ak_tells(0);
}
/* Every view is made anew, since the phone went from light to dark or back. */
AK(anew) {
  if (nt_now && !nt_now->over) nt_remake(), ak_shows(0);
}
/* What Java said before the program had a screen, which it is told then. */
static struct { int wide, tall, inset[4], light[7], dark[7]; bool is_dark, calm; } ak_knows;
static int ak_tells(void *unused) {
  nt_now->win->calm = ak_knows.calm;
  nt_colored(ak_knows.light, ak_knows.dark, ak_knows.is_dark);
  nt_roomed(ak_knows.wide, ak_knows.tall, ak_knows.inset);
  return false;
}
AK(roomed, jint wide, jint tall, jint left, jint top, jint right, jint bottom) {
  int inset[] = {left, top, right, bottom};
  ak_knows.wide = wide, ak_knows.tall = tall;
  memcpy(ak_knows.inset, inset, sizeof inset);
  if (nt_now && !nt_now->over) nt_roomed(wide, tall, inset);
}
AK(colored, jintArray light, jintArray dark, jboolean is_dark, jboolean calm) {
  (*env)->GetIntArrayRegion(env, light, 0, 7, ak_knows.light);
  (*env)->GetIntArrayRegion(env, dark, 0, 7, ak_knows.dark);
  ak_knows.is_dark = is_dark, ak_knows.calm = calm;
  if (nt_now && !nt_now->over) ak_tells(0);
}

/* ---- The start and the end ---- */

int lidra_main(int count, char **words);
static _Atomic bool ak_out;
/* The link that opened the app. */
static text *ak_address;
/* What the program prints goes to the phone's log, a line at a time. `lidra run` reads it
   there.
   @spec PHONE-004 */
static void *ak_hears(void *given) {
  int from = (int)(intptr_t)given & 0xffff, level = (int)((intptr_t)given >> 16);
  FILE *lines = fdopen(from, "r");
  char *line = 0;
  size_t room = 0;
  for (ssize_t size; (size = getline(&line, &room, lines)) > 0;) {
    if (line[size - 1] == '\n') line[--size] = 0;
    /* The log cuts what is longer. */
    for (ssize_t at = 0; at == 0 || at < size; at += 3000) __android_log_print(level, "lidra", "%.*s", size - at > 3000 ? 3000 : (int)(size - at), line + at);
  }
  return 0;
}
static void ak_prints(int to, int level) {
  int ways[2];
  pthread_t made;
  if (pipe(ways)) return;
  dup2(ways[1], to), close(ways[1]);
  if (!pthread_create(&made, 0, ak_hears, (void *)((intptr_t)level << 16 | ways[0]))) pthread_detach(made);
}
/* Ends the app for good, once its last words are in the log. */
_Noreturn void lidra_ends(int code) {
  fflush(0);
  usleep(100000);
  __android_log_print(ANDROID_LOG_INFO, "lidra_end", "%d", code);
  /* The phone would open an app anew that ends while it is still shown. */
  if (nt_now) {
    nt.later(ak_leaves, 0);
    for (int i = 0; i < 300 && !ak_out; i++) usleep(10000);
  }
  _exit(code);
}
AK(left) { ak_out = true; }
static void *ak_starts(void *unused) {
  static char *words[] = {"app", 0};
  lidra_ends(lidra_main(1, words));
}
/* @spec PHONE-030 */
AK(aside) { nt_goes_aside(); }
/* It was only out of sight, or the person closed it: what the note says is over. */
AK(over) { remove(NT_NOTE); }
/* @spec PHONE-045 */
AK(opened, jbyteArray given) {
  if (!nt_now) return;
  char *words = ak_words(env, given);
  text *address = text_say(text_room(0), words);
  if (is_text(address)) nt_tells("Opened", 0, json_quote(text_say(text_room(64), "\"address\":"), address));
  drop(address), free(words);
}
AK(start, jbyteArray folder, jbyteArray holds, jbyteArray zone, jboolean back, jbyteArray address) {
  nt_aside.back = back;
  (*env)->GetJavaVM(env, &ak.vm);
  ak.ui = env;
  ak.calls = (*env)->NewGlobalRef(env, (*env)->FindClass(env, "lidra/Calls"));
  ak.box = (*env)->NewGlobalRef(env, (*env)->FindClass(env, "lidra/Box"));
  ak.bytes = (*env)->NewGlobalRef(env, (*env)->FindClass(env, "[B"));
#define X(name, form) ak.name = (*env)->GetStaticMethodID(env, ak.calls, #name, form);
  AK_CALLS(X)
#undef X
  ak_met(env);
  if (pipe(ak.wakes)) return;
  ALooper_addFd(ALooper_forThread(), ak.wakes[0], ALOOPER_POLL_CALLBACK, ALOOPER_EVENT_INPUT, ak_wakes, 0);
  char *home = ak_words(env, folder), *most = ak_words(env, holds), *place = ak_words(env, zone);
  /* @spec PHONE-020 */
  chdir(home);
  setenv("HOME", home, 1), setenv("TMPDIR", most, 1), setenv("TZ", place, 1), setenv("LIDRA_BY_LINE", "1", 1);
  ak_prints(1, ANDROID_LOG_INFO), ak_prints(2, ANDROID_LOG_WARN);
  char *link = ak_words(env, address);
  ak_address = text_say(text_room(0), link);
  if (!is_text(ak_address)) tt_swap(&ak_address, text_room(0));
  free(home), free(most), free(place), free(link);
  pthread_t made;
  if (!pthread_create(&made, 0, ak_starts, 0)) pthread_detach(made);
}
static void ak_calls(void) { (void)ak_tells; }
//// open_phone
/* @spec PHONE-002 */
static void open_phone(T_Crew crew, text *name, T_Option_Network net) {
  nt_run(crew);
  crew->shut = close_phone;
  last_words = phone_last_words;
  ak_open();
  (void)ak_calls;
  nt.later(ak_shows, text_put(text_put(text_room(name->size + 1), name->at, name->size), "", 1));
  nt_hear(nt_now, text_say(json_quote(text_say(text_room(64), "{\"count\":0,\"what\":{\"Hello\":{\"address\":"), ak_address), "}}}"));
}
//// close_phone
static void close_phone(void *given) {
  last_words = 0;
  nt_now->over = true;
}
//// zone_named
/* Android keeps every time zone in one file: a list of names, each with its place.
   @spec PHONE-022 */
static T_Zone zone_named(const char *name) {
  static const char *const places[] = {"/apex/com.android.tzdata/etc/tz/tzdata", "/apex/com.android.runtime/etc/tz/tzdata", "/system/usr/share/zoneinfo/tzdata"};
  FILE *file = 0;
  for (int i = 0; i < 3 && !file; i++) file = fopen(places[i], "rb");
  if (!file) return 0;
  unsigned char head[24], row[52];
  T_Zone made = 0;
#define NUMBER(at) ((at)[0] << 24 | (at)[1] << 16 | (at)[2] << 8 | (at)[3])
  if (fread(head, 1, 24, file) == 24) {
    int from = NUMBER(head + 12), data = NUMBER(head + 16);
    fseek(file, from, SEEK_SET);
    for (int at = from; at < data && !made && fread(row, 1, 52, file) == 52; at += 52) {
      if (strncmp((char *)row, name, 40)) continue;
      int size = NUMBER(row + 44);
      unsigned char *held = room_for(0, 1, size, 0);
      fseek(file, data + NUMBER(row + 40), SEEK_SET);
      if (fread(held, 1, size, file) == (size_t)size && (made = zone_read(held, size))) snprintf(made->name, sizeof made->name, "%s", name);
      free(held);
      break;
    }
  }
#undef NUMBER
  fclose(file);
  return made;
}
//// need_network
static void need_network(void) {}
//// phone_why
/* Why the last request had no answer. */
static _Thread_local text *phone_why;
//// curl_said
static void curl_said(int why) {
  drop(file_trouble);
  file_trouble = phone_why;
  phone_why = 0;
}
//// ask_once
/* The phone sends the request with its own settings and certificates.
   @spec PHONE-021, PHONE-035 */
static int ask_once(T_Request request, text *address, const char *method, bool body, bool strange, asking *it, text **next) {
  JNIEnv *env;
  (void)ak_met, (void)ak_bytes;
  bool joined = (*ak.vm)->GetEnv(ak.vm, (void **)&env, JNI_VERSION_1_6) != JNI_OK;
  if (joined) (*ak.vm)->AttachCurrentThread(ak.vm, &env, 0);
  (*env)->PushLocalFrame(env, 16);
  T_Map_Text_Text headers = request->f2;
  text *lines = text_room(0);
  for (int64_t i = 0; i < headers->used; i++) {
    if (!headers->entries[i].live) continue;
    text *name = headers->entries[i].key;
    bool of_body = name->size == 12 && !strncasecmp(name->at, "content-type", 12);
    if (of_body ? !body : strange && !(name->size >= 6 && !strncasecmp(name->at, "accept", 6))) continue;
    lines = text_say(text_add(text_say(text_add(lines, name), "\n"), headers->entries[i].value), "\n");
  }
  char *where = written_address(address);
  int of = (*env)->CallStaticIntMethod(env, ak.calls, ak.ask, ak_bytes(env, where, strlen(where)), ak_bytes(env, method, strlen(method)), ak_bytes(env, lines->at, lines->size), body ? ak_bytes(env, request->f3->at, request->f3->size) : 0, 0);
  ak_met(env);
  drop(lines);
  free(where);
  int why = 0;
  int64_t status = 0;
  *next = 0;
  for (bool more = true; more;) {
    int news = 0;
    while (!news && !must_stop()) news = (*env)->CallStaticIntMethod(env, ak.calls, ak.news, of, how_long() < 0 ? 1000 : (jint)how_long()), ak_met(env);
    if (!news) {
      why = -1;
      break;
    }
    jbyteArray held = (*env)->CallStaticObjectMethod(env, ak.calls, ak.part, of);
    ak_met(env);
    int size = (*env)->GetArrayLength(env, held);
    text *part = text_room(size);
    (*env)->GetByteArrayRegion(env, held, 0, size, (jbyte *)part->at);
    part->size = size;
    (*env)->DeleteLocalRef(env, held);
    if (news == 1) {
      const char *at = memchr(part->at, '\n', part->size) + 1;
      status = atoi(part->at);
      /* Where it leads on to stands behind, as a whole address. */
      const char *leads = memchr(part->at, ' ', at - part->at);
      if (leads) *next = text_of(leads + 1, at - leads - 2);
      for (const char *end = part->at + part->size; at < end;) {
        const char *what = memchr(at, '\n', end - at) + 1, *over = memchr(what, '\n', end - what);
        it->headers = add_header(it->headers, at, what - at - 1, what, over - what);
        at = over + 1;
      }
    } else if (news == 2) {
      if (!it->into) it->body = text_put(it->body, part->at, part->size);
      else if (status >= 200 && status < 300 && !writer_put(it->into, part->at, part->size)) why = 23, more = false;
    } else more = false;
    if (news == 4) drop(phone_why), phone_why = part, why = 7;
    else drop(part);
  }
  (*env)->CallStaticVoidMethod(env, ak.calls, ak.forget, of);
  ak_met(env);
  (*env)->PopLocalFrame(env, 0);
  if (joined) (*ak.vm)->DetachCurrentThread(ak.vm);
  if (*next && (why || !(status == 301 || status == 302 || status == 303 || status == 307 || status == 308))) drop(*next), *next = 0;
  heard_status = why ? 0 : status;
  return why;
}
