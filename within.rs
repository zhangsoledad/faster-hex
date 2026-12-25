use std::{time::Instant,hint::black_box as bb};
use faster_hex::{hex_decode_vec,hex_decode_vec_with_case,CheckCase,Error};
#[inline] fn reference(src:&[u8])->Result<Vec<u8>,Error>{
    hex_decode_vec_with_case(src,CheckCase::None)
}
#[inline(never)]
fn bench<const NEW:bool>(src:&[u8],n:usize)->f64{
    let start=Instant::now();
    for _ in 0..n{
        let text=bb(src);
        let bytes=if NEW{hex_decode_vec(text)}else{reference(text)};
        drop(bb(bytes.unwrap()));
    }
    start.elapsed().as_secs_f64()*1e9/n as f64
}
fn main(){
    for n in [4usize,8,16,20,31,32,33,48,64,65,80,96,127,128,129,192,256,512,1024,4096,65536]{
        let text=b"0A".repeat(n);
        assert_eq!(reference(&text),hex_decode_vec(&text));
        let it=(2_000_000/(n+1)).clamp(30,60000);
        let _=bench::<true>(&text,it);
        let _=bench::<false>(&text,it);
        let mut d=[0f64;41]; let mut ns=[0f64;41];
        for i in 0..41{
            let mut pair=[0f64;2];
            for k in [0,1,1,0]{
                let idx=k^(i%2);
                pair[idx]+=if idx==1{bench::<true>(&text,it)}else{bench::<false>(&text,it)};
            }
            d[i]=100.0*(pair[1]/pair[0]-1.);
            ns[i]=pair[0]*0.5;
        }
        d.sort_by(f64::total_cmp);
        ns.sort_by(f64::total_cmp);
        println!("WITHIN {} {:.3} {:+.2} {} [{:+.2},{:+.2}]",n,ns[20],d[20],d.iter().filter(|x|**x>0.).count(),d[13],d[27]);
    }
}
