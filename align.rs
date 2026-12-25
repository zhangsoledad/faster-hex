use std::{hint::black_box as bb,time::Instant};
fn main(){
 let t=b"ab".repeat(20);
 for count in 0..16 {
    let mut keep: Vec<_>=(0..count).map(|_| Vec::<u8>::with_capacity(20)).collect();
    let mut v = faster_hex::hex_decode_vec(&t).unwrap();
    let lo=v.as_ptr() as usize % 64;
    drop(v);
    let mut scores=[0.;13];
    for s in &mut scores {
        let start=Instant::now();
        for _ in 0..60000 {drop(bb(faster_hex::hex_decode_vec(bb(&t)).unwrap()));}
        *s=start.elapsed().as_secs_f64()*1e9/60000.;
    }
    scores.sort_by(f64::total_cmp);
    v=faster_hex::hex_decode_vec(&t).unwrap();
    println!("OFFSET {} {} {} {:.2}",count,lo,v.as_ptr() as usize%64,scores[6]);
    keep.push(v);
    bb(&keep);
 }
}
