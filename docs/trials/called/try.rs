use std::os::raw::*; use std::panic::*;
#[link(name="pricesa",kind="static")] extern "C"{fn prices_call(w:c_int,i:*const u8,n:i64,o:*mut *mut u8,z:*mut i64,ask:extern "C" fn(*mut c_void,*const u8,i64)->c_int,with:*mut c_void)->c_int;fn prices_free(p:*mut u8);}
struct Asker<'a>{f:&'a mut dyn FnMut(&[u8])->bool,held:Option<Box<dyn std::any::Any+Send>>}
extern "C" fn ask(w:*mut c_void,a:*const u8,n:i64)->c_int{let q=unsafe{&mut *(w as *mut Asker)};let b=unsafe{std::slice::from_raw_parts(a,n as usize)};match catch_unwind(AssertUnwindSafe(||(q.f)(b))){Ok(v)=>v as c_int,Err(e)=>{q.held=Some(e);-1}}}
fn call(w:i32,d:&[u8],f:&mut dyn FnMut(&[u8])->bool)->Result<Vec<u8>,String>{let mut q=Asker{f,held:None};let(mut o,mut z)=(std::ptr::null_mut(),0);let st=unsafe{prices_call(w,d.as_ptr(),d.len() as i64,&mut o,&mut z,ask,&mut q as *mut _ as *mut c_void)};if st==3{resume_unwind(q.held.take().unwrap())}let r=unsafe{std::slice::from_raw_parts(o,z as usize)}.to_vec();unsafe{prices_free(o)};match st{0=>Ok(r),1=>Err("NoSuchCode".into()),_=>panic!("{}",String::from_utf8_lossy(&r))}}
fn i(n:i64)->Vec<u8>{n.to_le_bytes().to_vec()} fn s(t:&str)->Vec<u8>{[i(t.len() as i64),t.as_bytes().to_vec()].concat()}
fn tea()->Vec<u8>{let l=[s("Tea 👍🏽"),s("2.50"),i(3)].concat();[i(3),l.clone(),l.clone(),l].concat()}
fn total(c:&str)->Result<Vec<u8>,String>{call(0,&[i(1),tea(),i(1),s(c)].concat(),&mut|_|true)}
fn main(){println!("{:?} {:?}",String::from_utf8(total("TEN").unwrap()),total("x"));
for f in [(1,i(1<<62)),(3,tea()),(19,tea()),(18,i(10001))]{let r=catch_unwind(||call(f.0,&f.1,&mut|_|panic!("mine")));println!("caught {:?}",r.unwrap_err().downcast_ref::<&str>());}
let t=std::time::Instant::now();for _ in 0..100000{total("TEN").unwrap();}println!("rust total us {}",t.elapsed().as_secs_f64()*10.0);}
