#include "orders.h"
#include <stdio.h>
#include <sys/stat.h>

int main(void) {
  mkdir("shop", 0777);
  orders_files files = orders_files_inside("shop");
  orders_text lines[] = {orders_text_of("Tea"), orders_text_of("Milk")};

  orders_error *error = orders_save(orders_text_of("one.txt"), (orders_text_list){lines, 2}, files);
  orders_free(error);

  orders_text_list *read;
  error = orders_load(orders_text_of("one.txt"), files, &read);
  if (!error) {
    printf("%d lines, the last is %s\n", (int)read->count, read->at[1].at);
    orders_free(read);
  }

  error = orders_load(orders_text_of("../keep.c"), files, &read);
  if (error && error->kind == ORDERS_FILE_ERROR) printf("%s\n", error->message);
  orders_free(error);
  return 0;
}
