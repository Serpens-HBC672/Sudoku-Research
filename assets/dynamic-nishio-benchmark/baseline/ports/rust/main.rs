// Fixed-workload Dynamic Nishio port of Sudoku-Research legacy JS oracle.
// No answer access in search; row-major first-match and stable MRV nested order.
use std::io::{BufWriter, Write};
use std::time::Instant;

type Mask = u32;
type Grid = [u8; 81];
type Masks = [Mask; 81];
type Fact = (usize, u8);
const FULL: Mask = 0x1ff;
const LIMIT: usize = 6790;
const PUZZLE: &str = "000000012000000003002300400001800005060070800000009000008500000900040500470006000";

fn bit(d: u8) -> Mask { 1 << (d - 1) }
fn pop(mut m: Mask) -> usize {
    let mut n = 0; while m != 0 { n += (m & 1) as usize; m >>= 1; } n
}
fn digits(m: Mask) -> impl Iterator<Item = u8> { (1..=9).filter(move |&d| m & bit(d) != 0) }
fn box_idx(i: usize) -> usize { i / 27 * 3 + i % 9 / 3 }
fn unit_idx(t: usize, i: usize) -> usize {
    match t { 0 => i / 9, 1 => i % 9, _ => box_idx(i) }
}
fn unit_pos(t: usize, i: usize) -> usize {
    match t { 0 => i % 9, 1 => i / 9, _ => i / 9 % 3 * 3 + i % 3 }
}
fn unit_cells(t: usize, k: usize) -> [usize; 9] {
    std::array::from_fn(|p| match t { 0 => k * 9 + p, 1 => p * 9 + k, _ => k / 3 * 27 + k % 3 * 3 + p / 3 * 9 + p % 3 })
}
fn peers() -> [[usize; 20]; 81] {
    std::array::from_fn(|i| {
        let mut a=[0;20]; let mut n=0; let mut seen=[false;81]; seen[i]=true;
        // same peer order as JS (row,column,box: actual membership only matters)
        for t in 0..3 {
            for j in unit_cells(t, unit_idx(t,i)) {
                if !seen[j] { seen[j]=true; a[n]=j; n+=1; }
            }
        }
        assert_eq!(n,20); a
    })
}
fn raw_masks(g: &Grid) -> Masks {
    std::array::from_fn(|i| {
        if g[i] != 0 { return 0; }
        let mut used=0;
        for t in 0..3 { for j in unit_cells(t,unit_idx(t,i)) { if g[j]!=0 { used |=bit(g[j]); } } }
        FULL & !used
    })
}
#[derive(Clone, Debug)]
enum Action { Fill(Fact), Eliminate(Vec<Fact>) }
fn elim(a: Vec<Fact>) -> Option<Action> { if a.is_empty() {None} else {Some(Action::Eliminate(a))} }
fn naked(g: &Grid,m: &Masks) -> Option<Action> {
    for i in 0..81 {
        if g[i]==0 && m[i]!=0 && m[i]&(m[i]-1)==0 {
            return Some(Action::Fill((i,(32-m[i].leading_zeros()) as u8)));
        }
    }
    None
}
fn hidden(g: &Grid,m: &Masks) -> Option<Action> {
    for t in 0..3 { for k in 0..9 {
        let cells=unit_cells(t,k);
        let mut present=[false;10];
        for i in cells {if g[i]!=0 { present[g[i] as usize]=true; }}
        for d in 1..=9 {
            if present[d as usize] { continue; }
            let mut spot=0; let mut n=0;
            for i in cells {if g[i]==0 && m[i]&bit(d)!=0 {n+=1; if n>1 {break;} spot=i; }}
            if n==1 { return Some(Action::Fill((spot,d))); }
        }
    }}
    None
}
fn locked(g: &Grid,m: &Masks) -> Option<Action> {
    for b in 0..9 { for d in 1..=9 {
        let spots:Vec<_>=unit_cells(2,b).into_iter().filter(|&i|g[i]==0&&m[i]&bit(d)!=0).collect();
        if spots.len()<2 {continue;}
        for t in 0..2 {
            let k=unit_idx(t,spots[0]);
            if spots.iter().all(|&i|unit_idx(t,i)==k) {
                let a:Vec<_>=unit_cells(t,k).into_iter().filter(|&i|box_idx(i)!=b&&g[i]==0&&m[i]&bit(d)!=0).map(|i|(i,d)).collect();
                if let Some(a)=elim(a) { return Some(a); }
            }
        }
    }}
    for t in 0..2 { for k in 0..9 { for d in 1..=9 {
        let spots:Vec<_>=unit_cells(t,k).into_iter().filter(|&i|g[i]==0&&m[i]&bit(d)!=0).collect();
        if spots.len()<2 {continue;}
        let b=box_idx(spots[0]);
        if spots.iter().all(|&i|box_idx(i)==b) {
            let a=unit_cells(2,b).into_iter().filter(|&i|unit_idx(t,i)!=k&&g[i]==0&&m[i]&bit(d)!=0).map(|i|(i,d)).collect();
            if let Some(a)=elim(a) {return Some(a);}
        }
    }}}
    None
}
fn combinations(n: usize,k: usize) -> Vec<Vec<usize>> {
    fn rec(n:usize,k:usize,start:usize,chosen:&mut Vec<usize>,out:&mut Vec<Vec<usize>>) {
        if chosen.len()==k {out.push(chosen.clone()); return;}
        for i in start..n {chosen.push(i);rec(n,k,i+1,chosen,out);chosen.pop();}
    }
    let mut out=Vec::new(); rec(n,k,0,&mut Vec::new(),&mut out);out
}
fn naked_subset(g:&Grid,m:&Masks,k:usize)->Option<Action>{
    for t in 0..3 {for u in 0..9{
        let cells=unit_cells(t,u);
        let cand:Vec<_>=cells.into_iter().filter(|&i|g[i]==0&&pop(m[i])>=2&&pop(m[i])<=k).collect();
        if cand.len()<k {continue;}
        for combo in combinations(cand.len(),k) {
            let mut union=0; for &j in &combo {union|=m[cand[j]];}
            if pop(union)!=k {continue;}
            let mut a=Vec::new();
            for i in cells {
                if g[i]!=0||combo.iter().any(|&j|cand[j]==i) {continue;}
                for d in digits(m[i]&union) {a.push((i,d));}
            }
            if let Some(a)=elim(a) {return Some(a);}
        }
    }}
    None
}
fn hidden_subset(g:&Grid,m:&Masks,k:usize)->Option<Action>{
    for t in 0..3 { for u in 0..9 {
        let cells=unit_cells(t,u);let mut present=[false;10];
        for i in cells {if g[i]!=0 {present[g[i] as usize]=true;}}
        let mut eligible=Vec::new();
        let mut pos:[Vec<usize>;10]=std::array::from_fn(|_|Vec::new());
        for d in 1..=9 {
            if present[d as usize] {continue;}
            pos[d as usize]=cells.into_iter().filter(|&i|g[i]==0&&m[i]&bit(d)!=0).collect();
            if pos[d as usize].len()>=2&&pos[d as usize].len()<=k {eligible.push(d);}
        }
        if eligible.len()<k {continue;}
        for combo in combinations(eligible.len(),k) {
            let mut seen=[false;81];let mut keys=Vec::new();let mut digit_mask=0;
            for j in combo {let d=eligible[j];digit_mask|=bit(d);
                for &i in &pos[d as usize] {if !seen[i] {seen[i]=true;keys.push(i);}}
            }
            if keys.len()!=k {continue;}
            let mut a=Vec::new();for i in keys{for d in digits(m[i]&!digit_mask){a.push((i,d));}}
            if let Some(a)=elim(a){return Some(a);}
        }
    }}
    None
}
fn fish(g:&Grid,m:&Masks,k:usize)->Option<Action>{
    for d in 1..=9 {for t in 0..2 {
        let mut base=Vec::new();
        for u in 0..9 {
            let pos:Vec<_>=unit_cells(t,u).into_iter().filter(|&i|g[i]==0&&m[i]&bit(d)!=0).collect();
            if pos.len()>=2&&pos.len()<=k {base.push((u,pos));}
        }
        if base.len()<k {continue;}
        for combo in combinations(base.len(),k) {
            let mut seen=[false;9];let mut cover=Vec::new();
            for &j in &combo {for &i in &base[j].1{let c=unit_idx(1-t,i);if !seen[c]{seen[c]=true;cover.push(c);}}}
            if cover.len()!=k {continue;}
            let mut a=Vec::new();
            for c in cover {for i in unit_cells(1-t,c){
                if combo.iter().any(|&j|base[j].0==unit_idx(t,i)){continue;}
                if g[i]==0 && m[i]&bit(d)!=0 {a.push((i,d));}
            }}
            if let Some(a)=elim(a){return Some(a);}
        }
    }}
    None
}
#[derive(Clone)]
struct Prop {
    g:Grid,m:Masks,
    unit:[[[Mask;10];9];3],placed:[[Mask;9];3],
    true_set:[bool;729],false_set:[bool;729],
    touched_cell:[bool;81],touched_unit:[bool;243]
}
impl Prop{
    fn new(g:&Grid,m:&Masks,i:usize,d:u8)->Self{
        let mut s=Self {g:*g,m:[0;81],unit:[[[0;10];9];3],placed:[[0;9];3],
            true_set:[false;729],false_set:[false;729],touched_cell:[true;81],touched_unit:[true;243]};
        s.g[i]=d; s.true_set[i*9+d as usize-1]=true;
        let raw=raw_masks(&s.g);
        for i in 0..81{
            if s.g[i]!=0 {for t in 0..3 {s.placed[t][unit_idx(t,i)]|=bit(s.g[i]);}}
            else {s.m[i]=raw[i]&m[i];for d in digits(s.m[i]){for t in 0..3{s.unit[t][unit_idx(t,i)][d as usize]|=1<<unit_pos(t,i);}}}
        }
        s
    }
    fn clear_positions(&mut self,i:usize,d:u8){
        for t in 0..3 {
            let k=unit_idx(t,i);let b=1<<unit_pos(t,i);
            if self.unit[t][k][d as usize]&b!=0{
                self.unit[t][k][d as usize]&=!b;
                self.touched_unit[(d as usize-1)*27+t*9+k]=true;
            }
        }
    }
    fn clear_candidate(&mut self,i:usize,d:u8){
        if self.m[i]&bit(d)==0 {return;}
        self.m[i]&=!bit(d);self.touched_cell[i]=true;self.clear_positions(i,d);
    }
    fn mark_true(&mut self,i:usize,d:u8,peers:&[[usize;20];81])->bool{
        let k=i*9+d as usize-1;
        if self.true_set[k]{return true;}if self.false_set[k]{return false;}
        if self.g[i]!=0{return self.g[i]==d;}
        if self.m[i]&bit(d)==0{return false;}
        self.true_set[k]=true;
        for dd in digits(self.m[i]){self.clear_positions(i,dd);}
        self.m[i]=0;self.g[i]=d;
        for t in 0..3{self.placed[t][unit_idx(t,i)]|=bit(d);}
        for &j in &peers[i]{if self.g[j]==0 {self.clear_candidate(j,d);}}
        true
    }
    fn mark_false(&mut self,i:usize,d:u8)->bool{
        let k=i*9+d as usize-1;
        if self.false_set[k]{return true;}if self.true_set[k]{return false;}
        if self.g[i]!=0{return true;}
        self.false_set[k]=true;self.clear_candidate(i,d);true
    }
    fn contradiction(&mut self)->bool{
        for i in 0..81{if self.touched_cell[i]&&self.g[i]==0&&self.m[i]==0{return true;}}
        for k in 0..243{
            if self.touched_unit[k] {
                let d=(k/27+1) as u8;let t=k%27/9;let u=k%9;
                if self.unit[t][u][d as usize]==0&&self.placed[t][u]&bit(d)==0{return true;}
            }
        }
        self.touched_cell.fill(false);self.touched_unit.fill(false);false
    }
}
fn propagate(g:&Grid,m:&Masks,i:usize,d:u8,dynamic:bool,calls:&mut usize,peers:&[[usize;20];81])->bool{
    *calls+=1;if *calls>LIMIT{return false;}
    if g[i]!=0{return g[i]!=d;}
    let mut s=Prop::new(g,m,i,d);
    for _ in 0..200 {
        let mut a=naked(&s.g,&s.m).or_else(||hidden(&s.g,&s.m)).or_else(||locked(&s.g,&s.m));
        if dynamic && a.is_none() {
            a=naked_subset(&s.g,&s.m,2).or_else(||hidden_subset(&s.g,&s.m,2))
                .or_else(||naked_subset(&s.g,&s.m,3)).or_else(||hidden_subset(&s.g,&s.m,3))
                .or_else(||fish(&s.g,&s.m,2)).or_else(||fish(&s.g,&s.m,3))
                .or_else(||nested(&s.g,&s.m,calls,peers));
        }
        let Some(a)=a else{break;};
        match a{
            Action::Fill((i,d))=>{if !s.mark_true(i,d,peers){return true;}},
            Action::Eliminate(ed)=>{for(i,d)in ed{if !s.mark_false(i,d){return true;}}}
        }
        if s.contradiction(){return true;}
    }
    false
}
fn nested(g:&Grid,m:&Masks,calls:&mut usize,peers:&[[usize;20];81])->Option<Action>{
    if *calls>LIMIT{return None;}
    let mut cand=Vec::new();
    for i in 0..81 {if g[i]==0 {for d in digits(m[i]){cand.push((i,d,pop(m[i])));}}}
    cand.sort_by_key(|x|x.2); // stable MRV like JS Array.sort
    for (i,d,_) in cand{
        if *calls>LIMIT{return None;}
        if propagate(g,m,i,d,false,calls,peers){return Some(Action::Eliminate(vec![(i,d)]));}
    }
    None
}
fn dynamic_nishio(g:&Grid,m:&Masks,peers:&[[usize;20];81])->(Option<Fact>,usize){
    let mut calls=0;
    for i in 0..81{if g[i]==0{for d in digits(m[i]){
        if propagate(g,m,i,d,true,&mut calls,peers){return(Some((i,d)),calls);}
    }}}
    (None,calls)
}
struct Step{kind:char,i:usize,d:u8,calls:usize,g:Grid,m:Masks}
fn main(){
    let peers=peers();let mut g=[0u8;81];for (i,b) in PUZZLE.bytes().enumerate(){g[i]=b-b'0';}
    let mut m=raw_masks(&g);let mut steps=Vec::new();let(mut nc,mut peak,mut ne)=(0,0,0);
    let start=Instant::now();
    loop{
        if (0..81).all(|i|g[i]!=0||pop(m[i])==1){break;}
        let (f,calls)=dynamic_nishio(&g,&m,&peers);nc+=calls;peak=peak.max(calls);
        let(i,d)=f.expect("stalled during elimination");
        assert!(m[i]&bit(d)!=0);m[i]&=!bit(d);ne+=1;
        steps.push(Step{kind:'E',i,d,calls,g,m});
    }
    while let Some(Action::Fill((i,d)))=naked(&g,&m){
        g[i]=d;let raw=raw_masks(&g);for j in 0..81 {m[j]&=raw[j];}
        steps.push(Step{kind:'F',i,d,calls:0,g,m});
    }
    let sec=start.elapsed().as_secs_f64();
    let result:String=g.iter().map(|&d|char::from(b'0'+d)).collect();
    eprintln!("seconds={sec:.9} eliminations={ne} fills={} calls={nc} peak={peak} final={result}",steps.len()-ne);
    let mut out=BufWriter::new(std::io::stdout().lock());
    for(j,s)in steps.iter().enumerate(){
        let grid:String=s.g.iter().map(|&d|char::from(b'0'+d)).collect();
        let mask=s.m.iter().map(|x|x.to_string()).collect::<Vec<_>>().join(",");
        writeln!(out,"{}\t{}\t{}\t{}\t{}\t{}\t{}",j+1,s.kind,s.i,s.d,s.calls,grid,mask).unwrap();
    }
}
