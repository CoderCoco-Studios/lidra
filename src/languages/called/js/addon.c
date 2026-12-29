/* The library as Node calls it, on this system. What Node offers is written out here,
   since it stays the same from version to version and its headers may be missing. */
#define _GNU_SOURCE
#include <pthread.h>
#include <signal.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

typedef struct napi_env__ *napi_env;
typedef struct napi_value__ *napi_value;
typedef struct napi_callback_info__ *napi_callback_info;
typedef struct napi_deferred__ *napi_deferred;
typedef struct napi_handle_scope__ *napi_handle_scope;
typedef struct napi_threadsafe_function__ *napi_threadsafe_function;
typedef napi_value (*napi_callback)(napi_env, napi_callback_info);
extern int napi_get_cb_info(napi_env, napi_callback_info, size_t *, napi_value *, napi_value *, void **);
extern int napi_get_value_int32(napi_env, napi_value, int32_t *);
extern int napi_get_typedarray_info(napi_env, napi_value, int *, size_t *, void **, napi_value *, size_t *);
extern int napi_create_arraybuffer(napi_env, size_t, void **, napi_value *);
extern int napi_create_typedarray(napi_env, int, size_t, napi_value, size_t, napi_value *);
extern int napi_create_array_with_length(napi_env, size_t, napi_value *);
extern int napi_create_int32(napi_env, int32_t, napi_value *);
extern int napi_create_string_utf8(napi_env, const char *, size_t, napi_value *);
extern int napi_create_function(napi_env, const char *, size_t, napi_callback, void *, napi_value *);
extern int napi_set_named_property(napi_env, napi_value, const char *, napi_value);
extern int napi_set_element(napi_env, napi_value, uint32_t, napi_value);
extern int napi_get_element(napi_env, napi_value, uint32_t, napi_value *);
extern int napi_get_undefined(napi_env, napi_value *);
extern int napi_call_function(napi_env, napi_value, napi_value, size_t, const napi_value *, napi_value *);
extern int napi_open_handle_scope(napi_env, napi_handle_scope *);
extern int napi_close_handle_scope(napi_env, napi_handle_scope);
extern int napi_throw_error(napi_env, const char *, const char *);
extern int napi_create_promise(napi_env, napi_deferred *, napi_value *);
extern int napi_resolve_deferred(napi_env, napi_deferred, napi_value);
extern int napi_create_threadsafe_function(napi_env, napi_value, napi_value, napi_value, size_t, size_t, void *, void (*)(napi_env, void *, void *), void *, void (*)(napi_env, napi_value, void *, void *), napi_threadsafe_function *);
extern int napi_call_threadsafe_function(napi_threadsafe_function, void *, int);
extern int napi_release_threadsafe_function(napi_threadsafe_function, int);

typedef int asked(void *with, int which, const uint8_t *in, int64_t size, uint8_t **out, int64_t *out_size);
int LIDRA_CALL(int what, const uint8_t *in, int64_t size, uint8_t **out, int64_t *out_size, asked *ask, void *with);

/* What a call gives when nobody can be asked any more. */
enum { THROWN = 3 };

static napi_value bytes(napi_env env, const uint8_t *at, size_t size) {
  napi_value room, made = 0;
  void *to = 0;
  if (napi_create_arraybuffer(env, size, &to, &room)) return 0;
  if (size) memcpy(to, at, size);
  napi_create_typedarray(env, 1, size, room, 0, &made);
  return made;
}

/* `[how, bytes]`, as `library` in lidra.js wants it. */
static napi_value ended(napi_env env, int how, const uint8_t *at, size_t size) {
  napi_value both = 0, first, second = bytes(env, at, size);
  if (!second || napi_create_array_with_length(env, 2, &both) || napi_create_int32(env, how, &first)) return 0;
  napi_set_element(env, both, 0, first);
  napi_set_element(env, both, 1, second);
  return both;
}

static bool given(napi_env env, napi_value from, uint8_t **at, size_t *size) {
  int kind;
  void *place = 0;
  if (napi_get_typedarray_info(env, from, &kind, size, &place, 0, 0) || kind != 1) return false;
  *at = place;
  return true;
}

/* Asks a function of the caller's on Node's own thread. native.js sees to what it throws. */
static int ask_here(napi_env env, napi_value function, int which, const uint8_t *in, int64_t size, uint8_t **out, int64_t *out_size) {
  napi_handle_scope scope;
  if (napi_open_handle_scope(env, &scope)) return THROWN;
  int32_t how = THROWN;
  napi_value none, args[2], both, part;
  uint8_t *at;
  size_t count;
  if (!napi_get_undefined(env, &none) && !napi_create_int32(env, which, &args[0]) && (args[1] = bytes(env, in, size)) && !napi_call_function(env, none, function, 2, args, &both)
      && !napi_get_element(env, both, 1, &part) && given(env, part, &at, &count) && !napi_get_element(env, both, 0, &part) && !napi_get_value_int32(env, part, &how)) {
    *out = malloc(count + 1);
    if (*out && count) memcpy(*out, at, count);
    *out_size = *out ? count : 0;
    if (!*out) how = THROWN;
  }
  napi_close_handle_scope(env, scope);
  return how;
}

// ---- Calls that are answered at once ----

typedef struct { napi_env env; napi_value function; } here;
static int ask_now(void *with, int which, const uint8_t *in, int64_t size, uint8_t **out, int64_t *out_size) {
  here *it = with;
  return ask_here(it->env, it->function, which, in, size, out, out_size);
}
static napi_value call(napi_env env, napi_callback_info info) {
  size_t count = 3, size = 0;
  napi_value args[3];
  int32_t what;
  uint8_t *in, *out = 0;
  int64_t out_size = 0;
  if (napi_get_cb_info(env, info, &count, args, 0, 0) || napi_get_value_int32(env, args[0], &what) || !given(env, args[1], &in, &size)) return 0;
  here with = {env, args[2]};
  int how = LIDRA_CALL(what, in, size, &out, &out_size, ask_now, &with);
  napi_value made = ended(env, how, out, out_size);
  free(out);
  return made;
}

// ---- Calls that may wait ----

/* A call on a thread of its own. Node's thread and that one hold it, and the last of them
   lets it go. */
typedef struct {
  napi_deferred promise;
  napi_threadsafe_function node;
  int holds, what, how;
  uint8_t *in, *out;
  int64_t size, out_size;
  pthread_mutex_t lock;
  pthread_cond_t answered;
  /* What the library asks now. Its tasks ask one at a time. */
  bool asks, waits;
  int which, answer;
  const uint8_t *question;
  int64_t question_size, *answer_size;
  uint8_t **to;
} later;

static void let_go(later *it) {
  if (__atomic_sub_fetch(&it->holds, 1, __ATOMIC_ACQ_REL)) return;
  pthread_mutex_destroy(&it->lock);
  pthread_cond_destroy(&it->answered);
  free(it->in);
  free(it->out);
  free(it);
}

/* Has `turn` called on Node's thread, unless that one is ending. The lock is held, since
   nothing may use `node` once `over` was called. */
static bool tell(later *it) {
  if (it->node && napi_call_threadsafe_function(it->node, 0, 0)) it->node = 0;
  return it->node;
}

static int ask_later(void *with, int which, const uint8_t *in, int64_t size, uint8_t **out, int64_t *out_size) {
  later *it = with;
  pthread_mutex_lock(&it->lock);
  it->asks = it->waits = true;
  it->which = which, it->question = in, it->question_size = size, it->to = out, it->answer_size = out_size;
  if (!tell(it)) it->waits = false, it->answer = THROWN;
  while (it->waits) pthread_cond_wait(&it->answered, &it->lock);
  it->asks = false;
  int answer = it->answer;
  pthread_mutex_unlock(&it->lock);
  return answer;
}

static void *work(void *given) {
  later *it = given;
  it->how = LIDRA_CALL(it->what, it->in, it->size, &it->out, &it->out_size, ask_later, it);
  pthread_mutex_lock(&it->lock);
  if (tell(it)) napi_release_threadsafe_function(it->node, 0);
  it->node = 0;
  pthread_mutex_unlock(&it->lock);
  let_go(it);
  return 0;
}

/* On Node's thread: answers what is asked, or keeps the promise. */
static void turn(napi_env env, napi_value function, void *with, void *none) {
  later *it = with;
  pthread_mutex_lock(&it->lock);
  bool asks = it->asks;
  pthread_mutex_unlock(&it->lock);
  if (!asks) {
    if (env) napi_resolve_deferred(env, it->promise, ended(env, it->how, it->out, it->out_size));
    return;
  }
  int answer = env ? ask_here(env, function, it->which, it->question, it->question_size, it->to, it->answer_size) : THROWN;
  pthread_mutex_lock(&it->lock);
  it->answer = answer, it->waits = false;
  pthread_cond_signal(&it->answered);
  pthread_mutex_unlock(&it->lock);
}
/* Nothing can be asked from now on. */
static void over(napi_env env, void *with, void *none) {
  later *it = with;
  pthread_mutex_lock(&it->lock);
  it->node = 0;
  if (it->waits) it->answer = THROWN, it->waits = false;
  pthread_cond_signal(&it->answered);
  pthread_mutex_unlock(&it->lock);
  let_go(it);
}

/* @spec CALLED-051 */
static napi_value wait_for(napi_env env, napi_callback_info info) {
  size_t count = 3, size = 0;
  napi_value args[3], promise = 0, name;
  int32_t what;
  uint8_t *in;
  if (napi_get_cb_info(env, info, &count, args, 0, 0) || napi_get_value_int32(env, args[0], &what) || !given(env, args[1], &in, &size)) return 0;
  later *it = calloc(1, sizeof *it);
  uint8_t *copy = malloc(size + 1);
  if (!it || !copy) {
    free(it), free(copy);
    napi_throw_error(env, 0, "there is no memory left");
    return 0;
  }
  if (size) memcpy(copy, in, size);
  it->in = copy, it->size = size, it->what = what, it->holds = 2;
  pthread_mutex_init(&it->lock, 0);
  pthread_cond_init(&it->answered, 0);
  napi_create_string_utf8(env, "lidra", 5, &name);
  if (napi_create_threadsafe_function(env, args[2], 0, name, 0, 1, it, over, it, turn, &it->node)) {
    it->holds = 1;
    let_go(it);
    return 0;
  }
  napi_create_promise(env, &it->promise, &promise);
  /* Signals are the business of Node's own threads. */
  sigset_t all, before;
  sigfillset(&all);
  pthread_sigmask(SIG_SETMASK, &all, &before);
  pthread_t made;
  pthread_attr_t how;
  pthread_attr_init(&how);
  pthread_attr_setdetachstate(&how, PTHREAD_CREATE_DETACHED);
  int wrong = pthread_create(&made, &how, work, it);
  pthread_attr_destroy(&how);
  pthread_sigmask(SIG_SETMASK, &before, 0);
  if (wrong) {
    static const char why[] = "this library could not start a thread, because the system allows no more";
    napi_resolve_deferred(env, it->promise, ended(env, 2, (const uint8_t *)why, sizeof why - 1));
    napi_release_threadsafe_function(it->node, 0);
    let_go(it);
  }
  return promise;
}

__attribute__((visibility("default"))) int32_t node_api_module_get_api_version_v1(void) { return 8; }
__attribute__((visibility("default"))) napi_value napi_register_module_v1(napi_env env, napi_value exports) {
  napi_value it;
  napi_create_function(env, "call", 4, call, 0, &it);
  napi_set_named_property(env, exports, "call", it);
  napi_create_function(env, "later", 5, wait_for, 0, &it);
  napi_set_named_property(env, exports, "later", it);
  napi_create_string_utf8(env, LIDRA_MADE, sizeof LIDRA_MADE - 1, &it);
  napi_set_named_property(env, exports, "made", it);
  return exports;
}
