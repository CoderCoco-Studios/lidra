# How much a sort gains by not keeping the order of equals

`clang++ -O2 sorting.cpp && ./a.out` sorts a million records with C++'s two sorts, best of five.
One Linux machine:

| Record | Different keys | Keeps the order | Does not |
|---|---|---|---|
| 16 bytes | Nearly all | 98 ms | 80 ms |
| 16 bytes | 100 | 61 ms | 43 ms |
| 48 bytes | Nearly all | 180 ms | 106 ms |
| 48 bytes | 100 | 166 ms | 67 ms |

So it is 1.2 to 2.5 times as fast. It also needs no second list while it works.

In Lidra itself, half a million records sorted with `sorted_by` took 90 ms by a number and 430 ms
by a text; with `stable: false` 62 ms and 160 ms.
