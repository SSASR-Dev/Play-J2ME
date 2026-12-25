// Hands keys, controllers and fingers to the game. What they mean is decided in src/input.rs.

const [DOWN, UP, MOVE] = [0, 1, 2];

export class Input {
  #pads = new Set();

  /** `core()` gives the running game. */
  constructor(screen, core) {
    this.screen = screen;
    this.core = core;
    const key = (e, down) => {
      if (!e.ctrlKey && !e.metaKey && !e.altKey && core()?.key(e.code, down, e.repeat)) e.preventDefault();
    };
    addEventListener('keydown', (e) => key(e, true));
    addEventListener('keyup', (e) => key(e, false));
    addEventListener('blur', () => core()?.x.release_all());
    screen.addEventListener('pointerdown', (e) => {
      e.preventDefault();
      screen.setPointerCapture(e.pointerId);
      this.#finger(e, DOWN);
    });
    screen.addEventListener('pointermove', (e) => this.#finger(e, MOVE));
    for (const t of ['pointerup', 'pointercancel']) screen.addEventListener(t, (e) => this.#finger(e, UP));
    addEventListener('contextmenu', (e) => e.preventDefault());
  }

  #finger(e, kind) {
    const r = this.screen.getBoundingClientRect();
    this.core()?.x.finger(e.pointerId, (e.clientX - r.left) / r.width, (e.clientY - r.top) / r.height, kind, e.pointerType === 'mouse');
  }

  /** Browsers have no events for the buttons of controllers. */
  readControllers() {
    const now = new Set();
    for (const p of navigator.getGamepads?.() ?? []) {
      if (!p) continue;
      now.add(p.index);
      this.core().x.pad(p.index, p.buttons.slice(0, 16).reduce((bits, b, i) => bits | (b.pressed << i), 0), p.axes[0] ?? 0, p.axes[1] ?? 0);
    }
    for (const id of this.#pads) if (!now.has(id)) this.core().x.pad(id, 0, 0, 0);
    this.#pads = now;
  }
}
