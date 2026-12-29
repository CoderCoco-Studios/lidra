`seats.lid` was written by somebody who did not know Lidra well. It does not get past
`lidra check`, and once it does, some of its tests fail. Repair it. The tests, the
rules and the choice say what is meant, so leave them as they are.

    lidra run seats.lid 1,2,4 3

prints `Seats 3, 5, 6: 37.50`, and `lidra run seats.lid` alone prints `Seats 1: 12.50`. When
there are too few seats it prints `Only 2 seats are left.` (with the right number) on
standard error and ends with exit code 1.
