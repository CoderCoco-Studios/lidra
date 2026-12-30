goal Shop "Name the pages of a shop."

module Shop for Shop

import slugify from js "slugify" for Shop
import shade, Shade, TooBright from lidra "ann/colors" for Shop

export fn slug(title: Text) -> Text fails JSError { try slugify(title) }

export fn is_light(brightness: Int) -> Bool fails TooBright {
  (try shade(brightness)) == Light
}
