goal Photos "Handle photos."

module Photos for Photos

import basename from js "node:path" for Photos
  access Files

export fn name(path: Text) -> Text fails JSError { try basename(path) }
