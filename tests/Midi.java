import javax.sound.midi.*; import javax.sound.sampled.*; import java.io.*; import java.util.*;
/** Renders MIDI files with the synthesiser of OpenJDK: Midi soundfont.sf2 file.mid... writes file.s16; see midi.py. */
public class Midi { public static void main(String[] a) throws Exception {
 for (String f : Arrays.copyOfRange(a,1,a.length)) {
  com.sun.media.sound.SoftSynthesizer s=new com.sun.media.sound.SoftSynthesizer();
  AudioFormat fm=new AudioFormat(44100,16,2,true,false);
  AudioInputStream in=s.openStream(fm,new HashMap<>());
  Soundbank b=MidiSystem.getSoundbank(new File(a[0])); s.unloadAllInstruments(s.getDefaultSoundbank()); s.loadAllInstruments(b);
  Sequence q=MidiSystem.getSequence(new File(f)); Receiver r=s.getReceiver();
  List<MidiEvent> ev=new ArrayList<>(); for(Track t:q.getTracks()) for(int i=0;i<t.size();i++) ev.add(t.get(i));
  ev.sort(Comparator.comparingLong(MidiEvent::getTick)); double us=0; long tick=0; double tempo=500000;
  for(MidiEvent e:ev){us+=(e.getTick()-tick)*tempo/q.getResolution();tick=e.getTick();byte[] m=e.getMessage().getMessage(); if((m[0]&255)==0xff){if(m[1]==0x51)tempo=((m[3]&255)<<16)|((m[4]&255)<<8)|(m[5]&255);} else r.send(e.getMessage(),(long)us);}
  byte[] o=new byte[(int)(us/1e6*44100+44100)*4]; int p=0; while(p<o.length){int k=in.read(o,p,o.length-p); if(k<0)break;p+=k;}
  Files.write(f,o); s.close(); 
 } }
 static class Files{static void write(String f,byte[] o)throws Exception{try(FileOutputStream w=new FileOutputStream(f.replace(".mid",".s16"))){w.write(o);}}}
}
