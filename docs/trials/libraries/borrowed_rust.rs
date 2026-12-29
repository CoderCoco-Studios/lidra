use std::{any::Any,rc::Rc};
// A held value and what it borrows from. Fields drop in order: the value first.
struct Held{it:Box<dyn Any>,_from:Vec<Rc<dyn Any>>}

#[test] fn borrows(){
 let r=Rc::new(regex::Regex::new("b+").unwrap()); let t:Rc<String>=Rc::new("aabbcc".into());
 let rr:&'static regex::Regex=unsafe{&*Rc::as_ptr(&r)}; let tt:&'static str=unsafe{&*(t.as_str() as *const str)};
 let m:Option<regex::Match<'static>>=rr.find(tt);
 let h=Held{it:Box::new(m.unwrap()),_from:vec![r.clone(),t.clone()]};
 drop(r);drop(t);
 assert_eq!(h.it.downcast_ref::<regex::Match<'static>>().unwrap().as_str(),"bb");
 let r=regex::Regex::new(",").unwrap(); let v:Vec<String>=r.split("a,b").map(|s|s.to_string()).collect(); assert_eq!(v.len(),2);
 let caught=std::panic::catch_unwind(||rust_decimal::Decimal::ONE/rust_decimal::Decimal::ZERO); assert!(caught.is_err());
 use std::str::FromStr; let e=semver::Version::from_str("x").unwrap_err(); println!("{e} | {e:?}");
}
