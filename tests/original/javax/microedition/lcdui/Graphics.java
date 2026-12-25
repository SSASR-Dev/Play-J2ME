package javax.microedition.lcdui;
public class Graphics{final Image d;int tx,ty,c=0xFF000000,cx,cy,cx2,cy2;Font f=Font.f;
public Graphics(Image d){this.d=d;cx2=d.w;cy2=d.h;}
public void translate(int x,int y){tx+=x;ty+=y;} public int getTranslateX(){return tx;} public int getTranslateY(){return ty;}
public void setClip(int x,int y,int w,int h){if(platform.Host.calls!=null)platform.Host.call("setClip",x,y,w,h);x+=tx;y+=ty;cx=Math.max(0,x);cy=Math.max(0,y);cx2=Math.min(d.w,x+w);cy2=Math.min(d.h,y+h);}
public void clipRect(int x,int y,int w,int h){x+=tx;y+=ty;cx=Math.max(cx,x);cy=Math.max(cy,y);cx2=Math.min(cx2,x+w);cy2=Math.min(cy2,y+h);}
public int getClipX(){return cx-tx;} public int getClipY(){return cy-ty;} public int getClipWidth(){return Math.max(0,cx2-cx);} public int getClipHeight(){return Math.max(0,cy2-cy);}
public void setColor(int v){if(platform.Host.calls!=null)platform.Host.call("setColor",v);c=v|0xFF000000;} public int getColor(){return c&0xFFFFFF;} public int getDisplayColor(int v){return v&0xFFFFFF;}
public void setFont(Font f){} public Font getFont(){return f;} public void drawString(String s,int x,int y,int a){}
void px(int x,int y){if(x>=cx&&x<cx2&&y>=cy&&y<cy2)d.p[y*d.w+x]=c;}
void span(int x1,int x2,int y){if(y<cy||y>=cy2)return;if(x1<cx)x1=cx;if(x2>cx2)x2=cx2;for(int i=y*d.w+x1,e=y*d.w+x2;i<e;i++)d.p[i]=c;}
public void fillRect(int x,int y,int w,int h){if(platform.Host.calls!=null)platform.Host.call("fillRect",x,y,w,h);x+=tx;y+=ty;for(int j=Math.max(y,cy),e=Math.min(y+h,cy2);j<e;j++)span(x,x+w,j);}
public void drawRect(int x,int y,int w,int h){drawLine(x,y,x+w,y);drawLine(x,y+h,x+w,y+h);drawLine(x,y,x,y+h);drawLine(x+w,y,x+w,y+h);}
public void drawLine(int x,int y,int x2,int y2){if(platform.Host.calls!=null)platform.Host.call("drawLine",x,y,x2,y2);x+=tx;x2+=tx;y+=ty;y2+=ty;int dx=Math.abs(x2-x),dy=-Math.abs(y2-y),sx=x<x2?1:-1,sy=y<y2?1:-1,e=dx+dy;for(int n=0;n<20000;n++){px(x,y);if(x==x2&&y==y2)return;int e2=2*e;if(e2>=dy){e+=dy;x+=sx;}if(e2<=dx){e+=dx;y+=sy;}}}
public void fillTriangle(int x1,int y1,int x2,int y2,int x3,int y3){if(platform.Host.calls!=null)platform.Host.call("fillTriangle",x1,y1,x2,y2,x3,y3);x1+=tx;x2+=tx;x3+=tx;y1+=ty;y2+=ty;y3+=ty;int t;
if(y1>y2){t=y1;y1=y2;y2=t;t=x1;x1=x2;x2=t;} if(y2>y3){t=y2;y2=y3;y3=t;t=x2;x2=x3;x3=t;} if(y1>y2){t=y1;y1=y2;y2=t;t=x1;x1=x2;x2=t;}
if(y1==y3){span(Math.min(x1,Math.min(x2,x3)),Math.max(x1,Math.max(x2,x3))+1,y1);return;}
for(int y=Math.max(y1,cy);y<=y3&&y<cy2;y++){int a=x1+(int)((long)(x3-x1)*(y-y1)/(y3-y1)),b=y<y2?x1+(int)((long)(x2-x1)*(y-y1)/(y2-y1)):y3==y2?x2:x2+(int)((long)(x3-x2)*(y-y2)/(y3-y2));span(Math.min(a,b),Math.max(a,b)+1,y);}}
public void drawArc(int x,int y,int w,int h,int a,int b){System.err.println("ARC");} public void fillArc(int x,int y,int w,int h,int a,int b){System.err.println("ARC");fillRect(x,y,w,h);}
static int blend(int s,int d){int a=s>>>24;if(a==255)return s;if(a==0)return d;int n=255-a;return 0xFF000000|(((s>>16&255)*a+(d>>16&255)*n)/255<<16)|(((s>>8&255)*a+(d>>8&255)*n)/255<<8)|(((s&255)*a+(d&255)*n)/255);}
public void drawImage(Image i,int x,int y,int a){if(platform.Host.calls!=null)platform.Host.call("drawImage",i.w,i.h,x,y,a);if((a&1)!=0)x-=i.w/2;if((a&8)!=0)x-=i.w;if((a&2)!=0)y-=i.h/2;if((a&32)!=0)y-=i.h;region(i,0,0,i.w,i.h,0,x+tx,y+ty,false);}
public void drawRegion(Image i,int sx,int sy,int w,int h,int t,int x,int y,int a){if(platform.Host.calls!=null)platform.Host.call("drawRegion",sx,sy,w,h,t,x,y,a);int dw=t>=4?h:w,dh=t>=4?w:h;if((a&1)!=0)x-=dw/2;if((a&8)!=0)x-=dw;if((a&2)!=0)y-=dh/2;if((a&32)!=0)y-=dh;region(i,sx,sy,w,h,t,x+tx,y+ty,false);}
void region(Image i,int sx,int sy,int w,int h,int t,int x,int y,boolean raw){int dw=t>=4?h:w,dh=t>=4?w:h;
for(int v=Math.max(0,cy-y);v<dh&&y+v<cy2;v++)for(int u=Math.max(0,cx-x);u<dw&&x+u<cx2;u++){int a,b;
switch(t){case 2:a=w-1-u;b=v;break;case 1:a=u;b=h-1-v;break;case 3:a=w-1-u;b=h-1-v;break;case 5:a=v;b=h-1-u;break;case 6:a=w-1-v;b=u;break;case 4:a=v;b=u;break;case 7:a=w-1-v;b=h-1-u;break;default:a=u;b=v;}
int s=i.p[(sy+b)*i.w+sx+a],q=(y+v)*d.w+x+u;d.p[q]=raw?s:blend(s,d.p[q]);}}
public void drawRGB(int[] r,int o,int st,int x,int y,int w,int h,boolean al){if(platform.Host.calls!=null)platform.Host.call("drawRGB",o,st,x,y,w,h);x+=tx;y+=ty;for(int v=Math.max(0,cy-y);v<h&&y+v<cy2;v++)for(int u=Math.max(0,cx-x);u<w&&x+u<cx2;u++){int s=r[o+v*st+u],q=(y+v)*d.w+x+u;d.p[q]=al?blend(s,d.p[q]):s|0xFF000000;}}
}