/* A program that uses the package as a person would. */
#include "prices.h"
#include <pthread.h>
#include <signal.h>
#include <stdio.h>
#include <sys/resource.h>

static void told(const char *what, prices_error *error) {
  printf("%s: %s", what, error ? error->message : "worked");
  if (error && error->kind == PRICES_NO_SUCH_CODE) printf(" [%s]", error->no_such_code.code.at);
  if (error && error->kind == PRICES_SPOILED) printf(" [%s %lld]", error->spoiled.line.name.at, (long long)error->spoiled.days);
  if (error && error->kind == PRICES_BUG) printf(" [bug]");
  printf("\n");
  prices_free(error);
}

static bool cheap(void *with, prices_line line) {
  ++*(int *)with;
  prices_text *total;
  prices_order order = {{&line, 1}, 0};
  /* The library can be called again from here, even where that call has a bug. */
  prices_free(prices_twice(INT64_MAX, 2, 0));
  if (prices_total(order, &total)) return false;
  bool is = strlen(total->at) < 5;
  prices_free(total);
  return is;
}

static const prices_error *too_old(void *with, prices_line line) {
  static prices_error error = {PRICES_SPOILED, 0, {.spoiled = {.days = 3}}};
  static prices_error bug = {.kind = PRICES_BUG, .message = "nobody looked"};
  error.spoiled.line = line;
  return with ? &bug : strcmp(line.name.at, "Milk") ? 0 : &error;
}

/* Tasks of the library ask for each price, but only one at a time, and here. */
struct asked { pthread_t by; int now, wrong, count, bad; };
static const prices_error *priced(void *with, prices_line line, prices_text *result) {
  static const prices_error bug = {.kind = PRICES_BUG, .message = "no price"};
  static prices_error old = {.kind = PRICES_SPOILED, .spoiled = {.days = 5}};
  struct asked *it = with;
  it->wrong += it->now++ || !pthread_equal(it->by, pthread_self());
  int64_t n;
  prices_free(prices_deep(100, &n));
  it->count++, it->now--;
  if (line.count == it->bad) return &bug;
  if (line.count == -it->bad) return old.spoiled.line = line, &old;
  *result = line.price;
  return 0;
}

static int beside(int bad, char *says) {
  prices_line lines[40];
  for (int i = 0; i < 40; i++) lines[i] = (prices_line){prices_text_of("Tea"), prices_text_of("0.5"), i + 1};
  struct asked asked = {.by = pthread_self(), .bad = bad};
  if (bad < 0) lines[20].count = -bad, asked.bad = bad;
  prices_text_list *all;
  prices_error *error = prices_beside((prices_line_list){lines, 40}, priced, &asked, &all);
  strcpy(says, error ? error->message : all->at[39].at);
  int wrong = asked.wrong + (error ? 0 : all->count != 40);
  prices_free(error ? (void *)error : all);
  return wrong;
}

static void *many(void *of) {
  for (int i = 0; i < 3000; i++) {
    prices_text *total;
    prices_text code = prices_text_of(i % 3 ? "TEN" : "OLD");
    prices_line line = {prices_text_of("Tea"), prices_text_of("2.50"), i};
    prices_error *error = prices_total((prices_order){{&line, 1}, &code}, &total);
    if (error ? i % 3 || error->kind != PRICES_NO_SUCH_CODE : i % 3 == 0) *(int *)of += 1;
    prices_free(error ? (void *)error : total);
    int64_t n;
    char says[200];
    if (i % 300 == 0 && (beside(0, says) || strcmp(says, "20") || beside(7, says) || strcmp(says, "no price"))) *(int *)of += 1;
    if (i % 100 == 0 && (prices_deep(9000 + i % 7, &n) || n != 9000 + i % 7)) *(int *)of += 1;
  }
  return 0;
}

int main(void) {
  prices_line lines[] = {{prices_text_of("Tea \xf0\x9f\x8d\xb5"), prices_text_of("2.50"), 3}, {prices_text_of("Milk"), prices_text_of("1000.5"), 1}};
  prices_text ten = prices_text_of("TEN"), old = prices_text_of("OLD"), *total;
  told("total", prices_total((prices_order){{lines, 1}, &ten}, &total));
  printf("%s %lld\n", total->at, (long long)total->size);
  prices_free(total);
  told("no code", prices_total((prices_order){{lines, 1}, &old}, &total));
  told("not a number", prices_total((prices_order){{&(prices_line){ten, ten, 1}, 1}, 0}, &total));
  told("not a text", prices_total((prices_order){{0, 0}, &(prices_text){"\xff", 1}}, &total));
  int64_t n = 0;
  told("twice", prices_twice(21, 2, &n));
  told("too big", prices_twice(INT64_MAX, 2, &n));
  told("deep", prices_deep(9999, &n));
  printf("%lld\n", (long long)n);
  told("too deep", prices_deep(10001, &n));
  int asked = 0;
  prices_line_list *kept;
  told("keep", prices_keep_those((prices_line_list){lines, 2}, cheap, &asked, &kept));
  printf("%lld of %d: %s\n", (long long)kept->count, asked, kept->at[0].name.at);
  prices_free(kept);
  told("fine", prices_check_all((prices_line_list){lines, 1}, too_old, 0));
  told("spoiled", prices_check_all((prices_line_list){lines, 2}, too_old, 0));
  told("a bug of its own", prices_check_all((prices_line_list){lines, 2}, too_old, lines));
  prices_line *first = lines;
  told("oldest", prices_oldest(0, &lines[1], &first));
  printf("%s, at most %lld, %s\n", first->name.at, (long long)prices_most_lines, prices_samples.at[0].price.at);
  prices_free(first);
  told("none", prices_oldest(0, 0, &first));
  printf("%d\n", first == 0);

  char says[200];
  printf("%d ", beside(0, says)), puts(says);
  printf("%d ", beside(9, says)), puts(says);
  printf("%d ", beside(-9, says)), puts(says);
  told("stuck", prices_wait_forever(&n));

  pthread_t threads[4];
  int wrong[4] = {0};
  for (int i = 0; i < 4; i++) pthread_create(&threads[i], 0, many, &wrong[i]);
  for (int i = 0; i < 4; i++) pthread_join(threads[i], 0);
  printf("wrong: %d\n", wrong[0] + wrong[1] + wrong[2] + wrong[3]);

  /* Calls that were cut short leave nothing behind. */
  struct rusage before, after;
  for (int i = 0; i < 40000; i++) {
    if (i % 100 == 0) beside(9, says);
    if (i == 4000) getrusage(RUSAGE_SELF, &before);
    prices_free(prices_check_all((prices_line_list){lines, 2}, too_old, lines));
    prices_free(prices_twice(INT64_MAX, 2, &n));
    prices_free(prices_total((prices_order){{lines, 2}, &old}, &total));
  }
  getrusage(RUSAGE_SELF, &after);
  printf("more memory: %d\n", after.ru_maxrss - before.ru_maxrss > 1000);
  struct sigaction action;
  sigaction(SIGPIPE, 0, &action);
  printf("signals: %d\n", action.sa_handler != SIG_DFL);
}
