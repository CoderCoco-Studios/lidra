goal Shop "Name the pages of a shop."

module Shop for Shop

import slugify from js "slugify" for Shop

export fn slug(title: Text) -> Text fails JSError { try slugify(title) }

export fn shout(title: Text) -> Text { title.uppercase() }
