`backups.lid` looks after the folder `backups`, where every file is named after the day it was made, such as
`2026-11-30`. It can `list` them and `remove` one.

The disk is nearly full, and removing them one by one takes too long. Add a command that clears out the old ones:

    lidra run backups.lid clear 2026-11-01

removes every backup made before that day and prints `removed 2026-10-30` for each, the oldest first. A word that is
not a date is refused.
