goal Language "Show an import from a language Lidra does not call."

module Language for Language

import slugify from cobol "slugify" for Language

fn address(title: Text) -> Text { slugify(title) }
