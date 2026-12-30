#include "prices.h"
#include <stdio.h>

static bool more_than_one(void *with, prices_line line) {
  (void)with;
  return line.count > 1;
}

int main(void) {
  prices_line lines[] = {
    {prices_text_of("Tea"), prices_text_of("2.50"), 3},
    {prices_text_of("Milk"), prices_text_of("1000.50"), 1},
  };
  prices_text ten = prices_text_of("TEN");
  prices_order order = {{lines, 1}, &ten};

  prices_text *sum;
  prices_error *error = prices_total(order, &sum);
  if (!error) {
    printf("%s\n", sum->at);
    prices_free(sum);
  }

  prices_text half = prices_text_of("HALF");
  order.code = &half;
  error = prices_total(order, &sum);
  if (error && error->kind == PRICES_NO_SUCH_CODE) {
    printf("%s | %s\n", error->no_such_code.code.at, error->message);
  }
  prices_free(error);

  int64_t cents;
  error = prices_in_cents(INT64_MAX, 100, &cents);
  if (error && error->kind == PRICES_BUG) printf("%s\n", error->message);
  prices_free(error);

  prices_line_list *kept;
  error = prices_keep_those((prices_line_list){lines, 2}, more_than_one, NULL, &kept);
  if (!error) {
    printf("%d kept, the first is %s\n", (int)kept->count, kept->at[0].name.at);
    prices_free(kept);
  }
  return 0;
}
