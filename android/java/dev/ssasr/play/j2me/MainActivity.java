package dev.ssasr.play.j2me;

import android.app.Activity;
import android.content.Context;
import android.graphics.Rect;
import android.media.AudioAttributes;
import android.media.AudioFormat;
import android.media.AudioManager;
import android.media.AudioTrack;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.HandlerThread;
import android.os.Vibrator;
import android.view.DisplayCutout;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;

/** Connects the game to the screen, the fingers, controllers and the speaker of an Android device. */
public final class MainActivity extends Activity implements SurfaceHolder.Callback {
    /** The buttons of controllers in the order of the web's standard gamepad, which src/input.rs uses. */
    private static final int[] BUTTONS = {
        KeyEvent.KEYCODE_BUTTON_A, KeyEvent.KEYCODE_BUTTON_B, KeyEvent.KEYCODE_BUTTON_X, KeyEvent.KEYCODE_BUTTON_Y,
        KeyEvent.KEYCODE_BUTTON_L1, KeyEvent.KEYCODE_BUTTON_R1, KeyEvent.KEYCODE_BUTTON_L2, KeyEvent.KEYCODE_BUTTON_R2,
        KeyEvent.KEYCODE_BUTTON_SELECT, KeyEvent.KEYCODE_BUTTON_START, KeyEvent.KEYCODE_BUTTON_THUMBL, KeyEvent.KEYCODE_BUTTON_THUMBR,
        KeyEvent.KEYCODE_DPAD_UP, KeyEvent.KEYCODE_DPAD_DOWN, KeyEvent.KEYCODE_DPAD_LEFT, KeyEvent.KEYCODE_DPAD_RIGHT,
    };

    // The game keeps its state for as long as the process lives, also when Android makes a new activity.
    private static Handler game;
    private static boolean started;
    private static boolean fullScreen = true;
    private static volatile boolean audible;
    private static Thread sound;

    private SurfaceView view;
    private volatile Rect notches = new Rect();
    // Only the game's thread uses these.
    private SurfaceHolder holder;
    private int width;
    private int height;
    private boolean visible;
    private boolean running;
    // Only the main thread uses these.
    private int buttons;
    private int hat;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        if (Build.VERSION.SDK_INT >= 28) {
            WindowManager.LayoutParams p = getWindow().getAttributes();
            p.layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
            getWindow().setAttributes(p);
        }
        setVolumeControlStream(AudioManager.STREAM_MUSIC);
        if (game == null) {
            HandlerThread t = new HandlerThread("game");
            t.start();
            game = new Handler(t.getLooper());
        }
        view = new SurfaceView(this);
        view.setFocusable(true);
        view.setFocusableInTouchMode(true);
        view.getHolder().addCallback(this);
        view.setOnApplyWindowInsetsListener((v, insets) -> {
            notches = notches(insets);
            return insets;
        });
        setContentView(view);
        view.requestFocus();
    }

    private static Rect notches(WindowInsets insets) {
        if (Build.VERSION.SDK_INT >= 28) {
            DisplayCutout c = insets.getDisplayCutout();
            if (c != null) return new Rect(c.getSafeInsetLeft(), c.getSafeInsetTop(), c.getSafeInsetRight(), c.getSafeInsetBottom());
        }
        return new Rect();
    }

    // ---- the game's thread ----------------------------------------------------------------------------------------------

    private final Runnable step = this::step;

    private void step() {
        if (!running) return;
        int todo = Game.advance();
        int ms = Game.vibration();
        if (ms > 0) vibrate(ms);
        if ((todo & Game.OPTIONS) != 0) {
            write("options", Game.options());
        }
        if ((todo & (Game.WINDOW | Game.FULL_SCREEN)) != 0) {
            boolean on = (todo & Game.FULL_SCREEN) != 0;
            runOnUiThread(() -> {
                fullScreen = on;
                showBars();
            });
        }
        if ((todo & Game.DRAWN) != 0) {
            draw();
            byte[] saves = Game.saves();
            if (saves != null) write("saves", saves);
        }
        if ((todo & Game.QUIT) != 0) {
            running = false;
            runOnUiThread(() -> {
                finishAndRemoveTask();
                System.exit(0);                     // the game starts anew with the process
            });
            return;
        }
        game.postDelayed(step, Game.waitTime());
    }

    private void draw() {
        if (holder == null) return;
        Rect n = notches;
        Game.draw(holder.getSurface(), width, height, n.left, n.top, n.right, n.bottom);
    }

    /** Runs or pauses the game, depending on whether the player sees it. */
    private void update() {
        boolean run = visible && holder != null;
        if (run && !started) {
            started = true;
            int rate = AudioTrack.getNativeOutputSampleRate(AudioManager.STREAM_MUSIC);
            byte[] options = read("options");
            if (!Game.start(asset(), read("saves"), options, playWidth(), playHeight(), rate)) {
                throw new IllegalStateException("game.data is damaged");
            }
            fullScreen = Game.options()[3] != 0;
            runOnUiThread(this::showBars);
            startSound(rate);
        } else if (run && !running) {
            Game.resume();
        }
        if (!run && running) Game.pause();
        audible = run;
        if (sound != null) synchronized (sound) { sound.notifyAll(); }
        if (run == running) return;
        running = run;
        game.removeCallbacks(step);
        if (run) game.post(step);
    }

    private float playWidth() { return Math.max(1, width - notches.left - notches.right); }
    private float playHeight() { return Math.max(1, height - notches.top - notches.bottom); }

    // ---- sound ----------------------------------------------------------------------------------------------------------

    private static void startSound(int rate) {
        int channels = AudioFormat.CHANNEL_OUT_STEREO, format = AudioFormat.ENCODING_PCM_FLOAT;
        int size = Math.max(AudioTrack.getMinBufferSize(rate, channels, format), rate / 25 * 8);
        AudioFormat f = new AudioFormat.Builder().setSampleRate(rate).setChannelMask(channels).setEncoding(format).build();
        AudioAttributes a = new AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_GAME)
                .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build();
        AudioTrack track = new AudioTrack(a, f, size, AudioTrack.MODE_STREAM, AudioManager.AUDIO_SESSION_ID_GENERATE);
        if (track.getState() != AudioTrack.STATE_INITIALIZED) return;
        sound = new Thread("sound") {
            @Override
            public void run() {
                android.os.Process.setThreadPriority(android.os.Process.THREAD_PRIORITY_URGENT_AUDIO);
                float[] samples = new float[512];
                try {
                    while (true) {
                        if (!audible) {
                            track.pause();
                            synchronized (this) { while (!audible) wait(); }
                        }
                        track.play();
                        while (audible) {
                            Game.render(samples);
                            if (track.write(samples, 0, samples.length, AudioTrack.WRITE_BLOCKING) < 0) return;
                        }
                    }
                } catch (InterruptedException e) {
                    track.release();
                }
            }
        };
        sound.start();
    }

    @SuppressWarnings("deprecation")
    private void vibrate(int ms) {
        ((Vibrator) getSystemService(Context.VIBRATOR_SERVICE)).vibrate(ms);
    }

    // ---- files ----------------------------------------------------------------------------------------------------------

    private byte[] asset() {
        try (InputStream in = getAssets().open("game.data")) {
            return all(in);
        } catch (IOException e) {
            throw new IllegalStateException(e);
        }
    }

    private static byte[] all(InputStream in) throws IOException {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        byte[] part = new byte[65536];
        for (int n; (n = in.read(part)) > 0; ) out.write(part, 0, n);
        return out.toByteArray();
    }

    private byte[] read(String name) {
        try (InputStream in = new FileInputStream(new File(getFilesDir(), name))) {
            return all(in);
        } catch (IOException e) {
            return null;
        }
    }

    private void write(String name, byte[] data) {
        File part = new File(getFilesDir(), name + ".new");
        try (FileOutputStream out = new FileOutputStream(part)) {
            out.write(data);
        } catch (IOException e) {
            android.util.Log.e("ssasr", "could not save", e);
            return;
        }
        part.renameTo(new File(getFilesDir(), name));
    }

    // ---- the main thread ------------------------------------------------------------------------------------------------

    @Override
    protected void onResume() {
        super.onResume();
        showBars();
        game.post(() -> { visible = true; update(); });
    }

    @Override
    protected void onPause() {
        super.onPause();
        game.post(() -> { visible = false; update(); });
    }

    @Override
    public void onWindowFocusChanged(boolean focused) {
        if (focused) showBars();
    }

    /** Hides the bars of the system, or shows them. */
    @SuppressWarnings("deprecation")
    private void showBars() {
        if (Build.VERSION.SDK_INT >= 30) {
            WindowInsetsController c = getWindow().getInsetsController();
            if (c == null) return;
            c.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            if (fullScreen) c.hide(WindowInsets.Type.systemBars()); else c.show(WindowInsets.Type.systemBars());
        } else {
            view.setSystemUiVisibility(!fullScreen ? 0 : View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY | View.SYSTEM_UI_FLAG_FULLSCREEN
                    | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                    | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN);
        }
    }

    @Override
    public void surfaceCreated(SurfaceHolder h) {
    }

    @Override
    public void surfaceChanged(SurfaceHolder h, int format, int w, int hgt) {
        game.post(() -> {
            holder = h;
            width = w;
            height = hgt;
            if (started) Game.resize(playWidth(), playHeight());
            update();
            if (started) draw();
        });
    }

    @Override
    public void surfaceDestroyed(SurfaceHolder h) {
        // The surface must not be used after this method, so wait for the game's thread.
        Object done = new Object();
        boolean[] over = {false};
        game.post(() -> {
            holder = null;
            update();
            synchronized (done) { over[0] = true; done.notifyAll(); }
        });
        synchronized (done) {
            try {
                while (!over[0]) done.wait();
            } catch (InterruptedException e) {
                Thread.currentThread().interrupt();
            }
        }
    }

    // ---- controls -------------------------------------------------------------------------------------------------------

    @Override
    public boolean onTouchEvent(MotionEvent e) {
        int action = e.getActionMasked();
        if (action == MotionEvent.ACTION_MOVE) {
            for (int i = 0; i < e.getPointerCount(); i++) finger(e, i, 2);
        } else if (action == MotionEvent.ACTION_CANCEL) {
            for (int i = 0; i < e.getPointerCount(); i++) finger(e, i, 1);
        } else if (action == MotionEvent.ACTION_DOWN || action == MotionEvent.ACTION_POINTER_DOWN) {
            finger(e, e.getActionIndex(), 0);
        } else if (action == MotionEvent.ACTION_UP || action == MotionEvent.ACTION_POINTER_UP) {
            finger(e, e.getActionIndex(), 1);
        }
        return true;
    }

    private void finger(MotionEvent e, int i, int kind) {
        int id = e.getPointerId(i);
        float x = e.getX(i), y = e.getY(i);
        boolean mouse = e.getToolType(i) == MotionEvent.TOOL_TYPE_MOUSE;
        send(() -> {
            float w = playWidth(), h = playHeight();
            float shape = Math.max(1 / 3f, Math.min(3, w / h)), pw = Math.min(w, h * shape), ph = pw / shape;
            Game.finger(id, (x - notches.left - (w - pw) / 2) / pw, (y - notches.top - (h - ph) / 2) / ph, kind, mouse);
        });
    }

    private static void send(Runnable r) {
        game.post(() -> { if (started) r.run(); });
    }

    @Override
    public boolean dispatchKeyEvent(KeyEvent e) {
        int code = e.getKeyCode();
        boolean down = e.getAction() == KeyEvent.ACTION_DOWN;
        if (code == KeyEvent.KEYCODE_VOLUME_UP || code == KeyEvent.KEYCODE_VOLUME_DOWN || code == KeyEvent.KEYCODE_VOLUME_MUTE) {
            return super.dispatchKeyEvent(e);
        }
        boolean pad = e.isFromSource(InputDevice.SOURCE_GAMEPAD) || e.isFromSource(InputDevice.SOURCE_JOYSTICK);
        // The centre of a remote control.
        if (code == KeyEvent.KEYCODE_DPAD_CENTER) code = KeyEvent.KEYCODE_BUTTON_A;
        for (int i = 0; i < BUTTONS.length; i++) {
            if (code == BUTTONS[i] && (pad || i < 12)) {
                buttons = down ? buttons | 1 << i : buttons & ~(1 << i);
                sendPad();
                return true;
            }
        }
        if (e.isCtrlPressed() || e.isAltPressed() || e.isMetaPressed()) return super.dispatchKeyEvent(e);
        int key = code;
        boolean repeated = e.getRepeatCount() > 0;
        send(() -> Game.key(key, down, repeated));
        return true;
    }

    private float stickX;
    private float stickY;

    @Override
    public boolean onGenericMotionEvent(MotionEvent e) {
        if (!e.isFromSource(InputDevice.SOURCE_JOYSTICK) || e.getActionMasked() != MotionEvent.ACTION_MOVE) return super.onGenericMotionEvent(e);
        stickX = e.getAxisValue(MotionEvent.AXIS_X);
        stickY = e.getAxisValue(MotionEvent.AXIS_Y);
        float hx = e.getAxisValue(MotionEvent.AXIS_HAT_X), hy = e.getAxisValue(MotionEvent.AXIS_HAT_Y);
        float left = Math.max(e.getAxisValue(MotionEvent.AXIS_LTRIGGER), e.getAxisValue(MotionEvent.AXIS_BRAKE));
        float right = Math.max(e.getAxisValue(MotionEvent.AXIS_RTRIGGER), e.getAxisValue(MotionEvent.AXIS_GAS));
        // Many controllers report these as axes, others as buttons, some as both.
        hat = (left > 0.5 ? 1 << 6 : 0) | (right > 0.5 ? 1 << 7 : 0) | (hy < -0.5 ? 1 << 12 : 0) | (hy > 0.5 ? 1 << 13 : 0)
                | (hx < -0.5 ? 1 << 14 : 0) | (hx > 0.5 ? 1 << 15 : 0);
        sendPad();
        return true;
    }

    private void sendPad() {
        int bits = buttons | hat;
        float x = stickX, y = stickY;
        send(() -> Game.pad(0, bits, x, y));
    }
}
