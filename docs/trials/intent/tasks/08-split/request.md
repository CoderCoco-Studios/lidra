`split.lid` splits a bill evenly: `lidra run split.lid 10 ann bo cy` prints

    ann 3.34
    bo 3.33
    cy 3.33

Sometimes somebody pays for more people than themselves. Let a name have a number after a colon, for how many shares
it pays:

    lidra run split.lid 40 ann:2 bo cy

prints

    ann 20.00
    bo 10.00
    cy 10.00

A number that is not a whole number from 1 up is refused with the message there is now.
