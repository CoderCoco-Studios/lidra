#[no_mangle] pub extern "C" fn room(n:usize)->*mut u8{let mut v=Vec::<u8>::with_capacity(n);let p=v.as_mut_ptr();std::mem::forget(v);p}
fn give(s:String)->u64{let b=s.into_bytes().into_boxed_slice();let n=b.len() as u64;let p=Box::into_raw(b) as *mut u8 as usize as u64;(p<<32)|n}
#[no_mangle] pub unsafe extern "C" fn drop_it(p:*mut u8,n:usize){drop(Vec::from_raw_parts(p,0,n))}
#[no_mangle] pub unsafe extern "C" fn slug_of(p:*const u8,n:usize)->u64{give(slug::slugify(std::str::from_utf8(std::slice::from_raw_parts(p,n)).unwrap()))}
#[no_mangle] pub unsafe extern "C" fn html_of(p:*const u8,n:usize)->u64{let s=std::str::from_utf8(std::slice::from_raw_parts(p,n)).unwrap();let mut o=String::new();pulldown_cmark::html::push_html(&mut o,pulldown_cmark::Parser::new(s));give(o)}
#[no_mangle] pub extern "C" fn panics(n:i32)->i32{if n>0{panic!("on purpose")}n}
