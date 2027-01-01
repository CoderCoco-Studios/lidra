module Shop "Name the pages of a shop."

import slugify from js "slugify"
import shade, Shade, TooBright from lidra "ann/colors"

export fn slug(title: Text) -> Text fails JSError { try slugify(title) }

export fn is_light(brightness: Int) -> Bool fails TooBright {
  (try shade(brightness)) == Light
}
