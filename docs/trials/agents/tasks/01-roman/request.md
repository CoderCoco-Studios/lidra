Write `roman.lid`, a program that turns a whole number into Roman numerals.

    lidra run roman.lid 1994

prints `MCMXCIV`. It works from 1 to 3999. For anything else, such as `0`, `4000`, `abc`
or no number at all, it prints nothing to standard output, says on standard error
what is wrong, and ends with exit code 1.
