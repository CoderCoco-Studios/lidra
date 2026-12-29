/* The library as Java calls it, on this system. */
#include <jni.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

typedef int asked(void *with, int which, const uint8_t *in, int64_t size, uint8_t **out, int64_t *out_size);
int LIDRA_CALL(int what, const uint8_t *in, int64_t size, uint8_t **out, int64_t *out_size, asked *ask, void *with);

static jmethodID ask_method;

typedef struct {
  JNIEnv *env;
  jobject asked;
} Caller;

/* The bytes `[how, ...]` as an array of Java's, or null with an exception on its way. */
static jbyteArray given(JNIEnv *env, int how, const uint8_t *at, int64_t size) {
  if (size > INT32_MAX - 16) {
    jclass full = (*env)->FindClass(env, "java/lang/OutOfMemoryError");
    if (full) (*env)->ThrowNew(env, full, "what the library gives does not fit in an array");
    return 0;
  }
  jbyteArray made = (*env)->NewByteArray(env, (jsize)(size + (how >= 0)));
  if (!made) return 0;
  jbyte first = (jbyte)how;
  if (how >= 0) (*env)->SetByteArrayRegion(env, made, 0, 1, &first);
  if (size) (*env)->SetByteArrayRegion(env, made, how >= 0, (jsize)size, (const jbyte *)at);
  return made;
}

/* Runs a function of the caller's. It is on the thread that made the call. */
static int ask(void *with, int which, const uint8_t *in, int64_t size, uint8_t **out, int64_t *out_size) {
  Caller *caller = with;
  JNIEnv *env = caller->env;
  jbyteArray values = given(env, -1, in, size), made = 0;
  uint8_t *room = 0;
  int how = 3;
  if (values) made = (*env)->CallObjectMethod(env, caller->asked, ask_method, which, values);
  if (made && !(*env)->ExceptionCheck(env)) {
    jsize count = (*env)->GetArrayLength(env, made);
    room = malloc(count);
    if (room) {
      (*env)->GetByteArrayRegion(env, made, 0, count, (jbyte *)room);
      how = room[0];
      memmove(room, room + 1, count - 1);
      *out = room;
      *out_size = count - 1;
    }
  }
  /* A call can ask any number of times, and Java would keep these until it ends. */
  if (values) (*env)->DeleteLocalRef(env, values);
  if (made) (*env)->DeleteLocalRef(env, made);
  return how;
}

static jbyteArray JNICALL call(JNIEnv *env, jclass own, jint what, jbyteArray in, jint size, jobject asked) {
  (void)own;
  uint8_t *copy = malloc((size_t)size + 1), *out = 0;
  int64_t out_size = 0;
  Caller caller = { env, asked };
  if (!copy) return given(env, 2, (const uint8_t *)"there is no memory left", 23);
  (*env)->GetByteArrayRegion(env, in, 0, size, (jbyte *)copy);
  int how = LIDRA_CALL(what, copy, size, &out, &out_size, ask, &caller);
  free(copy);
  jbyteArray made = (*env)->ExceptionCheck(env) ? 0 : given(env, how, out, out ? out_size : 0);
  free(out);
  return made;
}

__attribute__((visibility("default"))) JNIEXPORT jint JNICALL JNI_OnLoad(JavaVM *vm, void *_) {
  (void)_;
  JNIEnv *env;
  if ((*vm)->GetEnv(vm, (void **)&env, JNI_VERSION_1_8)) return JNI_ERR;
  jclass own = (*env)->FindClass(env, LIDRA_CLASS), asked = own ? (*env)->FindClass(env, LIDRA_CLASS "$Asked") : 0;
  if (!asked || !(ask_method = (*env)->GetMethodID(env, asked, "ask", "(I[B)[B"))) return JNI_ERR;
  static const JNINativeMethod all[] = { { "call", "(I[BIL" LIDRA_CLASS "$Asked;)[B", (void *)call } };
  return (*env)->RegisterNatives(env, own, all, 1) ? JNI_ERR : JNI_VERSION_1_8;
}
