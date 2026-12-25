// Plays the game's sound files: WAV (PCM and IMA ADPCM) here, MIDI with the synthesiser in music.js.
import { Music } from './music.js';

const IMA_INDEX = [-1, -1, -1, -1, 2, 4, 6, 8];
const IMA_STEP = [7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66, 73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190,
  209, 230, 253, 279, 307, 337, 371, 408, 449, 494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066, 2272, 2499, 2749, 3024,
  3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630, 9493, 10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794, 32767];

/** Decodes a WAV file to {rate, channels: Float32Array[]}. */
export function decodeWav(b) {
  const v = new DataView(b.buffer, b.byteOffset, b.byteLength);
  let p = 12, format = 1, count = 1, rate = 8000, block = 1, bits = 8, data = new Uint8Array(0);
  while (p + 8 <= b.length) {
    const id = String.fromCharCode(...b.subarray(p, p + 4)), n = Math.min(v.getUint32(p + 4, true), b.length - p - 8);
    if (id === 'fmt ') [format, count, rate, block, bits] = [v.getUint16(p + 8, true), v.getUint16(p + 10, true), v.getUint32(p + 12, true), v.getUint16(p + 20, true), v.getUint16(p + 22, true)];
    if (id === 'data') data = b.subarray(p + 8, p + 8 + n);
    p += 8 + n + (n & 1);
  }
  const d = new DataView(data.buffer, data.byteOffset, data.byteLength);
  const out = Array.from({ length: count }, () => []);
  if (format === 0x11) {
    for (let at = 0; at + 4 * count <= data.length; at += block) {
      const end = Math.min(at + block, data.length);
      for (let c = 0; c < count; c++) {
        let value = d.getInt16(at + 4 * c, true), index = Math.min(88, data[at + 4 * c + 2]);
        out[c].push(value / 32768);
        // Channels alternate in groups of four bytes.
        for (let q = at + 4 * count + 4 * c; q < end; q += 4 * count) {
          for (let k = 0; k < 8 && q + (k >> 1) < end; k++) {
            const code = (data[q + (k >> 1)] >> (k & 1 ? 4 : 0)) & 15, step = IMA_STEP[index];
            const diff = (step >> 3) + (code & 1 ? step >> 2 : 0) + (code & 2 ? step >> 1 : 0) + (code & 4 ? step : 0);
            value = Math.max(-32768, Math.min(32767, value + (code & 8 ? -diff : diff)));
            index = Math.max(0, Math.min(88, index + IMA_INDEX[code & 7]));
            out[c].push(value / 32768);
          }
        }
      }
    }
  } else {
    const size = bits >> 3;
    for (let q = 0; q + size * count <= data.length; q += size * count)
      for (let c = 0; c < count; c++) out[c].push(size === 1 ? (data[q + c] - 128) / 128 : d.getInt16(q + 2 * c, true) / 32768);
  }
  return { rate, channels: out.map((s) => Float32Array.from(s)) };
}

const cache = new Map();

export class Sound {
  #players = new Map();
  #music = null;
  #waiting = [];

  /** wasm: the bytes of ssasr.wasm, font: those of the SoundFont; onEnded(id) tells that a sound is over. */
  constructor(wasm, font, onEnded) {
    this.onEnded = onEnded;
    this.ctx = new AudioContext({ latencyHint: 'interactive' });
    this.volume = new GainNode(this.ctx);
    this.volume.connect(this.ctx.destination);
    const options = { wasm, font, rate: this.ctx.sampleRate };
    this.#startMusic(options).catch((e) => console.error('music', e));
  }

  async #startMusic(options) {
    const { ctx } = this;
    let node, send;
    if (ctx.audioWorklet) {
      await ctx.audioWorklet.addModule(new URL('music.js', import.meta.url));
      node = new AudioWorkletNode(ctx, 'music', { numberOfInputs: 0, outputChannelCount: [2], processorOptions: options });
      node.port.onmessage = (e) => this.#ended(e.data);
      node.onprocessorerror = (e) => console.error('music', e);
      send = (m) => node.port.postMessage(m);
    } else {
      const music = new Music(options);
      node = ctx.createScriptProcessor(2048, 0, 2);
      node.onaudioprocess = ({ outputBuffer: b }) => music.render([b.getChannelData(0), b.getChannelData(1)], (id) => this.#ended(id));
      send = (m) => music.handle(m);
    }
    node.connect(this.volume);
    this.node = node;                       // keeps it alive
    this.#music = send;
    this.#waiting.forEach(send);
  }
  #send(message) {
    if (this.#music) this.#music(message); else this.#waiting.push(message);
  }
  #ended(id) {
    if (this.#players.get(id)?.playing) {
      this.#players.get(id).playing = false;
      this.onEnded(id);
    }
  }

  /** The game creates a player for every sound it plays, so decoded files are kept. */
  #decode(bytes) {
    let h = bytes.length;
    for (const c of bytes) h = Math.imul(h ^ c, 0x01000193);
    if (!cache.has(h)) {
      const { rate, channels } = decodeWav(bytes);
      // The recordings are very quiet (peaks around 5 to 15 %); bring them up to the level of the music.
      const peak = channels.reduce((m, c) => c.reduce((n, v) => Math.max(n, Math.abs(v)), m), 0.01);
      const gain = Math.min(6, 0.8 / peak);
      const buffer = new AudioBuffer({ numberOfChannels: channels.length, length: Math.max(1, channels[0].length), sampleRate: rate });
      channels.forEach((c, i) => buffer.copyToChannel(c.map((v) => v * gain), i));
      cache.set(h, buffer);
    }
    return cache.get(h);
  }

  create(id, bytes) {
    const midi = bytes[0] === 0x4d;
    this.#players.set(id, { midi, playing: false, buffer: midi ? null : this.#decode(bytes), node: null });
    if (midi) this.#send({ kind: 'create', id, bytes });
  }
  start(id, loops) {
    const p = this.#players.get(id);
    if (!p) return;
    this.stop(id);
    p.playing = true;
    if (p.midi) return this.#send({ kind: 'start', id, loops });
    const node = (p.node = new AudioBufferSourceNode(this.ctx, { buffer: p.buffer, loop: loops !== 1 }));
    node.connect(this.volume);
    node.onended = () => { if (p.node === node) { p.node = null; this.#ended(id); } };
    node.start();
    if (loops > 1) node.stop(this.ctx.currentTime + p.buffer.duration * loops);
  }
  stop(id) {
    const p = this.#players.get(id);
    if (!p?.playing) return;
    p.playing = false;
    if (p.midi) this.#send({ kind: 'stop', id });
    const node = p.node;
    p.node = null;
    node?.stop();
  }
  close(id) {
    this.stop(id);
    if (this.#players.get(id)?.midi) this.#send({ kind: 'close', id });
    this.#players.delete(id);
  }
  closeAll() {
    for (const id of [...this.#players.keys()]) this.close(id);
  }
  vibrate(ms) {
    navigator.vibrate?.(ms);
    for (const p of navigator.getGamepads?.() ?? []) p?.vibrationActuator?.playEffect?.('dual-rumble', { duration: ms, strongMagnitude: 0.6, weakMagnitude: 0.4 }).catch(() => {});
  }
  setVolume(v) { this.volume.gain.value = v; }
}
