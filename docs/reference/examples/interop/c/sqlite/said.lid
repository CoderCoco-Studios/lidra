module Said "Keep notes in a database."

import sqlite3_open, sqlite3_exec from c "sqlite3"

fn main(terminal: system.Terminal) {
  match sqlite3_open(":memory:") {
    CError(said) => terminal.print(said)
    db => {
      match sqlite3_exec(db, sql: "select nothing from nowhere") {
        CError(code, said) => terminal.print("{code}: {said}")
      }
    }
  }
}
