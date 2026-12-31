typings for go "path/filepath"

type DirEntry from "io/fs"

fn walk_dir(root: Text, fn_: fn(path: Text, d: DirEntry, err: Option<Text>))
