use std::time::Instant;
use operation_heuristic::{init,search,result_depth,result_nodes,result_tt_hits,result_value};
const CASES:[&str;7]=["1000000000000001","1234000010000010","0000234501262367","f000123402343456","fedcba9876541100","fedcba0098765432","eeddcba987654300"];
fn main(){
    let t=Instant::now();init();println!("Native init {:.3} ms",t.elapsed().as_secs_f64()*1000.);
    for h in CASES {
        let mut r=[0u32;4];
        for (i,c) in h.chars().enumerate(){r[i/4]|=c.to_digit(16).unwrap()<<(i%4*5);}
        search(r[0],r[1],r[2],r[3],500_000);
        let mut times=[0.;9];
        for t in &mut times {
            let now=Instant::now();
            search(r[0],r[1],r[2],r[3],500_000);
            *t=now.elapsed().as_secs_f64()*1000.;
        }
        times.sort_by(|a,b|a.partial_cmp(b).unwrap());
        let dir=search(r[0],r[1],r[2],r[3],500_000);
        println!("{h} native_ms={:.6} dir={dir} depth={} nodes={} hits={} value={:.17}",times[4],result_depth(),result_nodes(),result_tt_hits(),result_value());
    }
}
