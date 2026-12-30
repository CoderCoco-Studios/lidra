#include "dice.h"

int rolls_needed(int sides, int dice) {
  if (sides < 1 || dice < 1) return -1;
  return sides * dice;
}
