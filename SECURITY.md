# Security

Please do not report a security hole as a public issue. Use "Report a vulnerability" on this repository's [Security page](https://github.com/CoderCoco-Studios/lidra/security/advisories/new),
which only the owner can read. Say what somebody could do with it, and how to see it happen.

Only the newest version gets repairs. `lidra upgrade` takes it.

Of most interest is whatever lets a package, a web page or a sealed library do more than the program allowed, and whatever lets somebody change what `lidra` or its installer fetches.

Known: on a machine where several people are logged in at once, the others can see the address of a screen that opens in the browser, and be quicker. Show a screen in the terminal or in a
window there. The [design of the page](docs/intent/page/page-design.md#kept-to-this-person) says more.
