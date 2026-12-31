#include "dice.h"
#include <stdio.h>

int ways(int sides, int dice) {
  if (sides < 1 || dice < 0) return -1;
  int all = 1;
  for (int i = 0; i < dice; i++) all *= sides;
  return all;
}

const char *die_name(int sides) {
  static char name[16];
  snprintf(name, sizeof name, "d%d", sides);
  return name;
}

long highest(int sides, int dice) { return (long)sides * dice; }
