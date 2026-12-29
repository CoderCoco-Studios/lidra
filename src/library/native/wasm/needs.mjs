// Says what a JavaScript library needs that is not there, for `fits.mjs` and `compile.mjs`.
import { builtinModules } from 'node:module';

const list = (all) => (all.length > 1 ? `${all.slice(0, -1).join(', ')} and ${all.at(-1)}` : all[0]);

// @spec WEBJS-002, WEBJS-040
/** What a library needs, from what esbuild did not find, where `place` has none of Node. */
export function needs({ errors }, place) {
  if (!errors) return;
  const wanted = [...new Set(errors.map(({ text }) => /^Could not resolve "(?:node:)?(.+)"$/.exec(text)?.[1]).filter(Boolean))].sort();
  const nodes = wanted.filter((name) => builtinModules.includes(name) || builtinModules.includes(`node:${name}`));
  if (nodes.length) return `needs Node's ${list(nodes.length > 4 ? [...nodes.slice(0, 3), `${nodes.length - 3} more parts`] : nodes)}`;
  if (wanted.length) return `needs ${list(wanted)}, which is not among its packages`;
  if (errors.some(({ text }) => /^No loader is configured for "\.node"/.test(text))) return 'needs native code';
  return `cannot be put into ${place}: ${errors[0].text}`;
}
