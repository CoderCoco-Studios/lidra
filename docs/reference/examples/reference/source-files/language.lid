module Language "Show an import from a language Lidra does not call."

import slugify from cobol "slugify"

fn address(title: Text) -> Text { slugify(title) }
