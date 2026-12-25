use std::{time::Instant,hint::black_box as bb};
#[allow(unused_imports)]
use faster_hex::{hex_decode,Error};
#[inline]
fn decode<'a>(src:&[u8],dst:&'a mut[u8])->Result<&'a mut[u8],Error>{
    ROUTE
}
#[inline(never)]
fn timed(src:&[u8],out:&mut [u8],runs:usize)->f64{
    let start=Instant::now();
    for _ in 0..runs {bb(decode(bb(src),bb(&mut *out)).unwrap());}
    start.elapsed().as_secs_f64()*1e9 / runs as f64
}
fn main(){
    let mut args=std::env::args().skip(1);
    let rep:usize=args.next().unwrap().parse().unwrap();
    let cases=args.collect::<Vec<_>>();
    for off in 0..cases.len(){
        let i=if rep%2==0{off}else{cases.len()-off-1};
        let key=&cases[(i+rep*7)%cases.len()];
        let n:usize=key[1..].parse().unwrap();
        let mut raw=vec![0xabu8;n.div_ceil(2)];
        let mut text=faster_hex::hex_string(&raw).into_bytes();
        text.truncate(n);
        if n%2!=0{raw[n/2]=0xa0;}
        let mut out=vec![0xa5u8;n.div_ceil(2)];
        assert_eq!(decode(&text,&mut out).unwrap(),raw);
        let runs=(5_000_000/(n+1)).clamp(100,90000);
        timed(&text,&mut out,runs/2);
        let mut xs=[0.;5];
        for x in &mut xs{*x=timed(&text,&mut out,runs);}
        xs.sort_by(f64::total_cmp);
        println!("{key} {:.6}",xs[2]);
    }
}
