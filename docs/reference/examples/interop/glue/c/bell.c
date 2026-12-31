#include "bell.h"
#include <stdlib.h>

int sum_each(int count, int (*step)(int n)) {
  int sum = 0;
  for (int n = 0; n < count; n++) {
    int one = step(n);
    if (one < 0) return -1;
    sum += one;
  }
  return sum;
}

int sum_each_with(int count, int (*step)(void *data, int n), void *data) {
  int sum = 0;
  for (int n = 0; n < count; n++) {
    int one = step(data, n);
    if (one < 0) return -1;
    sum += one;
  }
  return sum;
}

struct bell { int rings; void (*run)(int times); };
bell *bell_new(void) { return calloc(1, sizeof(bell)); }
void bell_free(bell *it) { free(it); }
void bell_on_ring(bell *it, void (*run)(int times)) { it->run = run; }
int bell_ring(bell *it) {
  it->rings++;
  if (it->run) it->run(it->rings);
  return it->rings;
}
