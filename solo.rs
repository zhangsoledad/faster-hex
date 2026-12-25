use std::{hint::black_box as bb,time::Instant};
use faster_hex::hex_decode_vec;
#[inline(never)]
fn timed<const N:usize>(src:&[u8],runs:usize)->f64{
    let start=Instant::now();
    for _ in 0..runs {
        let src=bb(src);
        let raw=if N==0 { src } else { &src[..N] };
        drop(bb(hex_decode_vec(raw).unwrap()));
    }
    start.elapsed().as_secs_f64()*1e9/runs as f64
}
fn main(){
    let mut args=std::env::args().skip(1);
    let rep:usize=args.next().unwrap().parse().unwrap();
    let cases=args.collect::<Vec<_>>();
    for off in 0..cases.len(){
        let i=if rep%2==0{off}else{cases.len()-off-1};
        let key=&cases[(i+rep*7)%cases.len()];
        let n:usize=key[1..].parse().unwrap();
        let raw=vec![0xabu8;n];
        let text=b"Ab".repeat(n);
        assert_eq!(hex_decode_vec(&text).unwrap(),raw);
        let f=match key.as_str(){"k20"=>timed::<40>,"k32"=>timed::<64>,"k64"=>timed::<128>,_=>timed::<0>};
        let runs=(4_000_000/(n+1)).clamp(150,95000);
        f(&text,runs);
        let mut xs=[0.;5];
        for x in &mut xs{*x=f(&text,runs);}
        xs.sort_by(f64::total_cmp);
        println!("{key} {:.6}",xs[2]);
    }
}
