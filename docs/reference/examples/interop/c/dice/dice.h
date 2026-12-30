#ifndef DICE_H
#define DICE_H

/* How many ways a number of dice can fall, or -1 for dice that cannot be. */
int ways(int sides, int dice);

/* The name of a die, such as "d6". The text belongs to the library. */
const char *die_name(int sides);

/* The highest total of some dice. */
long highest(int sides, int dice);

#endif
