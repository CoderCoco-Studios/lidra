tests for Todo

test fn with_tasks(names: List<Text>) -> Todo {
  var todo = Todo()
  for name in names { todo = todo.after(add(name)) }
  todo
}

test show(with_tasks(["Milk", "Bread"])) == "1 [ ] Milk\n2 [ ] Bread"

test real_number {
  const files = system.Files.mock()
  const todo = main.start(files)
  step "Ann adds a task" {
    todo.do(Say("add Milk"))
    todo.shows("1 [ ] Milk")
  }
  step "she finishes a task that is not there" {
    todo.do(Say("done 7"))
    todo.shows("There is no task 7.")
  }
  step "the list is as it was" {
    todo.do(Say("add Bread"))
    todo.read() == [
      "1 [ ] Milk",
      "There is no task 7.",
      "1 [ ] Milk",
      "2 [ ] Bread",
    ]
  }
}

test nothing_lost {
  const files = system.Files.mock()
  const first = main.start(files)
  step "Ann adds two tasks and finishes one" {
    first.do(Say("add Milk"))
    first.do(Say("add Bread"))
    first.do(Say("done 1"))
    first.shows("1 [x] Milk")
  }
  step "she closes the program" {
    first.close()
    match first.ended() {
      Some(ran) => ran.code == 0
      None => false
    }
  }
  step "she starts it again, and the tasks are there" {
    const again = main.start(files)
    again.do(Say("add Eggs"))
    again.read() == ["1 [x] Milk", "2 [ ] Bread", "3 [ ] Eggs"]
  }
}
