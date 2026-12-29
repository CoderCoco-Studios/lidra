`todo.lid` is a to-do list that saves itself. Add two commands:

- `undo <number>` makes a finished task unfinished again. If that task is not
  finished, it says `Task 1 is not finished.` (with its number) and changes nothing.
- `rename <number> <new title>` changes a task's title and keeps whether it is
  finished. The new title can have several words.

Both say `There is no task 7.` for a task that is not on the list, as `done` does, and
both work as words after the program's name too. The list of commands in the help
message should name them.
