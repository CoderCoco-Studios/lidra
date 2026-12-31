goal Notes "Keep notes in a database."

module Names for Notes

import sqlite3_open, sqlite3_exec from c "sqlite3" for Notes
  error SQLITE_ERROR as BadQuestion

error BadQuestion "the question makes no sense"

fn main(terminal: Terminal) fails CError, BadQuestion {
  const db = try sqlite3_open(":memory:")
  try sqlite3_exec(db, sql: "create table notes (title text)")
  terminal.print("made")
}
