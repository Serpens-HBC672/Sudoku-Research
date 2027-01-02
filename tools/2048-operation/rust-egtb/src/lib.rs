// SPDX-License-Identifier: GPL-3.0-only
// Port of the WASM AIPlayer search in game-difficulty/2048EndgameTablebase
// pinned 02a13cfd15d381a97c0b2de2020ceb6a0fbe4309.
// Row scores, masking, cache policy and deterministic clock polling are preserved.
mod masks;
use masks::*;
const NIB:u64=0x1111111111111111;
const WEIGHTS:[i32;16]=[0,2,4,8,16,32,64,128,248,388,488,518,519,519,519,520];
#[cfg(target_arch="wasm32")]
#[link(wasm_import_module="env")]
extern "C" {fn clock_ms()->f64;}
#[cfg(not(target_arch="wasm32"))]
fn clock_ms()->f64 {0.0}
#[inline(always)] fn tick()->f64{unsafe{clock_ms()}}
#[inline(always)] fn transpose(mut b:u64)->u64{
 b=(b&0xFF00FF0000FF00FF)|((b&0x00FF00FF00000000)>>24)|((b&0x00000000FF00FF00)<<24);
 (b&0xF0F00F0FF0F00F0F)|((b&0x0F0F00000F0F0000)>>12)|((b&0x0000F0F00000F0F0)<<12)
}
#[inline(always)] fn mask(board:u64,t:i32)->u64{
 let ev=board&0x0f0f0f0f0f0f0f0f;let od=(board>>4)&0x0f0f0f0f0f0f0f0f;
 let add=(0x80-t) as u64*0x0101010101010101;let e=(ev+add)&0x8080808080808080;let o=(od+add)&0x8080808080808080;
 board|((e>>3)-(e>>7))|(((o>>3)-(o>>7))<<4)
}
fn diff(a:[i32;4])->i32{
 let mut d=a[0];for x in 0..3 {if a[x]<a[x+1]{if a[x]>400{d+=(a[x]<<1)+(a[x+1]-a[x])*x as i32}
 else if a[x]>300&&x==1&&a[0]>a[1]{d+=a[x]<<1}else{d-=(a[x+1]-a[x])<<3;d-=a[x+1]*3;if x<2&&a[x+2]<a[x+1]&&a[x+1]>30{d-=80.max(a[x+1]);}}}
 else if x<2{d+=a[x+1]+a[x]}else{d+=(a[x+1]+a[x])/2}}
 if a[0]>400&&a[1]>300&&a[2]>200&&a[2]>a[3]&&a[3]<300{d+=a[3]>>2}
 let t=if a[0].min(a[3])<32{-16384}else if (a[0]<a[1]&&a[0]<400)||(a[3]<a[2]&&a[3]<400){-a[1].max(a[2])*10}else{
  ((a[0] as f64*1.8+a[3] as f64*1.8)+a[1].max(a[2]) as f64*1.5+160.min(a[1].min(a[2])) as f64*2.5) as i32-if a[1].min(a[2])<8{60}else{0}};
 let sum=a[1]+a[2]+a[3];d.max(t)/4-if a[0]>100&&((a.iter().filter(|&&v|v==0).count()>1&&sum<32)||sum<12){4}else{0}
}
#[inline] fn line_weights(row:u16)->[i32;4]{std::array::from_fn(|i|WEIGHTS[((row>>(i*4))&15) as usize])}
fn row_move(row:u16,reverse:bool)->(u16,u16){
 let mut n=[0u8;4];let mut k=0;
 for i in 0..4 {let sh=if reverse{i*4}else{(3-i)*4};let v=((row>>sh)&15) as u8;if v!=0{n[k]=v;k+=1}}
 let(mut i,mut j,mut r,mut score)=(0,0,0u16,0u32);
 while i<k{let mut v=n[i];if i+1<k&&n[i+1]==v&&v!=15{v+=1;i+=1;score+=1u32<<v}let sh=if reverse{j*4}else{(3-j)*4};r|=(v as u16)<<sh;i+=1;j+=1}
 (r,score.min(65535) as u16)
}
struct Tables { mv:Box<[u64]>, eval:Box<[u32]> }
#[inline(always)] fn pack_eval(a:i32,b:i32)->u32{((a+8192) as u32)|(((b+8192) as u32)<<16)}
impl Tables {
 fn new()->Self {let mut mv=vec![0u64;65536].into_boxed_slice();let mut eval=vec![0u32;65536].into_boxed_slice();
 for i in 0..65536 {let r=i as u16;let(l,v)=row_move(r,false);let(rr,_)=row_move(r,true);mv[i]=((l^r) as u64)|(((rr^r) as u64)<<16)|((v as u64)<<32);
 let a=line_weights(r);let f=diff(a);let g=diff([a[3],a[2],a[1],a[0]]);assert!((-8192..7800).contains(&f)&&(-8192..7800).contains(&g));eval[i]=pack_eval(f,g);}Self{mv,eval}}
 #[inline(always)] fn move_pair(&self,b:u64)->(u64,u64,u32){
  // One 64-bit load per row supplies both XOR deltas and score. Compute
  // both directions together, and transpose the vertical board exactly once.
  let e0=unsafe{*self.mv.get_unchecked((b&65535) as usize)};
  let e1=unsafe{*self.mv.get_unchecked(((b>>16)&65535) as usize)};
  let e2=unsafe{*self.mv.get_unchecked(((b>>32)&65535) as usize)};
  let e3=unsafe{*self.mv.get_unchecked((b>>48) as usize)};
  let l=(e0&65535)|((e1&65535)<<16)|((e2&65535)<<32)|((e3&65535)<<48);
  let r=((e0>>16)&65535)|(e1&0xffff0000)|((e2&0xffff0000)<<16)|((e3&0xffff0000)<<32);
  (b^l,b^r,((e0>>32)+(e1>>32)+(e2>>32)+(e3>>32)) as u32)
 }
 #[inline(always)] fn moves(&self,b:u64)->[(u64,u32);4] {let(l,r,s)=self.move_pair(b);let(u,d,t)=self.move_pair(transpose(b));[(l,s),(r,s),(transpose(u),t),(transpose(d),t)]}
 #[inline(always)] fn eval_line(&self,b:u64)->i32{
  let a=unsafe{*self.eval.get_unchecked((b&65535) as usize)};
  let c=unsafe{*self.eval.get_unchecked(((b>>16)&65535) as usize)};
  let d=unsafe{*self.eval.get_unchecked(((b>>32)&65535) as usize)};
  let e=unsafe{*self.eval.get_unchecked((b>>48) as usize)};
  // All biased lane values are 0 <= v < 16384; four additions cannot carry between lanes.
  let v=a+c+d+e;
  ((v&65535).max(v>>16) as i32)-32768
 }
 fn update(&mut self,b:u64,f1:bool,f2:bool,f3:bool,f4:bool){
  let apply=get_22_mask(b)>0;
  for (i,j,bonus) in [(0x78ff,0xff87,300),(0x7fff,0xfff7,320),(0x8fff,0xfff8,360)]{
   let sc=diff(line_weights(i as u16))+if apply&&f3{bonus}else{0};
   self.eval[i]=(self.eval[i]&0xffff0000)|((sc+8192) as u32);
   self.eval[j]=(self.eval[j]&65535)|(((sc+8192) as u32)<<16)
  }
  for (i,j,b1,b2) in [(0x2fff,0xfff2,4,-4),(0x3fff,0xfff3,12,-10),(0x4fff,0xfff4,18,-16),(0x5fff,0xfff5,24,-20),(0x6fff,0xfff6,25,-8)]{
   let sc=diff(line_weights(i as u16))+if apply&&f1{b1}else if apply&&f2{b2}else if apply&&f4{b1>>1}else{0};
   self.eval[i]=(self.eval[i]&0xffff0000)|((sc+8192) as u32);
   self.eval[j]=(self.eval[j]&65535)|(((sc+8192) as u32)<<16)
  }
 }
}
#[derive(Default)] struct Merge {target:u8,initial_mass:u32}
impl Merge {
 fn reset(&mut self,b:u64){let mut c=[0u8;16];for i in 0..16{c[((b>>(i*4))&15) as usize]+=1}let mut g=0;for i in 1..15{if c[i]>=2{c[i+1]+=c[i]/2;g=i+1}}
 self.target=if g>=8{g as u8}else{0};self.rebase(b)}
 #[inline(always)] fn mass(&self,b:u64)->u32{
  let add=(0x80-self.target as u64)*0x0101010101010101;
  let ev=(((b&0x0f0f0f0f0f0f0f0f)+add)&0x8080808080808080)>>7;
  let od=((((b>>4)&0x0f0f0f0f0f0f0f0f)+add)&0x8080808080808080)>>3;
  let mut m=ev|od;let mut r=0;while m!=0{let p=m.trailing_zeros();r+=1u32<<((b>>p)&15);m&=m-1}r
 }
 fn rebase(&mut self,b:u64){self.initial_mass=if self.target!=0{self.mass(b)}else{0}}
 #[inline(always)] fn pending(&self,b:u64)->bool{self.target!=0&&self.mass(b)<=self.initial_mass}
 #[inline] fn threshold(&self,t:i32)->i32{t.max(self.target as i32)}
}
#[repr(C,align(64))] struct Bucket([u64;8]);
struct Player{
 b:u64,stop:bool,max_d:i32,max_layer:i32,best:u8,board_sum:u32,node:u64,deadline:f64,
 do_check:u8,masked:u8,fixed:u64,prune:u8,initial:i32,threshold:i32,scores:[i32;4],dead:i32,merge:Merge,
 buckets:Box<[Bucket]>,cache_mask:usize
}
impl Player{
 fn new(b:u64)->Self{
 let mut v=Vec::with_capacity(524288);v.resize_with(524288,||Bucket([0;8]));
 Self{b,stop:false,max_d:3,max_layer:5,best:0,board_sum:0,node:0,deadline:0.0,do_check:0,masked:0,fixed:0,prune:0,initial:0,threshold:4000,scores:[-131072;4],dead:131072,merge:Merge::default(),buckets:v.into_boxed_slice(),cache_mask:524287}}
 #[inline(always)] fn reset_cache(&mut self,n:usize){self.cache_mask=n-1;for bucket in &mut self.buckets[..n]{bucket.0=[0;8]}}
 #[inline(always)] fn sig(b:u64)->u32{((b^(b>>31)).wrapping_mul(0x1a7daf1b).wrapping_add(b)>>21) as u32}
 #[inline(always)] fn hash(&self,mut b:u64)->usize{b=(b^(b>>27)).wrapping_mul(0x1a85ec53).wrapping_add(b>>23).wrapping_add(b);(b^(b>>27)).wrapping_mul(0x1a85ec53).wrapping_add(b>>23).wrapping_add(b) as usize&self.cache_mask}
 #[cfg(all(target_arch="wasm32",target_feature="simd128"))]
 #[inline(always)] fn sig_matches(bucket:&[u64;8],sig:u32)->u32 {
  // Four SIMD loads inspect all eight 32-bit signatures simultaneously. The
  // odd lanes are the upper halves of the existing packed 64-bit entries.
  use std::arch::wasm32::*;
  let p=bucket.as_ptr();
  let key=u32x4_splat(sig);
  unsafe {
   ((i32x4_bitmask(u32x4_eq(v128_load(p.cast()),key)) as u32)
   |((i32x4_bitmask(u32x4_eq(v128_load(p.add(2).cast()),key)) as u32)<<4)
   |((i32x4_bitmask(u32x4_eq(v128_load(p.add(4).cast()),key)) as u32)<<8)
   |((i32x4_bitmask(u32x4_eq(v128_load(p.add(6).cast()),key)) as u32)<<12))&0xaaaa
  }
 }
 #[inline(always)] fn lookup(&self,idx:usize,b:u64,depth:i32)->Option<i32>{
 let sig=Self::sig(b);let bucket=unsafe{&self.buckets.get_unchecked(idx).0};
 #[cfg(all(target_arch="wasm32",target_feature="simd128"))]
 {
  let mut m=Self::sig_matches(bucket,sig);
  while m!=0{let i=m.trailing_zeros() as usize/2;let e=unsafe{*bucket.get_unchecked(i)};
   if e!=0&&((e>>6)&63) as i32>=depth{return Some(((e>>12)&0xfffff) as i32-524288)}m&=m-1;
  }
 }
 #[cfg(not(all(target_arch="wasm32",target_feature="simd128")))]
 for &e in bucket{if e!=0&&(e>>32) as u32==sig&&((e>>6)&63) as i32>=depth{return Some(((e>>12)&0xfffff) as i32-524288)}}
 None
 }
 #[inline(always)] fn update(&mut self,idx:usize,b:u64,mut depth:i32,score:i32,n:u64){
 let sig=Self::sig(b);if score<=-self.dead+32{depth=63}
 let effort=63-n.leading_zeros();let ent=((sig as u64)<<32)|((((score+524288) as u64)&0xfffff)<<12)|((depth as u64)<<6)|effort as u64;
 let buck=unsafe{&mut self.buckets.get_unchecked_mut(idx).0};
 #[cfg(all(target_arch="wasm32",target_feature="simd128"))]
 {
 use std::arch::wasm32::*;
 // Signature hit detection does not depend on replacement cost.
 let mut m=Self::sig_matches(buck,sig);
 while m!=0 {
   let i=m.trailing_zeros() as usize/2;let e=unsafe{*buck.get_unchecked(i)};
   if e!=0{if depth>((e>>6)&63) as i32{unsafe{*buck.get_unchecked_mut(i)=ent}}return}
   m&=m-1;
 }
 // On a miss, preserve last-empty / first-minimal-effort tie ordering.
 let z=i64x2_splat(0);let p=buck.as_ptr();
 let (a,b,c,d)=unsafe{(v128_load(p.cast()),v128_load(p.add(2).cast()),v128_load(p.add(4).cast()),v128_load(p.add(6).cast()))};
 let empty=(i64x2_bitmask(i64x2_eq(a,z)) as u32)|((i64x2_bitmask(i64x2_eq(b,z)) as u32)<<2)|((i64x2_bitmask(i64x2_eq(c,z)) as u32)<<4)|((i64x2_bitmask(i64x2_eq(d,z)) as u32)<<6);
 let i=if empty!=0{31-empty.leading_zeros() as usize}else{
  // Pack efforts into contiguous u32 lanes from the loaded bucket.
  let a=i32x4_shuffle::<0,2,4,6>(a,b);
  let b=i32x4_shuffle::<0,2,4,6>(c,d);
  let a=v128_and(a,u32x4_splat(63));let b=v128_and(b,u32x4_splat(63));
  let v=u32x4_min(a,b);
  let v=u32x4_min(v,i32x4_shuffle::<2,3,0,1>(v,v));
  let v=u32x4_min(v,i32x4_shuffle::<1,0,3,2>(v,v));
  let m=(i32x4_bitmask(u32x4_eq(a,v)) as u32)|((i32x4_bitmask(u32x4_eq(b,v)) as u32)<<4);
  m.trailing_zeros() as usize
 };
 unsafe{*buck.get_unchecked_mut(i)=ent}
 }
 #[cfg(not(all(target_arch="wasm32",target_feature="simd128")))]
 {
 let(mut min_i,mut min_v)=(0,255);
 for (i,&e) in buck.iter().enumerate(){
 if e==0{min_v=0;min_i=i;continue}
 if (e>>32) as u32==sig{if depth>((e>>6)&63) as i32{buck[i]=ent}return}
 let v=(e&63) as u32;if v<min_v{min_v=v;min_i=i}}
 buck[min_i]=ent;
 }
 }
 #[inline(always)] fn evaluate(&self,t:&Tables,b:u64)->i32{t.eval_line(b)+t.eval_line(transpose(b))-if self.do_check!=0{check_corner(b,self.masked)}else{0}}
 #[inline(always)] fn reward(s:u32)->i32{let s=s as i32;if s<200{0.max((s>>2)-10)}else if s<500{(s>>1)-12}else if s<1000{(s>>1)+144}else if s<2000{s+800}else{4000}}
 #[inline(always)] fn search0(&mut self,t:&Tables,b:u64)->i32{
  self.node+=4;let mut best=-self.dead;let tb=transpose(b);
  let (l,r,s)=t.move_pair(b);let (u,d,v)=t.move_pair(tb);
  let rs=Self::reward(s);let rv=Self::reward(v);
  for m in [l,r]{if m!=b{best=best.max(self.evaluate(t,m)+rs)}}
  for m in [u,d]{if m!=tb{let sm=transpose(m);let q=t.eval_line(m)+t.eval_line(sm)-if self.do_check!=0{check_corner(sm,self.masked)}else{0};
    best=best.max(q+rv)}}best
 }
 fn chance(&mut self,t:&Tables,b:u64,depth:i32,sum:i32)->(i32,u64){
 let now=self.node;self.node+=1;
 if now&1048575==0&&tick()>=self.deadline{self.stop=true}
 if self.stop{return (0,1)}
 if depth<self.max_d-2{let v=self.evaluate(t,b);if sum>self.max_layer{return(v,1)}
 if b&self.fixed!=self.fixed||v<self.initial-self.threshold{return(-self.dead,1)}}
 let mut e=(!(b|(b>>1)|(b>>2)|(b>>3)))&NIB;let count=e.count_ones();
 let mut eff=depth;if count>4&&self.masked<4 {let ord=if count>5{3}else{4};if depth>ord{let cap=if self.merge.pending(b){if count>5{6}else{7}}else{ord};eff=depth.min(cap)}}
 let idx=self.hash(b);if let Some(v)=self.lookup(idx,b,eff){return(v,2)}
 let mut sum_v=0i64;let mut nodes=1u64;
 while e!=0{let pos=e.trailing_zeros();let (s4,n4)=self.search(t,b|(2u64<<pos),eff-1,sum+2);
 let(s2,n2)=self.search(t,b|(1u64<<pos),eff-1,sum+1);
 nodes+=n4+n2;sum_v+=(s2 as i64*58983+s4 as i64*6553)>>16;e&=e-1}
 let v=(sum_v/count as i64) as i32;self.update(idx,b,eff,v,nodes);(v,nodes)
 }
 fn search(&mut self,t:&Tables,b:u64,depth:i32,sum:i32)->(i32,u64){
 if self.stop{return(0,1)}
 if depth<=0{return(self.search0(t,b),1)}
 let mut best=-self.dead;let mut nodes=1u64;
 for (i,(m,s)) in t.moves(b).into_iter().enumerate(){if m!=b{
 let cd=if depth<self.max_d-2&&s>250&&s<2000{(s.leading_zeros() as i32-16).min(depth.max(2))}else{depth};
 let (v,n)=self.chance(t,m,cd,sum);let v=v+Self::reward(s)+if depth>=self.max_d-2{1}else{0};
 nodes+=n;if v>best{best=v;if depth==self.max_d{self.best=(i+1) as u8}}
 if depth==self.max_d{self.scores[i]=v;self.node+=n}
 }}
 (best,nodes)
 }
 fn apply_mask(&mut self,t:&mut Tables)->u64{
 let mut c=[0u8;16];let mut small=0;self.board_sum=0;self.fixed=0;
 for i in 0..16{let x=((self.b>>(i*4))&15) as usize;c[x]+=1;if x>0{self.board_sum+=1u32<<x;if x<9{small+=1u32<<x}}}
 let gt128=c[8..].iter().map(|&i|i as i32).sum::<i32>();let gt256=c[9..].iter().map(|&i|i as i32).sum::<i32>();let distinct=c[9..15].iter().all(|&v|v<=1);
 let mut i=8;while i<16&&c[i]!=0{i+=1}i+=1;let mut large=0;
 while i<16{if c[i]==2&&i<15{large=0;break}large+=c[i] as i32;i+=1}
 self.threshold=if large>4{if self.prune==0{5600}else{3200}}else{if self.prune==0{8400}else{4000}};
 let rem=self.board_sum%1024;
 self.dead=if gt128<=4{262144}else if rem<8||rem>1008||gt128==5{131072}else if gt256>5&&distinct{if gt128==8&&(c[7]==1||c[6]>=1){4096}else if gt256>=6&&960<rem{32768}else{48000}}else{65536};
 if !distinct{return self.b}
 let a1=(rem>=48||(rem>12&&small==rem))&&rem<=512&&c[9]==0;let a2=rem>=512||rem<6;
 let b=mask(self.b,self.merge.threshold(if a1||a2{if rem>1000{11}else{9}}else{12}));
 self.masked=((b&(b>>1)&(b>>2)&(b>>3)&NIB).count_ones()) as u8;
 let mut min_mask=0;let mut acc=0u8;if self.masked>0{for i in (0..16).rev(){acc+=c[i];if acc>=self.masked{min_mask=i;break}}}
 let gt512=c[10..].iter().map(|&i|i as i32).sum::<i32>();let sum=self.board_sum;
 let f1=gt512==5&&(c[9]==1||c[8]>0)&&sum%512<72;
 let f2=((gt512==6||(gt512==5&&c[9]==1))&&rem<72)||(gt512==5&&c[9]==0&&(c[8]==1||c[7]>0)&&sum%256<72);
 let f3=gt512>=4&&self.masked>=5&&sum%256>132&&sum%256<234;
 let f4=gt512==4&&c[9]==1&&c[10]==1&&sum%256<60;
 t.update(b,f1,f2,f3,f4);
 let five=(sum>62000&&sum<65520||c[11..].iter().map(|&x|x as i32).sum::<i32>()==4&&c[10]==0)&&(rem<24||rem>996);
 self.fixed=if self.masked>=5&&c[0]>=3{get_22_mask(b)|get_21_mask(b)}
 else if (min_mask==12&&self.masked==4)||(min_mask==11&&self.masked==5)||(min_mask==10&&self.masked==6)||(self.masked>=5&&(large>5||(sum%256>48&&sum%256<224)||five)){get_23_mask(b)|get_22_mask(b)}
 else if self.do_check!=0||(self.prune==0&&(large>2||large==0))||((sum%256>246||sum%256<24)&&((large<5&&large>2)||large==0))||c[7]>1||(c[6]>1&&c[7]==1){0}
 else if self.masked>=4{get_22_mask(b)|get_21_mask(b)}
 else if self.masked==3&&gt512==3&&sum%512>24{get_21_mask(b)|get_20_mask(b)}
 else if self.masked>=2&&gt512==2&&sum%512>16{get_20_mask(b)}else{0};
 b
 }
 fn start(&mut self,t:&mut Tables,d:i32,timeout:i32){
 self.stop=false;self.best=0;self.max_d=d;
 // C++ get_max_layer uses promoted float 0.1f.
 let rate=0.1f32 as f64;let df=d as f64;self.max_layer=(2.0*df).min((df*(1.0+rate)+3.72*(df*rate*(1.0-rate)).sqrt()).ceil()) as i32;
 self.deadline=tick()+if timeout>0{timeout as f64}else{3600000.0};
 self.reset_cache(if d<3{4096}else if d<4{16384}else if d<5{65536}else if d<7{262144}else{524288});
 self.initial=self.evaluate(t,self.b);self.node=0;self.scores=[-self.dead;4];
 self.merge.reset(self.b);let b=self.apply_mask(t);self.merge.rebase(b);
 self.search(t,b,d,0);
 if self.best!=0&&self.fixed!=0 {let best=self.scores[self.best as usize-1];
 if best<(-2000).min(-(self.dead>>2))||(self.masked<5&&best<480*self.masked as i32&&self.board_sum%512<160){
 self.fixed=0;self.masked=0;self.threshold=self.threshold.max(6000);self.reset_cache(self.cache_mask+1);self.merge.rebase(self.b);self.search(t,self.b,d,0);}}
 }
}
struct Engine{tables:Tables,player:Player}
static mut STATE:*mut Engine=std::ptr::null_mut();
#[inline(always)] fn state()->&'static mut Engine{unsafe{assert!(!STATE.is_null());&mut *STATE}}
#[no_mangle] pub extern "C" fn egtb_init(b:u64){unsafe{if STATE.is_null(){STATE=Box::into_raw(Box::new(Engine{tables:Tables::new(),player:Player::new(b)}))}else{let p=&mut state().player;
 p.b=b;p.stop=false;p.max_d=3;p.max_layer=5;p.best=0;p.board_sum=0;p.node=0;p.deadline=0.0;p.do_check=0;p.masked=0;p.fixed=0;p.prune=0;p.initial=0;p.threshold=4000;p.scores=[-131072;4];p.dead=131072;p.merge=Merge::default();p.cache_mask=524287;
 // All searches reset the active cache before lookup. Avoid clearing the unused 32 MiB here.
 }}}
#[no_mangle] pub extern "C" fn egtb_board(b:u64){let p=&mut state().player;p.best=0;p.b=b;p.node=0;p.merge=Merge::default()}
#[no_mangle] pub extern "C" fn egtb_prune(v:u32){state().player.prune=v as u8}
#[no_mangle] pub extern "C" fn egtb_do_check(v:u32){state().player.do_check=v as u8}
#[no_mangle] pub extern "C" fn egtb_stop(v:u32){state().player.stop=v!=0}
#[no_mangle] pub extern "C" fn egtb_clear(){let p=&mut state().player;p.reset_cache(p.cache_mask+1)}
#[no_mangle] pub extern "C" fn egtb_start(d:i32,timeout:i32){let s=state();s.player.start(&mut s.tables,d,timeout)}
#[no_mangle] pub extern "C" fn egtb_best()->u32{state().player.best as u32}
#[no_mangle] pub extern "C" fn egtb_score(d:usize)->i32{state().player.scores[d]}
#[no_mangle] pub extern "C" fn egtb_stopped()->u32{state().player.stop as u32}
#[no_mangle] pub extern "C" fn egtb_nodes()->u64{state().player.node}
#[no_mangle] pub extern "C" fn egtb_dead()->i32{state().player.dead}
#[no_mangle] pub extern "C" fn egtb_evaluate(b:u64)->i32{let s=state();s.player.evaluate(&s.tables,b)}
#[no_mangle] pub extern "C" fn egtb_move(b:u64,d:usize)->u64{state().tables.moves(b)[d-1].0}
