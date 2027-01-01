module Names "Keep notes in a database."

import sqlite3_open, sqlite3_exec from c "sqlite3"
  error SQLITE_ERROR as BadQuestion

error BadQuestion "the question makes no sense"

fn main(terminal: Terminal) fails CError, BadQuestion {
  const db = try sqlite3_open(":memory:")
  try sqlite3_exec(db, sql: "create table notes (title text)")
  terminal.print("made")
}
