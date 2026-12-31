// Shows a camera in its frame, with a button that takes a picture.
// @spec BRING-041, BRING-042, BRING-043, BRING-044

const REFUSED = {
  NotAllowedError: 'the person did not allow the camera',
  NotFoundError: 'there is no camera here',
  NotReadableError: 'another program may be using the camera',
};
const STYLE = `
  body { display: flex; flex-direction: column; font: 16px system-ui, sans-serif; }
  video { display: block; width: 100%; min-height: 0; flex: 1; object-fit: contain; background: #000; }
  p { flex: 1; margin: 0; padding: 12px; display: grid; place-items: center; text-align: center; }
  button { align-self: center; margin-top: 8px; min-height: 44px; padding: 0 20px; border: 0; border-radius: 22px; font: inherit; }
  button:disabled { opacity: 0.5; }
  [hidden] { display: none; }
`;

export function view(place) {
  const [style, film, why, taker] = ['style', 'video', 'p', 'button'].map((tag) => document.createElement(tag));
  style.textContent = STYLE;
  film.muted = film.playsInline = true;
  film.ariaHidden = 'true';
  taker.textContent = 'Take picture';
  taker.disabled = true;
  why.hidden = true;
  place.node.append(style, film, why, taker);
  // Each time it opens a camera has a number, since much can change while the person is asked.
  let stream, which, inputs, turn = 0;

  const off = () => {
    turn++;
    stream?.getTracks().forEach((track) => track.stop());
    stream = undefined;
    film.srcObject = null;
    taker.disabled = true;
  };
  const failed = (words) => {
    off();
    why.textContent = `${inputs.label}: ${words}`;
    [why.hidden, film.hidden, taker.hidden] = [false, true, true];
    inputs.tell({ Failed: { why: words } });
  };
  const open = async () => {
    off();
    [why.hidden, film.hidden, taker.hidden] = [true, false, false];
    const mine = turn;
    if (!navigator.mediaDevices) return failed('this page may not use a camera, because it did not come over https');
    try {
      const come = await navigator.mediaDevices.getUserMedia({ video: { facingMode: { ideal: which === 'FrontCamera' ? 'user' : 'environment' }, width: { ideal: 1920 }, height: { ideal: 1080 } } });
      // It may have gone, or turned round, while the person was asked.
      if (mine !== turn) return come.getTracks().forEach((track) => track.stop());
      stream = come;
      come.getVideoTracks()[0].onended = () => mine === turn && failed('the camera stopped');
      film.srcObject = come;
      await film.play();
      if (mine !== turn) return;
      taker.disabled = false;
      inputs.tell('Started');
    } catch (trouble) {
      if (mine === turn) failed(REFUSED[trouble.name] ?? 'the camera could not be opened');
    }
  };
  taker.onclick = () => {
    const board = document.createElement('canvas');
    [board.width, board.height] = [film.videoWidth, film.videoHeight];
    board.getContext('2d').drawImage(film, 0, 0);
    taker.disabled = true;
    const mine = turn;
    board.toBlob(async (blob) => {
      const picture = await blob?.arrayBuffer();
      if (mine !== turn) return;
      taker.disabled = false;
      if (picture) inputs.tell({ Took: { picture } });
    }, 'image/jpeg', 0.92);
  };

  return {
    show(given) {
      inputs = given;
      const { panel, ink, well } = place.colors;
      Object.assign(taker.style, { background: panel, color: ink });
      Object.assign(why.style, { background: well, color: ink });
      film.style.transform = inputs.which === 'FrontCamera' ? 'scaleX(-1)' : '';
      if (inputs.which === which) return;
      which = inputs.which;
      open();
    },
    gone: off,
  };
}
