typings for c "sqlite3"

type Sqlite3 freed by sqlite3_close
type Sqlite3Stmt freed by sqlite3_finalize

fn sqlite3_open(filename: Text, out db: Sqlite3) fails unless SQLITE_OK

fn sqlite3_exec(
  db: Sqlite3,
  sql: Text,
  callback = None,
  data = None,
  errmsg = None
) fails unless 0, says sqlite3_errmsg(db)

fn sqlite3_prepare_v2(
  db: Sqlite3,
  sql: Text,
  n_byte = -1,
  out statement: Sqlite3Stmt,
  tail = None
) fails unless 0, says sqlite3_errmsg(db)

fn sqlite3_step(statement: Sqlite3Stmt) -> Int32 fails unless 100, 101

fn sqlite3_column_text(statement: Sqlite3Stmt, column: Int32) -> Option<Text>

fn sqlite3_libversion() -> Option<Text>
