module Names "Keep notes in a database."

import sqlite3_open, sqlite3_exec from c "sqlite3"
  error SQLITE_ERROR as BadQuestion

error BadQuestion "the question makes no sense"

fn run(terminal: system.Terminal) fails CError, BadQuestion {
  const db = try sqlite3_open(":memory:")
  try sqlite3_exec(db, sql: "create table notes (title text)")
  terminal.print("made")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError | BadQuestion as problem => system.exit(1, saying: problem.message)
  }
}
