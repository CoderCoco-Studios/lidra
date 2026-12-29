/* What Clang calls where a program uses `setjmp` and `longjmp` in WebAssembly, which
   older versions of its C library do not have. Built with `-O0`. */
#include "host.h"

struct given { void *to; int value; };
struct place { void *in; unsigned label; struct given given; };

/* Clang 18 does not know the tag of what is thrown without a use of its own. */
void lidra_tag(jmp_buf place) {
  extern void lidra_nothing(void);
  if (!setjmp(place)) lidra_nothing();
}
void lidra_nothing(void) {}

/* @spec WASM-010 */
void __wasm_longjmp(struct place *place, int value) {
  place->given = (struct given){place, value ? value : 1};
  __builtin_wasm_throw(1, &place->given);
}

/* From Clang 19 on. */
void __wasm_setjmp(struct place *place, unsigned label, void *in) { place->in = in, place->label = label; }
unsigned __wasm_setjmp_test(struct place *place, void *in) { return place->label && place->in == in ? place->label : 0; }

/* Before that, each call of a function has a table of the places it can go back to. */
struct entry { unsigned number, label; };
static unsigned numbers;
static int size_now;
void setTempRet0(int size) { size_now = size; }
int getTempRet0(void) { return size_now; }

struct entry *saveSetjmp(unsigned *place, unsigned label, struct entry *table, unsigned size) {
  unsigned at = 0;
  *place = ++numbers;
  while (at < size && table[at].number) at++;
  if (at + 1 >= size) {
    size *= 2;
    table = realloc(table, sizeof *table * (size + 1));
    if (!table) abort();
  }
  table[at] = (struct entry){*place, label};
  table[at + 1].number = 0;
  size_now = size;
  return table;
}

unsigned testSetjmp(unsigned number, struct entry *table, unsigned size) {
  for (unsigned at = 0; at < size && table[at].number; at++)
    if (table[at].number == number) return table[at].label;
  return 0;
}

#if __clang_major__ >= 22
/* The exception that a jump is. Before this version, Clang had one in every file that jumps. */
__asm__(".tagtype __c_longjmp i32\n.globl __c_longjmp\n__c_longjmp:\n");
#endif
