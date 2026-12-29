Write `lines.lid`, which counts the lines of many files at once:

    lidra run lines.lid a.txt b.txt missing.txt

It reads the files side by side, never more than four at a time. It prints a line for
each file in the order they were named, however long each took, then the sum:

    a.txt: 3
    b.txt: 120
    missing.txt: cannot be read
    total: 123

A file that cannot be read does not stop the others, but the program then ends with
exit code 1 after printing everything. When every file was read the exit code is 0. With no
names it says on standard error that it needs some, and ends with exit code 1.
