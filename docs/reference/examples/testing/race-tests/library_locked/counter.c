#include <pthread.h>
static int total;
static pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
int bump(int by) {
  pthread_mutex_lock(&lock);
  int now = total += by;
  pthread_mutex_unlock(&lock);
  return now;
}
