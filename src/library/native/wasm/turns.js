// Runs a program that is WebAssembly, and lets its tasks take turns. A task is a call
// that the engine suspends while it waits (JSPI). `tasks.h` is the program's half.
// docs/intent/wasm/wasm-design.md

/** Whether calls can be suspended here. Without it a program has one task, which never waits. */
export const suspends = 'Suspending' in WebAssembly;

/** What ends a program from inside. */
export class Ended extends Error {
  constructor(code) {
    super(`the program ended with ${code}`);
    this.code = code;
  }
}

/** What ends a wait where nothing can wait: in a function that a library calls. */
export class CannotWait extends Error {}

// @spec WASM-022
export class Turns {
  over = false;
  /** Whether a library runs a function of the program now. */
  inside = false;
  /** The values and the place of the task that begins to wait. */
  kept;
  #busy = false;
  #ready = [];
  #waits = new Map();
  #handed = new Uint8Array();
  #run;
  #fresh;
  #from;

  /** What the program finds under `lidra`. `more` is what this host adds. */
  imports(more = {}) {
    const imports = {
      wait: this.waiting((at, most) => this.#wait(at, most)),
      wake: (at, every) => {
        const all = this.#waits.get(at);
        for (const one of all?.splice(0, every ? all.length : 1) ?? []) one(0);
      },
      begin: (it, top) => {
        this.mayWait();
        this.#ready.push(() => {
          this.#load(this.#fresh, top);
          this.#run(it).then(() => {
            if (this.over) return;
            this.exports.lidra_over(it);
            this.#next();
          }, this.ended);
        });
      },
      size: () => this.#handed.length,
      take: (to) => this.bytes(to, this.#handed.length).set(this.#handed),
    };
    // Without libraries there is none to call.
    imports.call = more.call ?? (() => 2);
    for (const name of ['open', 'show', 'next', 'ask', 'connect', 'news', 'say', 'leave', 'later', 'forget', 'back', 'gone', 'drop']) imports[name] = more[name] ?? (() => { throw new Error(`this host has no ${name}`); });
    return imports;
  }

  bytes(at, size) {
    return new Uint8Array(this.exports.memory.buffer, at, size);
  }

  text(at, size) {
    return new TextDecoder().decode(this.bytes(at, size));
  }

  /** Keeps bytes until the program takes them, and gives how many. */
  hand(bytes) {
    this.#handed = typeof bytes === 'string' ? new TextEncoder().encode(bytes) : bytes;
    return this.#handed.length;
  }

  // @spec WEBJS-012
  mayWait() {
    if (this.inside) throw new CannotWait();
  }

  /** A call of the program that waits for a promise, while other tasks go on. Where that
      gives a function, the function gives the value once it is this task's turn. */
  waiting(work) {
    if (!suspends) return () => { throw new Error('this host cannot suspend a call'); };
    return new WebAssembly.Suspending((...given) => {
      this.mayWait();
      return this.#waiting(work, given);
    });
  }

  async #waiting(work, given) {
    const kept = (this.kept = this.#own());
    const doing = work(...given);
    this.#next();
    const gives = await doing;
    // Whoever goes on is the only one to run until it waits itself.
    await new Promise((go) => this.#ready.push(go) && !this.#busy && this.#next());
    this.#load(...kept);
    return typeof gives === 'function' ? gives() : gives;
  }

  /** Has the program do something within a call that it made, or that this task waits for. */
  nested(work) {
    const [outer, top] = [this.inside, this.exports.__stack_pointer.value];
    this.inside = true;
    try {
      work();
    } finally {
      this.inside = outer;
      this.exports.__stack_pointer.value = top;
    }
  }

  /** The same as the task that waits with these values. */
  of(kept, work) {
    const before = this.#own();
    this.#load(...kept);
    try {
      this.nested(work);
    } finally {
      kept[0] = this.#own()[0];
      this.#load(...before);
    }
  }

  /** Runs the program to its end, and calls `ended` with how it was if it was not usual. */
  start({ exports }, ended) {
    this.exports = exports;
    this.ended = (why) => {
      if (this.over) return;
      this.over = true;
      ended(why);
    };
    this.#from = exports.lidra_own_start();
    this.#fresh = this.bytes(this.#from, exports.lidra_own_end() - this.#from).slice();
    this.#run = suspends && WebAssembly.promising(exports.lidra_run);
    this.#busy = true;
    WebAssembly.promising(exports._start)().then(() => this.ended(), this.ended);
  }

  #own() {
    return [this.bytes(this.#from, this.#fresh.length).slice(), this.exports.__stack_pointer.value];
  }

  #load(own, top) {
    this.bytes(this.#from, own.length).set(own);
    this.exports.__stack_pointer.value = top;
  }

  #next() {
    const go = this.over ? undefined : this.#ready.shift();
    this.#busy = go !== undefined;
    go?.();
  }

  #wait(at, most) {
    // Nobody wakes this one: it only lets the others, and what has come, go first.
    if (!at) return new Promise((go) => setTimeout(go, 0, 1));
    return new Promise((go) => {
      if (!this.#waits.has(at)) this.#waits.set(at, []);
      const all = this.#waits.get(at);
      const late = most < 0 ? 0 : setTimeout(() => wake(1), most);
      const wake = (gives) => {
        clearTimeout(late);
        const place = all.indexOf(wake);
        if (place >= 0) all.splice(place, 1);
        if (!all.length && this.#waits.get(at) === all) this.#waits.delete(at);
        go(gives);
      };
      all.push(wake);
    });
  }
}
