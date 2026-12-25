package platform;import java.util.*;import javax.microedition.lcdui.*;
public class Host{public static int W=800,H=480;public static long now=1000000L;public static Map<String,byte[]> res=new HashMap<>();public static Image fb;static Graphics g;
public static long now(){return now;}
public static java.io.PrintWriter calls;static int callsAt=Integer.getInteger("calls",-1);
/** -Dcalls=frame lists the drawing calls of that picture in <to>/calls.txt, with the methods they came from. */
public static void call(String n,int... a){StringBuilder b=new StringBuilder(n);for(int v:a)b.append(' ').append(v);b.append(" @");StackTraceElement[] t=new Throwable().getStackTrace();for(int i=2;i<Math.min(t.length,6);i++)b.append(' ').append(t[i].getMethodName()).append(':').append(t[i].getLineNumber());calls.println(b);}
public static void begin(int n){if(n==callsAt)try{calls=new java.io.PrintWriter(System.getProperty("to")+"/calls.txt");}catch(java.io.IOException e){throw new RuntimeException(e);}else if(calls!=null){calls.close();calls=null;}}
static Set<String> at=new HashSet<>(Arrays.asList(System.getProperty("dump","").split(",")));
/** -Ddump=frame,frame -Dto=directory saves those pictures. */
public static void dump(int n){if(!at.contains(""+n))return;var b=new java.awt.image.BufferedImage(W,H,1);b.setRGB(0,0,W,H,fb.p,0,W);try{javax.imageio.ImageIO.write(b,"png",new java.io.File(System.getProperty("to"),n+".png"));}catch(java.io.IOException e){throw new RuntimeException(e);}}
public static java.io.InputStream open(String n){byte[] b=res.get(n);return b==null?null:new java.io.ByteArrayInputStream(b);}
public static void init(){fb=Image.createImage(W,H);g=new Graphics(fb);}
public static void frame(int ms){now+=ms;Canvas c=(Canvas)Display.getDisplay(null).getCurrent();c.hostPaint(new Graphics(fb));}
public static Canvas canvas(){return (Canvas)Display.getDisplay(null).getCurrent();}
public static int hash(){int h=0x811c9dc5;for(int v:fb.p){h=(h^v)*0x01000193;}return h;} }