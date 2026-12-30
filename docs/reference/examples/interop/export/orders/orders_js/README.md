# Orders

Keep the orders of a shop.

```js
import { Files, FileError, Missing, save, load, count } from "shop-orders";
```

`index.d.ts` says what each does, what it is given and the errors that it throws. A fault in the package itself is thrown as a `LidraBug`.

It runs in Node from version 20 on, on the systems that it has a folder for. It is not for browsers, because `save` is given Files.
