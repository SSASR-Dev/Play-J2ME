package platform;import javax.microedition.lcdui.Image;import java.util.zip.Inflater;
public class Png{static int i(byte[] b,int o){return (b[o]&255)<<24|(b[o+1]&255)<<16|(b[o+2]&255)<<8|b[o+3]&255;}
public static Image decode(byte[] b,int o,int l){int e=o+l,q=o+8,w=0,h=0,bd=0,ct=0;byte[] pl=null,tr=null;java.io.ByteArrayOutputStream z=new java.io.ByteArrayOutputStream();
while(q+8<=e){int n=i(b,q),t=i(b,q+4),d=q+8;if(t==0x49484452){w=i(b,d);h=i(b,d+4);bd=b[d+8];ct=b[d+9];}else if(t==0x504C5445)pl=java.util.Arrays.copyOfRange(b,d,d+n);else if(t==0x74524E53)tr=java.util.Arrays.copyOfRange(b,d,d+n);else if(t==0x49444154)z.write(b,d,n);else if(t==0x49454E44)break;q=d+n+4;}
int ch=ct==2?3:ct==6?4:ct==4?2:1,bpp=Math.max(1,ch*bd/8),st=(w*ch*bd+7)/8;byte[] r=new byte[(st+1)*h];
try{Inflater f=new Inflater();f.setInput(z.toByteArray());int k=0;while(k<r.length){int m=f.inflate(r,k,r.length-k);if(m<=0)break;k+=m;}}catch(Exception x){throw new RuntimeException("png "+x);}
int[] p=new int[w*h];byte[] pr=new byte[st],c=new byte[st];
for(int y=0;y<h;y++){int s=y*(st+1),ft=r[s];for(int x=0;x<st;x++){int a=x>=bpp?c[x-bpp]&255:0,u=pr[x]&255,ul=x>=bpp?pr[x-bpp]&255:0,v=r[s+1+x]&255;
if(ft==1)v+=a;else if(ft==2)v+=u;else if(ft==3)v+=(a+u)/2;else if(ft==4){int pa=Math.abs(u-ul),pb=Math.abs(a-ul),pc=Math.abs(a+u-2*ul);v+=pa<=pb&&pa<=pc?a:pb<=pc?u:ul;}c[x]=(byte)v;}
for(int x=0;x<w;x++){int v;if(ct==3||ct==0){int k=bd==8?c[x]&255:(c[x*bd/8]&255)>>(8-bd-(x*bd)%8)&((1<<bd)-1);if(ct==3){v=(tr!=null&&k<tr.length?(tr[k]&255):255)<<24|(pl[k*3]&255)<<16|(pl[k*3+1]&255)<<8|pl[k*3+2]&255;}else{k=k*255/((1<<bd)-1);v=0xFF000000|k*0x10101;}}
else if(ct==2)v=0xFF000000|(c[x*3]&255)<<16|(c[x*3+1]&255)<<8|c[x*3+2]&255;else if(ct==6)v=(c[x*4+3]&255)<<24|(c[x*4]&255)<<16|(c[x*4+1]&255)<<8|c[x*4+2]&255;else v=(c[x*2+1]&255)<<24|(c[x*2]&255)*0x10101;p[y*w+x]=v;}
byte[] t=pr;pr=c;c=t;}return Image.mk(w,h,p);}}