package javax.microedition.lcdui;
public class Image{public final int w,h;public final int[] p;public final boolean mutable;
Image(int w,int h,int[] p,boolean m){this.w=w;this.h=h;this.p=p;mutable=m;}
public static Image createImage(int w,int h){int[] p=new int[w*h];java.util.Arrays.fill(p,0xFFFFFFFF);return new Image(w,h,p,true);}
public static Image createImage(byte[] b,int o,int l){return platform.Png.decode(b,o,l);}
public static Image mk(int w,int h,int[] p){return new Image(w,h,p,false);}
public static Image createImage(Image s,int x,int y,int w,int h,int t){boolean r=t>=4;Image d=new Image(r?h:w,r?w:h,new int[w*h],false);new Graphics(d).region(s,x,y,w,h,t,0,0,true);return d;}
public static Image createRGBImage(int[] a,int w,int h,boolean alpha){int[] p=new int[w*h];for(int i=0;i<p.length;i++)p[i]=alpha?a[i]:a[i]|0xFF000000;return new Image(w,h,p,false);}
public Graphics getGraphics(){return new Graphics(this);} public int getWidth(){return w;} public int getHeight(){return h;}
public void getRGB(int[] d,int o,int s,int x,int y,int w,int h){for(int j=0;j<h;j++)System.arraycopy(p,(y+j)*this.w+x,d,o+j*s,w);} }