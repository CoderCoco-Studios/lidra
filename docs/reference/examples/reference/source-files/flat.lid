goal Flat "Show a line under an import that is not indented."

module Flat for Flat

import slugify from js "slugify" for Flat
access none

fn address(title: Text) -> Text { slugify(title) }
