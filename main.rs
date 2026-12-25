use faster_hex::{hex_decode_vec,hex_decode_vec_with_case,hex_decode_append,hex_decode_array,hex_decode,CheckCase as Case,Error};
use std::{hint::black_box as bb,time::Instant};
#[cfg(feature="json")]
use serde::Deserialize;
#[cfg(feature="json")]
#[derive(Deserialize)]
struct Record(#[serde(with="faster_hex")] Vec<u8>);
#[cfg(feature="json")]
#[derive(Deserialize)]
struct Array(#[serde(with="faster_hex::array")] [u8;32]);
#[inline(never)]
fn timed<const K:u8>(src:&[u8],out:&mut Vec<u8>,runs:usize)->f64{
    let then=Instant::now();
    for _ in 0..runs {
        let text=bb(src);
        match K {
            0=>drop(bb(hex_decode_vec(text).unwrap())),
            1=>drop(bb(hex_decode_vec(text))),
            2=>drop(bb(hex_decode_vec_with_case(text,Case::Lower).unwrap())),
            3=>drop(bb(hex_decode_vec_with_case(text,bb(Case::None)).unwrap())),
            4=>{out.clear();bb(hex_decode_append(text,bb(out)).unwrap());},
            5=>{bb(hex_decode_array::<32>(text).unwrap());},
            6=>{bb(hex_decode(text,bb(&mut **out)).unwrap());},
            #[cfg(feature="json")]
            7=>drop(bb(serde_json::from_slice::<Record>(text).unwrap().0)),
            #[cfg(feature="json")]
            8=>{bb(serde_json::from_slice::<Array>(text).unwrap().0);},
            _=>unreachable!(),
        }
    }
    then.elapsed().as_secs_f64()*1e9/runs as f64
}
fn main(){
    let mut args=std::env::args().skip(1);
    let rep:usize=args.next().unwrap().parse().unwrap();
    let cases=args.collect::<Vec<_>>();
    for offset in 0..cases.len(){
        let i=if rep%2==0{offset}else{cases.len()-offset-1};
        let key=&cases[(i+rep*7)%cases.len()];
        let (kind,n)=key.split_at(1);
        let n:usize=n.parse().unwrap();
        let bytes:Vec<_>=(0..n).map(|i|(i*137+173) as u8).collect();
        let mut text=faster_hex::hex_string(&bytes).into_bytes();
        if kind!="l"{for x in text.iter_mut().step_by(3){x.make_ascii_uppercase();}}
        let mut out=vec![0u8;n];
        #[allow(unused_mut)]
        let mut runs=(1_000_000/(n+1)).clamp(24,20000);
        let f=match kind{
            "v"=>{assert_eq!(hex_decode_vec(&text).unwrap(),bytes);timed::<0>},
            "f"|"m"|"t"=>{
                let idx=match kind{"f"=>0,"m"=>n,_=>n*2-1};
                text[idx]=b'!';
                assert!(matches!(hex_decode_vec(&text),Err(Error::InvalidChar{index,byte:b'!',..}) if index==idx));
                timed::<1>
            }
            "l"=>{assert_eq!(hex_decode_vec_with_case(&text,Case::Lower).unwrap(),bytes);timed::<2>},
            "n"=>timed::<3>, "p"=>timed::<4>, "a"=>timed::<5>, "d"=>timed::<6>,
            #[cfg(feature="json")]
            "j"|"e"|"b"|"c"=>{
                let mut s=String::from_utf8(text).unwrap();
                if kind=="e" || kind=="c"{s.replace_range(0..1,"\\u0041");}
                text=format!(r#""0x{s}""#).into_bytes();
                runs=(200_000/(n+1)).clamp(10,4900);
                if kind=="b" || kind=="c" {assert_eq!(serde_json::from_slice::<Array>(&text).unwrap().0.as_slice(),bytes);timed::<8>}
                else{assert_eq!(serde_json::from_slice::<Record>(&text).unwrap().0,bytes);timed::<7>}
            }
            _=>unreachable!(),
        };
        f(&text,&mut out,runs/3+1);
        let mut xs=[0.;3];
        for x in &mut xs{*x=f(&text,&mut out,runs);}
        xs.sort_by(f64::total_cmp);
        println!("{key} {:.6}",xs[1]);
    }
}
