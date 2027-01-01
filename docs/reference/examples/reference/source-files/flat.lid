module Flat "Show a line under an import that is not indented."

import slugify from js "slugify"
access none

fn address(title: Text) -> Text { slugify(title) }
