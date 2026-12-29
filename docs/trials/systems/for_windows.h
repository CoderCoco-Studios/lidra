/* The headers and small functions that get 8 samples to build for Windows: -include for_windows.h */
#include <pthread.h>
#include <signal.h>
#include <unistd.h>
#include "memrchr.h"
#define tell lidra_tell /* Windows has a function of this name */
