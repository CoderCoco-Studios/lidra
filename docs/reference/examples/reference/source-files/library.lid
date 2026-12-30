goal Library "Show an import of a package that was never added."

module Library for Library

import slugify from js "slugify" for Library
  access none

fn address(title: Text) -> Text { slugify(title) }
