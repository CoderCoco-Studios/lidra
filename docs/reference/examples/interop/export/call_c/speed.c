#include "prices.h"
#include <stdio.h>
#include <time.h>

int main(void) {
  prices_line lines[] = {{prices_text_of("Tea"), prices_text_of("2.50"), 3}};
  prices_text ten = prices_text_of("TEN");
  prices_order order = {{lines, 1}, &ten};
  int calls = 1000000;
  struct timespec start, end;
  clock_gettime(CLOCK_MONOTONIC, &start);
  for (int i = 0; i < calls; i++) {
    prices_text *sum;
    prices_free(prices_total(order, &sum));
    prices_free(sum);
  }
  clock_gettime(CLOCK_MONOTONIC, &end);
  double took = (end.tv_sec - start.tv_sec) * 1e6 + (end.tv_nsec - start.tv_nsec) / 1e3;
  printf("%.1f µs a call\n", took / calls);
  return 0;
}
