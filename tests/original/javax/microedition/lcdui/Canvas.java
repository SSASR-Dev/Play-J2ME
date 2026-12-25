package javax.microedition.lcdui;
public abstract class Canvas extends Displayable{
protected abstract void paint(Graphics g);
public void repaint(){} public void serviceRepaints(){} public void setFullScreenMode(boolean b){} public void setCommandListener(CommandListener l){} public void addCommand(Command c){}
protected void keyPressed(int k){} protected void keyReleased(int k){}
protected void pointerPressed(int x,int y){} protected void pointerReleased(int x,int y){} protected void pointerDragged(int x,int y){}
protected void showNotify(){} protected void hideNotify(){} protected void sizeChanged(int w,int h){}
public void hostPaint(Graphics g){paint(g);} public void hostKey(int k,boolean d){if(d)keyPressed(k);else keyReleased(k);}
public void hostPointer(int x,int y,int t){if(t==0)pointerPressed(x,y);else if(t==1)pointerReleased(x,y);else pointerDragged(x,y);} }