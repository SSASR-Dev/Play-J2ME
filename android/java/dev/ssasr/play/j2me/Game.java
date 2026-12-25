package dev.ssasr.play.j2me;

import android.view.Surface;

/** The game, in android/src/lib.rs. All methods but render belong to one thread. */
final class Game {
    static {
        System.loadLibrary("ssasr_j2me_android");
    }

    static final int DRAWN = 1;
    static final int OPTIONS = 2;
    static final int WINDOW = 4;
    static final int FULL_SCREEN = 8;
    static final int QUIT = 16;

    /** Starts the game; `data` is game.data, `saves` and `options` may be null. */
    static native boolean start(byte[] data, byte[] saves, byte[] options, float width, float height, int sampleRate);

    static native void resize(float width, float height);

    /** Computes the frames that are due and returns what else there is to do. */
    static native int advance();

    /** Milliseconds until the next frame. */
    static native int waitTime();

    /** Draws the last picture into the window, clear of notches at its sides. */
    static native void draw(Surface surface, int width, int height, int left, int top, int right, int bottom);

    static native byte[] options();

    /** Saved games if they changed, or null. */
    static native byte[] saves();

    /** For how many milliseconds the phone should vibrate, or 0. */
    static native int vibration();

    /** x and y from 0 to 1; kind: 0 down, 1 up, 2 move. */
    static native void finger(int id, float x, float y, int kind, boolean mouse);

    /** A key by its Android number; returns whether the game uses it. */
    static native void key(int code, boolean down, boolean repeated);

    static native void pad(int id, int buttons, float x, float y);

    static native void pause();

    static native void resume();

    /** The next samples, left and right in turn; for the sound thread. */
    static native void render(float[] samples);
}
