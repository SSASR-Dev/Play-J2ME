// The game's MIDI music, computed by src/synth.rs in the audio thread. Loaded as an audio worklet by audio.js, or as a
// normal module where the browser has no worklets (pages without HTTPS).

export class Music {
  constructor({ wasm, font, rate }) {
    const none = () => 0;
    this.x = new WebAssembly.Instance(new WebAssembly.Module(wasm), { env: { try_call: none, sound_event: none, now: none } }).exports;
    this.#send(font);
    this.x.music_init(rate);
  }
  #send(bytes) {
    const p = this.x.buffer(bytes.length);
    new Uint8Array(this.x.memory.buffer, p, bytes.length).set(bytes);
  }
  handle({ kind, id, bytes, loops }) {
    if (kind === 'create') { this.#send(bytes); this.x.music_create(id); }
    else if (kind === 'start') this.x.music_start(id, loops);
    else if (kind === 'stop') this.x.music_stop(id);
    else this.x.music_close(id);
  }
  /** Fills both channels; calls `ended` with the number of every piece that is over. */
  render([left, right], ended) {
    const n = left.length;
    left.set(new Float32Array(this.x.memory.buffer, this.x.music_render(n, 0), n));
    right.set(new Float32Array(this.x.memory.buffer, this.x.music_render(n, 1), n));
    for (let id; (id = this.x.music_ended()) >= 0;) ended(id);
  }
}

if (globalThis.registerProcessor) {
  registerProcessor('music', class extends AudioWorkletProcessor {
    constructor({ processorOptions }) {
      super();
      const music = new Music(processorOptions);
      this.port.onmessage = (e) => music.handle(e.data);
      this.process = (_, [out]) => { music.render(out, (id) => this.port.postMessage(id)); return true; };
    }
    process() { return true; }
  });
}
