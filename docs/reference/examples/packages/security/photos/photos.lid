module Photos "Handle photos."

import basename from js "node:path"
  access Files

export fn name(path: Text) -> Text fails JSError { try basename(path) }
