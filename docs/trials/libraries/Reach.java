import java.lang.reflect.*;import java.util.*;import java.util.jar.*;import java.io.*;import java.net.*;
public class Reach{
 static Set<String> why=new HashSet<>();
 static void ty(Type t){
  if(t instanceof Class<?> c){while(c.isArray())c=c.getComponentType();
   if(c==Object.class)why.add("any");else if(c.isInterface()&&c.isAnnotationPresent(FunctionalInterface.class))why.add("function");
   else if(c.getName().startsWith("java.io.")&&(c.getSimpleName().endsWith("Stream")||c.getSimpleName().endsWith("Reader")||c.getSimpleName().endsWith("Writer")))why.add("stream");
   else if(c==Class.class)why.add("class");return;}
  if(t instanceof ParameterizedType p){Class<?> r=(Class<?>)p.getRawType();if(r==Class.class){why.add("class");return;}ty(r);for(Type a:p.getActualTypeArguments())ty(a);return;}
  if(t instanceof WildcardType w){for(Type u:w.getUpperBounds())if(u!=Object.class)ty(u);return;}
  if(t instanceof GenericArrayType g){ty(g.getGenericComponentType());return;}
  why.add("generic");}
 public static void main(String[] a)throws Exception{
  File[] js=new File("jars").listFiles();URL[] us=new URL[js.length];for(int i=0;i<js.length;i++)us[i]=js[i].toURI().toURL();
  var cl=new URLClassLoader(us);int A=0,O=0;
  for(File j:js){int all=0,ok=0,named=0,wants=0,over=0;var w=new TreeMap<String,Integer>();
   try(var jf=new JarFile(j)){for(var e:Collections.list(jf.entries())){String n=e.getName();if(!n.endsWith(".class")||n.contains("internal")||n.startsWith("META-INF")||n.endsWith("-info.class"))continue;
    Class<?> c;try{c=Class.forName(n.replace('/','.').replace(".class",""),false,cl);if(!Modifier.isPublic(c.getModifiers()))continue;
     var ms=new ArrayList<Executable>(List.of(c.getDeclaredConstructors()));ms.addAll(List.of(c.getDeclaredMethods()));var names=new HashSet<String>();
     for(var m:ms){if(!Modifier.isPublic(m.getModifiers())||m.isSynthetic())continue;why.clear();for(var t:m.getGenericParameterTypes())ty(t);if(m instanceof Method q)ty(q.getGenericReturnType());
      all++;if(why.isEmpty())ok++;for(var s:why)w.merge(s,1,Integer::sum);if(!names.add(m.getName()))over++;if(m.getParameterCount()>1){wants++;if(m.getParameters()[0].isNamePresent())named++;}}
    }catch(Throwable x){continue;}}}
   if(all>0)System.out.println(j.getName()+" "+ok+" of "+all+" "+w+" several forms "+over+"; names in the class file "+named+" of "+wants);A+=all;O+=ok;}
  System.out.println(O+" of "+A);}}
