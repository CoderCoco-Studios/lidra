import java.nio.*; import java.nio.charset.StandardCharsets; import java.io.*;
public class Try {
  static native byte[] call(int what, byte[] in, java.util.function.Function<byte[],Boolean> f) throws Exception;
  static byte[] i(long n){return ByteBuffer.allocate(8).order(ByteOrder.LITTLE_ENDIAN).putLong(n).array();}
  static byte[] cat(byte[]...a){var o=new ByteArrayOutputStream();for(var b:a)o.writeBytes(b);return o.toByteArray();}
  static byte[] s(String t){var b=t.getBytes(StandardCharsets.UTF_8);return cat(i(b.length),b);}
  static byte[] tea(){var l=cat(s("Tea 👍🏽"),s("2.50"),i(3));return cat(i(3),l,l,l);}
  static String total(String c)throws Exception{return new String(call(0,cat(i(1),tea(),i(1),s(c)),null),StandardCharsets.UTF_8);}
  interface T{Object go()throws Exception;}
  public static void main(String[] a)throws Exception{ System.load(new File("libtryjni.so").getAbsolutePath());
    System.out.println(total("TEN")); var own=new IllegalStateException("mine");
    for(T t:new T[]{()->total("👍🏽"),()->call(1,i(1L<<62),null),()->call(3,tea(),b->{throw own;}),()->call(19,tea(),b->{throw own;}),()->call(18,i(9999),null).length,()->call(18,i(10001),null),()->call(19,tea(),b->true).length})
      try{System.out.println("gave "+t.go());}catch(Exception e){System.out.println(e+" "+(e==own));}
    for(int r=0;r<3;r++){long t=System.nanoTime();for(int k=0;k<50000;k++)total("TEN");System.out.println("java total us "+(System.nanoTime()-t)/5e7);} } }
