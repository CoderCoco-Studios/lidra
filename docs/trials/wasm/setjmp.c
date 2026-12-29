/* What Clang calls for setjmp and longjmp with -wasm-enable-sjlj. */
struct arg { void *env; int val; };
struct jb { void *func; unsigned label; struct arg arg; };
void __wasm_setjmp(struct jb *b, unsigned label, void *func) { b->func = func; b->label = label; }
unsigned __wasm_setjmp_test(struct jb *b, void *func) { return b->label && b->func == func ? b->label : 0; }
void __wasm_longjmp(struct jb *b, int val) { b->arg.env = b; b->arg.val = val ? val : 1; __builtin_wasm_throw(1, &b->arg); }
/* The same for Clang 18 and before. */
#include <stdlib.h>
struct entry { unsigned id, label; };
static unsigned ids; static _Thread_local int temp;
void setTempRet0(int v) { temp = v; } int getTempRet0(void) { return temp; }
struct entry *saveSetjmp(unsigned *env, unsigned label, struct entry *t, unsigned size) {
  *env = ++ids; unsigned i = 0;
  for (; i < size; i++) { if (!t[i].id) { t[i].id = ids; t[i].label = label; t[i+1].id = 0; temp = size; return t; } }
  size *= 2; t = realloc(t, sizeof *t * (size + 1)); t[i].id = ids; t[i].label = label; t[i+1].id = 0; temp = size; return t;
}
unsigned testSetjmp(unsigned id, struct entry *t, unsigned size) { for (unsigned i = 0; i < size && t[i].id; i++) if (t[i].id == id) return t[i].label; return 0; }
#include "inc/setjmp.h"
void keep_tag(jmp_buf b) { if (setjmp(b)) return; extern void any(void); any(); }
void any(void) {}
