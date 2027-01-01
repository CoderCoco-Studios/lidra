module Library "Show an import of a package that was never added."

import slugify from js "slugify"
  access none

fn address(title: Text) -> Text { slugify(title) }
