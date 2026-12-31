// Plays a Lottie file in its frame, with the player that the format's makers wrote.
// @spec BRING-051, BRING-052, BRING-053, BRING-054

import { unzipSync } from 'fflate';
import lottie from 'lottie-web/build/player/lottie_light.js';

const less = matchMedia('(prefers-reduced-motion: reduce)');

const text = new TextDecoder();
const letters = (bytes) => bytes.reduce((all, byte) => all + String.fromCharCode(byte), '');
const KINDS = { svg: 'svg+xml', jpg: 'jpeg' };

/** The animation in a file: JSON, or a .lottie file, which holds the JSON and its pictures in a zip. */
const read = (file) => {
  try {
    if (letters(file.subarray(0, 2)) !== 'PK') return checked(JSON.parse(text.decode(file)));
    const all = unzipSync(file);
    const first = JSON.parse(text.decode(all['manifest.json'])).animations[0].id;
    const drawn = checked(JSON.parse(text.decode(all[`a/${first}.json`] ?? all[`animations/${first}.json`])));
    for (const asset of drawn.assets ?? []) {
      const picture = all[`i/${asset.p}`] ?? all[`images/${asset.p}`];
      if (!picture) continue;
      const kind = asset.p.split('.').pop().toLowerCase();
      Object.assign(asset, { u: '', e: 1, p: `data:image/${KINDS[kind] ?? kind};base64,${btoa(letters(picture))}` });
    }
    return drawn;
  } catch {
    throw new Error('this file is not a Lottie animation');
  }
};
const checked = (drawn) => {
  if (!Array.isArray(drawn.layers)) throw new Error('no layers');
  return drawn;
};

export function view(place) {
  let player, inputs, last = {};
  const move = () => {
    if (less.matches) return player.goToAndStop(player.totalFrames - 1, true);
    if (!inputs.playing) return player.pause();
    // One that has come to its end begins anew.
    if (player.currentFrame >= player.totalFrames - 1) player.goToAndPlay(0, true);
    else player.play();
  };
  less.onchange = () => player && move();
  return {
    show(given) {
      inputs = given;
      const { file, playing, again } = given;
      if (file !== last.file) {
        player?.destroy();
        player = lottie.loadAnimation({ container: place.node, renderer: 'svg', autoplay: false, loop: again, animationData: read(file) });
      }
      player.loop = again;
      if (file !== last.file || playing !== last.playing || again !== last.again) move();
      last = { file, playing, again };
    },
    gone: () => player?.destroy(),
  };
}
