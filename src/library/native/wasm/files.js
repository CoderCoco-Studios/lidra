// Files for a program in a page: a folder that the browser keeps for this page alone,
// under the calls that a WebAssembly program makes (WASI 0.1).
// docs/intent/wasm/wasm-design.md

const NO = { access: 2, number: 8, there: 20, value: 28, broken: 29, folder: 31, missing: 44, room: 51, plain: 54, full: 55, never: 58 };
const [FOLDER, FILE] = [3, 4];

class Wrong extends Error {
  constructor(number) {
    super();
    this.number = number;
  }
}

const wrongs = { NotFoundError: NO.missing, TypeMismatchError: NO.plain, QuotaExceededError: NO.room, InvalidModificationError: NO.full, NoModificationAllowedError: NO.access, NotAllowedError: NO.access };
/** The number of what went wrong. */
const number = (why) => (why instanceof Wrong ? why.number : (wrongs[why?.name] ?? NO.broken));

/** The same number for the same path, as a file system gives each file one. */
const inode = (path) => [...path].reduce((all, letter) => BigInt.asUintN(63, (all ^ BigInt(letter.codePointAt(0))) * 1099511628211n), 1469598103934665603n);

const parts = (path) => {
  const made = [];
  for (const part of path.split('/')) {
    if (part === '..') made.pop();
    else if (part && part !== '.') made.push(part);
  }
  return made;
};

// @spec WASM-023
export class Files {
  #numbers = new Map();
  /** What is in each open file, by its path. */
  #open = new Map();
  #kept;
  #zones;

  /** `turns` runs the program, `kept` gives the browser's folder, and `zones` what a time zone's file holds. */
  constructor(turns, kept, zones) {
    this.turns = turns;
    this.#kept = kept;
    this.#zones = zones;
    this.#numbers.set(3, { path: '/', folder: true }).set(4, { path: '/usr/share/zoneinfo', folder: true, zones: true });
  }

  async #folder(names, create = false) {
    let at = await this.#kept();
    for (const name of names) at = await at.getDirectoryHandle(name, { create });
    return at;
  }

  /** What stands at a path: its folder's handle, its name, and its own handle if there is one. */
  async #find(path) {
    const names = parts(path);
    const name = names.pop();
    if (!name) return { it: await this.#folder([]) };
    let inside;
    try {
      inside = await this.#folder(names);
      return { inside, name, it: await inside.getFileHandle(name) };
    } catch (why) {
      if (inside && why.name === 'TypeMismatchError') return { inside, name, it: await inside.getDirectoryHandle(name) };
      if (inside && why.name === 'NotFoundError') return { inside, name };
      throw why;
    }
  }

  async #save(node) {
    if (!node.changed) return;
    node.changed = false;
    const { inside, name } = await this.#find(node.path);
    const writes = await (await inside.getFileHandle(name, { create: true })).createWritable();
    await writes.write(node.bytes.slice(0, node.size));
    await writes.close();
    node.when = Date.now();
  }

  #view() {
    return new DataView(this.turns.exports.memory.buffer);
  }

  /** The path that a call names, from the folder that it is in. */
  #path(of, at, size) {
    const from = this.#numbers.get(of);
    if (!from) throw new Wrong(NO.number);
    return { path: `/${parts(`${from.path}/${this.turns.text(at, size)}`).join('/')}`, zones: from.zones, name: this.turns.text(at, size) };
  }

  #about(to, path, kind, size, when) {
    const view = this.#view();
    const time = BigInt(Math.round(when ?? 0)) * 1000000n;
    [0n, inode(path), BigInt(kind), 1n, BigInt(size), time, time, time].forEach((value, at) => view.setBigUint64(to + 8 * at, value, true));
  }

  #file(of) {
    const it = this.#numbers.get(of);
    if (!it) throw new Wrong(NO.number);
    if (it.folder) throw new Wrong(NO.folder);
    return it;
  }

  #new(it) {
    let of = 5;
    while (this.#numbers.has(of)) of++;
    this.#numbers.set(of, it);
    return of;
  }

  #put(node, from, at) {
    const end = at + from.length;
    if (end > node.bytes.length) {
      const larger = new Uint8Array(Math.max(end, node.bytes.length * 2, 4096));
      larger.set(node.bytes.subarray(0, node.size));
      node.bytes = larger;
    }
    if (at > node.size) node.bytes.fill(0, node.size, at);
    node.bytes.set(from, at);
    node.size = Math.max(node.size, end);
    node.changed = true;
  }

  /** The pieces of memory that a call reads from or writes to. */
  *#pieces(at, count) {
    for (let i = 0; i < count; i++) yield this.turns.bytes(this.#view().getUint32(at + 8 * i, true), this.#view().getUint32(at + 8 * i + 4, true));
  }

  #read(it, at, pieces, count, out) {
    let size = 0;
    for (const piece of this.#pieces(pieces, count)) {
      const part = it.node.bytes.subarray(at + size, Math.min(it.node.size, at + size + piece.length));
      piece.set(part);
      size += part.length;
      if (part.length < piece.length) break;
    }
    this.#view().setUint32(out, size, true);
    return size;
  }

  #write(it, at, pieces, count, out) {
    let size = 0;
    for (const piece of this.#pieces(pieces, count)) {
      this.#put(it.node, piece, at + size);
      size += piece.length;
    }
    this.#view().setUint32(out, size, true);
    return size;
  }

  /** The calls about files. Those that ask the browser suspend the program. */
  imports() {
    const now = (work) => (...given) => {
      try {
        return work(...given) ?? 0;
      } catch (why) {
        return number(why);
      }
    };
    const later = (work) => this.turns.waiting(async (...given) => {
      try {
        return (await work(...given)) ?? 0;
      } catch (why) {
        return number(why);
      }
    });
    return {
      fd_prestat_get: now((of, to) => {
        const it = this.#numbers.get(of);
        if (!it || of > 4) return NO.number;
        this.#view().setUint32(to, 0, true);
        this.#view().setUint32(to + 4, it.path.length, true);
      }),
      fd_prestat_dir_name: now((of, to, size) => void this.turns.bytes(to, size).set(new TextEncoder().encode(this.#numbers.get(of).path))),
      fd_fdstat_get: now((of, to) => {
        const it = this.#numbers.get(of);
        const view = this.#view();
        if (!it && of > 2) return NO.number;
        view.setBigUint64(to, BigInt(of < 3 ? 2 : it.folder ? FOLDER : FILE), true);
        view.setUint16(to + 2, it?.adds ? 1 : 0, true);
        view.setBigUint64(to + 8, (1n << 30n) - 1n, true);
        view.setBigUint64(to + 16, (1n << 30n) - 1n, true);
      }),
      fd_fdstat_set_flags: now((of, flags) => void (this.#file(of).adds = Boolean(flags & 1))),
      path_open: later(async (of, _, at, size, how, rights, inner, flags, out) => {
        const { path, zones, name } = this.#path(of, at, size);
        const [create, folder, fresh, empty] = [1, 2, 4, 8].map((bit) => how & bit);
        let it;
        if (zones) {
          const bytes = this.#zones(name);
          if (!bytes) return NO.missing;
          it = { path, node: { path, bytes, size: bytes.length, when: 0, users: 1 }, at: 0 };
        } else {
          const found = await this.#find(path);
          if (found.it && create && fresh) return NO.there;
          if (!found.it && !create) return NO.missing;
          if (found.it?.kind === 'directory') it = { path, folder: true };
          else if (folder) return NO.plain;
          else {
            let node = this.#open.get(path);
            if (!node) {
              if (!found.it) await found.inside.getFileHandle(found.name, { create: true });
              const file = found.it && (await found.it.getFile());
              const bytes = empty || !file ? new Uint8Array() : new Uint8Array(await file.arrayBuffer());
              node = this.#open.get(path) ?? { path, bytes, size: bytes.length, when: file?.lastModified ?? Date.now(), users: 0 };
              node.changed ||= Boolean(empty && file?.size);
            } else if (empty) node.size = 0, node.changed = true;
            node.users++;
            this.#open.set(path, node);
            it = { path, node, at: 0, adds: Boolean(flags & 1) };
          }
        }
        this.#view().setUint32(out, this.#new(it), true);
      }),
      fd_close: later(async (of) => {
        const it = this.#numbers.get(of);
        if (!it) return NO.number;
        this.#numbers.delete(of);
        if (it.folder) return 0;
        const { node } = it;
        try {
          await this.#save(node);
        } finally {
          // It may have been moved, or opened anew, meanwhile.
          if (!--node.users && this.#open.get(node.path) === node) this.#open.delete(node.path);
        }
      }),
      fd_sync: later((of) => this.#save(this.#file(of).node)),
      fd_datasync: later((of) => this.#save(this.#file(of).node)),
      fd_read: now((of, pieces, count, out) => {
        if (!of) return void this.#view().setUint32(out, 0, true);
        const it = this.#file(of);
        it.at += this.#read(it, it.at, pieces, count, out);
      }),
      fd_pread: now((of, pieces, count, at, out) => void this.#read(this.#file(of), Number(at), pieces, count, out)),
      fd_write: now((of, pieces, count, out) => {
        if (of < 3) {
          let size = 0;
          for (const piece of this.#pieces(pieces, count)) this.print(of, piece.slice()), (size += piece.length);
          return void this.#view().setUint32(out, size, true);
        }
        const it = this.#file(of);
        if (it.adds) it.at = it.node.size;
        it.at += this.#write(it, it.at, pieces, count, out);
      }),
      fd_pwrite: now((of, pieces, count, at, out) => void this.#write(this.#file(of), Number(at), pieces, count, out)),
      fd_seek: now((of, by, from, out) => {
        if (of < 3) return 70;
        const it = this.#file(of);
        const to = [0, it.at, it.node.size][from] + Number(by);
        if (to < 0) return NO.value;
        it.at = to;
        this.#view().setBigUint64(out, BigInt(to), true);
      }),
      fd_tell: now((of, out) => this.#view().setBigUint64(out, BigInt(this.#file(of).at), true)),
      fd_filestat_get: now((of, to) => {
        const it = this.#numbers.get(of);
        if (of < 3) this.#about(to, '', 2, 0, 0);
        else if (!it) return NO.number;
        else if (it.folder) this.#about(to, it.path, FOLDER, 0, 0);
        else this.#about(to, it.path, FILE, it.node.size, it.node.when);
      }),
      fd_filestat_set_size: now((of, size) => {
        const { node } = this.#file(of);
        if (Number(size) > node.size) this.#put(node, new Uint8Array(), Number(size));
        node.size = Number(size);
        node.changed = true;
      }),
      fd_filestat_set_times: () => 0,
      path_filestat_set_times: () => 0,
      path_filestat_get: later(async (of, _, at, size, to) => {
        const { path, zones } = this.#path(of, at, size);
        if (zones) return NO.missing;
        const { it } = await this.#find(path);
        const node = this.#open.get(path);
        if (!it) return NO.missing;
        if (it.kind === 'directory') return this.#about(to, path, FOLDER, 0, 0);
        const file = node ? undefined : await it.getFile();
        this.#about(to, path, FILE, node?.size ?? file.size, node?.when ?? file.lastModified);
      }),
      path_create_directory: later(async (of, at, size) => {
        const { inside, name, it } = await this.#find(this.#path(of, at, size).path);
        if (it) return NO.there;
        await inside.getDirectoryHandle(name, { create: true });
      }),
      path_remove_directory: later(async (of, at, size) => {
        const { inside, name, it } = await this.#find(this.#path(of, at, size).path);
        if (!it) return NO.missing;
        if (it.kind !== 'directory') return NO.plain;
        if (!inside) return NO.access;
        await inside.removeEntry(name);
      }),
      path_unlink_file: later(async (of, at, size) => {
        const { path } = this.#path(of, at, size);
        const { inside, name, it } = await this.#find(path);
        if (!it) return NO.missing;
        if (it.kind === 'directory') return NO.folder;
        // Whoever still has it open reads on, and what they write goes nowhere.
        const node = this.#open.get(path);
        if (node) this.#open.delete(path), Object.defineProperty(node, 'changed', { get: () => false, set() {} });
        await inside.removeEntry(name);
      }),
      path_rename: later(async (of, at, size, other, to, many) => {
        const [from, into] = [this.#path(of, at, size).path, this.#path(other, to, many).path];
        if (from === into) return 0;
        const [old, next] = [await this.#find(from), await this.#find(into)];
        if (!old.it) return NO.missing;
        if (!old.inside || !next.inside) return NO.access;
        if (next.it && (next.it.kind === 'directory') !== (old.it.kind === 'directory')) return next.it.kind === 'directory' ? NO.folder : NO.plain;
        const node = this.#open.get(from);
        if (node) await this.#save(node);
        await copy(old.it, next.inside, next.name);
        await old.inside.removeEntry(old.name, { recursive: true });
        this.#open.delete(into);
        if (node) this.#open.delete(from), this.#open.set((node.path = into), node);
      }),
      fd_readdir: later(async (of, to, size, from, out) => {
        const it = this.#numbers.get(of);
        if (!it?.folder) return it ? NO.plain : NO.number;
        if (!from || !it.list) {
          it.list = [];
          for await (const [name, one] of (await this.#folder(parts(it.path))).entries()) it.list.push([new TextEncoder().encode(name), one.kind === 'directory' ? FOLDER : FILE, inode(`${it.path}/${name}`)]);
        }
        let used = 0;
        for (let at = Number(from); at < it.list.length && used < size; at++) {
          const [name, kind, own] = it.list[at];
          const one = new Uint8Array(24 + name.length);
          const view = new DataView(one.buffer);
          view.setBigUint64(0, BigInt(at + 1), true);
          view.setBigUint64(8, own, true);
          view.setUint32(16, name.length, true);
          view.setUint8(20, kind);
          one.set(name, 24);
          const part = one.subarray(0, size - used);
          this.turns.bytes(to + used, part.length).set(part);
          used += part.length;
        }
        this.#view().setUint32(out, used, true);
      }),
      // The browser keeps no links.
      path_readlink: () => NO.value,
      path_link: () => NO.never,
      path_symlink: () => NO.never,
    };
  }
}

async function copy(from, inside, name) {
  if (from.kind === 'directory') {
    const to = await inside.getDirectoryHandle(name, { create: true });
    for await (const [part, one] of from.entries()) await copy(one, to, part);
    return;
  }
  const writes = await (await inside.getFileHandle(name, { create: true })).createWritable();
  await writes.write(await from.getFile());
  await writes.close();
}
