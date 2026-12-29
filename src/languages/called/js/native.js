// Runs a library that is built for this system, as an add-on of Node.
// @spec CALLED-004

import { AsyncResource } from "node:async_hooks";

/** Gives what `library` in lidra.js calls. `made` says which version of it this is. */
export function host(require, made) {
  const system = `${process.platform}-${process.arch}`;
  let addon;
  try {
    addon = require(`./${system}/library.node`);
  } catch (why) {
    const what = why.code === "MODULE_NOT_FOUND" ? "it has none. Running lidra export on such a system adds it" : why.message;
    throw new Error(`the library of this package for ${system} could not be loaded: ${what}`, { cause: why });
  }
  if (addon.made !== made) throw new Error(`the library of this package for ${system} is from another version of it. Run lidra export there again`);

  // What a function of the caller's throws goes around the library, which ends its call.
  function asking(asks) {
    const it = {
      ask(which, bytes) {
        try {
          return asks[which](bytes);
        } catch (why) {
          it.thrown = { why };
          return [3, new Uint8Array(0)];
        }
      },
      ended([how, bytes]) {
        if (it.thrown) throw it.thrown.why;
        return how === 3 ? [2, new TextEncoder().encode("a function that this library was given could not be asked")] : [how, bytes];
      },
    };
    return it;
  }

  const call = (what, given, asks) => {
    const it = asking(asks);
    return it.ended(addon.call(what, given, it.ask));
  };
  call.later = async (what, given, asks) => {
    const it = asking(asks);
    return it.ended(await addon.later(what, given, AsyncResource.bind(it.ask)));
  };
  return call;
}
