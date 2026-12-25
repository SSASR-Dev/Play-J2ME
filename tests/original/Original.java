import java.lang.reflect.Field;
import java.nio.file.*;
import java.util.*;
import java.util.zip.*;
import jdk.internal.org.objectweb.asm.*;
import platform.Host;

/**
 * Runs an input script on the original, untouched classes of a game JAR: Original game.jar script log [screenshots]
 * Clock, threads and resources are redirected to the harness and the advertising module is emptied; everything else is the
 * bytecode that shipped.
 */
public class Original extends ClassLoader implements Opcodes {
    final Map<String, byte[]> classes = new HashMap<>();
    final String ads;

    Original(String ads) {
        super(Original.class.getClassLoader());
        this.ads = ads;
    }

    @Override
    protected Class<?> loadClass(String n, boolean resolve) throws ClassNotFoundException {
        Class<?> c = findLoadedClass(n);
        if (c != null) return c;
        byte[] b = classes.get(n);
        if (b == null) return super.loadClass(n, resolve);
        ClassReader r = new ClassReader(b);
        ClassWriter w = new ClassWriter(0);
        r.accept(new ClassVisitor(ASM8, w) {
            @Override
            public MethodVisitor visitMethod(int access, String name, String d, String s, String[] e) {
                MethodVisitor m = super.visitMethod(access, name, d, s, e);
                if (n.equals(ads) && (access & ACC_STATIC) != 0 && (access & ACC_PRIVATE) == 0 && !name.equals("<clinit>")) {
                    // Nothing to show, and closes at once.
                    m.visitCode();
                    Type t = Type.getReturnType(d);
                    if (t.getSort() == Type.VOID) m.visitInsn(RETURN);
                    else if (t.getSort() >= Type.ARRAY) { m.visitInsn(ACONST_NULL); m.visitInsn(ARETURN); }
                    else { m.visitInsn(d.equals("(I)Z") ? ICONST_1 : ICONST_0); m.visitInsn(IRETURN); }
                    m.visitMaxs(1, 8);
                    m.visitEnd();
                    return null;
                }
                return new MethodVisitor(ASM8, m) {
                    @Override
                    public void visitMethodInsn(int op, String owner, String name, String d, boolean itf) {
                        String k = owner + "." + name;
                        if (k.equals("java/lang/System.currentTimeMillis")) super.visitMethodInsn(INVOKESTATIC, "platform/Host", "now", "()J", false);
                        else if (k.equals("java/lang/Thread.sleep")) super.visitInsn(POP2);
                        else if (k.equals("java/lang/Thread.start")) super.visitInsn(POP);
                        else if (k.equals("java/lang/Thread.yield") || k.equals("java/lang/System.gc")) super.visitInsn(NOP);
                        else if (k.equals("java/lang/Class.getResourceAsStream"))
                            super.visitMethodInsn(INVOKESTATIC, "Original", "open", "(Ljava/lang/Class;Ljava/lang/String;)Ljava/io/InputStream;", false);
                        else super.visitMethodInsn(op, owner, name, d, itf);
                    }
                };
            }
        }, 0);
        b = w.toByteArray();
        return defineClass(n, b, 0, b.length);
    }

    public static java.io.InputStream open(Class<?> c, String n) {
        return Host.open(n);
    }

    static Field field(Class<?> c, String name, Class<?> type) throws Exception {
        for (Field f : c.getDeclaredFields())
            if (f.getName().equals(name) && f.getType() == type) {
                f.setAccessible(true);
                return f;
            }
        throw new NoSuchFieldException(c + " " + name);
    }

    static final StringBuilder log = new StringBuilder();
    static int n = 0, dt = 83;
    static Field state, loop, resumed;
    static javax.microedition.lcdui.Canvas game;

    static void run(int count) throws Exception {
        while (count-- > 0 && loop.getInt(null) >= 0) {
            Host.now += dt;
            Host.begin(n + 1);
            game.hostPaint(new javax.microedition.lcdui.Graphics(Host.fb));
            resumed.setBoolean(null, false);
            log.append(++n + " " + state.get(null) + " " + loop.getInt(null) + " " + Integer.toHexString(Host.hash()) + "\n");
            Host.dump(n);
        }
    }

    public static void main(String[] a) throws Exception {
        Original l = new Original("u");
        try (ZipFile z = new ZipFile(a[0])) {
            for (ZipEntry e : Collections.list(z.entries())) {
                byte[] b = z.getInputStream(e).readAllBytes();
                if (e.getName().endsWith(".class")) l.classes.put(e.getName().replace(".class", ""), b);
                else if (!e.isDirectory()) Host.res.put("/" + e.getName(), b);
            }
        }
        Host.init();
        Class<?> engine = l.loadClass("o"), main = l.loadClass("h");
        state = field(main, "b", int.class);
        loop = field(engine, "a_", int.class);
        resumed = field(engine, "i", boolean.class);
        javax.microedition.midlet.MIDlet m = (javax.microedition.midlet.MIDlet) l.loadClass("GloftSORA").getDeclaredConstructor().newInstance();
        m.hostStart();
        field(engine, "a", boolean.class).setBoolean(null, false);     // GameEngine.run does this
        game = javax.microedition.lcdui.Display.getDisplay(null).getCurrent() instanceof javax.microedition.lcdui.Canvas c ? c : null;
        for (String line : Files.readAllLines(Path.of(a[1]))) {
            String[] s = line.split("#")[0].trim().split("\\s+");
            int[] v = new int[Math.max(3, s.length)];
            for (int i = 1; i < s.length; i++) if (s[i].matches("-?\\d+")) v[i] = Integer.parseInt(s[i]);
            switch (s[0]) {
                case "" -> { }
                case "dt" -> dt = v[1];
                case "frames" -> run(v[1]);
                case "key" -> { game.hostKey(v[1], true); run(1); game.hostKey(v[1], false); run(1); }
                case "down" -> game.hostKey(v[1], true);
                case "up" -> game.hostKey(v[1], false);
                case "hold" -> { game.hostKey(v[1], true); run(v[2]); game.hostKey(v[1], false); }
                case "tap" -> { game.hostPointer(v[1], v[2], 0); run(1); game.hostPointer(v[1], v[2], 1); run(1); }
                case "press" -> game.hostPointer(v[1], v[2], 0);
                case "drag" -> game.hostPointer(v[1], v[2], 2);
                case "release" -> game.hostPointer(v[1], v[2], 1);
                case "shot" -> {
                    if (a.length > 3) {
                        var b = new java.awt.image.BufferedImage(Host.W, Host.H, 1);
                        b.setRGB(0, 0, Host.W, Host.H, Host.fb.p, 0, Host.W);
                        javax.imageio.ImageIO.write(b, "png", new java.io.File(a[3], s[1] + ".png"));
                    }
                }
                default -> throw new RuntimeException(line);
            }
        }
        Files.writeString(Path.of(a[2]), log.toString());
        System.out.println(n + " frames, state " + state.get(null) + ", loop " + loop.getInt(null));
    }
}
