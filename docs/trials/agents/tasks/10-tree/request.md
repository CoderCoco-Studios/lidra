Write `tree.lid`, which shows everything inside a folder, folders within folders too:

    lidra run tree.lid photos

    2026/
      beach.jpg 2048
      winter/
        snow.jpg 10
    notes.txt 5

    3 files, 2063 bytes

Names are in the order that `files.list` gives. What is inside a folder is two spaces further in. A folder's name
ends in `/`, and a file's name is followed by its size in bytes. After an empty line comes the
count, as `1 file, 1 byte` when there is one. An empty folder shows only its own line. If the
folder named does not exist, the program says so on standard error and ends with exit code 1.
