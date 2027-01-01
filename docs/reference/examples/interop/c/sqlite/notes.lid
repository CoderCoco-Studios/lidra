module Notes "Keep notes in a database."
  rule first "The first title that was put in is the first that comes out."

import sqlite3_open,
  sqlite3_exec,
  sqlite3_prepare_v2,
  sqlite3_step,
  sqlite3_column_text,
  sqlite3_libversion from c "sqlite3"
  access Files

fn first_title(path: Text) -> Option<Text> fails CError {
  const db = try sqlite3_open(path)
  try sqlite3_exec(db, sql: "create table notes (title text)")
  try sqlite3_exec(
    db,
    sql: "insert into notes values ('Buy tea'), ('Call Ann')",
  )
  const titles = try sqlite3_prepare_v2(db, sql: "select title from notes")
  if (try sqlite3_step(titles)) == 100 {
    try sqlite3_column_text(statement: titles, column: 0)
  } else {
    None
  }
}

fn run(terminal: system.Terminal) fails CError {
  terminal.print((try sqlite3_libversion()) else "?")
  terminal.print((try first_title(":memory:")) else "no notes")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}

test first: first_title(":memory:") == Some("Buy tea")
