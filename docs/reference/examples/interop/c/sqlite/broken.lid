goal Notes "Keep notes in a database."

module Broken for Notes

import sqlite3_open, sqlite3_exec from c "sqlite3" for Notes
  error SQLITE_ERROR as BadQuestion

error BadQuestion "the question makes no sense"

fn main(terminal: Terminal) {
  match sqlite3_open(":memory:") {
    BadQuestion => terminal.print("a bad question")
    CError(said) => terminal.print(said)
    db => {
      match sqlite3_exec(db, sql: "select nothing from nowhere") {
        BadQuestion => terminal.print("a bad question")
        CError(code, said) => terminal.print("{code}: {said}")
      }
    }
  }
}
