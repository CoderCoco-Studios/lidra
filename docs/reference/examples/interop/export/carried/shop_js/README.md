# Shop

Name the pages of a shop.

It uses slugify for JavaScript, which may reach nothing outside it. The machine that runs it needs Node.

```js
import { JSError, slug, shout } from "shop-names";
```

`index.d.ts` says what each does, what it is given and the errors that it throws. A fault in the package itself is thrown as a `LidraBug`.

It runs in Node from version 20 on, on the systems that it has a folder for. It is not for browsers, because `slug` uses slugify, which runs in Node.
