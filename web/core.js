// Loads ssasr.wasm and wraps its interface (src/web.rs). Used by the page and by tests/wasm.mjs.

export class Core {
  /** sound: {create(id, bytes), start(id, loops), stop(id), close(id), vibrate(ms)} */
  static async load(wasm, sound) {
    let x;
    const env = {
      now: () => performance.now(),
      // A Java try block: a trap inside is the exception.
      try_call(fn, data) {
        const stack = x.__stack_pointer.value;
        try {
          x.__indirect_function_table.get(fn)(data);
          return 0;
        } catch (e) {
          if (!(e instanceof WebAssembly.RuntimeError)) throw e;
          x.__stack_pointer.value = stack;
          return 1;
        }
      },
      sound_event(kind, id, arg) {
        if (kind === 0) sound.create(id, core.received());
        else if (kind === 1) sound.start(id, arg);
        else if (kind === 2) sound.stop(id);
        else if (kind === 3) sound.close(id);
        else sound.vibrate(id);
      },
    };
    const { instance } = await WebAssembly.instantiate(wasm, { env });
    x = instance.exports;
    const core = new Core(x);
    return core;
  }

  constructor(x) {
    this.x = x;
  }

  /** Puts bytes into the shared buffer. */
  send(bytes) {
    const p = this.x.buffer(bytes.length);
    new Uint8Array(this.x.memory.buffer, p, bytes.length).set(bytes);
  }

  /** A copy of the shared buffer. */
  received() {
    return new Uint8Array(this.x.memory.buffer, this.x.buffer_ptr(), this.x.buffer_len()).slice();
  }

  /** Reads game.data and returns the SoundFont in it. */
  use(data) {
    this.send(data);
    if (!this.x.use_data()) throw new Error('game.data is damaged');
    return this.received();
  }

  /** Starts the game for a window. `options` are those that `options` gave the last time. */
  start(saved, options, width, height) {
    if (saved) {
      this.send(saved);
      this.x.use_records();
    }
    this.send(new Uint8Array(Int32Array.from(options).buffer));
    this.x.start(width, height, Date.now());
  }

  /** Computes the frames that are due and tells what else there is to do. */
  advance(now) {
    const bits = this.x.advance(now);
    this.x.flush_sounds();
    return { drawn: !!(bits & 1), options: !!(bits & 2), fullScreen: bits & 12 ? !!(bits & 8) : null, quit: !!(bits & 16) };
  }

  get options() { return [0, 1, 2, 3].map((id) => this.x.option(id)); }

  /** The size of the last picture. It changes between menus and races. */
  get width() { return this.x.width(); }
  get height() { return this.x.height(); }

  /** The picture; valid until the next call into the game. */
  picture() {
    const p = this.x.picture();     // may grow the memory, which replaces the buffer
    return new ImageData(new Uint8ClampedArray(this.x.memory.buffer, p, this.width * this.height * 4), this.width, this.height);
  }

  /** A key by its KeyboardEvent.code; returns whether the game uses it. */
  key(code, down, repeated) {
    this.send(new TextEncoder().encode(code));
    return !!this.x.key(down, repeated);
  }

  /** Saved games if they changed since the last call, else null. */
  changedRecords() {
    return this.x.changed_records() ? this.received() : null;
  }
}
