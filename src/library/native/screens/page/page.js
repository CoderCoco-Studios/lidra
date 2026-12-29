// The page that draws a Lidra program's screen. The program works everything out: this
// file draws what it is told, and tells the program what the person does.
// docs/intent/page/page-design.md

const [key, first] = split(location.hash.slice(1));
const calm = matchMedia('(prefers-reduced-motion: reduce)');
const darkened = matchMedia('(prefers-color-scheme: dark)');
const root = document.documentElement;
root.dir = /^(ar|fa|he|iw|ur|ps|sd|ug|yi|dv|ckb)\b/i.test(navigator.language) ? 'rtl' : 'ltr';
root.lang = navigator.language;

/** The elements shown, by number. Number 0 is the page itself. */
const all = new Map([[0, { id: 0, node: document.body, host: document.body, kind: '', look: 0 }]]);
const looks = new Map();
let count = 0;
let did = 0;
let over = false;

function split(hash) {
  const at = hash.indexOf('/');
  return at < 0 ? [hash, ''] : [hash.slice(0, at), decodeURI(hash.slice(at))];
}

function make(tag, names = {}, ...inside) {
  const node = document.createElement(tag);
  for (const [name, value] of Object.entries(names)) if (value !== undefined && value !== false) node.setAttribute(name, value === true ? '' : value);
  node.append(...inside);
  return node;
}

/** A value of a type with cases, as its name and what it holds. */
const open = (value) => (typeof value === 'string' ? [value, {}] : Object.entries(value)[0]);

// ---- The line to the program ----

// In a program that is part of the page, `host.js` has made the line.
const line = globalThis.lidra ?? new WebSocket(`ws://${location.host}/line`);
line.onopen = () => {
  line.send(key);
  line.send(JSON.stringify({ count: 0, what: { Hello: { address: first } } }));
};
/** What calls libraries that run on this page, once the program does. */
let browser;
line.onmessage = ({ data }) => {
  if (data[0] === '[') return apply(JSON.parse(data));
  // @spec WEBJS-030
  browser ??= import('./browser.js');
  browser.then(({ take }) => take(data, (words) => line.readyState === 1 && line.send(words)));
};
line.onclose = () => end('');
// A page that comes back at once must not find the program still busy with this one.
addEventListener('pagehide', () => line.close());
addEventListener('pageshow', ({ persisted }) => persisted && location.reload());

function tell(what, holds) {
  if (over || line.readyState !== 1) return 0;
  line.send(JSON.stringify({ count: ++count, what: { [what]: holds } }));
  return count;
}

// @spec PAGE-010
function apply(message) {
  const orders = message.map(open);
  const moving = remember();
  for (const [what, holds] of orders) ORDERS[what](holds);
  for (const el of all.values()) el.settle?.();
  settlePlaces();
  travel(moving);
  for (const el of all.values()) stages(el);
  follow();
}

const ORDERS = {
  Start({ theme }) {
    paintTheme(theme);
    for (const [id, el] of all) if (id) drop(el, true);
  },
  Look({ number, traits }) {
    looks.set(number, traits);
    writeLook(number, traits);
  },
  Add({ element, look, shows }) {
    const [kind, holds] = open(shows);
    const el = KINDS[kind](holds, element);
    el.id = element;
    el.kind = kind;
    el.host ??= el.node;
    el.node.element = el;
    el.node.classList.add('e', `k-${kind}`);
    el.node.dataset.kind = kind;
    all.set(element, el);
    wear(el, look);
    el.holds = holds;
    el.set?.(holds, {});
    el.isNew = true;
  },
  Change({ element, look, shows }) {
    const el = all.get(element);
    if (look !== el.look) wear(el, look);
    const [, holds] = open(shows);
    const before = el.holds;
    el.holds = holds;
    el.set?.(holds, before);
  },
  Move({ inside, order }) {
    const el = all.get(inside);
    place(el, order.map((id) => all.get(id)));
  },
  Holds({ element, inputs }) {
    all.get(element).given(inputs);
  },
  Misfit({ element, why }) {
    all.get(element)?.failed(why);
  },
  Gone({ element }) {
    drop(all.get(element));
  },
  Say({ words }) {
    say(words);
  },
  Count(holds) {
    did = holds.count;
  },
  End({ words }) {
    end(words);
  },
};

/** Puts the elements inside another in order, and moves no more of them than it must. */
function place(el, wanted) {
  const focus = document.activeElement;
  const nodes = wanted.map((one) => el.wrap?.(one) ?? one.node);
  const floats = (node) => !node.element && !node.cell;
  let at = el.host.firstChild;
  const skip = () => {
    while (at && (floats(at) || at.dataset?.leaving !== undefined)) at = at.nextSibling;
  };
  for (const node of nodes) {
    skip();
    if (node === at) at = at.nextSibling;
    else el.host.insertBefore(node, at);
  }
  for (const one of wanted) one.shown?.();
  if (focus !== document.activeElement && focus?.isConnected) focus.focus({ preventScroll: true });
}

function drop(el, atOnce) {
  all.delete(el.id);
  if (el.was && !atOnce) parted.set(trait(el, 'Same').name, el);
  el.gone?.();
  const node = el.node.parentNode?.cell ? el.node.parentNode : el.node;
  // What stood inside something that has gone leaves with it.
  if (!atOnce && (!node.isConnected || node.parentNode.closest('[data-leaving]'))) return;
  if (atOnce || !leave(el, node)) taken(node, atOnce);
}
/** Takes something away, once every frame in it has been told. */
// @spec BRING-026
function taken(node, atOnce) {
  const frames = [...node.querySelectorAll('iframe')];
  if (atOnce || !frames.length) return node.remove();
  node.dataset.leaving = '';
  node.style.display = 'none';
  // What stands inside it is told a little later in this same turn.
  queueMicrotask(() => Promise.all(frames.map((frame) => frame.goes)).then(() => node.remove()));
}

// ---- Looks ----

const sheet = new CSSStyleSheet();
document.adoptedStyleSheets = [sheet];
const theme = { colors: {}, narrow: 600, roomy: 840 };
const ROLES = ['Paper', 'Panel', 'Well', 'Accent', 'Alert', 'Ink', 'Soft'];
const STEPS = { Tiny: 4, Small: 8, Medium: 16, Large: 24, Huge: 40 };
const LETTERS = { Tiny: 0.75, Small: 0.875, Medium: 1, Large: 1.5, Huge: 2.25 };
const SHADES = { Flat: 'none', Soft: '0 1px 2px rgb(0 0 0 / 0.12), 0 2px 8px rgb(0 0 0 / 0.1)', Lifted: '0 4px 8px rgb(0 0 0 / 0.12), 0 12px 32px rgb(0 0 0 / 0.2)' };
const WEIGHTS = { Light: 300, Regular: 400, Bold: 700 };
const SIDES = { Top: 'top', Bottom: 'bottom', Start: 'inset-inline-start', End: 'inset-inline-end' };
const ALIGNS = { Start: 'flex-start', Middle: 'center', End: 'flex-end', Stretch: 'stretch' };

const hex = (color) => `#${color.toString(16).padStart(6, '0')}`;
const pair = ({ light, dark }) => `light-dark(${hex(light)}, ${hex(dark)})`;
const points = (size) => (typeof size === 'string' ? STEPS[size] : size.Exactly.points);
const letters = (size) => (typeof size === 'string' ? LETTERS[size] : size.Exactly.points / 16);

/** How much light a color gives, as WCAG 2 works it out. */
function light(color) {
  const part = (shift) => {
    const step = ((color >> shift) & 255) / 255;
    return step <= 0.04045 ? step / 12.92 : ((step + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * part(16) + 0.7152 * part(8) + 0.0722 * part(0);
}
function contrast(one, other) {
  const [low, high] = [light(one), light(other)].sort((a, b) => a - b);
  return (high + 0.05) / (low + 0.05);
}

/** The colors in a paint, for light or for dark. */
function colors(paint, mode) {
  const [name, holds] = open(paint);
  if (name === 'Tint') return [holds[mode]];
  if (name === 'Blend') return [...colors(holds.from, mode), ...colors(holds.end, mode)];
  return [theme.colors[name][mode]];
}

/** The ink of the theme that stands out most from a paint. */
// @spec LOOK-020
function inkOn(paint) {
  const best = (mode) => {
    const apart = (ink) => Math.min(...colors(paint, mode).map((color) => contrast(theme.colors[ink][mode], color)));
    return theme.colors[apart('Paper') > apart('Ink') ? 'Paper' : 'Ink'][mode];
  };
  return { light: best('light'), dark: best('dark') };
}

// @spec LOOK-045
function paintTheme(given) {
  for (const role of ROLES) theme.colors[role] = given[role.toLowerCase()].Tint;
  theme.narrow = given.narrow;
  theme.roomy = given.roomy;
  while (sheet.cssRules.length) sheet.deleteRule(0);
  const names = ROLES.map((role) => `--${role.toLowerCase()}: ${pair(theme.colors[role])}; --on-${role.toLowerCase()}: ${pair(inkOn(role))};`);
  sheet.insertRule(`:root { ${names.join(' ')} --c-ink: var(--ink); --on: var(--on-paper); }`);
  // @spec PICK-002
  sheet.insertRule(`@container (width >= ${theme.roomy}px) { .k-Tabs { grid-template: auto / auto minmax(0, 1fr); align-items: start; & > .flaps { flex-direction: column; position: sticky; top: 0; padding: 12px 8px; box-shadow: inset -1px 0 0 color-mix(in srgb, currentColor 14%, transparent); } & > .flaps > button { flex-direction: row; justify-content: flex-start; flex: none; } } }`, 1);
  looks.clear();
}

/** A paint where only one color can stand. */
function plain(paint) {
  const [name, holds] = open(paint);
  if (name === 'Tint') return pair(holds);
  if (name === 'Blend') return `color-mix(in oklab, ${plain(holds.from)}, ${plain(holds.end)})`;
  return `var(--${name.toLowerCase()})`;
}
const blend = ({ from, end, turn }) => `linear-gradient(${turn}deg, ${plain(from)}, ${plain(end)})`;

/** The conditions under which a variant holds: a rule around, or an addition to a name. */
const VARIANTS = {
  Pressed: (name) => ({ name: `${name}:where(:active, [data-down])` }),
  Hovered: (name) => ({ name: `${name}:where(:hover)`, around: '@media (hover: hover)' }),
  Focused: (name) => ({ name: `${name}:where([data-focus])` }),
  Disabled: (name) => ({ name: `${name}:where(:disabled, [aria-disabled="true"])` }),
  Selected: (name) => ({ name: `${name}:where([aria-pressed="true"], [aria-checked="true"])` }),
  Dragged: (name) => ({ name: `${name}:where([data-held])` }),
  Dark: (name) => ({ name, around: '@media (prefers-color-scheme: dark)' }),
  Calm: (name) => ({ name, around: '@media (prefers-reduced-motion: reduce)' }),
  Narrow: (name) => ({ name, around: `@container (width < ${theme.narrow}px)` }),
  Roomy: (name) => ({ name, around: `@container (width >= ${theme.roomy}px)` }),
  // @spec TERM-036
  InWindow: (name) => ({ name }),
  InTerminal: (name) => ({ name, around: '@media not all' }),
};

/** What each trait is in the browser's own words. */
const TRAITS = {
  Fill({ paint }) {
    const [name, holds] = open(paint);
    return { background: name === 'Blend' ? blend(holds) : plain(paint), '--on': pair(inkOn(paint)), ...(name === 'Blend' ? {} : { 'background-image': 'none' }) };
  },
  Edge({ paint, wide }) {
    const [name, holds] = open(paint);
    if (name !== 'Blend') return { border: `${wide}px solid ${plain(paint)}`, '--edge': 'none' };
    return { border: `${wide}px solid transparent`, '--edge': blend(holds) };
  },
  Corner: ({ points }) => ({ 'border-radius': `${points}px` }),
  Shade: ({ shading }) => ({ 'box-shadow': SHADES[shading] }),
  Blur: ({ points }) => ({ 'backdrop-filter': `blur(${points}px)` }),
  Fade: ({ shown }) => ({ opacity: shown }),
  Face: ({ font }) => ({ 'font-family': `${face(font)}, system-ui, sans-serif` }),
  Letter: ({ size }) => ({ 'font-size': `${letters(size)}rem` }),
  Weight: ({ weighing }) => ({ 'font-weight': WEIGHTS[weighing] }),
  Inked({ paint }) {
    const [name, holds] = open(paint);
    return name === 'Blend' ? { color: 'transparent', background: `${blend(holds)} text` } : { color: plain(paint) };
  },
  Pad: ({ size }) => ({ padding: `${points(size)}px` }),
  Width: ({ points }) => ({ width: `${points}px`, 'flex-shrink': 0, 'container-type': 'inline-size' }),
  Height: ({ points }) => ({ '--height': `${points}px` }),
  Share: ({ parts }) => ({ flex: `${parts} 1 0`, 'min-width': 0, 'align-self': 'stretch' }),
  Hidden: () => ({ display: 'none' }),
  Stick: ({ side }) => ({ position: 'sticky', [SIDES[side]]: 0, 'z-index': 1 }),
  // @spec PLACE-001
  Placed: ({ across, down }) => ({ '--across': ALIGNS[across], '--down': ALIGNS[down] }),
  // @spec PLACE-010, PLACE-012
  Pinned: ({ side }) => ({
    position: 'var(--pins, fixed)', 'z-index': 2, margin: 'auto',
    inset: { Top: '0 0 auto', Bottom: 'auto 0 0' }[side] ?? 'var(--pin-Top, 0) auto var(--pin-Bottom, 0)', [SIDES[side]]: 0,
  }),
  Shift: ({ across, down }) => ({ translate: `${across}px ${down}px` }),
  Turn: ({ degrees }) => ({ rotate: `${degrees}deg` }),
  Scale: ({ times }) => ({ scale: `${times}` }),
  // @spec MOVE-020, MOVE-021, MOVE-026
  Moves({ how }) {
    if (how === 'Still') return { transition: 'none' };
    const { over, easing } = timing(how);
    return { transition: PAINTS.concat(TRAVELS).map((name) => `${name} ${over}ms ${easing}`).join(', ') };
  },
};
const PAINTS = ['background-color', 'color', 'opacity', 'border-color', 'box-shadow', 'border-radius', 'backdrop-filter', 'font-size'];
const TRAVELS = ['translate', 'rotate', 'scale', 'padding', 'width', 'height', 'min-height', 'border-width'];
const written = (names) => Object.entries(names).map(([name, value]) => `${name}: ${value};`).join(' ');

/** Writes the rules of a look, in order, so that a later trait wins. */
// @spec LOOK-040
function writeLook(number, traits) {
  const holdsMoves = (list, inCalm) => list.some((one) => {
    const [name, holds] = open(one);
    return (name === 'Moves' && inCalm) || (holds.look && holdsMoves(holds.look, inCalm || name === 'Calm'));
  });
  const calmed = holdsMoves(traits, false);
  const add = (name, around, text) => sheet.insertRule(around.reduceRight((inner, one) => `${one} { ${inner} }`, `${name} { ${text} }`), sheet.cssRules.length);
  const write = (list, name, cell, around) => {
    for (const one of list) {
      const [trait, holds] = open(one);
      if (trait === 'Like') write(holds.look, name, cell, around);
      else if (VARIANTS[trait]) {
        const inner = VARIANTS[trait](name);
        write(holds.look, inner.name, cell, inner.around ? [...around, inner.around] : around);
      } else if (TRAITS[trait]) {
        add(name, around, written(TRAITS[trait](holds)));
        if (trait === 'Edge') add(`${name}::after`, around, 'content: ""; position: absolute; inset: 0; padding: inherit; border-radius: inherit; pointer-events: none; display: var(--edge, none);'.replace('var(--edge, none)', open(holds.paint)[0] === 'Blend' ? 'block' : 'none') + (open(holds.paint)[0] === 'Blend' ? ` inset: -${holds.wide}px; padding: ${holds.wide}px; background: ${blend(open(holds.paint)[1])}; mask: linear-gradient(#000 0 0) content-box exclude, linear-gradient(#000 0 0);` : ''));
        if (trait === 'Hidden') add(cell, around, 'display: none;');
        if (trait === 'Moves' && holds.how !== 'Still' && !calmed) add(name, [...around, '@media (prefers-reduced-motion: reduce)'], `transition: ${PAINTS.slice(0, 5).map((name) => `${name} 150ms linear`).join(', ')};`);
      }
    }
  };
  write(traits, `.l${number}`, `.c${number}`, []);
}

function wear(el, look) {
  el.node.classList.remove(`l${el.look}`, 'plain');
  el.node.classList.add(look ? `l${look}` : 'plain');
  el.look = look;
  const has = active(el).map((one) => open(one)[0]);
  // @spec LOOK-044
  el.rings = !holds(looks.get(look) || [], 'Focused');
  // A fill with no size of its own lies behind what follows it in a `Stack`.
  el.node.toggleAttribute('data-covers', has.includes('Fill') && !['Width', 'Height', 'Placed', 'Pinned'].some((name) => has.includes(name)));
  if (holds(looks.get(look) || [], 'Pinned')) sized.observe(el.node);
  el.node.toggleAttribute('data-shares', has.includes('Share'));
  el.wore?.();
}
const holds = (traits, name) => traits.some((one) => open(one)[0] === name || (open(one)[1].look && holds(open(one)[1].look, name)));

/** The traits that hold for an element now, for what the browser has no rules for. */
function active(el, traits = looks.get(el.look) || []) {
  const node = el.node;
  const wide = () => {
    let up = node.parentElement;
    while (up && !getComputedStyle(up).containerType.includes('size')) up = up.parentElement;
    return up ? up.clientWidth : innerWidth;
  };
  const now = {
    Like: () => true,
    Dark: () => darkened.matches,
    Calm: () => calm.matches,
    Narrow: () => wide() < theme.narrow,
    Roomy: () => wide() >= theme.roomy,
    Selected: () => node.matches('[aria-pressed="true"], [aria-checked="true"]'),
    Focused: () => node.matches('[data-focus]'),
    Hovered: () => node.matches(':hover'),
    Pressed: () => node.matches(':active'),
    Dragged: () => node.matches('[data-held]'),
    Disabled: () => false,
    InWindow: () => true,
    InTerminal: () => false,
  };
  return traits.flatMap((one) => {
    const [name, holds] = open(one);
    return now[name] ? (now[name]() ? active(el, holds.look) : []) : [one];
  });
}
function trait(el, name) {
  const found = active(el).filter((one) => open(one)[0] === name);
  return found.length ? open(found.at(-1))[1] : undefined;
}

const asked = new Map();
function face(font) {
  const name = `lidra-${font.number}`;
  if (!asked.has(name)) {
    const made = new FontFace(name, `url("${packed(font)}")`);
    asked.set(name, made);
    document.fonts.add(made);
    made.load().then(redraw, () => {});
  }
  return name;
}

// ---- Files ----

const packed = ({ name, number }) => `${globalThis.lidra ? '' : '/'}file/${number}${name.slice(name.lastIndexOf('.'))}?${key}`;
/** Where the page finds a source. What the program may not reach, the browser blocks. */
const from = (source) => (source.Packed ? packed(source.Packed.file) : source.At.address);

// ---- Elements ----

const own = (name, press) => {
  const node = make('button', { type: 'button', class: 'own', 'data-own': true }, name);
  node.onclick = press;
  return node;
};
const press = (el, part) => tell('Pressed', { element: el.id, part });

/** A value that an element owns: the view's is taken only when the program has
    handled every report, and says something new. */
// @spec VIEW-042, VIEW-043, PAGE-013
function owned(take, same = (a, b) => a === b, steers = false) {
  const it = {
    view: undefined, given: undefined, told: undefined, at: 0, moved: false,
    // The reports of a value that the program steers.
    sent: [],
    /** The last report that the program has handled. */
    known() {
      while (it.sent[1]?.at <= did) it.sent.shift();
      return it.sent[0]?.at <= did ? it.sent[0].value : undefined;
    },
    says(value) {
      // What went and came back while reports were on their way is new too.
      if (it.view !== undefined && !same(value, it.view)) it.moved = true;
      it.view = value;
    },
    reports(value, at) {
      it.told = value;
      if (!at) return;
      it.at = at;
      if (steers) it.sent.push({ value, at });
    },
    /** For what a person picks: where the program does not take it, the view's value comes
        back, though it is the one from before. */
    // @spec PICK-007
    asks(value, at) {
      it.reports(value, at);
      it.moved = true;
    },
    settle() {
      // What the program was told is an echo, and anything else is a move of its own, which
      // counts though the film has gone on since.
      const steered = steers && it.moved, echo = steered && same(it.view, it.known());
      if (!steered && (it.at > did || (same(it.view, it.given) && !it.moved))) return;
      it.moved = false;
      it.given = it.view;
      if (echo) return;
      if (it.told === undefined || !same(it.view, it.told)) take(it.view);
      it.told = undefined;
    },
  };
  return it;
}

/** What a browser is told of each kind of field. The kinds it checks by itself would change
    what the program gets, so those are plain boxes with the keyboard that fits. */
// @spec PICK-002
const BOXES = {
  Plain: {},
  Email: { inputmode: 'email', autocomplete: 'email', autocapitalize: 'off', spellcheck: 'false' },
  Number: { inputmode: 'decimal' },
  Phone: { type: 'tel', autocomplete: 'tel' },
  WebAddress: { inputmode: 'url', autocapitalize: 'off', spellcheck: 'false' },
  Secret: { type: 'password' },
};

const KINDS = {
  Room: () => ({
    node: make('div'),
    set({ across, gap, align, wrap }) {
      this.node.toggleAttribute('data-across', across);
      this.node.toggleAttribute('data-wrap', wrap);
      this.node.style.setProperty('--gap', `${points(gap)}px`);
      this.node.style.alignItems = ALIGNS[align];
    },
  }),
  Words: () => ({
    node: make('p'),
    set({ words, tone }) {
      this.node.textContent = words;
      this.node.dataset.tone = tone;
    },
  }),
  // @spec LOOK-047
  Prose: () => ({
    node: make('p'),
    set({ parts }) {
      this.node.replaceChildren(...parts.map((part, at) => {
        const [name, { words, look }] = open(part);
        if (name === 'Plain') return words;
        if (name === 'Styled') return make('span', { class: `l${look}` }, words);
        const link = make('a', { role: 'link', tabindex: 0 }, words);
        link.onclick = () => press(this, String(at));
        link.onkeydown = ({ key }) => key === 'Enter' && link.click();
        return link;
      }));
    },
  }),
  Readout: () => ({
    node: make('dl', {}, make('dt'), make('dd')),
    set({ label, words }) {
      this.node.firstChild.textContent = label;
      this.node.lastChild.textContent = words;
    },
  }),
  Button: () => {
    const el = { node: make('button', { type: 'button' }), set({ label, tone }) {
      el.node.textContent = label;
      el.node.dataset.tone = tone;
    } };
    el.node.onclick = async () => {
      // @spec LAYER-015
      if (el.holds.copies !== undefined && el.holds.copies !== null) await copy(el.holds.copies);
      press(el);
    };
    return el;
  },
  // @spec LAYER-014
  Picker: () => {
    const el = { node: make('button', { type: 'button' }), set({ label, tone }) {
      el.node.textContent = label;
      el.node.dataset.tone = tone;
    } };
    el.node.onclick = () => {
      const chooser = make('input', { type: 'file', multiple: true });
      chooser.onchange = () => hand(el, [...chooser.files]);
      chooser.click();
    };
    return el;
  },
  Toggle: () => {
    const el = { node: make('button', { type: 'button', role: 'switch' }, make('span', { class: 'track' }), make('span')), set({ label, on }) {
      el.node.lastChild.textContent = label;
      el.node.setAttribute('aria-checked', on);
    } };
    el.node.onclick = () => press(el);
    return el;
  },
  // @spec TERM-020, TERM-023
  Field: (holds) => {
    const many = holds.lines > 1;
    const box = many ? make('textarea', { rows: 1, autocomplete: 'off', ...BOXES[holds.kind] }) : make('input', { type: 'text', autocomplete: 'off', ...BOXES[holds.kind] });
    /** A browser that cannot fit a box to its words has it fitted here. */
    const fit = () => {
      if (!many || CSS.supports('field-sizing', 'content')) return;
      box.style.height = 'auto';
      box.style.height = `${box.scrollHeight}px`;
    };
    const text = owned((value) => {
      box.value = value;
      fit();
    });
    let changed = false;
    const el = {
      node: make('label', {}, make('span'), box),
      set({ label, text: words, lines }) {
        el.node.firstChild.textContent = label;
        el.node.style.setProperty('--lines', lines);
        text.says(words);
        offers.shows();
      },
      settle: text.settle,
      gone: () => offers.gone(),
    };
    const change = () => {
      changed = true;
      fit();
      text.reports(box.value, tell('Changed', { element: el.id, text: box.value }));
    };
    const offers = offering(el, box, (words) => {
      box.value = words;
      change();
    });
    const done = () => {
      if (changed) text.reports(box.value, tell('Done', { element: el.id, text: box.value }));
      changed = false;
    };
    const below = () => {
      box.setRangeText('\n', box.selectionStart, box.selectionEnd, 'end');
      change();
    };
    box.oninput = () => {
      offers.asks();
      change();
    };
    box.onfocus = () => offers.asks();
    box.onblur = () => {
      offers.quits();
      done();
    };
    box.onkeydown = (event) => {
      const { key, isComposing, shiftKey, altKey, ctrlKey } = event;
      if (isComposing) return;
      if (offers.takes(key)) return event.preventDefault();
      if (many && (key === 'Enter' ? shiftKey || altKey || !el.holds.enters : key === 'j' && ctrlKey)) {
        event.preventDefault();
        return below();
      }
      if (key !== 'Enter') return;
      event.preventDefault();
      done();
      text.reports(box.value, tell('Entered', { element: el.id }));
    };
    return el;
  },
  // @spec TERM-020, TERM-021
  Feed: () => {
    const rows = make('div', { class: 'in', role: 'log', tabindex: 0 });
    const newer = make('button', { type: 'button', class: 'newer', 'data-own': true, hidden: true });
    let follows = true, seen = 0;
    const count = () => rows.querySelectorAll(':scope > .e:not([data-leaving])').length;
    const last = () => {
      if (follows) {
        rows.scrollTop = rows.scrollHeight;
        seen = count();
      }
      const come = count() - seen;
      newer.hidden = follows || come <= 0;
      newer.textContent = `${come} new`;
    };
    const el = { node: make('div', { class: 'fills' }, rows, newer), host: rows, set({ label }) {
      rows.setAttribute('aria-label', label);
    }, settle: last };
    rows.onscroll = () => {
      const now = rows.scrollTop + rows.clientHeight >= rows.scrollHeight - 4;
      if (now === follows) return;
      follows = now;
      if (!now) seen = count();
      last();
    };
    newer.onclick = () => {
      follows = true;
      last();
    };
    const sizes = new ResizeObserver(() => follows && last());
    sizes.observe(rows);
    el.gone = () => sizes.disconnect();
    return el;
  },
  Progress: () => {
    const bar = make('progress', { max: 1 }), said = make('span');
    return { node: make('label', { class: 'fills' }, make('span'), said, bar), set({ label, part }) {
      const known = part !== undefined && part !== null;
      this.node.firstChild.textContent = label;
      bar.setAttribute('aria-label', label);
      said.textContent = known ? `${Math.round(Math.min(Math.max(part, 0), 1) * 100)}%` : '';
      if (known) bar.value = part;
      else bar.removeAttribute('value');
    } };
  },
  Page: () => {
    const heading = make('h1');
    const inner = make('div', { class: 'in' }, heading);
    const el = { node: make('main', {}, inner), host: inner, set({ title, back, address }) {
      heading.textContent = title;
      document.title = title;
      el.back?.remove();
      el.back = back ? own(root.dir === 'rtl' ? '→ Back' : '← Back', () => tell('Back', { element: el.id })) : undefined;
      if (back) inner.prepend(el.back);
      stand(back, address);
    } };
    return el;
  },
  Tile: () => {
    const el = { node: make('button', { type: 'button' }), set({ label, selected }) {
      el.node.setAttribute('aria-label', label);
      if (selected === undefined || selected === null) el.node.removeAttribute('aria-pressed');
      else el.node.setAttribute('aria-pressed', selected);
    } };
    el.node.onclick = () => press(el);
    return el;
  },
  Slider: () => {
    const range = make('input', { type: 'range' }), said = make('span');
    const value = owned((now) => {
      range.value = now;
      said.textContent = now;
    });
    const el = {
      node: make('label', { class: 'fills' }, make('span'), said, range),
      set({ label, value: now, least, most }) {
        el.node.firstChild.textContent = label;
        const whole = Number.isInteger(least) && Number.isInteger(most) && most - least >= 10;
        Object.assign(range, { min: least, max: most, step: whole ? 1 : (most - least) / 100 || 'any' });
        value.says(now);
      },
      settle: value.settle,
    };
    range.oninput = () => {
      said.textContent = range.value;
      value.reports(Number(range.value), tell('Slid', { element: el.id, value: Number(range.value) }));
    };
    return el;
  },
  // @spec PICK-002
  Tabs: (_, id) => {
    const flaps = make('div', { class: 'flaps', role: 'tablist' });
    const inner = make('div', { class: 'in', role: 'tabpanel', id: `tabs${id}` });
    const el = { node: make('div', { class: 'fills' }, flaps, inner), host: inner, set({ tabs }, before) {
      const same = before.tabs?.length === tabs.length && tabs.every(({ picture }, at) => JSON.stringify(picture) === JSON.stringify(before.tabs[at].picture));
      if (!same) flaps.replaceChildren(...tabs.map(({ picture }, at) => {
        const one = make('button', { type: 'button', role: 'tab', id: `tab${id}-${at}`, 'aria-controls': inner.id }, ...(picture ? [make('img', { src: from(picture), alt: '', draggable: false })] : []), make('span'));
        one.onclick = () => press(el, String(at));
        return one;
      }));
      tabs.forEach(({ label, selected }, at) => {
        const one = flaps.children[at];
        one.lastChild.textContent = label;
        one.setAttribute('aria-selected', selected);
        one.tabIndex = selected ? 0 : -1;
        if (selected) inner.setAttribute('aria-labelledby', one.id);
      });
    } };
    /** The arrows go from tab to tab, and Tab goes on to what the chosen one holds. */
    flaps.onkeydown = (event) => {
      const many = flaps.children.length, at = [...flaps.children].indexOf(event.target);
      const [less, more] = getComputedStyle(flaps).flexDirection === 'column' ? ['ArrowUp', 'ArrowDown'] : root.dir === 'rtl' ? ['ArrowRight', 'ArrowLeft'] : ['ArrowLeft', 'ArrowRight'];
      const to = { [less]: (at + many - 1) % many, [more]: (at + 1) % many, Home: 0, End: many - 1 }[event.key];
      if (at < 0 || to === undefined) return;
      event.preventDefault();
      flaps.children[to].focus();
      flaps.children[to].click();
    };
    return el;
  },
  // @spec PICK-002
  Choice: () => {
    const box = make('select');
    const chosen = owned((value) => (box.value = value));
    const el = {
      node: make('label', {}, make('span'), box),
      set({ label, options, chosen: now }, before) {
        el.node.firstChild.textContent = label;
        if (JSON.stringify(options) !== JSON.stringify(before.options)) {
          const was = box.value;
          box.replaceChildren(...options.map((option) => make('option', { value: option }, option)));
          box.value = before.options ? was : now;
        }
        chosen.says(now);
      },
      settle: chosen.settle,
    };
    box.onchange = () => chosen.asks(box.value, tell('Chose', { element: el.id, value: box.value }));
    return el;
  },
  // @spec PICK-002
  DayField: () => {
    const box = make('input', { type: 'date', max: '9999-12-31' });
    const day = owned((value) => (box.value = value));
    const el = {
      node: make('label', {}, make('span'), box),
      set({ label, day: now }) {
        el.node.firstChild.textContent = label;
        day.says(now);
      },
      settle: day.settle,
    };
    // While a year is typed the field holds days such as 0002-12-26, so they wait.
    let typed = false;
    const done = () => {
      if (box.value && box.value !== el.holds.day) day.asks(box.value, tell('Chose', { element: el.id, value: box.value }));
      else if (!box.value) box.value = el.holds.day;
      typed = false;
    };
    box.onkeydown = ({ key }) => (key === 'Enter' ? done() : (typed = true));
    box.onpointerdown = () => (typed = false);
    box.onchange = () => typed || done();
    box.onblur = done;
    return el;
  },
  // @spec LOOK-034
  Picture: () => {
    const el = { node: make('img', { draggable: false }), set({ label, from: source }, before) {
      el.node.alt = label;
      if (JSON.stringify(source) === JSON.stringify(before.from)) return;
      el.node.onerror = () => {
        const instead = make('div', { role: 'img', 'aria-label': `${label}: this picture could not be shown`, class: el.node.className, 'data-kind': 'Picture' }, label);
        instead.element = el;
        el.node.replaceWith(instead);
        el.node = instead;
        el.set = ({ label }) => (instead.textContent = label);
      };
      el.node.src = from(source);
    } };
    return el;
  },
  Grid: () => {
    let columns = [];
    const el = {
      node: make('div', { class: 'fills' }),
      set(holds) {
        columns = holds.columns.map(open);
        const wide = ([name, { points, parts }]) => (name === 'Fit' ? 'max-content' : name === 'Share' ? `minmax(0, ${parts}fr)` : `${points}px`);
        el.node.style.gridTemplateColumns = columns.map(wide).join(' ');
        el.node.style.setProperty('--gap', `${points(holds.gap)}px`);
        el.node.style.setProperty('--align', ALIGNS[holds.align]);
        el.settle();
      },
      /** A cell is as wide as its column, and what stands in it goes by that width. */
      // @spec LOOK-013, LOOK-017
      wrap(one) {
        if (!one.node.parentNode?.cell) {
          const cell = make('div', { class: 'cell' });
          cell.cell = true;
          cell.append(one.node);
        }
        return one.node.parentNode;
      },
      settle() {
        let turn = 0;
        for (const cell of el.node.children) {
          const one = cell.firstChild?.element;
          if (!one || cell.dataset.leaving !== undefined) continue;
          // @spec PLACE-040
          if (['Hint', 'Popup', 'Sheet', 'Shortcut', 'Sound'].includes(one.kind)) {
            cell.className = 'cell floats';
            continue;
          }
          const framed = columns[turn % columns.length]?.[0] !== 'Fit';
          cell.className = `cell c${one.look}${framed ? ' framed' : ''}`;
          if (getComputedStyle(cell).display !== 'none') turn++;
        }
      },
    };
    return el;
  },
  Stack: () => ({
    node: make('div'),
    set({ align }) {
      this.node.style.placeItems = align === 'Stretch' ? 'stretch' : `${align === 'Middle' ? 'center' : align.toLowerCase()}`;
    },
  }),
  Scroll: () => ({
    node: make('div', { class: 'fills', tabindex: 0 }),
    set({ along, label }) {
      this.node.dataset.along = along;
      if (label) this.node.setAttribute('aria-label', label);
      else this.node.removeAttribute('aria-label');
    },
  }),
  Sheet: () => {
    const heading = make('h2');
    const inner = make('div', { class: 'in' }, heading);
    const el = { node: make('dialog', {}, inner), host: inner, set({ title, close }) {
      heading.textContent = title;
      el.node.setAttribute('aria-label', title);
      el.close?.remove();
      el.close = close ? own('Close', () => tell('Back', { element: el.id })) : undefined;
      if (close) inner.append(el.close);
    }, shown() {
      if (!el.node.open) el.node.showModal();
    } };
    el.node.oncancel = (event) => {
      event.preventDefault();
      if (el.holds.close) tell('Back', { element: el.id });
    };
    return el;
  },
  Menu: () => {
    const opener = make('button', { type: 'button', 'data-own': true, 'aria-haspopup': 'true' });
    const inner = make('div', { class: 'in', popover: 'auto' });
    const el = { node: make('div', {}, opener, inner), host: inner, set({ label, list }, before) {
      opener.textContent = label;
      el.node.setAttribute('aria-label', label);
      el.node.setAttribute('role', 'group');
      // @spec PLACE-030
      inner.classList.remove(`l${before.list}`);
      if (list) inner.classList.add(`l${list}`);
    } };
    opener.popoverTargetElement = inner;
    el.follow = () => inner.matches(':popover-open') && beside(inner, opener, { side: 'Bottom', align: 'Start' });
    inner.onbeforetoggle = ({ newState }) => newState === 'open' && requestAnimationFrame(el.follow);
    inner.onclick = ({ target }) => target.closest('button, a') && inner.hidePopover();
    return el;
  },
  // @spec PLACE-020, PLACE-024, PLACE-026
  Popup: () => {
    const el = { node: make('div', { role: 'group', popover: 'manual' }), set() {
      el.follow();
    }, shown() {
      if (el.node.matches(':popover-open')) return;
      el.block = blockOf(el);
      const speaks = named(el);
      if (speaks) {
        speaks.id ||= `block${el.id}`;
        el.node.setAttribute('aria-labelledby', speaks.id);
        speaks.setAttribute('aria-expanded', true);
      }
      el.node.showPopover();
      sized.observe(el.node);
      if (el.block) sized.observe(el.block);
    }, gone() {
      const speaks = named(el);
      speaks?.removeAttribute('aria-expanded');
      if (el.node.contains(document.activeElement)) speaks?.focus({ preventScroll: true });
    }, follow() {
      if (el.block && el.node.matches(':popover-open')) beside(el.node, el.block, el.holds);
    } };
    const named = ({ block }) => block?.querySelector('button, input, textarea, a, [tabindex]');
    return el;
  },
  Hint: (_, id) => {
    const el = { node: make('div', { role: 'tooltip', popover: 'manual', id: `hint${id}` }), set({ words }) {
      el.node.textContent = words;
    }, shown() {
      const about = blockOf(el);
      if (el.about === about) return;
      el.about = about;
      const show = () => {
        if (!el.node.isConnected || el.node.matches(':popover-open')) return;
        el.node.showPopover();
        beside(el.node, about, { side: 'Top', align: 'Middle' });
      };
      const hide = () => el.node.isConnected && el.node.matches(':popover-open') && el.node.hidePopover();
      (about.querySelector('button, input, a, [tabindex]') || about).setAttribute('aria-describedby', el.node.id);
      about.addEventListener('pointerenter', show);
      about.addEventListener('focusin', show);
      about.addEventListener('pointerleave', hide);
      about.addEventListener('focusout', hide);
      about.addEventListener('keydown', ({ key }) => key === 'Escape' && hide());
    } };
    return el;
  },
  Drag: () => {
    const el = { node: make('div', { role: 'group', tabindex: 0, 'aria-roledescription': 'draggable' }), set({ label }) {
      el.node.setAttribute('aria-label', label);
    } };
    dragged(el);
    return el;
  },
  Landing: () => {
    const el = { node: make('div', { role: 'group' }), set({ label, takes }) {
      el.node.setAttribute('aria-label', label);
      if (takes) el.node.tabIndex = 0;
    } };
    const files = (event) => el.holds.takes && [...((event.dataTransfer || event.clipboardData)?.items || [])].some((one) => one.kind === 'file');
    el.node.ondragover = (event) => {
      if (!files(event)) return;
      event.preventDefault();
      el.node.dataset.over = '';
    };
    el.node.ondragleave = () => delete el.node.dataset.over;
    el.node.ondrop = (event) => {
      delete el.node.dataset.over;
      if (!files(event)) return;
      event.preventDefault();
      event.stopPropagation();
      hand(el, [...event.dataTransfer.files]);
    };
    el.paste = (event) => {
      if (!files(event)) return false;
      event.preventDefault();
      hand(el, [...event.clipboardData.files]);
      return true;
    };
    return el;
  },
  Drawing: () => drawing(),
  Video: () => player(make('video', { playsinline: true, preload: 'metadata' }), 'Video'),
  Sound: () => player(make('audio', { preload: 'auto' }), 'Sound'),
  Frame: () => framed(),
  Shortcut: () => ({ node: make('span', { 'data-own': true, hidden: true }), set({ label }) {
    this.node.hidden = true;
    this.node.style.display = 'none';
    this.node.title = label;
  } }),
};

/** The words that a field offers while a person types in it. */
// @spec TERM-023
function offering(el, box, take) {
  const list = make('div', { class: 'offers', role: 'listbox', popover: 'manual', id: `offers${offering.count = (offering.count ?? 0) + 1}`, 'data-own': true });
  let asks = false, at = -1;
  const shown = () => list.matches(':popover-open');
  const pick = (to) => {
    at = to;
    [...list.children].forEach((node, now) => node.setAttribute('aria-selected', now === at));
    if (at < 0) return box.removeAttribute('aria-activedescendant');
    box.setAttribute('aria-activedescendant', list.children[at].id);
    list.children[at].scrollIntoView({ block: 'nearest' });
  };
  const it = {
    shows() {
      const words = el.holds.offers;
      if (!words.length && !list.isConnected) return;
      if (!list.isConnected) {
        el.node.after(list);
        box.setAttribute('role', 'combobox');
        box.setAttribute('aria-controls', list.id);
        box.setAttribute('aria-autocomplete', 'list');
      }
      const wanted = asks && words.length > 0 && document.activeElement === box;
      if ([...list.children].map((node) => node.textContent).join('\n') !== words.join('\n')) {
        list.replaceChildren(...words.map((each, now) => {
          const node = make('div', { role: 'option', id: `${list.id}-${now}` }, each);
          // The box keeps the keyboard.
          node.onpointerdown = (event) => event.preventDefault();
          node.onclick = () => it.gives(now);
          return node;
        }));
        pick(-1);
      }
      if (wanted !== shown()) list.togglePopover(wanted);
      if (!wanted && at >= 0) pick(-1);
      box.setAttribute('aria-expanded', wanted);
      if (!wanted) return;
      list.style.minWidth = `${el.node.offsetWidth}px`;
      beside(list, el.node, { side: 'Bottom', align: 'Start' });
    },
    gives(which) {
      const words = el.holds.offers[which];
      asks = false;
      it.shows();
      take(words);
    },
    asks() {
      asks = true;
      it.shows();
    },
    quits() {
      asks = false;
      it.shows();
    },
    /** Whether a key was for the list. */
    takes(key) {
      if (!shown()) return false;
      const many = list.children.length;
      if (key === 'ArrowDown') pick((at + 1) % many);
      else if (key === 'ArrowUp') pick(at <= 0 ? many - 1 : at - 1);
      else if (key === 'Enter' && at >= 0) it.gives(at);
      else if (key === 'Escape') it.quits();
      else return false;
      return true;
    },
    gone: () => list.remove(),
  };
  return it;
}

/** What stands before an element that lies beside something. */
function blockOf(el) {
  let node = el.node.parentNode.cell ? el.node.parentNode : el.node;
  do node = node.previousElementSibling;
  while (node?.dataset.leaving !== undefined);
  return node?.cell ? node.firstElementChild : node;
}

/** The room that something takes, or, for what only holds others, that they take. */
function roomOf(about) {
  const inside = [...about.children].filter((one) => one.element && one.getClientRects().length);
  if (about.element?.kind !== 'Room' || !inside.length) return about.getBoundingClientRect();
  const boxes = inside.map((one) => one.getBoundingClientRect());
  const [left, top, right, bottom] = [Math.min(...boxes.map((box) => box.left)), Math.min(...boxes.map((box) => box.top)), Math.max(...boxes.map((box) => box.right)), Math.max(...boxes.map((box) => box.bottom))];
  return { left, top, right, bottom, width: right - left, height: bottom - top };
}

/** Whether some of this room is in sight, in the window and in all that scrolls round it. */
function inSight(room, node) {
  let { left, top, right, bottom } = { left: 0, top: 0, right: innerWidth, bottom: innerHeight };
  for (let up = node.parentElement; up && up !== document.body; up = up.parentElement) {
    if (getComputedStyle(up).overflowY === 'visible') continue;
    const box = up.getBoundingClientRect();
    [left, top, right, bottom] = [Math.max(left, box.left), Math.max(top, box.top), Math.min(right, box.right), Math.min(bottom, box.bottom)];
  }
  return room.right > left && room.left < right && room.bottom > top && room.top < bottom;
}

/** Puts a box beside something, on the other side where only that has the room. */
// @spec PLACE-024, PLACE-025
function beside(node, about, { side, align }) {
  const to = roomOf(about), flipped = root.dir === 'rtl', gap = 6, edge = 8;
  const aside = side === 'Start' || side === 'End';
  node.style.minWidth = align === 'Stretch' && !aside ? `${to.width}px` : '';
  node.style.minHeight = align === 'Stretch' && aside ? `${to.height}px` : '';
  node.style.maxHeight = `${innerHeight - 2 * edge}px`;
  node.style.visibility = inSight(to, about) ? '' : 'hidden';
  const wide = node.offsetWidth, tall = node.offsetHeight;
  let before = side === 'Top' || (aside && (side === 'Start') !== flipped);
  const [first, after, own] = aside ? [to.left, innerWidth - to.right, wide] : [to.top, innerHeight - to.bottom, tall];
  const [here, there] = before ? [first, after] : [after, first];
  if (here < own + gap + edge && there > here) before = !before;
  const along = before ? (aside ? to.left : to.top) - own - gap : (aside ? to.right : to.bottom) + gap;
  const ends = aside ? align : flipped ? { Start: 'End', End: 'Start', Stretch: 'End' }[align] ?? align : align;
  const [from, room, size] = aside ? [to.top, to.height, tall] : [to.left, to.width, wide];
  const across = ends === 'Middle' ? from + (room - size) / 2 : ends === 'End' ? from + room - size : from;
  const inside = (at, most) => Math.max(edge, Math.min(at, most - edge));
  const [left, top] = aside ? [along, across] : [across, along];
  Object.assign(node.style, { left: `${inside(left, innerWidth - wide)}px`, top: `${inside(top, innerHeight - tall)}px` });
}

/** Puts what lies beside something there again, and keeps room for what is pinned. */
// @spec PLACE-011, PLACE-025
function settlePlaces() {
  const kept = { Top: 0, Bottom: 0, Start: 0, End: 0 };
  for (const el of all.values()) {
    if (!el.id || !holds(looks.get(el.look) || [], 'Pinned') || !el.node.getClientRects().length) continue;
    const pinned = trait(el, 'Pinned');
    if (!pinned || getComputedStyle(el.node).position !== 'fixed') continue;
    const across = pinned.side === 'Start' || pinned.side === 'End';
    kept[pinned.side] = Math.max(kept[pinned.side], across ? el.node.offsetWidth : el.node.offsetHeight);
  }
  for (const [side, room] of Object.entries(kept)) if (room || root.style.getPropertyValue(`--pin-${side}`)) root.style.setProperty(`--pin-${side}`, `${room}px`);
  for (const el of all.values()) el.follow?.();
}
let places = 0;
const follows = () => (places ||= requestAnimationFrame(() => {
  places = 0;
  settlePlaces();
}));
const sized = new ResizeObserver(follows);
addEventListener('scroll', follows, { capture: true, passive: true });
addEventListener('resize', follows);

const popups = () => [...all.values()].filter((el) => el.kind === 'Popup' && el.node.isConnected);
/** The popup that lies over the others, unless a sheet that it is not in lies over it. */
function topPopup() {
  const sheet = [...document.querySelectorAll('dialog[open]')].at(-1);
  return popups().filter((el) => !sheet || sheet.contains(el.node)).at(-1);
}
// @spec PLACE-022, PLACE-023
addEventListener('pointerdown', ({ target }) => {
  const el = topPopup();
  if (!el || over || said.contains(target) || el.node.contains(target)) return;
  const block = el.block?.element?.kind === 'Room' ? [...el.block.children] : [el.block];
  if (!block.some((one) => one?.contains(target))) tell('Back', { element: el.id });
}, true);

async function copy(words) {
  try {
    await navigator.clipboard.writeText(words);
  } catch {
    const box = make('textarea', { class: 'unseen' });
    box.value = words;
    document.body.append(box);
    box.select();
    document.execCommand('copy');
    box.remove();
  }
}

/** What a file holds, as a message carries it. */
const encoded = (file) => new Promise((go, fail) => {
  const reader = new FileReader();
  reader.onload = () => go(reader.result.slice(reader.result.indexOf(',') + 1));
  reader.onerror = () => fail(reader.error);
  reader.readAsDataURL(file);
});

/** Gives the program the files that the person handed over. */
async function hand(el, files) {
  if (!files.length) return;
  if (files.reduce((sum, file) => sum + file.size, 0) > 150e6) return say('These files are too large to hand over here.');
  try {
    tell('Handed', { element: el.id, files: await Promise.all(files.map(async (file) => ({ name: file.name, kind: file.type || 'application/octet-stream', bytes: await encoded(file) }))) });
  } catch {
    say('This file could not be read.');
  }
}
addEventListener('paste', (event) => {
  const at = document.activeElement?.closest('[data-kind="Landing"]')?.element;
  const takes = [...all.values()].filter((el) => el.kind === 'Landing' && el.holds.takes);
  const to = at?.holds.takes ? at : takes.length === 1 ? takes[0] : undefined;
  to?.paste(event);
});
// A file dropped beside a landing must not make the browser leave this page.
for (const name of ['dragover', 'drop']) addEventListener(name, (event) => event.preventDefault());

// ---- What the person sees above the page ----

const said = make('div', { id: 'said', role: 'alert', popover: 'manual' });
document.body.append(said);
// @spec LAYER-012
function say(words) {
  const over = [...document.querySelectorAll('dialog[open]')].at(-1) || document.body;
  if (said.parentNode !== over) over.append(said);
  if (said.matches(':popover-open')) said.hidePopover();
  said.textContent = words ?? '';
  if (words) said.showPopover();
}

// @spec PAGE-004, PAGE-031
function end(words) {
  if (over) return;
  over = true;
  const [title, ...rest] = (words || 'This program has ended.').split('\n');
  for (const node of document.body.children) node.inert = true;
  for (const el of all.values()) el.gone?.();
  document.querySelectorAll('dialog[open]').forEach((node) => node.close());
  document.body.append(make('dialog', { id: 'ended', open: true, role: 'alertdialog' }, make('strong', {}, title), ...(rest.join('\n').trim() ? [make('pre', {}, rest.join('\n').trim())] : [])));
}

// Only what the keyboard is on shows a ring.
addEventListener('focusin', ({ target }) => {
  document.querySelectorAll('[data-focus]').forEach((node) => delete node.dataset.focus);
  const el = target.closest('.e')?.element;
  if (el && target.matches(':focus-visible') && el.node.contains(target)) {
    el.node.dataset.focus = '';
    el.node.style.outline = el.rings || !el.look ? '' : 'none';
  }
});
addEventListener('focusout', ({ target }) => delete target.closest('.e')?.dataset.focus);

// ---- Addresses, going back, and keys ----

let stands = first;
let backs = false;
const top = () => [...all.values()].filter((el) => el.kind === 'Page' || (el.kind === 'Sheet' && el.holds.close)).at(-1);

/** Keeps the browser's address and its back button in step with the page shown. */
// @spec LAYER-019
function stand(back, address) {
  stands = address ?? '';
  const to = `#${key}${encodeURI(stands)}`;
  if (back && !history.state?.back) history.pushState({ back: true }, '', to);
  else if (location.hash !== to) history.replaceState(history.state, '', to);
  backs = back;
}
addEventListener('popstate', ({ state }) => {
  const [given, address] = split(location.hash.slice(1));
  const page = top();
  if (given !== key) return location.reload();
  // @spec LAYER-018
  if (!state && address !== stands) tell('Opened', { address });
  else if (page?.holds.back || page?.holds.close) tell('Back', { element: page.id });
});

const KEYS = { ' ': 'Space', Enter: 'EnterKey', End: 'EndKey', Shift: 'ShiftKey', Control: 'ControlKey', Alt: 'AltKey', Meta: 'CommandKey' };
const SAME = ['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Escape', 'Tab', 'Backspace', 'Delete', 'Home', 'PageUp', 'PageDown'];
function named(name) {
  if (KEYS[name] || SAME.includes(name)) return KEYS[name] || name;
  if (/^F\d+$/.test(name)) return { Numbered: { number: Number(name.slice(1)) } };
  return [...name].length === 1 ? { Character: { letter: name.toLowerCase() } } : undefined;
}
const mac = /Mac|iPhone|iPad/.test(navigator.platform);
const held = new Map();
const typing = (node) => node.matches?.('input:not([type=range]), textarea');

// @spec LAYER-017
function shortcut(event) {
  const down = new Set([JSON.stringify(named(event.key))]);
  if (event.shiftKey) down.add('"ShiftKey"');
  if (event.altKey) down.add('"AltKey"');
  if (event.ctrlKey) down.add(mac ? '"ControlKey"' : '"CommandKey"');
  if (event.metaKey) down.add('"CommandKey"');
  if (!mac) down.delete('"ControlKey"');
  const hits = [...all.values()].find((el) => {
    if (el.kind !== 'Shortcut') return false;
    const keys = new Set(el.holds.keys.map((one) => JSON.stringify(one === 'ControlKey' && !mac ? 'CommandKey' : one)));
    // A letter typed with Shift is a key of its own on some keyboards.
    return keys.size === down.size && [...keys].every((one) => down.has(one));
  });
  if (!hits || (typing(event.target) && down.size === 1 && [...event.key].length === 1)) return false;
  event.preventDefault();
  if (!event.repeat) press(hits);
  return true;
}
addEventListener('keydown', (event) => {
  if (over || shortcut(event)) return;
  // @spec PLACE-022
  if (event.key === 'Escape' && !event.defaultPrevented && !document.querySelector(':popover-open:is(.offers, .k-Menu > .in)') && !document.querySelector('[data-held]')) {
    const popup = topPopup();
    if (popup) {
      event.preventDefault();
      return void tell('Back', { element: popup.id });
    }
  }
  if (typing(event.target)) return;
  const games = [...all.values()].filter((el) => el.kind === 'Drawing' && el.holds.framed);
  const what = named(event.key);
  if (!games.length || !what || event.metaKey || event.ctrlKey) return;
  if (!event.repeat && !held.has(event.code)) {
    held.set(event.code, what);
    games.forEach((el) => el.keys.push(what));
  }
  if (/^(Arrow|Page|Home|End|Space| )/.test(event.key) && !event.target.closest?.('button, a')) event.preventDefault();
});
addEventListener('keyup', ({ code }) => held.delete(code));
addEventListener('blur', () => held.clear());

// ---- Motion ----

/** How a movement goes: its length, and how far it is at a moment, from 0 to 1. */
function timing(how) {
  const [name, holds] = open(how);
  if (name === 'Timed') {
    const curve = { Linear: 'linear', EaseIn: 'ease-in', EaseOut: 'ease-out', EaseBoth: 'ease-in-out' }[holds.curve];
    const bends = { Linear: (t) => t, EaseIn: (t) => t ** 2, EaseOut: (t) => 1 - (1 - t) ** 2, EaseBoth: (t) => (t < 0.5 ? 2 * t * t : 1 - 2 * (1 - t) ** 2) }[holds.curve];
    const over = Math.max(holds.over * 1000, 1);
    return { over, easing: curve, left: (gap, speed, t) => (t >= over ? 0 : gap * (1 - bends(t / over)) + speed * t * (1 - t / over) ** 2) };
  }
  const slows = Math.min(Math.max(1 - holds.bounce, 0.08), 1), pull = (2 * Math.PI) / 500;
  const over = Math.min(6.5 / (slows * pull), 4000);
  // What is left of a gap that began at some speed, as a spring closes it.
  const left = (gap, speed, t) => {
    if (t >= over) return 0;
    const fades = Math.exp(-slows * pull * t);
    if (slows === 1) return fades * (gap + (speed + pull * gap) * t);
    const swings = pull * Math.sqrt(1 - slows * slows);
    return fades * (gap * Math.cos(swings * t) + ((speed + slows * pull * gap) / swings) * Math.sin(swings * t));
  };
  return { over, easing: eased(left, over, 0), left };
}
const eased = (left, over, speed) => `linear(${Array.from({ length: 41 }, (_, at) => (at === 40 ? 1 : 1 - left(1, speed, (over * at) / 40)).toFixed(4)).join(', ')})`;

const howOf = (el) => {
  const how = trait(el, 'Moves')?.how;
  return how === 'Still' ? undefined : how;
};
const wholeOf = ({ how, parts }, t) => parts.map(({ gap, speed }) => how.left(gap, speed, t));

/** Where an element that travels is now, how fast each part of it goes, and where it rests. */
function motionNow(el) {
  if (!el.motion) return { gaps: [0, 0, 1, 1, 0], speeds: [0, 0, 0, 0, 0] };
  const t = el.running?.currentTime ?? performance.now() - el.motion.from;
  const at = (t) => wholeOf(el.motion, t).map((gap, part) => gap + (part === 2 || part === 3 ? 1 : 0));
  const gaps = at(t), next = at(t + 1);
  return { gaps, speeds: gaps.map((gap, part) => next[part] - gap) };
}

function measure(el) {
  const style = getComputedStyle(el.node), box = el.node.getBoundingClientRect();
  const turn = parseFloat(style.rotate) || 0, scale = style.scale === 'none' ? 1 : parseFloat(style.scale);
  return { x: box.left + box.width / 2, y: box.top + box.height / 2, wide: el.node.offsetWidth, tall: el.node.offsetHeight, turn, scale, seen: box.width > 0 };
}

/** What left in this step and has a name that something new may take over, by that name. */
const parted = new Map();

/** Notes where everything that can travel is, before the page changes. */
function remember() {
  const moving = new Map();
  for (const el of all.values()) {
    el.was = undefined;
    if (document.hidden) continue;
    if (!el.id || !el.look || !el.node.isConnected) continue;
    const named = holds(looks.get(el.look) || [], 'Same') && trait(el, 'Same');
    if (!named && !howOf(el)) continue;
    const now = { ...measure(el), ...motionNow(el) };
    if (named) el.was = now;
    if (howOf(el)) moving.set(el, now);
  }
  return moving;
}

/** Starts everything that has another place or size now on its way there. */
// @spec MOVE-020, MOVE-022, MOVE-024, MOVE-025, MOVE-028
function travel(before) {
  const still = [];
  // The styles that a new look brings are measured at their end, not on their way.
  for (const el of before.keys()) if (all.has(el.id)) still.push(...el.node.getAnimations().filter((one) => one instanceof CSSTransition && TRAVELS.some((name) => one.transitionProperty.startsWith(name))));
  for (const one of still) one.finish();
  const goes = [];
  for (const [el, was] of before) {
    if (!all.has(el.id) || !el.node.isConnected) continue;
    if (el.lands) el.lands();
    el.running?.cancel();
    const is = measure(el), how = howOf(el);
    el.after = is;
    if (is.seen && was.seen && how) goes.push([el, was, is, how]);
  }
  for (const [el, was, is, how] of goes) {
    // What moves along with something around it is not moved twice.
    let up = el.node.parentElement?.closest('.e');
    while (up && !(before.has(up.element) && up.element.after)) up = up.parentElement?.closest('.e');
    const [wide, high] = up ? [before.get(up.element), up.element.after] : [{ x: 0, y: 0 }, { x: 0, y: 0 }];
    const gaps = [was.x - wide.x - (is.x - high.x), was.y - wide.y - (is.y - high.y), ((was.wide * was.scale) / (is.wide * is.scale || 1)) * was.gaps[2] - 1, ((was.tall * was.scale) / (is.tall * is.scale || 1)) * was.gaps[3] - 1, was.turn - is.turn + was.gaps[4]];
    const speeds = el.thrown || was.speeds;
    el.thrown = undefined;
    carry(el, gaps, speeds, how);
  }
  const fresh = [...all.values()].filter((el) => el.isNew);
  const grows = [];
  for (const el of fresh) {
    el.isNew = false;
    const named = parted.size ? trait(el, 'Same') : undefined, old = named && parted.get(named.name);
    if (old?.was.seen) grows.push([el, old]);
    enter(el, old?.was.seen);
  }
  // Measured with all around it where it starts, so that it starts in the right place.
  // @spec MOVE-041, MOVE-044, MOVE-045
  for (const [el, { was, node }] of grows) {
    node.style.visibility = 'hidden';
    const is = measure(el);
    if (!is.seen) continue;
    const gaps = [was.x - is.x, was.y - is.y, (was.wide * was.scale * was.gaps[2]) / (is.wide * is.scale || 1) - 1, (was.tall * was.scale * was.gaps[3]) / (is.tall * is.scale || 1) - 1, was.turn + was.gaps[4] - is.turn];
    carry(el, gaps, [was.speeds[0], was.speeds[1], 0, 0, 0], howOf(el) ?? BRIEFLY);
  }
  parted.clear();
}

/** Carries an element over some gaps to where it stands. */
function carry(el, gaps, speeds, how) {
  if (gaps.every((gap, part) => Math.abs(gap) < (part < 2 ? 0.5 : 0.002)) && speeds.every((speed) => Math.abs(speed) < 0.001)) {
    el.motion = undefined;
    return;
  }
  if (calm.matches && !trait(el, 'Calm') && !calmMoves(el)) {
    el.motion = undefined;
    el.running = el.node.animate([{ opacity: 0.2 }, {}], { duration: 180 });
    return;
  }
  const going = timing(how);
  el.motion = { from: performance.now(), how: going, parts: gaps.map((gap, part) => ({ gap, speed: speeds[part] })) };
  const frames = Array.from({ length: Math.ceil(going.over / 16) + 1 }, (_, at) => {
    const [x, y, wide, tall, turn] = wholeOf(el.motion, Math.min(at * 16, going.over));
    return { transform: `translate(${x}px, ${y}px) scale(${1 + wide}, ${1 + tall}) rotate(${turn}deg)` };
  });
  frames.push({ transform: 'none' });
  el.running = el.node.animate(frames, { duration: going.over });
  el.running.onfinish = () => (el.motion = undefined);
}
const calmMoves = (el) => holds(looks.get(el.look) || [], 'Calm') && !!howOf(el) && holds((looks.get(el.look) || []).filter((one) => open(one)[0] === 'Calm'), 'Moves');
const hasCalm = (el) => holds(looks.get(el.look) || [], 'Calm');

/** The look that some traits give, for an element to come from or go to. */
function frame(el, traits) {
  // @spec MOVE-026
  return calm.matches && !hasCalm(el) ? { opacity: 0 } : styled(el, traits);
}
function styled(el, traits) {
  const names = Object.assign({}, ...active(el, traits).map((one) => TRAITS[open(one)[0]]?.(open(one)[1]) ?? {}));
  if ('--height' in names) names.height = names['--height'];
  return Object.fromEntries(Object.entries(names).filter(([name]) => !name.startsWith('--') && name !== 'transition' && name !== 'container-type').map(([name, value]) => [name === 'background' ? 'backgroundColor' : name.replace(/-(\w)/g, (_, letter) => letter.toUpperCase()), value]));
}
/** How a thing comes, goes or takes over where its look does not say. */
const BRIEFLY = { Timed: { over: 0.25, curve: 'EaseOut' } };
const pace = (el) => {
  const how = howOf(el) ?? BRIEFLY;
  const { over, easing } = timing(how);
  return calm.matches && !hasCalm(el) ? { duration: 180 } : { duration: over, easing };
};
function enter(el, takesOver) {
  const from = trait(el, 'Entering');
  if (!from || !el.node.isConnected) return;
  const start = frame(el, from.look);
  if (takesOver) for (const name of ['translate', 'rotate', 'scale', 'width', 'height', 'padding', 'borderWidth', 'border', 'flex', 'fontSize']) delete start[name];
  el.entering = el.node.animate([start, {}], pace(el));
}

// ---- Longer motion ----

/** Whether an element may move by a trait: always, or where its `Calm` says that trait. */
const mayMove = (el, name) => !calm.matches || holds((looks.get(el.look) || []).filter((one) => open(one)[0] === 'Calm'), name);

/** How far each thing that a look can be tied to has gone, in points, by its name. */
function distances() {
  const far = new Map();
  for (const { kind, node, holds, pulled } of all.values()) {
    if (kind === 'Page') far.set(holds.title, scrollY);
    else if (kind === 'Scroll' && holds.label) far.set(holds.label, Math.abs(holds.along === 'Across' ? node.scrollLeft : node.scrollTop));
    else if (kind === 'Drag') far.set(holds.label, pulled());
  }
  return far;
}

/** Brings every element that is tied to a place as far as that place has gone. */
// @spec LONG-002, LONG-006
let following = 0;
function follow() {
  cancelAnimationFrame(following);
  let gone, more = false;
  const named = new Set();
  for (const el of all.values()) {
    const tied = el.id && holds(looks.get(el.look) || [], 'Tied') && el.node.isConnected ? active(el).filter((one) => open(one)[0] === 'Tied').map((one) => one.Tied) : [];
    if (!tied.length && !el.ties) continue;
    const key = JSON.stringify(tied);
    if (el.ties?.key !== key || el.ties.node !== el.node) {
      const before = el.ties?.each ?? [];
      const each = tied.map(({ to, look }, at) => {
        const goes = el.node.animate([{}, styled(el, look)], { duration: 1000, fill: 'both' });
        goes.pause();
        return { goes, far: before[at]?.to === to ? before[at].far : undefined, to };
      });
      for (const { goes } of before) goes.cancel();
      el.ties = tied.length ? { key, each, node: el.node } : undefined;
    }
    gone ??= distances();
    tied.forEach(({ to, from, end }, at) => {
      named.add(to);
      const tie = el.ties.each[at], far = gone.get(to);
      let now = far === undefined ? 0 : end === from ? Number(far >= end) : Math.min(Math.max((far - from) / (end - from), 0), 1);
      if (!mayMove(el, 'Tied')) now = Number(now >= 0.5);
      // What was let go comes back at once, and the look after it in a moment.
      else if (tie.far !== undefined && released.has(to) && Math.abs(now - tie.far) > 0.01) {
        now = tie.far + (now - tie.far) * 0.25;
        more = true;
      }
      if (now !== tie.far) tie.goes.currentTime = now * 1000;
      tie.far = now;
    });
  }
  if (!more) released.clear();
  following = more ? requestAnimationFrame(follow) : 0;
  stay(named);
}
/** Keeps the browser from moving what a look is tied to when that look changes the room that
    things take. It would move it to keep in place what the person reads, the look would follow,
    and the two would chase each other. */
// @spec LONG-009
function stay(named) {
  for (const { kind, node, holds } of all.values()) {
    const held = kind === 'Page' ? document.documentElement : kind === 'Scroll' && holds.label ? node : undefined;
    if (held) held.style.overflowAnchor = named.has(kind === 'Page' ? holds.title : holds.label) ? 'none' : '';
  }
}
/** The names of what was dragged and let go, until every look tied to it has come back. */
const released = new Set();
const followSoon = () => (following ||= requestAnimationFrame(follow));
addEventListener('scroll', followSoon, { capture: true, passive: true });
addEventListener('resize', followSoon);

/** Carries an element through its stages, each leg from where the one before ended. */
// @spec LONG-004, LONG-005, LONG-006
function stages(el) {
  const given = el.id && holds(looks.get(el.look) || [], 'Stages') && el.node.isConnected ? trait(el, 'Stages') : undefined;
  if (!given && !el.staged) return;
  const moves = mayMove(el, 'Stages'), key = given?.stages.length ? JSON.stringify([given, moves]) : undefined;
  if (el.staged?.key === key && el.staged?.node === el.node) return;
  el.staged?.goes?.cancel();
  el.staged = undefined;
  if (!key) return;
  const all = given.stages, run = { key, node: el.node };
  const [name, { count }] = open(given.again);
  const legs = name === 'Forever' ? Infinity : all.length * (name === 'Once' ? 1 : count);
  el.staged = run;
  if (legs <= 0) return;
  if (!moves) {
    const last = styled(el, all.at(-1).look);
    if (legs !== Infinity) run.goes = el.node.animate([last, last], { duration: 1, fill: 'both' });
    return;
  }
  const leg = (at, from) => {
    const { look, how } = all[at % all.length], { over, easing } = how === 'Still' ? { over: 1, easing: 'linear' } : timing(how);
    const before = run.goes, goes = el.node.animate([at ? styled(el, all[(at - 1) % all.length].look) : {}, styled(el, look)], { duration: over, easing, fill: 'both' });
    if (from !== undefined) goes.startTime = from;
    run.goes = goes;
    before?.cancel();
    goes.onfinish = () => {
      if (at + 1 < legs && el.staged === run && el.node.isConnected) leg(at + 1, goes.startTime + over);
    };
  };
  leg(0);
}
calm.addEventListener('change', () => {
  for (const el of all.values()) stages(el);
  follow();
});

/** Keeps an element that has gone on the page until it reaches its last look. */
// @spec MOVE-023
function leave(el, node) {
  const to = el.look && node.isConnected && !document.hidden ? trait(el, 'Leaving') : undefined;
  if (!to) return false;
  const box = node.getBoundingClientRect(), up = node.offsetParent || document.body, around = up.getBoundingClientRect();
  const style = getComputedStyle(node);
  const now = { translate: style.translate, opacity: getComputedStyle(el.node).opacity };
  const moved = now.translate === 'none' ? [0, 0] : now.translate.split(' ').map(parseFloat);
  Object.assign(node.style, { position: 'absolute', margin: 0, left: `${box.left - around.left - up.clientLeft + up.scrollLeft - moved[0]}px`, top: `${box.top - around.top - up.clientTop + up.scrollTop - (moved[1] || 0)}px`, width: `${node.offsetWidth}px`, height: `${node.offsetHeight}px` });
  node.dataset.leaving = '';
  node.setAttribute('aria-hidden', true);
  node.inert = true;
  if (node.open) node.close();
  const last = el.node.animate([{}, frame(el, to.look)], { ...pace(el), fill: 'forwards' });
  last.onfinish = () => node.remove();
  return true;
}

/** Lets a style that turns round on its way keep its speed. */
// @spec MOVE-025
addEventListener('transitionrun', ({ target, propertyName }) => {
  const el = target.element;
  const how = el && (!calm.matches || calmMoves(el)) && howOf(el);
  const one = how && target.getAnimations().find((one) => one.transitionProperty === propertyName);
  if (!one || !one.effect) return;
  const [start, stop] = one.effect.getKeyframes().map((frame) => Object.entries(frame).find(([name]) => !['offset', 'easing', 'composite', 'computedOffset'].includes(name))?.[1]);
  const number = (words) => (String(words).match(/-?[\d.]+(e-?\d+)?/g) || []).map(Number);
  const [from, to] = [number(start), number(stop)];
  const at = from.findIndex((one, at) => Math.abs(one - to[at]) > 1e-6);
  const before = (target.going ??= new Map()).get(propertyName);
  const going = timing(how), now = performance.now();
  let speed = 0;
  if (before && at >= 0 && now - before.from < before.going.over && before.gap.length === from.length) {
    const t = now - before.from, left = (t) => before.going.left(1, before.speed, t);
    speed = ((left(t + 1) - left(t)) * before.gap[at]) / (from[at] - to[at]);
  }
  one.effect.updateTiming({ duration: going.over, easing: speed ? eased(going.left, going.over, speed) : going.easing });
  target.going.set(propertyName, { from: now, going, speed, gap: from.map((one, at) => one - to[at]) });
});

/** Lets the pointer or the arrow keys carry an element, and says once where it was let go. */
// @spec MOVE-027, MOVE-028, MOVE-029
function dragged(el) {
  const node = el.node;
  let from, last, start = [0, 0], moved = [0, 0], speed = [0, 0], waits = 0;
  const allowed = ([across, down]) => [el.holds.along === 'Down' ? 0 : across, el.holds.along === 'Across' ? 0 : down];
  const show = () => {
    node.style.transform = moved[0] || moved[1] ? `translate(${moved[0]}px, ${moved[1]}px)` : '';
    followSoon();
  };
  el.pulled = () => Math.hypot(...moved);
  const under = () => {
    const box = node.getBoundingClientRect();
    const at = last ? [last.x, last.y] : [box.left + box.width / 2, box.top + box.height / 2];
    const found = document.elementsFromPoint(...at).map((one) => one.closest('[data-kind="Landing"]')).find((one) => one && !node.contains(one));
    return found?.element;
  };
  const mark = (to) => {
    document.querySelectorAll('[data-over]').forEach((one) => one !== to?.node && delete one.dataset.over);
    if (to) to.node.dataset.over = '';
  };
  const letGo = () => {
    const onto = under()?.holds.label;
    mark();
    delete node.dataset.held;
    const [across, down] = moved.map((one) => Math.round(one * 10) / 10);
    waits = tell('Dropped', { element: el.id, across, down, speed_across: Math.round(speed[0] * 1000), speed_down: Math.round(speed[1] * 1000), onto });
    el.waits = true;
  };
  const give = () => {
    released.add(el.holds.label);
    moved = [0, 0];
    show();
    from = last = undefined;
  };
  // The program has answered, so the element goes from where it was let go to its place.
  el.settle = () => {
    if (!el.waits || did < waits) return;
    el.waits = false;
    const how = howOf(el);
    if (how) {
      el.thrown = [...speed, 0, 0, 0];
      return;
    }
    rest();
  };
  /** Goes to where it stands when nobody holds it. */
  const rest = () => {
    const was = measure(el);
    give();
    const is = measure(el), how = howOf(el) || { Spring: { bounce: 0 } }, going = timing(how);
    el.motion = { from: performance.now(), how: going, parts: [was.x - is.x, was.y - is.y, 0, 0, 0].map((gap, part) => ({ gap, speed: speed[part] || 0 })) };
    el.running = node.animate(Array.from({ length: 61 }, (_, at) => ({ transform: `translate(${wholeOf(el.motion, (going.over * at) / 60).slice(0, 2).map((one) => `${one}px`).join(', ')})` })), { duration: going.over });
    el.running.onfinish = () => (el.motion = undefined);
  };
  /** Takes it from where it is, also when it was still on its way. */
  const take = () => {
    const was = measure(el);
    el.running?.cancel();
    el.motion = undefined;
    const is = measure(el);
    start = moved = allowed([was.x - is.x, was.y - is.y]), speed = [0, 0];
    show();
  };
  el.lands = () => !el.waits && !('held' in node.dataset) && (moved[0] || moved[1]) && give();
  node.onpointerdown = (event) => {
    if (event.button || el.waits || event.target.closest('button, input, a') !== null) return;
    from = last = event;
    take();
    node.setPointerCapture(event.pointerId);
    event.stopPropagation();
  };
  node.onpointermove = (event) => {
    if (!from || el.waits) return;
    const gone = allowed([event.clientX - from.clientX, event.clientY - from.clientY]), next = [start[0] + gone[0], start[1] + gone[1]];
    if (!('held' in node.dataset) && Math.hypot(...gone) < 4) return;
    node.dataset.held = '';
    const passed = Math.max(event.timeStamp - last.timeStamp, 1);
    speed = speed.map((one, at) => one * 0.4 + ((next[at] - moved[at]) / passed) * 0.6);
    moved = next, last = event;
    show();
    mark(under());
  };
  const up = (event) => {
    if (!from || el.waits) return;
    if (!('held' in node.dataset)) return rest();
    if (event.timeStamp - last.timeStamp > 80) speed = [0, 0];
    letGo();
    from = undefined;
  };
  node.onpointerup = up;
  node.onpointercancel = up;
  node.onkeydown = (event) => {
    if (event.target !== node || el.waits) return;
    const step = { ArrowLeft: [-10, 0], ArrowRight: [10, 0], ArrowUp: [0, -10], ArrowDown: [0, 10] }[event.key];
    const go = step && allowed(step);
    if (go && (go[0] || go[1])) {
      if (!('held' in node.dataset)) take();
      last = undefined, speed = [0, 0];
      node.dataset.held = '';
      moved = [moved[0] + go[0], moved[1] + go[1]];
      show();
      mark(under());
    } else if (event.key === 'Enter' && 'held' in node.dataset) letGo();
    else if (event.key === 'Escape' && 'held' in node.dataset) {
      delete node.dataset.held;
      mark();
      give();
    } else return;
    event.preventDefault();
    event.stopPropagation();
  };
  node.addEventListener('blur', () => 'held' in node.dataset && !from && !el.waits && (delete node.dataset.held, mark(), give()));
}

// ---- Players ----

// @spec MEDIA-020, MEDIA-022, MEDIA-031, MEDIA-023, MEDIA-024, MEDIA-025, MEDIA-026, MEDIA-027, MEDIA-028
function player(film, kind) {
  let last = 0;
  const heard = (event) => (el.holds.tells === false ? 0 : tell('Heard', { element: el.id, event }));
  const plays = owned((wanted) => {
    if (wanted && film.paused) film.play().catch((why) => why.name !== 'AbortError' && !film.error && plays.reports(false, heard('Stopped')));
    if (!wanted && !film.paused) film.pause();
  });
  const place = owned((to) => (film.currentTime = to), (one, other) => one !== undefined && other !== undefined && Math.abs(one - other) < 0.001, true);
  const el = {
    node: kind === 'Video' ? make('div', { class: 'fills', role: 'group' }, film) : film,
    set(holds, before) {
      if (holds.label !== undefined) film.setAttribute('aria-label', holds.label);
      if (JSON.stringify(holds.captions) !== JSON.stringify(before.captions)) {
        film.replaceChildren();
        if (holds.captions) {
          if (holds.captions.from.At) film.crossOrigin = 'anonymous';
          film.append(make('track', { kind: 'captions', default: true, srclang: holds.captions.language, src: from(holds.captions.from) }));
          film.textTracks[film.textTracks.length - 1].mode = 'showing';
        }
      }
      if (JSON.stringify(holds.from) !== JSON.stringify(before.from)) film.src = from(holds.from);
      film.volume = Math.min(Math.max(holds.volume, 0), 1);
      film.loop = holds.again === true;
      film.controls = holds.controls === 'Standard';
      plays.says(holds.playing);
      if (holds.at !== undefined) place.says(holds.at);
    },
    settle() {
      if (place.given === undefined && place.view === 0) place.given = 0;
      if (kind === 'Video') place.settle();
      plays.settle();
    },
    gone() {
      film.onplaying = film.onpause = film.onerror = null;
      film.pause();
      if (!over) film.removeAttribute('src');
    },
  };
  film.onloadedmetadata = () => heard({ Ready: { length: Number.isFinite(film.duration) ? film.duration : null } });
  film.onplay = () => plays.reports(true, heard('Started'));
  film.onpause = () => !film.ended && plays.reports(false, heard('Stopped'));
  film.onended = () => plays.reports(false, heard('Ended'));
  film.onwaiting = () => heard('Waiting');
  film.onerror = () => film.hasAttribute('src') && heard({ Failed: { why: { 2: 'the line broke', 3: 'it cannot be played' }[film.error?.code] ?? 'it could not be fetched, or is of a kind that cannot be played here' } });
  // @spec MEDIA-021
  const reached = (always) => {
    if (kind !== 'Video' && !el.holds.tells) return;
    if (always === true || performance.now() - last > 240) {
      last = performance.now();
      place.reports(film.currentTime, heard({ Reached: { place: film.currentTime } }));
    }
  };
  film.ontimeupdate = reached;
  film.onseeked = () => reached(true);
  return el;
}

// ---- Views that a file in JavaScript draws ----

// The browser's names for what a frame can be given.
const DEVICES = ['camera', 'microphone', 'geolocation', 'accelerometer', 'gyroscope', 'magnetometer', 'bluetooth', 'usb', 'serial', 'hid', 'midi', 'gamepad', 'display-capture', 'xr-spatial-tracking'];
const codes = new Map();
function codeOf(file) {
  if (!codes.has(file)) codes.set(file, fetch(packed({ name: 'view.js', number: file })).then((came) => (came.ok ? came.text() : Promise.reject(new Error('its file could not be loaded')))));
  return codes.get(file);
}
const rolesNow = () => Object.fromEntries(ROLES.map((role) => [role.toLowerCase(), hex(theme.colors[role][darkened.matches ? 'dark' : 'light'])]));

// @spec BRING-020, BRING-021, BRING-022, BRING-023, BRING-024, BRING-025, BRING-026
function framed() {
  const why = make('p', { 'data-own': true }), inputs = {};
  let frame, line;
  const start = async () => {
    // It loads anew when it moves to another place on the page.
    line?.close();
    line = undefined;
    const { port1, port2 } = new MessageChannel(), mine = frame;
    const code = await codeOf(el.holds.file).catch((trouble) => el.failed(trouble.message));
    if (!code || mine !== frame) return;
    port1.onmessage = ({ data }) => {
      if (data.failed !== undefined) el.failed(data.failed);
      else if (data.gone) mine.told?.();
      else if (data.input !== undefined) tell('Called', { element: el.id, input: data.input, value: data.value });
      else if (data.ready) {
        line = port1;
        line.postMessage({ hears: el.holds.hears, inputs });
      }
    };
    mine.contentWindow.postMessage({ code, colors: rolesNow() }, '*', [port2]);
  };
  const el = {
    node: make('div', { class: 'fills' }),
    set({ label, devices }) {
      if (!frame) {
        // A browser gives a device only to a frame that counts as part of the page's site.
        const allow = DEVICES.map((device) => (devices.includes(device) ? device : `${device} 'none'`)).join('; ');
        frame = make('iframe', { sandbox: devices.length ? 'allow-scripts allow-same-origin' : 'allow-scripts', allow, src: `${globalThis.lidra ? '' : '/'}frame.html` });
        frame.onload = start;
        el.node.append(frame);
      }
      frame.title = label;
    },
    given(holdings) {
      const changed = {};
      for (const [kind, { name, value }] of holdings.map(open)) {
        const bytes = kind !== 'Known' && Uint8Array.from(atob(value), (letter) => letter.charCodeAt(0));
        changed[name] = kind === 'Known' ? JSON.parse(value) : kind === 'InBytes' ? bytes : new Float32Array(bytes.buffer);
      }
      Object.assign(inputs, changed);
      line?.postMessage({ inputs: changed });
    },
    colored: () => line?.postMessage({ colors: rolesNow() }),
    failed(words) {
      if (el.node.dataset.failed !== undefined) return;
      why.textContent = `${el.holds.label}: ${words}`;
      el.node.dataset.failed = '';
      line?.close();
      line = undefined;
      frame.replaceWith(why);
    },
    gone() {
      if (!line) return;
      const mine = frame;
      mine.goes = Promise.race([new Promise((go) => (mine.told = go)), new Promise((go) => setTimeout(go, 500))]);
      line.postMessage({ gone: true });
      line = undefined;
    },
  };
  return el;
}
darkened.addEventListener('change', () => all.forEach((el) => el.colored?.()));

// ---- Drawings ----

const pictures = new Map();
const redraw = () => all.forEach((el) => el.draw?.());
function picture(source) {
  const address = from(source);
  if (!pictures.has(address)) {
    const made = new Image();
    made.onload = redraw;
    made.src = address;
    pictures.set(address, made);
  }
  return pictures.get(address);
}

// @spec DRAW-030, DRAW-031, DRAW-032, DRAW-033, DRAW-034, DRAW-035, DRAW-036
function drawing() {
  const canvas = make('canvas', { 'aria-hidden': true });
  const list = make('ul', { class: 'unseen' });
  const pen = canvas.getContext('2d');
  let ops = [], size, asks = 0, waits = 0, then, pointer, ring, drawn = 0;
  const el = { node: make('div', { class: 'fills', role: 'group' }, canvas, list), keys: [] };

  const color = (paint, box) => {
    const mode = darkened.matches ? 'dark' : 'light', [name, holds] = open(paint);
    if (name !== 'Blend') return hex(colors(paint, mode)[0]);
    const turn = ((holds.turn - 90) * Math.PI) / 180, [x, y, w, h] = box;
    const reach = (Math.abs(w * Math.cos(turn)) + Math.abs(h * Math.sin(turn))) / 2, mid = [x + w / 2, y + h / 2];
    const made = pen.createLinearGradient(mid[0] - Math.cos(turn) * reach, mid[1] - Math.sin(turn) * reach, mid[0] + Math.cos(turn) * reach, mid[1] + Math.sin(turn) * reach);
    made.addColorStop(0, hex(colors(holds.from, mode)[0]));
    made.addColorStop(1, hex(colors(holds.end, mode).at(-1)));
    return made;
  };

  /** The shapes in order, each with its numbers in one list, so that they can travel. */
  const flat = (shapes, about, into) => {
    shapes.forEach((shape, at) => {
      const [kind, it] = open(shape), key = `${about.key}/${at}`;
      if (kind === 'Painted') {
        const worn = active({ node: el.node }, it.look).reduce((all, one) => ({ ...all, [open(one)[0]]: open(one)[1] }), { ...about.worn });
        const first = into.length;
        flat(it.shapes, { ...about, key, worn: { ...worn, Shift: undefined, Turn: undefined, Scale: undefined } }, into);
        const move = [worn.Shift !== about.worn.Shift && worn.Shift, worn.Turn, worn.Scale];
        if (move.some(Boolean)) {
          const inside = into.slice(first), box = around(inside.map(bounds));
          for (const op of inside) op.moves.unshift({ mid: [box[0] + box[2] / 2, box[1] + box[3] / 2], shift: worn.Shift, turn: worn.Turn?.degrees ?? 0, scale: worn.Scale?.times ?? 1 });
        }
      } else if (kind === 'Part' || kind === 'Spot') {
        flat(it.shapes, { ...about, key: `:${it.label}`, part: it.label, spot: kind === 'Spot' ? it.label : about.spot }, into);
      } else {
        const legs = kind === 'Path' ? it.legs.map(open) : [];
        const numbers = {
          Box: () => [it.left, it.top, it.wide, it.tall],
          Oval: () => [it.left, it.top, it.wide, it.tall],
          Image: () => [it.left, it.top, it.wide, it.tall],
          Line: () => [it.from.across, it.from.down, it.end.across, it.end.down],
          Letters: () => [it.place.across, it.place.down],
          Path: () => [it.from.across, it.from.down, ...legs.flatMap(([, leg]) => ['by', 'then', 'end'].flatMap((name) => (leg[name] ? [leg[name].across, leg[name].down] : [])))],
        }[kind]();
        into.push({ kind, key, it, legs, numbers, worn: about.worn, part: about.part, spot: about.spot, moves: [], shown: about.worn.Fade?.shown ?? 1 });
      }
    });
    return into;
  };
  const bounds = (op) => {
    const n = op.now ?? op.numbers;
    if (op.kind === 'Letters') {
      const tall = letters(op.worn.Letter?.size ?? 'Medium') * 16, wide = op.wide ?? op.it.words.length * tall * 0.55;
      const left = op.it.anchor === 'Middle' ? n[0] - wide / 2 : (op.it.anchor === 'End') !== (root.dir === 'rtl') ? n[0] - wide : n[0];
      return [left, n[1] - tall, wide, tall * 1.25];
    }
    if (op.kind === 'Line' || op.kind === 'Path') {
      const across = n.filter((_, at) => at % 2 === 0), down = n.filter((_, at) => at % 2);
      const [left, high] = [Math.min(...across), Math.min(...down)];
      return [left, high, Math.max(...across) - left, Math.max(...down) - high];
    }
    return n;
  };
  const around = (boxes) => {
    const left = Math.min(...boxes.map((box) => box[0])), high = Math.min(...boxes.map((box) => box[1]));
    return [left, high, Math.max(...boxes.map((box) => box[0] + box[2])) - left, Math.max(...boxes.map((box) => box[1] + box[3])) - high];
  };

  const outline = (op) => {
    const path = new Path2D(), n = op.now;
    if (op.kind === 'Oval') path.ellipse(n[0] + n[2] / 2, n[1] + n[3] / 2, Math.abs(n[2] / 2), Math.abs(n[3] / 2), 0, 0, 7);
    else if (op.kind === 'Line') path.moveTo(n[0], n[1]), path.lineTo(n[2], n[3]);
    else if (op.kind === 'Path') {
      path.moveTo(n[0], n[1]);
      let at = 2;
      for (const [name] of op.legs) {
        if (name === 'Straight') path.lineTo(n[at], n[at + 1]), (at += 2);
        else path.bezierCurveTo(...n.slice(at, at + 6)), (at += 6);
      }
      if (op.it.closed) path.closePath();
    } else if (op.kind === 'Letters') path.rect(...bounds(op));
    else if (op.worn.Corner) path.roundRect(...n, op.worn.Corner.points);
    else path.rect(...n);
    return path;
  };
  const placed = (op) => {
    for (const { mid, shift, turn, scale } of op.moves) {
      if (shift) pen.translate(shift.across, shift.down);
      pen.translate(...mid);
      pen.rotate((turn * Math.PI) / 180);
      pen.scale(scale, scale);
      pen.translate(-mid[0], -mid[1]);
    }
  };

  const paint = () => {
    drawn = 0;
    if (!size || !canvas.isConnected) return;
    const fine = devicePixelRatio || 1, now = performance.now();
    if (canvas.width !== Math.round(size[0] * fine) || canvas.height !== Math.round(size[1] * fine)) {
      canvas.width = Math.round(size[0] * fine);
      canvas.height = Math.round(size[1] * fine);
    }
    pen.setTransform(fine, 0, 0, fine, 0, 0);
    pen.clearRect(0, 0, ...size);
    pen.direction = root.dir;
    const ink = getComputedStyle(el.node).color;
    let going = false;
    for (const op of ops) {
      const t = op.going ? now - op.going.from : 0;
      if (op.going && t >= op.going.how.over) op.going = undefined;
      op.now = op.going ? op.numbers.map((one, at) => one + op.going.how.left(op.going.gaps[at], op.going.speeds[at], t)) : op.numbers;
      going ||= !!op.going;
      const { Fill, Edge, Inked, Letter, Weight, Face, Shade } = op.worn, box = bounds(op);
      pen.save();
      placed(op);
      pen.globalAlpha = op.shown;
      if (Shade && Shade.shading !== 'Flat') Object.assign(pen, { shadowColor: 'rgb(0 0 0 / 0.25)', shadowBlur: Shade.shading === 'Soft' ? 6 : 20, shadowOffsetY: Shade.shading === 'Soft' ? 2 : 8 });
      if (op.kind === 'Letters') {
        const rem = parseFloat(getComputedStyle(root).fontSize);
        pen.font = `${WEIGHTS[Weight?.weighing ?? 'Regular']} ${letters(Letter?.size ?? 'Medium') * rem}px ${Face ? `${face(Face.font)}, ` : ''}system-ui, sans-serif`;
        pen.textAlign = { Start: 'start', Middle: 'center', End: 'end', Stretch: 'start' }[op.it.anchor];
        pen.fillStyle = Inked ? color(Inked.paint, box) : ink;
        op.wide = pen.measureText(op.it.words).width;
        pen.fillText(op.it.words, op.now[0], op.now[1]);
      } else if (op.kind === 'Image') {
        const image = picture(op.it.from);
        if (image.complete && image.naturalWidth) pen.drawImage(image, ...op.now);
      } else {
        const path = outline(op), thin = op.kind === 'Line' || (op.kind === 'Path' && !op.it.closed && !Fill);
        if (Fill && op.kind !== 'Line') (pen.fillStyle = color(Fill.paint, box)), pen.fill(path);
        else if (!Edge && !thin) (pen.fillStyle = ink), pen.fill(path);
        if (Edge || thin) {
          Object.assign(pen, { strokeStyle: Edge ? color(Edge.paint, box) : ink, lineWidth: Edge?.wide ?? 1, lineCap: 'round', lineJoin: 'round' });
          pen.stroke(path);
        }
      }
      pen.restore();
    }
    if (ring !== undefined) {
      const boxes = ops.filter((op) => op.spot === ring).map(bounds);
      if (boxes.length) {
        const [x, y, w, h] = around(boxes);
        Object.assign(pen, { strokeStyle: hex(theme.colors.Accent[darkened.matches ? 'dark' : 'light']), lineWidth: 3 });
        pen.strokeRect(x - 3, y - 3, w + 6, h + 6);
      }
    }
    if (going) el.draw();
  };
  el.draw = () => (drawn ||= requestAnimationFrame(paint));

  el.set = ({ label, shapes, framed }) => {
    el.node.setAttribute('aria-label', label);
    const before = new Map(ops.map((op) => [op.key, op])), now = performance.now();
    ops = flat(shapes, { key: '', worn: {} }, []);
    for (const op of ops) {
      const was = before.get(op.key), how = op.worn.Moves?.how;
      if (!was?.now || !how || how === 'Still' || calm.matches || !op.part || was.kind !== op.kind || was.numbers.length !== op.numbers.length) continue;
      const speeds = was.now.map((_, at) => (was.going ? was.going.how.left(was.going.gaps[at], was.going.speeds[at], now - was.going.from + 1) - was.going.how.left(was.going.gaps[at], was.going.speeds[at], now - was.going.from) : 0));
      const gaps = was.now.map((one, at) => one - op.numbers[at]);
      if (gaps.some((gap) => Math.abs(gap) > 0.01)) op.going = { from: now, how: timing(how), gaps, speeds };
    }
    const names = [];
    const listed = (shapes) => shapes.forEach((shape) => {
      const [kind, it] = open(shape);
      if (kind === 'Part' || kind === 'Spot') names.push([kind, it.label]);
      if (it.shapes) listed(it.shapes);
    });
    listed(shapes);
    names.forEach(([kind, label], at) => {
      const old = list.children[at];
      if (old?.dataset.name === `${kind} ${label}`) return;
      const node = make('li', { 'data-name': `${kind} ${label}` });
      if (kind === 'Part') node.textContent = label;
      else {
        const button = make('button', { type: 'button' }, label);
        button.onclick = () => press(el, label);
        button.onfocus = () => button.matches(':focus-visible') && ((ring = label), el.draw());
        button.onblur = () => ((ring = undefined), el.draw());
        node.append(button);
      }
      if (old) old.replaceWith(node);
      else list.append(node);
    });
    while (list.children.length > names.length) list.lastChild.remove();
    if (framed && !el.framed) (then = performance.now()), requestAnimationFrame(turn);
    el.framed = framed;
    paint();
  };

  /** Asks for the next picture of a game, once the last has been answered. */
  // @spec PAGE-014
  const turn = (now) => {
    if (!all.has(el.id) || !el.holds.framed || over) return;
    requestAnimationFrame(turn);
    if (did < waits || !size) return;
    const passed = Math.max(now - then, 0) / 1000;
    if (!passed) return;
    then = now;
    waits = tell('Ticked', { element: el.id, tick: { passed: Number(passed.toFixed(6)), held: [...new Set([...held.values()].map((one) => JSON.stringify(one)))].map((one) => JSON.parse(one)), pressed: el.keys.splice(0), pointer: pointer ? { across: pointer[0], down: pointer[1] } : null } });
  };
  // Time in which nobody can see the page does not pass in a game.
  const hidden = () => (then = performance.now());
  document.addEventListener('visibilitychange', hidden);

  const watch = new ResizeObserver(() => {
    const box = canvas.getBoundingClientRect(), now = [el.node.clientWidth, el.node.clientHeight];
    if (!box.width || !now[0] || !now[1] || (size && now[0] === size[0] && now[1] === size[1] && asks)) return;
    el.next = now;
    asks = tell('Space', { element: el.id, room: { wide: now[0], tall: now[1] } });
  });
  watch.observe(el.node);
  // Until the shapes for the new room are here, the old ones are stretched.
  el.settle = () => {
    if (!el.next || did < asks) return;
    size = el.next;
    el.next = undefined;
    paint();
  };
  el.gone = () => {
    watch.disconnect();
    document.removeEventListener('visibilitychange', hidden);
  };

  const spotAt = (event) => {
    const at = [event.offsetX, event.offsetY], fine = devicePixelRatio || 1;
    for (const op of [...ops].reverse()) {
      if (!op.now) continue;
      pen.save();
      placed(op);
      const path = outline(op);
      pen.lineWidth = Math.max(op.worn.Edge?.wide ?? 1, 8);
      const hit = pen.isPointInPath(path, at[0] * fine, at[1] * fine) || (op.kind === 'Line' && pen.isPointInStroke(path, at[0] * fine, at[1] * fine));
      pen.restore();
      if (hit && op.spot !== undefined) return op.spot;
      if (hit && op.kind !== 'Letters' && op.kind !== 'Line') return undefined;
    }
    return undefined;
  };
  canvas.onpointermove = (event) => {
    pointer = [event.offsetX, event.offsetY];
    canvas.style.cursor = spotAt(event) === undefined ? '' : 'pointer';
  };
  canvas.onpointerdown = canvas.onpointermove;
  canvas.onpointerleave = () => (pointer = undefined);
  canvas.onclick = (event) => {
    const spot = spotAt(event);
    if (spot !== undefined) press(el, spot);
  };
  return el;
}
darkened.addEventListener('change', redraw);
