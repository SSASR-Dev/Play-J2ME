package javax.microedition.lcdui;
public class Display{static Display d=new Display();Displayable c;
public static Display getDisplay(javax.microedition.midlet.MIDlet m){return d;} public Displayable getCurrent(){return c;} public void setCurrent(Displayable x){c=x;}
public void callSerially(Runnable r){} public boolean vibrate(int i){return true;} public boolean flashBacklight(int i){return true;} }