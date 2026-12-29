import java.lang.annotation.*;import java.util.*;
public class KotlinNotes {
 static int p; static long vi(byte[] b){long r=0;int s=0;while(true){int c=b[p++];r|=(long)(c&127)<<s;s+=7;if(c>=0)return r;}}
 static List<Object[]> f(byte[] b){int keep=p;p=0;List<Object[]> o=new ArrayList<>();while(p<b.length){long k=vi(b);int w=(int)(k&7);Object v;if(w==0)v=vi(b);else if(w==2){int l=(int)vi(b);v=Arrays.copyOfRange(b,p,p+l);p+=l;}else{p+=w==5?4:8;v=null;}o.add(new Object[]{k>>3,v});}p=keep;return o;}
 public static void main(String[] a)throws Exception{ for(String cn:a){
  Class<?> c=Class.forName(cn,false,KotlinNotes.class.getClassLoader()); Annotation m=null; for(Annotation x:c.getAnnotations())if(x.annotationType().getName().equals("kotlin.Metadata"))m=x;
  String[] d1=(String[])m.annotationType().getMethod("d1").invoke(m), d2=(String[])m.annotationType().getMethod("d2").invoke(m);
  System.out.println(cn+" utf8 mode "+(d1[0].charAt(0)==0));
  StringBuilder all=new StringBuilder();for(String s:d1)all.append(s); byte[] b=new byte[all.length()-1];for(int i=0;i<b.length;i++)b[i]=(byte)all.charAt(i+1);
  p=0;int l=(int)vi(b);byte[] st=Arrays.copyOfRange(b,p,p+l);byte[] cls=Arrays.copyOfRange(b,p+l,b.length);
  List<String> names=new ArrayList<>();int d=0;
  for(Object[] r:f(st))if((long)r[0]==1){long range=1;Integer pre=null;String s=null;boolean odd=false;for(Object[] q:f((byte[])r[1])){long k=(long)q[0];if(k==1)range=(long)q[1];else if(k==2){pre=((Long)q[1]).intValue();}else if(k==6)s=new String((byte[])q[1]);else odd=true;}
    for(int i=0;i<range;i++){names.add(pre!=null?"<pre"+pre+">":s!=null?s:(d<d2.length?d2[d]:"?")+(odd?"*":""));d++;}}
  for(Object[] r:f(cls))if((long)r[0]==9||(long)r[0]==8){String n="<init>";StringBuilder ps=new StringBuilder();long vk=(long)r[0]==9?6:2;for(Object[] q:f((byte[])r[1])){if((long)q[0]==2&&(long)r[0]==9)n=names.get(((Long)q[1]).intValue());if((long)q[0]==vk){long fl=0;String pn="";for(Object[] z:f((byte[])q[1])){if((long)z[0]==1)fl=(long)z[1];if((long)z[0]==2)pn=names.get(((Long)z[1]).intValue());}ps.append(pn).append((fl&2)!=0?"=?":"").append(", ");}}
   if(ps.indexOf("=?")>=0)System.out.println("  "+n+"("+ps+")");}
 }}}
