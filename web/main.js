// Starts the game as soon as everything is there, and gives it the shape of the window.
import { Core } from './core.js';
import { Input } from './input.js';
import { Sound } from './audio.js';
import * as storage from './storage.js';

const SAVES = 'S8000';                                // name of the saved games, as in earlier versions of this page
const PICTURE = 2;                                    // an option, see src/front.rs
const HOME = 'https://ssasr.dev';                     // where QUIT leads
const canvas = document.getElementById('screen');
const view = canvas.getContext('2d', { alpha: false });
const root = document.documentElement;

// ---- options --------------------------------------------------------------------------------------------------------
// They are in the game's own menu; this page keeps their values and fills the screen.

const touch = matchMedia('(pointer: coarse)').matches;
const canFill = document.fullscreenEnabled && !matchMedia('(display-mode: fullscreen)').matches;
let options = [3, 0, 0, touch ? 1 : 0];
try { Object.assign(options, JSON.parse(localStorage.getItem('options'))); } catch { /* start with the defaults */ }

const showFullScreen = () => core?.x.set_full_screen(canFill ? (document.fullscreenElement ? 1 : 0) : -1);
function fillScreen(on) {
  if (on === !!document.fullscreenElement) return;
  (on ? root.requestFullscreen({ navigationUI: 'hide' }) : document.exitFullscreen()).catch(showFullScreen);
}
document.addEventListener('fullscreenchange', showFullScreen);

// ---- picture --------------------------------------------------------------------------------------------------------

function windowSize() {
  const s = getComputedStyle(document.body);
  return [innerWidth - parseFloat(s.paddingLeft) - parseFloat(s.paddingRight), innerHeight - parseFloat(s.paddingTop) - parseFloat(s.paddingBottom)];
}
let place = [1, 1];                                   // size of the picture on the page
const small = new OffscreenCanvas(1, 1), smallView = small.getContext('2d', { alpha: false });

function draw() {
  const { width: w, height: h } = core;
  if (small.width !== w || small.height !== h) Object.assign(small, { width: w, height: h });
  smallView.putImageData(core.picture(), 0, 0);
  // Whole-number enlargement first, then the browser scales to fit: sharp pixels of even size on every screen.
  const k = options[PICTURE] === 0 ? Math.max(1, Math.min(6, Math.ceil((place[0] * devicePixelRatio) / w - 0.01))) : 1;
  if (canvas.width !== w * k || canvas.height !== h * k) Object.assign(canvas, { width: w * k, height: h * k });
  view.imageSmoothingEnabled = false;
  view.drawImage(small, 0, 0, w * k, h * k);
}
function fit() {
  const [w, h] = windowSize();
  if (core) core.x.resize(w, h);
  place = core ? [core.x.place(w, h, 0), core.x.place(w, h, 1)] : [w, h];
  [canvas.style.width, canvas.style.height] = place.map((v) => `${v}px`);
}
addEventListener('resize', fit);

function progress(part) {
  const [w, h] = place;
  Object.assign(canvas, { width: w, height: h });
  view.fillStyle = '#333';
  view.fillRect(w * 0.3, h / 2 - 2, w * 0.4, 4);
  view.fillStyle = '#e00b1c';
  view.fillRect(w * 0.3, h / 2 - 2, w * 0.4 * part, 4);
}

// ---- loading --------------------------------------------------------------------------------------------------------

const loads = [];
async function load(url) {
  const state = { have: 0, all: 0 };
  loads.push(state);
  const r = await fetch(url);
  if (!r.ok) throw new Error(`${url} is missing (${r.status}).`);
  state.all = +r.headers.get('content-length');
  const parts = [];
  for (const reader = r.body.getReader();;) {
    const { done, value } = await reader.read();
    if (done) break;
    parts.push(value);
    state.have += value.length;
    if (!core && loads.every((l) => l.all)) progress(Math.min(1, loads.reduce((n, l) => n + l.have, 0) / loads.reduce((n, l) => n + l.all, 0)));
  }
  return new Uint8Array(await new Blob(parts).arrayBuffer());
}

// ---- running the game -----------------------------------------------------------------------------------------------

let core, sound, wasm, data, saving = Promise.resolve(), held = false, left = false, request = 0;
const input = new Input(canvas, () => core);
fit();

async function start() {
  const player = {};
  const next = await Core.load(wasm, player);
  const font = next.use(data);
  sound = new Sound(wasm, font, (id) => core.x.sound_ended(id));
  for (const f of ['create', 'start', 'stop', 'close', 'vibrate']) player[f] = (...a) => sound[f](...a);
  await saving;
  next.start(await storage.load(SAVES).catch(() => null), options, ...windowSize());
  core = next;
  fit();
  showFullScreen();
  sound.setVolume(core.x.volume());
  request = requestAnimationFrame(tick);
}

function tick(now) {
  input.readControllers();
  const todo = core.advance(now);
  if (todo.options) {
    options = core.options;
    sound.setVolume(core.x.volume());
    localStorage.setItem('options', JSON.stringify(options));
  }
  if (todo.fullScreen !== null) fillScreen(todo.fullScreen);
  if (todo.drawn) {
    draw();
    const records = core.changedRecords();
    if (records) saving = storage.save(SAVES, records).catch((e) => console.error('save', e));
  }
  if (todo.quit) leave();
  else request = requestAnimationFrame(tick);
}

function leave() {
  left = true;
  sound.closeAll();
  saving.then(() => location.assign(HOME));
}
// The Back button may bring the page back as it was left, with the game over.
addEventListener('pageshow', (e) => { if (e.persisted && left) location.reload(); });

function hold(on) {
  if (on === held || !core || left) return;
  held = on;
  cancelAnimationFrame(request);
  if (on) {
    core.x.pause();
    core.x.flush_sounds();
    sound.ctx.suspend();
  } else {
    core.x.resume();
    sound.ctx.resume();
    request = requestAnimationFrame(tick);
  }
}
document.addEventListener('visibilitychange', () => hold(document.hidden));

// Browsers allow sound and the full screen only once the player has done something.
let first = true;
for (const type of ['pointerup', 'keydown']) {
  addEventListener(type, () => {
    if (!held && sound?.ctx.state !== 'running') sound?.ctx.resume();
    if (first && core && touch && canFill && options[3] === 1) fillScreen(true);
    if (core) first = false;
  });
}

function fail(e) {
  console.error(e);
  canvas.hidden = true;
  document.getElementById('message').textContent = `The game could not start: ${e.message}`;
}

try {
  [wasm, data] = await Promise.all([load('ssasr.wasm'), load('game.data')]);
  await start();
  navigator.storage?.persist?.();
  window.ssasr = { get core() { return core; }, sound };
} catch (e) {
  fail(e);
}
