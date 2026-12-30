goal Notes "Keep notes in a database."

module Said for Notes

import sqlite3_open, sqlite3_exec from c "sqlite3" for Notes

fn main(terminal: Terminal) {
  match sqlite3_open(":memory:") {
    CError(said) => terminal.print(said)
    db => {
      match sqlite3_exec(db, sql: "select nothing from nowhere") {
        CError(code, said) => terminal.print("{code}: {said}")
      }
    }
  }
}
