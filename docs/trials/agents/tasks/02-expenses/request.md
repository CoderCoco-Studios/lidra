Write `expenses.lid`, which adds up a file of expenses. Each line of the file is a
date, a category and an amount:

    2026-12-01,food,12.50
    2026-12-02,travel,40
    2026-12-03,food,7.25

`lidra run expenses.lid spent.csv` prints one line for each category, the largest sum
first and categories with equal sums in order of the alphabet, then the total. Every
amount has two decimals:

    travel 40.00
    food 19.75
    total 59.75

Empty lines are skipped. If a line is wrong in any way (not three parts, not a real
date, not a number), the program prints no sums, says on standard error which line it
is, as in `line 2`, and ends with exit code 1.
