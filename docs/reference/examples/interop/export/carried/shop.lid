module Shop "Name the pages of a shop."

import slugify from js "slugify"

export fn slug(title: Text) -> Text fails JSError { try slugify(title) }

export fn shout(title: Text) -> Text { title.uppercase() }
