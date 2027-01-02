//! Allocation-free 5-bit-row Expectimax port of AI2048Kit.
//! Search order, JS float32 row heuristic, float64 summation order,
//! direct-mapped transposition replacement, generation, and budget semantics
//! deliberately match the deterministic JavaScript baseline.
use std::cell::RefCell;

include!("powers.rs");

const ROWS: usize = 1 << 20;
const TT_BITS: u32 = 18;
const TT_SIZE: usize = 1 << TT_BITS;
const ROW_MASK: u32 = (ROWS - 1) as u32;
const CPROB: f64 = 0.0001;
const MAXLV: u8 = 24;
const ABORT: f64 = f64::NAN;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Board([u32; 4]);

impl Board {
    #[inline(always)]
    fn transpose(self) -> Self {
        // Pair adjacent rows in ten-bit lanes, then interleave pairs.
        // This avoids the per-cell loop and data-dependent shuffles.
        const EVEN: u32 = 0x7c1f;
        let [a,b,c,d] = self.0;
        let e0 = (a & EVEN) | ((b & EVEN) << 5);
        let e1 = (c & EVEN) | ((d & EVEN) << 5);
        let o0 = ((a >> 5) & EVEN) | (((b >> 5) & EVEN) << 5);
        let o1 = ((c >> 5) & EVEN) | (((d >> 5) & EVEN) << 5);
        Self([
            (e0 & 1023) | ((e1 & 1023) << 10),
            (o0 & 1023) | ((o1 & 1023) << 10),
            (e0 >> 10) | ((e1 >> 10) << 10),
            (o0 >> 10) | ((o1 >> 10) << 10),
        ])
    }

    #[inline(always)]
    fn identity(self) -> (u64,u64) {
        let [a,b,c,d] = self.0;
        (a as u64 | ((b as u64) << 20), c as u64 | ((d as u64) << 20))
    }

    #[inline(always)]
    fn slot(self) -> usize {
        let [a,b,c,d] = self.0;
        ((a.wrapping_mul(0x9E3779B1) ^ b.wrapping_mul(0x85EBCA6B) ^
          c.wrapping_mul(0xC2B2AE35) ^ d.wrapping_mul(0x27D4EB2F)) >> (32-TT_BITS)) as usize
    }

    #[inline(always)]
    fn spawn(self, bit: u32, rank: u32) -> Self {
        let mut b = self;
        let row=(bit >> 2) as usize;
        let shift=(bit & 3) * 5;
        // SAFETY: bit obtained by trailing_zeros on a nonzero 16-bit mask.
        unsafe{ *b.0.get_unchecked_mut(row) |= rank << shift };
        b
    }

    fn distinct_nonzero(self) -> u32 {
        let mut mask=0u32;
        for r in self.0 { for i in 0..4 { mask |= 1 << ((r>>(5*i))&31); } }
        (mask & !1).count_ones()
    }

    fn beyond_upstream(self) -> bool {
        let mut rank15=0;
        for r in self.0 { for i in 0..4 {
            let rank=(r>>(5*i))&31;
            if rank>=16 {return true}
            if rank==15 {rank15+=1}
        }}
        rank15>=2
    }

    fn valid(self) -> bool {
        self.0.iter().all(|r| *r <= ROW_MASK && (0..4).all(|i| ((r >> (i*5)) & 31) <= 17))
    }
}

#[inline(always)]
fn reverse_row(r:u32)->u32 {
    ((r & 31) << 15) | ((r & (31<<5)) << 5) |
    ((r & (31<<10)) >> 5) | ((r>>15)&31)
}

struct Tables {
    left: Box<[u32]>,
    right: Box<[u32]>,
    heuristic: Box<[f32]>,
    empties: Box<[u8]>,
}

impl Tables {
    fn new() -> Self {
        let mut t = Self {
            left: vec![0;ROWS].into_boxed_slice(),
            right: vec![0;ROWS].into_boxed_slice(),
            heuristic: vec![0.0;ROWS].into_boxed_slice(),
            empties: vec![0;ROWS].into_boxed_slice(),
        };
        for row in 0..ROWS {
            let r = row as u32;
            let ranks = [r&31,(r>>5)&31,(r>>10)&31,(r>>15)&31];
            let mut n = 0u32;
            let mut prev = 0u32;
            let mut packed = 0u32;
            for &v in &ranks {
                if v==0 {continue}
                if prev==v {
                    let shift=(n-1)*5;
                    packed=(packed & !(31<<shift)) | ((v+1)<<shift);
                    prev=0;
                } else {
                    packed |= v << (n*5);
                    n+=1;
                    prev=v;
                }
            }
            t.left[row]=packed;

            let (mut sum, mut empty_mask,mut merges,mut counter)=(0.0,0u8,0u32,0u32);
            prev=0;
            for (i,&rank) in ranks.iter().enumerate() {
                sum += PW_SUM[rank as usize];
                if rank==0 {empty_mask |=1<<i;}
                else {
                    if prev==rank {counter+=1;}
                    else if counter>0 {merges+=1+counter;counter=0;}
                    prev=rank;
                }
            }
            if counter>0 {merges+=1+counter;}
            let (mut mono_l,mut mono_r)=(0.0,0.0);
            for i in 1..4 {
                let a=ranks[i-1] as usize;
                let b=ranks[i] as usize;
                if a>b {mono_l+=PW_MONO[a]-PW_MONO[b];}
                else {mono_r+=PW_MONO[b]-PW_MONO[a];}
            }
            t.empties[row] = empty_mask;
            t.heuristic[row]=(200000.0 + 270.0 * empty_mask.count_ones() as f64 +
                700.0 * merges as f64 - 47.0 * mono_l.min(mono_r) - 11.0 * sum) as f32;
        }
        for row in 0..ROWS {
            t.right[row]=reverse_row(t.left[reverse_row(row as u32) as usize]);
        }
        t
    }

    #[inline(always)]
    fn eval(&self,b:Board)->f64 {
        let [a,b0,c,d] = b.0;
        let [e,f,g,h]=b.transpose().0;
        // SAFETY: public rows valid and reachable ranks <=22 on bounded 4x4
        // input even after every future spawn; every row therefore fits 20 bits.
        unsafe {
            let t=&self.heuristic;
            *t.get_unchecked(a as usize) as f64 +
            *t.get_unchecked(b0 as usize) as f64 +
            *t.get_unchecked(c as usize) as f64 +
            *t.get_unchecked(d as usize) as f64 +
            *t.get_unchecked(e as usize) as f64 +
            *t.get_unchecked(f as usize) as f64 +
            *t.get_unchecked(g as usize) as f64 +
            *t.get_unchecked(h as usize) as f64
        }
    }

    #[inline(always)]
    fn empty_mask(&self,b:Board)->u32 {
        let [a,b,c,d]=b.0;
        unsafe {
            *self.empties.get_unchecked(a as usize) as u32 |
            ((*self.empties.get_unchecked(b as usize) as u32)<<4) |
            ((*self.empties.get_unchecked(c as usize) as u32)<<8) |
            ((*self.empties.get_unchecked(d as usize) as u32)<<12)
        }
    }

    #[inline(always)]
    fn horizontal(&self,b:Board,right:bool)->Board {
        let t=if right {&self.right} else {&self.left};
        let [a,b,c,d]=b.0;
        unsafe{Board([*t.get_unchecked(a as usize),*t.get_unchecked(b as usize),
            *t.get_unchecked(c as usize),*t.get_unchecked(d as usize)])}
    }

    #[inline(always)]
    fn move_board(&self,b:Board,bt:Board,dir:i32)->Board {
        match dir {
            0 => self.horizontal(bt,false).transpose(),
            1 => self.horizontal(bt,true).transpose(),
            2 => self.horizontal(b,false),
            _ => self.horizontal(b,true),
        }
    }
}

// Cache tags share space with each 40-bit board half. The exact original hash
// and replacement policy, including cross-depth reuse, are preserved.
#[derive(Clone, Copy, Default)]
#[repr(C)]
struct Entry { a_gen: u64, b_rem: u64, value: f64 }

#[derive(Default, Clone, Copy)]
struct SearchResult {
    dir:i32, depth:u32, nodes:u32, value:f64, hits:u32, forced:bool,
}
struct Engine {
    tables: Tables, cache:Box<[Entry]>,
    generation:u16, limit:u8, cap:u32, nodes:u32, hits:u32, hit_limit:bool,
    result:SearchResult,
    adaptive_heuristic:Option<Box<[f32]>>,
    adaptive_high:bool,
}

impl Engine {
    fn new()->Self {
        Self {tables:Tables::new(),cache:vec![Entry::default();TT_SIZE].into_boxed_slice(),
            generation:1,limit:1,cap:1,nodes:0,hits:0,hit_limit:false,result:SearchResult::default(),adaptive_heuristic:None,adaptive_high:false}
    }

    #[inline]
    fn max_node(&mut self,b:Board,lv:u8,cprob:f64)->f64 {
        if self.nodes >= self.cap {return ABORT}
        self.nodes+=1;
        if lv>=self.limit {
            self.hit_limit=true;
            return self.tables.eval(b);
        }
        if cprob<CPROB {return self.tables.eval(b)}
        let bt=b.transpose();
        let mut best=f64::NEG_INFINITY;
        // Root and every internal max-node use original ordering, even on ties.
        macro_rules! try_move {
            ($n:expr)=> {{
                let n=$n;
                if n!=b {
                    let value=self.chance_node(n,lv,cprob);
                    if value.is_nan(){return ABORT}
                    if value>best {best=value}
                }
            }};
        }
        try_move!(self.tables.horizontal(bt,false).transpose());
        try_move!(self.tables.horizontal(bt,true).transpose());
        try_move!(self.tables.horizontal(b,false));
        try_move!(self.tables.horizontal(b,true));
        if best==f64::NEG_INFINITY {0.0} else {best}
    }

    /// Both spawned alternatives arrive at leaves. Reuse the unchanged
    /// six row/column table values; preserve the original eight-add order.
    #[inline(always)]
    fn leaf_pair<const I:usize,const J:usize>(
        t:&[f32],r:usize,c:usize,rows:[f64;4],cols:[f64;4],total:&mut f64
    ) {
        const MASKS:[usize;4]=[1,1<<5,1<<10,1<<15];
        let rs=MASKS[J];let cs=MASKS[I];
        macro_rules! one {
            ($rank:expr,$p:expr) => {{
                let v=unsafe{*t.get_unchecked(r | (rs*$rank)) as f64};
                let n=unsafe{*t.get_unchecked(c | (cs*$rank)) as f64};
                let row_sum = if I==0 {v+rows[1]+rows[2]+rows[3]}
                    else if I==1 {rows[0]+v+rows[2]+rows[3]}
                    else if I==2 {rows[0]+rows[1]+v+rows[3]}
                    else {rows[0]+rows[1]+rows[2]+v};
                let full = if J==0 {row_sum+n+cols[1]+cols[2]+cols[3]}
                    else if J==1 {row_sum+cols[0]+n+cols[2]+cols[3]}
                    else if J==2 {row_sum+cols[0]+cols[1]+n+cols[3]}
                    else {row_sum+cols[0]+cols[1]+cols[2]+n};
                *total += $p*full;
            }};
        }
        one!(1,0.9);one!(2,0.1);
    }

    #[inline]
    fn chance_leaves(&mut self,b:Board,mask:u32,hit_limit:bool)->f64 {
        let leaf_count=mask.count_ones()*2;
        // Entire leaf-only chance subtree has no TT writes. On budget
        // exhaustion its partial score is discarded, so account for the
        // exact nodes the reference would visit and abort before extra work.
        let remaining=self.cap-self.nodes;
        if leaf_count>remaining {
            if hit_limit && remaining>0 {self.hit_limit=true}
            self.nodes=self.cap;
            return ABORT
        }
        self.nodes+=leaf_count;
        if hit_limit {self.hit_limit=true}
        let t=&self.tables.heuristic;
        let cols=b.transpose().0;
        let mut rh=[0.;4];let mut ch=[0.;4];
        unsafe {
            for i in 0..4 {
                rh[i]=*t.get_unchecked(b.0[i] as usize) as f64;
                ch[i]=*t.get_unchecked(cols[i] as usize) as f64;
            }
        }
        let mut total=0.;
        macro_rules! visit {
            ($i:expr,$j:expr)=>{if mask & (1<<($i*4+$j))!=0 {
                Self::leaf_pair::<$i,$j>(t,b.0[$i] as usize,cols[$j] as usize,rh,ch,&mut total);
            }};
        }
        visit!(0,0);visit!(0,1);visit!(0,2);visit!(0,3);
        visit!(1,0);visit!(1,1);visit!(1,2);visit!(1,3);
        visit!(2,0);visit!(2,1);visit!(2,2);visit!(2,3);
        visit!(3,0);visit!(3,1);visit!(3,2);visit!(3,3);
        total
    }

    #[inline]
    fn chance_node(&mut self,b:Board,lv:u8,cprob:f64)->f64 {
        let need=self.limit-lv;
        let (a,keyb)=b.identity();
        let ag=a | ((self.generation as u64)<<40);
        let slot=b.slot();
        let e=unsafe{*self.cache.get_unchecked(slot)};
        if e.a_gen==ag && (e.b_rem&((1u64<<40)-1))==keyb && ((e.b_rem>>40)as u8)>=need {
            self.hits+=1;
            return e.value;
        }
        let mut mask=self.tables.empty_mask(b);
        if mask==0 {return self.tables.eval(b)}
        let empties=mask.count_ones() as f64;
        let cp=cprob/empties;
        let cp2=cp*0.9;
        let cp4=cp*0.1;
        let nl=lv+1;
        let total=if nl>=self.limit || cp2<CPROB {
            let v=self.chance_leaves(b,mask,nl>=self.limit);
            if v.is_nan(){return ABORT}
            v
        } else {
            let mut total=0.0;
            while mask!=0 {
                let bit=mask.trailing_zeros();
                let v2=self.max_node(b.spawn(bit,1),nl,cp2);
                if v2.is_nan(){return ABORT}
                total += 0.9*v2;
                let v4=self.max_node(b.spawn(bit,2),nl,cp4);
                if v4.is_nan(){return ABORT}
                total += 0.1*v4;
                mask &= mask - 1;
            }
            total
        };
        let res=total/empties;
        unsafe{*self.cache.get_unchecked_mut(slot)=Entry{a_gen:ag,b_rem:keyb|((need as u64)<<40),value:res}};
        res
    }

    // Upstream depth is evaluated at CHANCE entry, before spawning a tile.
    // The original C++ uses float accumulators and a fresh cache per root move.
    // Retain the bounded direct-mapped full-key cache and five-bit movement.
    fn init_adaptive_heuristic(&mut self) {
        if self.adaptive_heuristic.is_some(){return}
        let mut table=vec![0.;ROWS].into_boxed_slice();
        for (i,h) in table.iter_mut().enumerate(){
            let ranks=[i&31,(i>>5)&31,(i>>10)&31,(i>>15)&31];
            let (mut sum,mut left,mut right)=(0f32,0f32,0f32);
            let (mut empty,mut merges,mut prev,mut counter)=(0u32,0u32,0usize,0u32);
            for &r in &ranks {
                sum=(sum as f64+PW_SUM[r]) as f32;
                if r==0 {empty+=1} else {
                    if prev==r {counter+=1} else if counter>0 {merges+=1+counter;counter=0}
                    prev=r;
                }
            }
            if counter>0 {merges+=1+counter}
            for j in 1..4{
                let a=ranks[j-1];let b=ranks[j];
                if a>b {left=(left as f64+PW_MONO[a]-PW_MONO[b]) as f32}
                else {right=(right as f64+PW_MONO[b]-PW_MONO[a]) as f32}
            }
            *h=200000f32+270f32*empty as f32+700f32*merges as f32-47f32*left.min(right)-11f32*sum;
        }
        self.adaptive_heuristic=Some(table);
    }
    #[inline]
    fn upstream_eval(&self,b:Board)->f32{
        let t=self.adaptive_heuristic.as_ref().unwrap();
        let a=b.0;let c=b.transpose().0;
        let r=t[a[0] as usize]+t[a[1] as usize]+t[a[2] as usize]+t[a[3] as usize];
        let q=t[c[0] as usize]+t[c[1] as usize]+t[c[2] as usize]+t[c[3] as usize];
        r+q
    }
    #[inline]
    fn upstream_chance(&mut self,b:Board,depth:u8,p:f32)->f32 {
        if p<0.0001f32 || depth>=self.limit {return self.upstream_eval(b)}
        let remain=self.limit-depth;
        let (a,k)=b.identity();
        let ag=a|((self.generation as u64)<<40);
        let slot=b.slot();let e=self.cache[slot];
        if depth<15 && e.a_gen==ag && e.b_rem&((1u64<<40)-1)==k && (e.b_rem>>40) as u8>=remain {
            self.hits+=1;return e.value as f32
        }
        let mut mask=self.tables.empty_mask(b);
        if mask==0{return self.upstream_eval(b)}
        let n=mask.count_ones() as f32;
        let cp=p/n;
        let mut total=0f32;
        while mask!=0 {
            let bit=mask.trailing_zeros();
            let v2=self.upstream_max(b.spawn(bit,1),depth+1,cp*0.9f32);
            if v2.is_nan(){return f32::NAN}
            total+=0.9f32*v2;
            let v4=self.upstream_max(b.spawn(bit,2),depth+1,cp*0.1f32);
            if v4.is_nan(){return f32::NAN}
            total+=0.1f32*v4;
            mask&=mask-1;
        }
        let v=total/n;
        if depth<15 {self.cache[slot]=Entry{a_gen:ag,b_rem:k|((remain as u64)<<40),value:v as f64}}
        v
    }
    #[inline]
    fn upstream_max(&mut self,b:Board,depth:u8,p:f32)->f32{
        if self.nodes==self.cap {return f32::NAN}
        self.nodes+=1;
        let bt=b.transpose();
        // The upstream zero floor assumes the original 4-bit score domain.
        // For double 32768 / rank 16+ only, allow negative legal scores and
        // penalize true death, rather than preferring a terminal branch.
        let mut best=if self.adaptive_high {f32::NEG_INFINITY} else {0.};
        for d in 0..4{
            let moved=self.tables.move_board(b,bt,d);
            if moved!=b{
                let v=self.upstream_chance(moved,depth,p);
                if v.is_nan(){return f32::NAN}
                best=best.max(v);
            }
        }
        if best==f32::NEG_INFINITY {-1e9} else {best}
    }
    fn search_adaptive(&mut self,b:Board)->i32{
        self.result=SearchResult{dir:-2,..Default::default()};
        if !b.valid(){return -2}
        let bt=b.transpose();
        let mut legal=[(0,Board([0;4]));4];let mut n=0;
        for d in 0..4{
            let m=self.tables.move_board(b,bt,d);
            if m!=b{legal[n]=(d,m);n+=1}
        }
        if n==0 {self.result.dir=-1;return -1}
        if n==1 {self.result=SearchResult{dir:legal[0].0,forced:true,..Default::default()};return legal[0].0}
        self.init_adaptive_heuristic();
        self.adaptive_high=b.beyond_upstream();
        self.limit=b.distinct_nonzero().saturating_sub(2).max(3) as u8;
        self.cap=u32::MAX;self.nodes=0;self.hits=0;
        let (mut best,mut dir)=(f32::NEG_INFINITY,-2);
        for &(d,m) in &legal[..n]{
            self.generation=self.generation.wrapping_add(1);
            if self.generation==0 {self.cache.fill(Entry::default());self.generation=1}
            let v=self.upstream_chance(m,0,1.);
            // No partial move is accepted, even at the deterministic integer cap.
            if v.is_nan(){return -2}
            if v>best{best=v;dir=d}
        }
        self.result=SearchResult{dir,depth:self.limit as u32,nodes:self.nodes,value:best as f64,hits:self.hits,forced:false};
        dir
    }

    fn search(&mut self,b:Board,budget:u32)->i32 {
        self.result=SearchResult{dir:-2,..Default::default()};
        if !b.valid() || budget==0 {return -2}
        let bt=b.transpose();
        let mut legal=[(0,Board([0;4]));4];
        let mut nlegal=0;
        for d in 0..4 {
            let moved=self.tables.move_board(b,bt,d);
            if moved!=b {
                legal[nlegal]=(d,moved);
                nlegal+=1;
            }
        }
        if nlegal==0 {self.result.dir=-1;return -1}
        if nlegal==1 {
            self.result=SearchResult{dir:legal[0].0,forced:true,..Default::default()};
            return self.result.dir;
        }
        self.cap=budget;self.nodes=0;self.hits=0;
        self.generation=self.generation.wrapping_add(1);
        if self.generation==0 {
            self.cache.fill(Entry::default());
            self.generation=1;
        }
        let (mut best_dir,mut best_value,mut reached)=(legal[0].0,0.0,0u32);
        'outer: for limit in 1..=MAXLV {
            self.limit=limit;self.hit_limit=false;
            let mut lb=-1;let mut lv=f64::NEG_INFINITY;
            for &(dir,moved) in &legal[..nlegal]{
                let v=self.chance_node(moved,0,1.0);
                if v.is_nan(){break 'outer}
                if v>lv {lv=v;lb=dir}
            }
            best_dir=lb;best_value=lv;reached=limit as u32;
            if !self.hit_limit {break}
        }
        self.result=SearchResult{dir:best_dir,depth:reached,nodes:self.nodes,value:best_value,hits:self.hits,forced:false};
        best_dir
    }
}

thread_local! {
    static ENGINE:RefCell<Option<Engine>> = const {RefCell::new(None)};
}

#[no_mangle]
pub extern "C" fn init()->i32 {
    ENGINE.with(|e|{let mut e=e.borrow_mut(); if e.is_none(){*e=Some(Engine::new());}1})
}
#[no_mangle]
pub extern "C" fn search(r0:u32,r1:u32,r2:u32,r3:u32,node_budget:u32)->i32 {
    ENGINE.with(|e| {
        let mut e=e.borrow_mut();
        if e.is_none(){*e=Some(Engine::new());}
        e.as_mut().unwrap().search(Board([r0,r1,r2,r3]),node_budget)
    })
}
#[no_mangle]
pub extern "C" fn search_adaptive(r0:u32,r1:u32,r2:u32,r3:u32)->i32 {
    ENGINE.with(|e| {
        let mut e=e.borrow_mut();
        if e.is_none(){*e=Some(Engine::new());}
        e.as_mut().unwrap().search_adaptive(Board([r0,r1,r2,r3]))
    })
}
fn result()->SearchResult {
    ENGINE.with(|e|e.borrow().as_ref().map(|e|e.result).unwrap_or_default())
}
#[no_mangle] pub extern "C" fn result_depth()->u32{result().depth}
#[no_mangle] pub extern "C" fn result_nodes()->u32{result().nodes}
#[no_mangle] pub extern "C" fn result_value()->f64{result().value}
#[no_mangle] pub extern "C" fn result_tt_hits()->u32{result().hits}
#[no_mangle] pub extern "C" fn result_forced()->u32{result().forced as u32}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transposed_board(){
        let b=Board([0x20c41,0x41cc5,0x62d49,0x83dcd]);
        assert_eq!(b.transpose().transpose().0,b.0);
        let mut slow=[0;4];
        for (i,r) in b.0.iter().enumerate(){for j in 0..4 {slow[j] |= ((r>>(j*5))&31)<<(i*5);}}
        assert_eq!(b.transpose().0,slow);
    }
    #[test]
    fn high_rank(){
        let mut e=Engine::new();
        let b=Board([15|(15<<5)|(16<<10)|(16<<15),0,0,0]);
        assert_eq!(e.tables.horizontal(b,false).0,[16|(17<<5),0,0,0]);
        assert_eq!(e.search(Board([0;4]),10),-1);
        assert_eq!(e.search(Board([1,0,0,0]),1),1); // first legal direction down
    }
}
