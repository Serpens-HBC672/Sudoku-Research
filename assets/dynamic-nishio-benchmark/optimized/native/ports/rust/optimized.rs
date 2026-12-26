#![allow(unused_unsafe)]
// Fixed trace, independent Rust implementation of archived Dynamic Nishio.
// Search order/limits fixed; all tables are geometry or nine-bit masks, never puzzle results.
use std::io::{BufWriter, Write};
use std::time::Instant;

type M = u16;
use std::arch::x86_64::*;
#[inline(always)]
unsafe fn confinable(ptr:*const M,both:bool)->u32 {
    let x=_mm512_loadu_si512(ptr.cast::<__m512i>());
    let multi=_mm512_test_epi16_mask(x,_mm512_sub_epi16(x,_mm512_set1_epi16(1)));
    let mut group=_mm512_testn_epi16_mask(x,_mm512_set1_epi16((FULL^7) as i16))
        |_mm512_testn_epi16_mask(x,_mm512_set1_epi16((FULL^56) as i16))
        |_mm512_testn_epi16_mask(x,_mm512_set1_epi16((FULL^448) as i16));
    if both {
        group|=_mm512_testn_epi16_mask(x,_mm512_set1_epi16((FULL^73) as i16))
            |_mm512_testn_epi16_mask(x,_mm512_set1_epi16((FULL^146) as i16))
            |_mm512_testn_epi16_mask(x,_mm512_set1_epi16((FULL^292) as i16));
    }
    multi&group
}

// Popcount each 16-bit lane in full-width 512-bit groups.
// Arrays have padding for all vector loads; only valid logical bits are consumed.
#[inline(always)]
unsafe fn eligible_lanes<const K:u32>(ptr:*const M)->u32{
    let x=_mm512_loadu_si512(ptr.cast::<__m512i>());
    let n=_mm512_popcnt_epi16(x);
    _mm512_cmpge_epu16_mask(n,_mm512_set1_epi16(2))
        &_mm512_cmple_epu16_mask(n,_mm512_set1_epi16(K as i16))
}
#[inline(always)]
fn cell_eligible<const K:u32>(m:&[M;96])->[u64;2]{
    unsafe{[
        eligible_lanes::<K>(m.as_ptr()) as u64 | (eligible_lanes::<K>(m.as_ptr().add(32)) as u64)<<32,
        eligible_lanes::<K>(m.as_ptr().add(64)) as u64,
    ]}
}
#[inline(always)]
fn unit_eligible<const K:u32>(u:&[M;288])->[u64;4]{
    std::array::from_fn(|j|unsafe{
        eligible_lanes::<K>(u.as_ptr().add(j*64)) as u64 |
            (eligible_lanes::<K>(u.as_ptr().add(j*64+32)) as u64)<<32
    })
}
#[inline(always)]
fn contiguous_eligible(bits:&[u64;4],start:usize)->M{
    let j=start>>6;let offset=start&63;
    let mut x=bits[j]>>offset;
    if offset>55{x|=bits[j+1]<<(64-offset);}
    (x as M)&511
}
#[inline(always)]
fn extract_cell(bits:&[u64;2],sel:[u64;2])->M{
    unsafe { (_pext_u64(bits[0],sel[0]) | (_pext_u64(bits[1],sel[1]) << sel[0].count_ones())) as M }
}
#[inline(always)]
fn extract_fish(bits:&[u64;4],sel:[u64;4])->M{
    let mut out=0;
    let mut shift=0;
    for j in 0..4{
        out|=unsafe{_pext_u64(bits[j],sel[j])}<<shift;
        shift+=sel[j].count_ones();
    }
    out as M
}
const FULL: M = 511;
const LIMIT: usize = 6790;
const PUZZLE: &str = "000000012000000003002300400001800005060070800000009000008500000900040500470006000";
const GROUP: [M;3] = [7,56,448];
const BOXCOL: [M;3] = [73,146,292];
#[derive(Clone,Copy)]
struct CellGeo {
    u:[usize;3], // unit index, row, column, box
    pos:[M;3],   // position bit in unit
}
struct Geometry {
    cells: [[u8;9];27],
    peer: [[u8;20];81],
    loc: [CellGeo;81],
    pr:[u8;27],
    pc:[u8;27],
    cl:[u8;54],
    cell_extract:[[u64;2];27],
    fish_extract:[[[u64;4];9];2],
    gc:[u8;512],
    cc:[u8;512],
}
const fn geo() -> Geometry {
    let mut out=Geometry{cells:[[0;9];27],peer:[[0;20];81],loc:[CellGeo{u:[0;3],pos:[0;3]};81],
        pr:[0;27],pc:[0;27],cl:[0;54],cell_extract:[[0;2];27],fish_extract:[[[0;4];9];2],gc:[255;512],cc:[255;512]};
    let mut i=0;
    while i<81 {
        let r=i/9;let c=i%9;let b=r/3*3+c/3;let p=r%3*3+c%3;
        out.cells[r][c]=i as u8;out.cells[9+c][r]=i as u8;out.cells[18+b][p]=i as u8;
        out.loc[i]=CellGeo{u:[r,9+c,18+b],pos:[1<<c,1<<r,1<<p]};
        let mut j=0;let mut n=0;
        while j<81 {
            let rr=j/9;let cc=j%9;
            if j!=i&&(rr==r||cc==c||rr/3*3+cc/3==b){out.peer[i][n]=j as u8;n+=1;}
            j+=1;
        }
        assert!(n==20);i+=1;
    }
    let mut b=0;
    while b<9 {
        let mut q=0;
        while q<3{out.pr[b*3+q]=(b/3*3+q) as u8;out.pc[b*3+q]=(9+b%3*3+q) as u8;q+=1;}
        b+=1;
    }
    let mut u=0;
    while u<18 {
        let mut q=0;
        while q<3{
            out.cl[u*3+q]=(18+if u<9{u/3*3+q}else{q*3+(u-9)/3}) as u8;
            q+=1;
        }
        u+=1;
    }
    let mut u=0;
    while u<27 {
        let mut j=0;
        while j<9 {
            let i=out.cells[u][j] as usize;
            out.cell_extract[u][i>>6] |= 1u64<<(i&63);
            j+=1;
        }
        u+=1;
    }
    let mut t=0;
    while t<2 {
        let mut d=0;
        while d<9{
            let mut j=0;
            while j<9{
                let q=(t*9+j)*9+d;
                out.fish_extract[t][d][q>>6] |=1u64<<(q&63);
                j+=1;
            }
            d+=1;
        }
        t+=1;
    }
    let mut m=1;
    while m<512 {
        if (m as M).count_ones()>=2{
            let mut q=0;
            while q<3 {
                if m as M & !GROUP[q]==0{out.gc[m]=q as u8;}
                if m as M & !BOXCOL[q]==0{out.cc[m]=q as u8;}
                q+=1;
            }
        }
        m+=1;
    }
    out
}
static G: Geometry=geo();
#[derive(Clone,Copy)]
struct Combos { values:[M;84], n:usize }
const fn combinations(k:usize)->[Combos;512] {
    let mut out=[Combos{values:[0;84],n:0};512];
    let mut m=0;
    while m<512 {
        let mut x=0;
        while x<9{
            if m&(1<<x)!=0{
                let mut y=x+1;
                while y<9{
                    if m&(1<<y)!=0 {
                        let v=(1<<x)|(1<<y);
                        if k==2 {out[m].values[out[m].n]=v;out[m].n+=1;}
                        else {
                            let mut z=y+1;
                            while z<9 {
                                if m&(1<<z)!=0 {out[m].values[out[m].n]=v|(1<<z);out[m].n+=1;}
                                z+=1;
                            }
                        }
                    }
                    y+=1;
                }
            }
            x+=1;
        }
        m+=1;
    }
    out
}
static PAIR:[Combos;512]=combinations(2);
static TRIPLE:[Combos;512]=combinations(3);
#[inline(always)]
fn bit(d:usize)->M{debug_assert!(d<9);1<<d}
#[inline(always)]
fn first(m:M)->usize{debug_assert!(m!=0&&m<=FULL);m.trailing_zeros() as usize}
#[inline(always)]
fn pop(m:M)->u32{m.count_ones()}
#[inline(always)]
fn singleton(m:M)->bool{m!=0&&(m&(m-1))==0}

// Fixed-array bounds are guaranteed by cell geometry, 9-bit masks and loop ranges.
#[cfg(debug_assertions)]
macro_rules! get { ($a:expr,$i:expr) => {{ let i=$i; $a[i] }}; }
#[cfg(debug_assertions)]
macro_rules! slot { ($a:expr,$i:expr) => {{ let i=$i; &mut $a[i] }}; }
#[cfg(not(debug_assertions))]
macro_rules! get { ($a:expr,$i:expr) => {{ let i=$i; unsafe{*$a.get_unchecked(i)} }}; }
#[cfg(not(debug_assertions))]
macro_rules! slot { ($a:expr,$i:expr) => {{ let i=$i; unsafe{$a.get_unchecked_mut(i)} }}; }

#[repr(C)]
#[derive(Clone,Copy)]
struct Board {
    g:[u8;81],
    m:[M;96],
    u:[M;288],     // 243 entries, padding for safe 512-bit lane loads
    p:[M;27],      // already placed digits
    ns:[u64;2],    // ordered naked single index
    hs:[u64;4],    // ordered hidden single index
    bad:bool,
}
impl Board {
    fn new(g:[u8;81],m:[M;81])->Self {
        let mut padded=[0;96];padded[..81].copy_from_slice(&m);
        let mut s=Self {g,m:padded,u:[0;288],p:[0;27],ns:[0;2],hs:[0;4],bad:false};
        for i in 0..81{
            if g[i]!=0 {
                let b=bit(g[i] as usize-1);
                for k in G.loc[i].u{s.p[k]|=b;}
            }
        }
        for i in 0..81{
            if g[i]==0 {
                let loc=G.loc[i];
                let mut x=s.m[i]&!(s.p[loc.u[0]]|s.p[loc.u[1]]|s.p[loc.u[2]]);
                s.m[i]=x;
                if x==0{s.bad=true;}
                if singleton(x){s.ns[i>>6]|=1<<(i&63);}
                while x!=0 {
                    let d=first(x);x&=x-1;
                    for k in 0..3{s.u[loc.u[k]*9+d]|=loc.pos[k];}
                }
            }else{s.m[i]=0;}
        }
        for u in 0..27{for d in 0..9{
            if s.p[u]&bit(d)==0 {
                let q=u*9+d;let x=s.u[q];
                if x==0{s.bad=true;}else if singleton(x){s.hs[q>>6]|=1<<(q&63);}
            }
        }}
        s
    }
    #[inline(always)]
    fn clear_units(&mut self,loc:CellGeo,d:usize){
        let b=bit(d);
        for k in 0..3 {
            let u=get!(loc.u,k);let q=u*9+d;
            let x=get!(self.u,q)&!get!(loc.pos,k);
            *slot!(self.u,q)=x;
            // Checked only when singleton/zero is reached; all other transitions leave index unchanged.
            if x&(x.wrapping_sub(1))==0 {
                let h=slot!(self.hs,q>>6);let bm=1u64<<(q&63);
                if get!(self.p,u)&b==0{
                    if x==0 {*h&=!bm;self.bad=true;}else{*h|=bm;}
                }else{*h&=!bm;}
            }
        }
    }
    #[inline(always)]
    fn clear(&mut self,i:usize,d:usize){
        let b=bit(d);let m=get!(self.m,i);
        if m&b==0{return;}
        let x=m&!b;
        *slot!(self.m,i)=x;
        if x&(x.wrapping_sub(1))==0 {
            let n=slot!(self.ns,i>>6);let bm=1u64<<(i&63);
            if x!=0 {*n|=bm;}else{*n&=!bm;self.bad=true;}
        }
        self.clear_units(get!(G.loc,i),d);
    }
    #[inline(always)]
    fn place(&mut self,i:usize,d:usize){
        let b=bit(d);let loc=get!(G.loc,i);
        for u in loc.u{*slot!(self.p,u)|=b;}
        let mut m=get!(self.m,i);
        while m!=0{let dd=first(m);m&=m-1;self.clear_units(loc,dd);}
        *slot!(self.m,i)=0;*slot!(self.g,i)=d as u8+1;
        *slot!(self.ns,i>>6)&=!(1u64<<(i&63));
        // Row, column, box candidate positions are already indexed. Clear
        // only actual candidates; duplicate peers disappear from later masks.
        // Exhaustion checks occur after all candidates are cleared.
        for u in loc.u {
            let mut active=get!(self.u,u*9+d);
            let cs=get!(G.cells,u);
            while active!=0 {
                let j=first(active);active&=active-1;
                self.clear(get!(cs,j) as usize,d);
            }
        }
    }
}
#[derive(Clone,Copy)]
struct Prop {
    b:Board,
    t:[M;81],f:[M;81],
}
impl Prop {
    #[inline(always)]
    fn fresh(b:&Board)->Self{Self{b:*b,t:[0;81],f:[0;81]}}
    #[inline(always)]
    fn mark_true(&mut self,i:usize,d:usize)->bool{
        let b=bit(d);
        if get!(self.t,i)&b!=0{return true;}
        if get!(self.f,i)&b!=0{return false;}
        let old=get!(self.b.g,i);
        if old!=0{return old==d as u8+1;}
        if get!(self.b.m,i)&b==0{return false;}
        *slot!(self.t,i)|=b;
        self.b.place(i,d);
        true
    }
    #[inline(always)]
    fn mark_false(&mut self,i:usize,d:usize)->bool{
        let b=bit(d);
        if get!(self.f,i)&b!=0{return true;}
        if get!(self.t,i)&b!=0{return false;}
        if get!(self.b.g,i)!=0{return true;}
        *slot!(self.f,i)|=b;
        self.b.clear(i,d);
        true
    }
    #[inline(always)]
    fn remove_mask(&mut self,i:usize,mut m:M)->i32{
        while m!=0{
            let d=first(m);m&=m-1;
            if !self.mark_false(i,d){return -1;}
        }
        1
    }
    #[inline(always)]
    fn remove_positions(&mut self,u:usize,mut pos:M,d:usize)->i32{
        let cell=get!(G.cells,u);
        while pos!=0{
            let j=first(pos);pos&=pos-1;
            if !self.mark_false(get!(cell,j) as usize,d){return -1;}
        }
        1
    }
    #[inline(always)]
    fn naked(&mut self)->i32{
        for j in 0..2 {
            let x=self.b.ns[j];
            if x!=0{
                let i=j*64+x.trailing_zeros() as usize;
                return if self.mark_true(i,first(get!(self.b.m,i))){1}else{-1};
            }
        }
        0
    }
    #[inline(always)]
    fn hidden(&mut self)->i32{
        for j in 0..4 {
            let x=self.b.hs[j];
            if x!=0 {
                let q=j*64+x.trailing_zeros() as usize;
                let u=q/9;let d=q%9;
                let i=get!(get!(G.cells,u),first(get!(self.b.u,q))) as usize;
                return if self.mark_true(i,d){1}else{-1};
            }
        }
        0
    }
    #[inline]
    fn locked(&mut self)->i32{
        // AVX-512 BW tests 32 unit-digit position masks at a time for
        // confinement feasibility. The remaining candidates are still
        // visited in original row/column and digit enumeration order.
        for begin in [162usize,194,226] {
            let mut candidates=unsafe{confinable(self.b.u.as_ptr().add(begin),true)};
            if begin==226{candidates&=(1u32<<17)-1;}
            while candidates!=0 {
                let q=begin+candidates.trailing_zeros() as usize;candidates&=candidates-1;
                let b=q/9-18;let d=q%9;
                let pos=get!(self.b.u,q) as usize;
                let rg=get!(G.gc,pos) as usize;
                if rg!=255 {
                    let u=get!(G.pr,b*3+rg) as usize;
                    let targets=get!(self.b.u,u*9+d)&(FULL^GROUP[b%3]);
                    if targets!=0{return self.remove_positions(u,targets,d);}
                }
                let cg=get!(G.cc,pos) as usize;
                if cg!=255 {
                    let u=get!(G.pc,b*3+cg) as usize;
                    let targets=get!(self.b.u,u*9+d)&(FULL^GROUP[b/3]);
                    if targets!=0{return self.remove_positions(u,targets,d);}
                }
            }
        }
        for begin in [0usize,32,64,96,128,160]{
            let mut candidates=unsafe{confinable(self.b.u.as_ptr().add(begin),false)};
            if begin==160{candidates&=3;}
            while candidates!=0{
                let q=begin+candidates.trailing_zeros() as usize;candidates&=candidates-1;
                let u=q/9;let d=q%9;
                let class=get!(G.gc,get!(self.b.u,q) as usize) as usize;
                if class!=255 {
                    let b=get!(G.cl,u*3+class) as usize;
                    let outside=FULL^if u<9{GROUP[u%3]}else{BOXCOL[u%3]};
                    let targets=get!(self.b.u,b*9+d)&outside;
                    if targets!=0{return self.remove_positions(b,targets,d);}
                }
            }
        }
        0
    }
    #[inline]
    fn naked_subset<const K:u32>(&mut self)->i32{
        let table=if K==2{&PAIR}else{&TRIPLE};
        let all=cell_eligible::<K>(&self.b.m);
        for u in 0..27 {
            let cell=get!(G.cells,u);let eligible=extract_cell(&all,get!(G.cell_extract,u));

            let combo=&table[eligible as usize];
            for &sel in &combo.values[..combo.n] {
                let mut x=sel;let mut union=0;
                while x!=0{
                    union|=get!(self.b.m,get!(cell,first(x)) as usize);x&=x-1;
                }
                if pop(union)!=K{continue;}
                let mut changed=false;let mut others=FULL^sel;
                while others!=0 {
                    let i=get!(cell,first(others)) as usize;others&=others-1;
                    let m=get!(self.b.m,i)&union;
                    if m!=0 {
                        changed=true;
                        if self.remove_mask(i,m)<0{return -1;}
                    }
                }
                if changed{return 1;}
            }
        }
        0
    }
    #[inline]
    fn hidden_subset<const K:u32>(&mut self)->i32{
        let table=if K==2{&PAIR}else{&TRIPLE};
        let all=unit_eligible::<K>(&self.b.u);
        for u in 0..27{
            let cell=get!(G.cells,u);let base=u*9;
            let eligible=contiguous_eligible(&all,base)&!get!(self.b.p,u);

            let combo=&table[eligible as usize];
            for &sel in &combo.values[..combo.n] {
                let mut x=sel;let mut union=0;
                while x!=0 {union|=get!(self.b.u,base+first(x));x&=x-1;}
                if pop(union)!=K{continue;}
                let mut seen=0;let mut changed=false;x=sel;
                while x!=0{
                    let mut y=get!(self.b.u,base+first(x))&!seen;x&=x-1;seen|=y;
                    while y!=0 {
                        let i=get!(cell,first(y)) as usize;y&=y-1;
                        let m=get!(self.b.m,i)&!sel;
                        if m!=0{changed=true;if self.remove_mask(i,m)<0{return -1;}}
                    }
                }
                if changed{return 1;}
            }
        }
        0
    }
    #[inline]
    fn fish<const K:u32>(&mut self)->i32{
        let table=if K==2{&PAIR}else{&TRIPLE};
        let all=unit_eligible::<K>(&self.b.u);
        for d in 0..9 {for t in 0..2 {
            let offset=t*9;let opposite=(1-t)*9;let eligible=extract_fish(&all,get!(get!(G.fish_extract,t),d));

            let combo=&table[eligible as usize];
            for &sel in &combo.values[..combo.n] {
                let mut x=sel;let mut union=0;
                while x!=0 {union|=get!(self.b.u,(offset+first(x))*9+d);x&=x-1;}
                if pop(union)!=K{continue;}
                let mut seen=0;let mut changed=false;x=sel;
                while x!=0 {
                    let mut y=get!(self.b.u,(offset+first(x))*9+d)&!seen;x&=x-1;seen|=y;
                    while y!=0 {
                        let cover=first(y);y&=y-1;
                        let target=get!(self.b.u,(opposite+cover)*9+d)&!sel;
                        if target!=0{changed=true;if self.remove_positions(opposite+cover,target,d)<0{return -1;}}
                    }
                }
                if changed{return 1;}
            }
        }}
        0
    }
}
#[inline(never)]
fn nested(s:&mut Prop,calls:&mut usize)->i32{
    if *calls>LIMIT{return 0;}
    let mut bucket=[[0u8;81];10];let mut len=[0usize;10];
    for i in 0..81 {
        let n=pop(get!(s.b.m,i)) as usize;
        if n!=0 {
            let l=get!(len,n);*slot!(slot!(bucket,n),l)=i as u8;*slot!(len,n)=l+1;
        }
    }
    for n in 1..=9 {
        for j in 0..len[n]{
            let i=bucket[n][j] as usize;
            let mut m=get!(s.b.m,i);
            while m!=0{
                let d=first(m);m&=m-1;
                if *calls>LIMIT{return 0;}
                if propagate::<false>(&s.b,i,d,calls) {return if s.mark_false(i,d){1}else{-1};}
            }
        }
    }
    0
}
#[inline(never)]
fn propagate<const DYNAMIC:bool>(base:&Board,i:usize,d:usize,calls:&mut usize)->bool{
    *calls+=1;if *calls>LIMIT{return false;}
    let mut s=Prop::fresh(base);
    if !s.mark_true(i,d){return true;}
    for _ in 0..200 {
        let mut r=s.naked();
        if r==0{r=s.hidden();}
        if r==0{r=s.locked();}
        if DYNAMIC{
            if r==0{r=s.naked_subset::<2>();}
            if r==0{r=s.hidden_subset::<2>();}
            if r==0{r=s.naked_subset::<3>();}
            if r==0{r=s.hidden_subset::<3>();}
            if r==0{r=s.fish::<2>();}
            if r==0{r=s.fish::<3>();}
            if r==0{r=nested(&mut s,calls);}
        }
        if r==0{break;}
        if r<0||s.b.bad{return true;}
    }
    false
}
fn dynamic_nishio(base:&Board)->((usize,usize),usize){
    let mut calls=0;
    for i in 0..81 {
        let mut m=base.m[i];
        while m!=0{
            let d=first(m);m&=m-1;
            if propagate::<true>(base,i,d,&mut calls){return ((i,d),calls);}
        }
    }
    panic!("stalled");
}
struct Step{kind:char,i:usize,d:usize,calls:usize,g:[u8;81],m:[M;81]}
#[cfg(debug_assertions)]
fn validate_simd(){
    let all: [M;512]=std::array::from_fn(|i|i as M);
    for start in (0..512).step_by(32){
        assert!(start+32<=all.len());
        let ptr=unsafe{all.as_ptr().add(start)};
        let rows=unsafe{confinable(ptr,false)};
        let both=unsafe{confinable(ptr,true)};
        let p2=unsafe{eligible_lanes::<2>(ptr)};
        let p3=unsafe{eligible_lanes::<3>(ptr)};
        for j in 0..32{
            let k=start+j;let pop=all[k].count_ones();let b=1u32<<j;
            assert_eq!(rows&b!=0,G.gc[k]!=255);
            assert_eq!(both&b!=0,G.gc[k]!=255||G.cc[k]!=255);
            assert_eq!(p2&b!=0,pop==2);
            assert_eq!(p3&b!=0,(2..=3).contains(&pop));
        }
    }
    // One-hot extraction tests for every cell and unit-digit fact.
    for i in 0..81{
        let mut bits=[0u64;2];bits[i>>6]=1<<(i&63);
        for u in 0..27{
            let want=G.cells[u].iter().position(|&x|x as usize==i).map(|p|1<<p).unwrap_or(0);
            assert_eq!(extract_cell(&bits,G.cell_extract[u]),want);
        }
    }
    for i in 0..243{
        let mut bits=[0u64;4];bits[i>>6]=1<<(i&63);
        for t in 0..2{for d in 0..9{
            let q=(0..9).position(|j|(t*9+j)*9+d==i).map(|p|1<<p).unwrap_or(0);
            assert_eq!(extract_fish(&bits,G.fish_extract[t][d]),q);
        }}
        for u in 0..27{
            let want=(0..9).position(|d|u*9+d==i).map(|p|1<<p).unwrap_or(0);
            assert_eq!(contiguous_eligible(&bits,u*9),want);
        }
    }
}
fn solve(run:usize)->Vec<Step>{
    let mut g=[0u8;81];for (i,b) in PUZZLE.bytes().enumerate(){g[i]=b-b'0';}
    let mut board=Board::new(g,[FULL;81]);
    let mut steps=Vec::with_capacity(512);
    let(mut nc,mut peak,mut ne)=(0,0,0);
    let start=Instant::now();
    loop {
        if (0..81).all(|i|board.g[i]!=0||singleton(board.m[i])){break;}
        let ((i,d),calls)=dynamic_nishio(&board);
        nc+=calls;peak=peak.max(calls);ne+=1;board.clear(i,d);
        steps.push(Step{kind:'E',i,d:d+1,calls,g:board.g,m:board.m[..81].try_into().unwrap()});
    }
    while board.g.iter().any(|&v|v==0) {
        let i=(0..81).find(|&i|singleton(board.m[i])).expect("single stall");
        let d=first(board.m[i]);board.place(i,d);
        steps.push(Step{kind:'F',i,d:d+1,calls:0,g:board.g,m:board.m[..81].try_into().unwrap()});
    }
    let sec=start.elapsed().as_secs_f64();
    let result:String=board.g.iter().map(|&d|char::from(b'0'+d)).collect();
    eprintln!("seconds={sec:.9} run={run} eliminations={ne} fills={} calls={nc} peak={peak} final={result}",steps.len()-ne);
    steps
}
fn main(){
    #[cfg(debug_assertions)]
    validate_simd();
    let runs=std::env::args().nth(1).map(|s|s.parse::<usize>().expect("runs")).unwrap_or(1);
    assert!(runs>0);
    let mut steps=Vec::new();
    for run in 1..=runs { steps=solve(run); }
    let mut out=BufWriter::new(std::io::stdout().lock());
    for(j,s)in steps.iter().enumerate(){
        let grid:String=s.g.iter().map(|&d|char::from(b'0'+d)).collect();
        let mask=s.m.iter().map(|x|x.to_string()).collect::<Vec<_>>().join(",");
        writeln!(out,"{}\t{}\t{}\t{}\t{}\t{}\t{}",j+1,s.kind,s.i,s.d,s.calls,grid,mask).unwrap();
    }
}
