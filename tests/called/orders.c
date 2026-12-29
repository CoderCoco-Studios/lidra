/* Hands access to a library, and prints how each call went. */
#include "orders.h"
#include <arpa/inet.h>
#include <pthread.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>

static bool went(const char *what, orders_error *error) {
  if (error) printf("%s: %s [%d]\n", what, error->message, error->kind);
  else printf("%s: worked\n", what);
  orders_free(error);
  return !error;
}

static double now(void) {
  struct timespec it;
  clock_gettime(CLOCK_MONOTONIC, &it);
  return it.tv_sec + it.tv_nsec / 1e9;
}

static pthread_t own;
static bool three_times(void *with, int64_t done) {
  if (!pthread_equal(own, pthread_self())) puts("on another thread!");
  *(int64_t *)with += 1;
  return done < 3;
}

/* Answers one request, as a server would. */
static void *serve(void *given) {
  int line = accept(*(int *)given, 0, 0);
  char room[4096];
  if (read(line, room, sizeof room) < 0) return 0;
  static const char answer[] = "HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello";
  if (write(line, answer, sizeof answer - 1) < 0) return 0;
  close(line);
  return 0;
}

static const orders_text tea[] = {{"Tea", 3}, {"Milk", 4}};

static void *many(void *given) {
  int *wrong = given;
  char name[32];
  snprintf(name, sizeof name, "%lx.txt", (unsigned long)pthread_self());
  for (int i = 0; i < 100; i++) {
    orders_text_list *lines = 0;
    orders_error *error = orders_save(orders_text_of(name), (orders_text_list){tea, i % 3}, orders_files_inside("shop"));
    if (!error) error = orders_load(orders_text_of(name), orders_files_inside("shop"), &lines);
    if (error || lines->count != i % 3) __atomic_fetch_add(wrong, 1, __ATOMIC_RELAXED);
    orders_free(error);
    orders_free(lines);
    orders_text *words = 0;
    if (i % 20) continue;
    if ((error = orders_count_words(orders_text_of("a b c"), orders_programs_only("wc"), &words)) || strcmp(words->at, "3")) __atomic_fetch_add(wrong, 1, __ATOMIC_RELAXED);
    orders_free(error);
    orders_free(words);
  }
  return 0;
}

int main(void) {
  own = pthread_self();
  mkdir("shop", 0777);
  orders_text name = orders_text_of("one.txt");
  orders_text_list *lines;
  went("save", orders_save(name, (orders_text_list){tea, 2}, orders_files_inside("shop")));
  if (went("load", orders_load(orders_text_of("shop/one.txt"), orders_files_all(), &lines))) printf("%d %s\n", (int)lines->count, lines->at[1].at), orders_free(lines);
  went("outside", orders_load(orders_text_of("../main.c"), orders_files_inside("shop"), &lines));
  went("missing", orders_load(orders_text_of("two.txt"), orders_files_inside("shop"), &lines));
  went("nothing", orders_load(name, (orders_files){0}, &lines));

  int64_t asked = 0, done;
  double start = now();
  if (went("wait", orders_wait_for(orders_text_of("0.05"), orders_clock_all(), three_times, &asked, &done))) printf("%d %d %d\n", (int)asked, (int)done, now() - start > 0.14);

  /* What it prints stands between what this program prints. */
  orders_text *who;
  puts("before");
  if (went("greet", orders_greet(orders_terminal_all(), &who))) printf("after %s\n", who->at), orders_free(who);
  char rest[16] = "";
  if (fgets(rest, sizeof rest, stdin)) printf("mine: %s", rest);

  orders_text *said;
  if (went("words", orders_count_words(orders_text_of("a b c"), orders_programs_all(), &said))) puts(said->at), orders_free(said);
  went("other program", orders_count_words(orders_text_of("a"), orders_programs_only("ls"), &said));

  int door = socket(AF_INET, SOCK_STREAM, 0);
  struct sockaddr_in place = {.sin_family = AF_INET, .sin_addr.s_addr = htonl(INADDR_LOOPBACK)};
  socklen_t size = sizeof place;
  if (bind(door, (struct sockaddr *)&place, size) || listen(door, 1) || getsockname(door, (struct sockaddr *)&place, &size)) return 1;
  pthread_t server;
  pthread_create(&server, 0, serve, &door);
  char address[64];
  snprintf(address, sizeof address, "http://127.0.0.1:%d/", ntohs(place.sin_port));
  if (went("fetch", orders_fetch(orders_text_of(address), orders_network_only(address), &said))) puts(said->at), orders_free(said);
  pthread_join(server, 0);
  went("other address", orders_fetch(orders_text_of("http://127.0.0.2/"), orders_network_only("http://127.0.0.1/"), &said));

  setenv("SHOP", "corner", 1);
  if (went("setting", orders_setting(orders_text_of("SHOP"), orders_settings_all(), &said))) puts(said->at), orders_free(said);
  bool fine;
  if (went("dice", orders_dice(orders_random_all(), &fine))) printf("%d\n", fine);

  int wrong = 0;
  pthread_t all[4];
  for (int i = 0; i < 4; i++) pthread_create(&all[i], 0, many, &wrong);
  for (int i = 0; i < 4; i++) pthread_join(all[i], 0);
  struct sigaction pipe;
  sigaction(SIGPIPE, 0, &pipe);
  printf("wrong: %d\nsignals: %d\n", wrong, pipe.sa_handler != SIG_DFL);
}
