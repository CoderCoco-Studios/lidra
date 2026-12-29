
// Turns bytes into base64 and back in a browser, for `shared.mjs`.
const base64 = (it) => {
  if (it.toBase64) return it.toBase64();
  let letters = '';
  for (let at = 0; at < it.length; at += 8192) letters += String.fromCharCode(...it.subarray(at, at + 8192));
  return btoa(letters);
};
const bytesOf = (it) => (Uint8Array.fromBase64 ? Uint8Array.fromBase64(it) : Uint8Array.from(atob(it), (letter) => letter.charCodeAt(0)));

