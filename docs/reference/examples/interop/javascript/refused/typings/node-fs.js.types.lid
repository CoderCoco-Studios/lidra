typings for js "node:fs"

fn read_file_sync(
  path: Text,
  options {
    encoding: "ascii" or "utf8" or "utf-8" or "utf16le" or "utf-16le" or "ucs2" or "ucs-2" or "base64" or "base64url" or "latin1" or "binary" or "hex"
  }
) -> Text
