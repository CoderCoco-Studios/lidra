goal Data "Show a const that is not data."

module Data for Data

type Job {
  name: Text
  run: fn() -> Int
}

const first = Job(
  name: "count",
  run: fn() { 1 },
)
