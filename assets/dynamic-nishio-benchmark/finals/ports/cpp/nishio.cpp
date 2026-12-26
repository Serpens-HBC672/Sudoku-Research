// Independent C++ fixed-workload port of Dynamic Nishio (legacy JS), preserving
// every first-match, branch order, rule, 200-round and 6790-call budget.
// This version uses compact copied derived state and incremental singleton sets;
// no solver, result cache, replay or puzzle-specific lookup.
#include <array>
#include <cstddef>
#include <bit>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <chrono>
#include <cstring>
#include <fstream>
#include <iostream>
#include <string>
#include <vector>
#include <algorithm>
#include <immintrin.h>

using Mask=uint16_t;
using Grid=std::array<uint8_t,81>;
using Masks=std::array<Mask,81>;
constexpr Mask FULL=511;
constexpr int LIMIT=6790,ROUND_LIMIT=200;
constexpr char PUZZLE[]="000000012000000003002300400001800005060070800000009000008500000900040500470006000";
constexpr int pop(unsigned m){return std::popcount(m);}
constexpr int first(unsigned m){return std::countr_zero(m);}
constexpr Mask bit(int d){return Mask(1u<<d);}
template<size_t N> struct Selector {
 std::array<uint64_t,N> mask{};
 std::array<uint8_t,N> shift{};
 constexpr void add(int i){mask[i>>6]|=1ull<<(i&63);}
 constexpr void finalize(){int n=0;for(size_t w=0;w<N;w++){shift[w]=n;n+=std::popcount(mask[w]);}}
 inline unsigned extract(const std::array<uint64_t,N>& words) const {
  unsigned ans=0;
  for(size_t w=0;w<N;w++)ans|=unsigned(_pext_u64(words[w],mask[w]))<<shift[w];
  return ans;
 }
};
struct Geometry {
 uint8_t cells[27][9]{},r[81]{},c[81]{},b[81]{},p[81]{},peer[81][20]{};
 uint16_t unitOffsets[81][3]{};
 uint8_t units[81][3]{},pr[9][3]{},pc[9][3]{},cl[18][3]{};
 Mask pos[81][3]{};
 std::array<uint8_t,512> gclass{},cclass{};
 std::array<Mask,3> group{7,56,448},boxcol{73,146,292};
 struct Combos{std::array<Mask,84> values{};uint8_t size{};};
 Combos pairs[512]{},triples[512]{};
 Selector<2> house[27]{};
 Selector<4> fishSelect[2][9]{};
 constexpr Geometry(){
  for(int i=0;i<81;i++){
   int rr=i/9,cc=i%9,bb=rr/3*3+cc/3,pp=rr%3*3+cc%3;
   r[i]=rr;c[i]=cc;b[i]=bb;p[i]=pp;
   units[i][0]=rr;units[i][1]=9+cc;units[i][2]=18+bb;
   pos[i][0]=bit(cc);pos[i][1]=bit(rr);pos[i][2]=bit(pp);
   for(int k=0;k<3;k++)unitOffsets[i][k]=units[i][k]*9;
   cells[rr][cc]=i;cells[9+cc][rr]=i;cells[18+bb][pp]=i;
  }
  for(int u=0;u<27;u++){for(int i:cells[u])house[u].add(i);house[u].finalize();}
  for(int t=0;t<2;t++)for(int d=0;d<9;d++){
   for(int j=0;j<9;j++)fishSelect[t][d].add((t*9+j)*9+d);
   fishSelect[t][d].finalize();
  }
  for(int i=0;i<81;i++){int n=0;for(int j=0;j<81;j++)
    if(i!=j&&(r[i]==r[j]||c[i]==c[j]||b[i]==b[j]))peer[i][n++]=j;}
  for(int i=0;i<512;i++){
   gclass[i]=cclass[i]=255;
   if(pop(i)>=2)for(int q=0;q<3;q++){
    if(!(i&~group[q]))gclass[i]=q;
    if(!(i&~boxcol[q]))cclass[i]=q;
   }
   for(int a=0;a<9;a++)if(i&bit(a))for(int b=a+1;b<9;b++)if(i&bit(b)){
    Mask m=bit(a)|bit(b);pairs[i].values[pairs[i].size++]=m;
    for(int c=b+1;c<9;c++)if(i&bit(c))triples[i].values[triples[i].size++]=m|bit(c);
   }
  }
  for(int b=0;b<9;b++)for(int q=0;q<3;q++){
   pr[b][q]=b/3*3+q;pc[b][q]=9+b%3*3+q;
  }
  for(int u=0;u<18;u++)for(int q=0;q<3;q++)cl[u][q]=18+(u<9?u/3*3+q:q*3+(u-9)/3);
 }
};
constexpr Geometry GEO{};
template<size_t N> struct Bitset {
 std::array<uint64_t,N> bits{};
 inline void set(int i){bits[i>>6]|=1ull<<(i&63);}
 [[gnu::always_inline]] inline void clear(int i){bits[i>>6]&=~(1ull<<(i&63));}
 inline int find() const{
  for(size_t n=0;n<N;n++)if(bits[n])return n*64+std::countr_zero(bits[n]);
  return -1;
 }
};
// Single flat array, not cross-row pointer arithmetic, for SIMD loads.
struct UnitPositions {
 std::array<Mask,243> flat{};
 inline Mask* operator[](size_t u){return flat.data()+9*u;}
 inline const Mask* operator[](size_t u)const{return flat.data()+9*u;}
};
struct alignas(64) State {
 Grid g{};
 Masks m{};
 UnitPositions u{};
 std::array<Mask,27> p{};
 Bitset<2> ns{};
 Bitset<4> hs{};
 bool bad{};
 std::array<Mask,81> t{},f{};
 void rebuild(const Grid& grid,const Masks& mask){
  *this=State{};g=grid;m=mask;
  for(int i=0;i<81;i++)if(g[i]){
   auto d=bit(g[i]-1);
   for(int un:GEO.units[i])p[un]|=d;
  }
  for(int i=0;i<81;i++)if(!g[i]){
   m[i]&=~(p[GEO.units[i][0]]|p[GEO.units[i][1]]|p[GEO.units[i][2]]);
   unsigned x=m[i];if(!x)bad=true;
   else if(!(x&(x-1)))ns.set(i);
   while(x){int d=first(x);x&=x-1;
    for(int t=0;t<3;t++)u[GEO.units[i][t]][d]|=GEO.pos[i][t];}
  }
  for(int j=0;j<27;j++)for(int d=0;d<9;d++)if(!(p[j]&bit(d))){
   auto x=u[j][d];if(!x)bad=true;else if(!(x&(x-1)))hs.set(j*9+d);
  }
 }
 inline void clone(const State& from){
  // Copy derived state including cached singleton masks; fact history is local to each branch.
  std::memcpy(this,&from,offsetof(State,t));t.fill(0);f.fill(0);
 }
 [[gnu::always_inline]] inline void clearOneUnit(unsigned q,unsigned mask,unsigned unit,unsigned dBit){
  auto x=Mask(u.flat[q]&~mask);u.flat[q]=x;
  if(!(x&(x-1))){
   if(x&&!(p[unit]&dBit))hs.set(q);
   else{hs.clear(q);if(!x&&!(p[unit]&dBit))bad=true;}
  }
 }
 [[gnu::always_inline]] inline void clearUnit(int i,int d){
  const Mask b=bit(d);
  clearOneUnit(GEO.unitOffsets[i][0]+d,GEO.pos[i][0],GEO.units[i][0],b);
  clearOneUnit(GEO.unitOffsets[i][1]+d,GEO.pos[i][1],GEO.units[i][1],b);
  clearOneUnit(GEO.unitOffsets[i][2]+d,GEO.pos[i][2],GEO.units[i][2],b);
 }
 [[gnu::always_inline]] inline void clearKnown(int i,int d){
  auto x=Mask(m[i]&~bit(d));m[i]=x;
  if(!(x&(x-1))){if(x)ns.set(i);else{ns.clear(i);bad=true;}}
  clearUnit(i,d);
 }
 [[gnu::always_inline]] inline void clear(int i,int d){
  if(m[i]&bit(d))clearKnown(i,d);
 }
 [[gnu::always_inline]] inline void place(int i,int d){
  auto b=bit(d);
  for(int un:GEO.units[i])p[un]|=b;
  unsigned x=m[i];while(x){int dd=first(x);x&=x-1;clearUnit(i,dd);}
  m[i]=0;g[i]=d+1;ns.clear(i);
  // Exact same peer eliminations, traversing current unit-position masks
  // row, column, box. Earlier removals also update later unit masks, so
  // duplicate peers are naturally omitted. No contradiction check early.
  for(int un:GEO.units[i]){
   unsigned positions=u[un][d];
   while(positions){int j=GEO.cells[un][first(positions)];positions&=positions-1;clearKnown(j,d);}
  }
 }
 [[gnu::always_inline]] inline bool markTrue(int i,int d){
  auto b=bit(d);if(t[i]&b)return true;if(f[i]&b)return false;
  if(g[i])return g[i]==d+1;
  if(!(m[i]&b))return false;
  t[i]|=b;place(i,d);return true;
 }
 [[gnu::always_inline]] inline bool markFalse(int i,int d){
  auto b=bit(d);if(f[i]&b)return true;if(t[i]&b)return false;
  if(g[i])return true;
  f[i]|=b;clear(i,d);return true;
 }
};
// Two SIMD bitmaps of positions with popcount ==2 or in [2,3].
// Compute from masks once; selector pext preserves row-major/ascending order.
template<size_t N,size_t W=(N+63)/64> struct Eligibility {
 std::array<uint64_t,W> pair{},triple{};
 explicit Eligibility(const std::array<Mask,N>& masks){
  const __m512i two=_mm512_set1_epi16(2),three=_mm512_set1_epi16(3);
  for(size_t offset=0;offset<N;offset+=32){
   const auto remain=N-offset;
   const __mmask32 valid=remain>=32?0xffffffffu:uint32_t((uint64_t(1)<<remain)-1);
   const __m512i count=_mm512_popcnt_epi16(_mm512_maskz_loadu_epi16(valid,masks.data()+offset));
   unsigned p=_mm512_cmpeq_epi16_mask(count,two);
   unsigned t=p|_mm512_cmpeq_epi16_mask(count,three);
   pair[offset/64]|=uint64_t(p)<<(offset%64);
   triple[offset/64]|=uint64_t(t)<<(offset%64);
  }
 }
 template<int K> inline const auto& get()const{
  if constexpr(K==2)return pair;else return triple;
 }
};
template<size_t N> inline unsigned extract9(const std::array<uint64_t,N>& words,unsigned position){
 auto w=position>>6,off=position&63;
 uint64_t val=words[w]>>off;
 if(off>55&&w+1<N)val|=words[w+1]<<(64-off);
 return unsigned(val)&FULL;
}
struct Engine {
 State root,outer,inner;
 int calls=0;
 uint8_t bucket[10][81]{},length[10]{};
 [[gnu::always_inline]] inline int removeMask(State& s,int i,unsigned m){
  while(m){int d=first(m);m&=m-1;if(!s.markFalse(i,d))return -1;}return 1;
 }
 [[gnu::always_inline]] inline int removePositions(State& s,int u,unsigned pos,int d){
  while(pos){int j=first(pos);pos&=pos-1;if(!s.markFalse(GEO.cells[u][j],d))return -1;}return 1;
 }
 [[gnu::always_inline]] inline int naked(State& s){
  int i=s.ns.find();if(i<0)return 0;
  return s.markTrue(i,first(unsigned(s.m[i])))?1:-1;
 }
 [[gnu::always_inline]] inline int hidden(State& s){
  int q=s.hs.find();if(q<0)return 0;
  int u=q/9,d=q%9;return s.markTrue(GEO.cells[u][first(unsigned(s.u[u][d]))],d)?1:-1;
 }
 // Parallel confinement prefilter: inspect 32 position masks at a time
 // with AVX512BW/BITALG, excluding zeros/singles and masks crossing groups.
 // Enumeration is still the exact box/line and first-match digit order.
 template<bool Box> inline unsigned confinement32(const Mask* positions,__mmask32 valid){
  const __m512i v=_mm512_maskz_loadu_epi16(valid,positions);
  unsigned confined=_mm512_testn_epi16_mask(v,_mm512_set1_epi16(~7))
     |_mm512_testn_epi16_mask(v,_mm512_set1_epi16(~56))
     |_mm512_testn_epi16_mask(v,_mm512_set1_epi16(~448));
  if constexpr(Box)confined|=_mm512_testn_epi16_mask(v,_mm512_set1_epi16(~73))
     |_mm512_testn_epi16_mask(v,_mm512_set1_epi16(~146))
     |_mm512_testn_epi16_mask(v,_mm512_set1_epi16(~292));
  return confined&_mm512_cmpgt_epi16_mask(_mm512_popcnt_epi16(v),_mm512_set1_epi16(1));
 }
 int locked(State& s){
  for(int off=0;off<81;off+=32){
   const __mmask32 valid=(off+32<=81)?0xffffffffu:((1u<<(81-off))-1);
   unsigned eligible=confinement32<true>(s.u.flat.data()+162+off,valid);
   while(eligible){
    int q=off+first(eligible);eligible&=eligible-1;
    int b=q/9,d=q%9;
    unsigned ro=FULL^GEO.group[b%3],co=FULL^GEO.group[b/3];
    unsigned pos=s.u[18+b][d];
    int rg=GEO.gclass[pos],cg=GEO.cclass[pos];
    if(rg!=255){int u=GEO.pr[b][rg];unsigned targets=s.u[u][d]&ro;if(targets)return removePositions(s,u,targets,d);}
    if(cg!=255){int u=GEO.pc[b][cg];unsigned targets=s.u[u][d]&co;if(targets)return removePositions(s,u,targets,d);}
   }
  }
  for(int off=0;off<162;off+=32){
   const __mmask32 valid=(off+32<=162)?0xffffffffu:((1u<<(162-off))-1);
   unsigned eligible=confinement32<false>(s.u.flat.data()+off,valid);
   while(eligible){
    int q=off+first(eligible);eligible&=eligible-1;
    int u=q/9,d=q%9;
    unsigned outside=FULL^(u<9?GEO.group[u%3]:GEO.boxcol[u%3]);
    int group=GEO.gclass[s.u[u][d]];
    if(group!=255){int b=GEO.cl[u][group];unsigned targets=s.u[b][d]&outside;if(targets)return removePositions(s,b,targets,d);}
   }
  }
  return 0;
 }
 template<int K> int nakedSubset(State& s,const Eligibility<81>& elig){
  for(int u=0;u<27;u++){
   const unsigned eligible=GEO.house[u].extract(elig.get<K>());
   auto& combos=(K==2?GEO.pairs:GEO.triples)[eligible];
   for(int q=0;q<combos.size;q++){
    unsigned sel=combos.values[q],x=sel,uni=0;
    while(x){uni|=s.m[GEO.cells[u][first(x)]];x&=x-1;}
    if(pop(uni)!=K)continue;
    int changed=0;unsigned others=FULL^sel;
    while(others){int i=GEO.cells[u][first(others)];unsigned m=s.m[i]&uni;others&=others-1;
     if(m){changed=1;if(removeMask(s,i,m)<0)return -1;}}
    if(changed)return 1;
   }
  }
  return 0;
 }
 template<int K> int hiddenSubset(State& s,const Eligibility<243>& elig){
  for(int u=0;u<27;u++){
   const unsigned eligible=extract9(elig.get<K>(),u*9)&~s.p[u];
   auto& combos=(K==2?GEO.pairs:GEO.triples)[eligible];
   for(int q=0;q<combos.size;q++){
    unsigned sel=combos.values[q],x=sel,uni=0;
    while(x){uni|=s.u[u][first(x)];x&=x-1;}
    if(pop(uni)!=K)continue;
    unsigned seen=0;int changed=0;x=sel;
    while(x){
     unsigned y=s.u[u][first(x)]&~seen;x&=x-1;seen|=y;
     while(y){int i=GEO.cells[u][first(y)];unsigned m=s.m[i]&~sel;y&=y-1;if(m){changed=1;if(removeMask(s,i,m)<0)return -1;}}
    }
    if(changed)return 1;
   }
  }
  return 0;
 }
 template<int K> int fish(State& s,const Eligibility<243>& elig){
  for(int d=0;d<9;d++)for(int t=0;t<2;t++){
   int offset=t*9,opposite=(1-t)*9;
   const unsigned eligible=GEO.fishSelect[t][d].extract(elig.get<K>());
   auto& combos=(K==2?GEO.pairs:GEO.triples)[eligible];
   for(int q=0;q<combos.size;q++){
    unsigned sel=combos.values[q],x=sel,uni=0;
    while(x){uni|=s.u[offset+first(x)][d];x&=x-1;}
    if(pop(uni)!=K)continue;
    unsigned seen=0;int changed=0;x=sel;
    while(x){
     unsigned y=s.u[offset+first(x)][d]&~seen;x&=x-1;seen|=y;
     while(y){int cover=first(y);unsigned targets=s.u[opposite+cover][d]&~sel;y&=y-1;
      if(targets){changed=1;if(removePositions(s,opposite+cover,targets,d)<0)return -1;}}
    }
    if(changed)return 1;
   }
  }
  return 0;
 }
 int nested(State& s);
 template<bool dynamic> bool propagate(const State& base,State& s,int i,int d){
  if(++calls>LIMIT)return false;
  s.clone(base);if(!s.markTrue(i,d))return true;
  for(int guard=0;guard<ROUND_LIMIT;guard++){
   int r=naked(s);if(!r)r=hidden(s);if(!r)r=locked(s);
   if constexpr(dynamic){
    if(!r){
     const Eligibility<81> mEligible(s.m);
     r=nakedSubset<2>(s,mEligible);
     if(!r){
      // These derived eligibility masks stay valid until a rule makes a hit.
      const Eligibility<243> uEligible(s.u.flat);
      r=hiddenSubset<2>(s,uEligible);
      if(!r)r=nakedSubset<3>(s,mEligible);
      if(!r)r=hiddenSubset<3>(s,uEligible);
      if(!r)r=fish<2>(s,uEligible);
      if(!r)r=fish<3>(s,uEligible);
      if(!r)r=nested(s);
     }
    }
   }
   if(!r)break;
   if(r<0||s.bad)return true;
  }
  return false;
 }
 int nishio(const Grid& g,const Masks& m){
  calls=0;root.rebuild(g,m);
  for(int i=0;i<81;i++)if(!g[i]){
   unsigned x=m[i];while(x){int d=first(x);x&=x-1;if(propagate<true>(root,outer,i,d))return i*9+d;}
  }
  return -1;
 }
};
int Engine::nested(State& s){
 if(calls>LIMIT)return 0;
 std::memset(length,0,sizeof length);
 for(int i=0;i<81;i++)if(!s.g[i]){int n=pop(unsigned(s.m[i]));if(n)bucket[n][length[n]++]=i;}
 for(int n=1;n<=9;n++)for(int j=0;j<length[n];j++){
  int i=bucket[n][j];unsigned m=s.m[i];
  while(m){int d=first(m);m&=m-1;if(calls>LIMIT)return 0;
   if(propagate<false>(s,inner,i,d))return s.markFalse(i,d)?1:-1;}
 }
 return 0;
}
struct Record{int n;char kind;int i,d,calls;Grid g;Masks m;};
struct Result{double seconds;int elim,fill,calls,peak;std::vector<Record> trace;};
Result solve(){
 Grid g{};Masks m{};std::array<Mask,27> p{};
 for(int i=0;i<81;i++){g[i]=PUZZLE[i]-'0';if(g[i])for(int j:GEO.units[i])p[j]|=bit(g[i]-1);}
 for(int i=0;i<81;i++)if(!g[i])m[i]=FULL&~(p[GEO.units[i][0]]|p[GEO.units[i][1]]|p[GEO.units[i][2]]);
 Engine engine{};
 Result r{};r.trace.reserve(257);bool phase=false;
 const auto start=std::chrono::steady_clock::now();
 while(r.fill+21<81&&r.trace.size()<800){
  if(!phase){phase=true;for(int i=0;i<81;i++)if(!g[i]&&pop(unsigned(m[i]))!=1){phase=false;break;}}
  int i=0,d=0,calls=0;char kind;
  if(!phase){int f=engine.nishio(g,m);if(f<0)throw std::runtime_error("stalled");i=f/9;d=f%9;calls=engine.calls;r.calls+=calls;r.peak=std::max(r.peak,calls);m[i]&=~bit(d);r.elim++;kind='E';}
  else {for(;i<81;i++)if(!g[i]&&pop(unsigned(m[i]))==1)break;if(i==81)throw std::runtime_error("single stalled");
   d=first(unsigned(m[i]));g[i]=d+1;m[i]=0;for(int j:GEO.peer[i])m[j]&=~bit(d);r.fill++;kind='F';}
  r.trace.push_back(Record{int(r.trace.size()+1),kind,i,d+1,calls,g,m});
 }
 r.seconds=std::chrono::duration<double>(std::chrono::steady_clock::now()-start).count();
 return r;
}
void writeTrace(const std::string& path,const Result& r){
 std::ofstream out(path);
 for(auto& step:r.trace){out<<step.n<<"\t"<<step.kind<<"\t"<<step.i<<"\t"<<step.d<<"\t"<<step.calls<<"\t";
  for(auto d:step.g)out<<int(d);out<<"\t";
  for(int i=0;i<81;i++){if(i)out<<',';out<<step.m[i];}out<<"\n";
 }
}
int main(int argc,char**argv){
 int repeat=1;std::string tracePath;
 for(int i=1;i<argc;i++){
  if(!std::strcmp(argv[i],"--repeat")&&i+1<argc)repeat=std::atoi(argv[++i]);
  else if(!std::strcmp(argv[i],"--trace")&&i+1<argc)tracePath=argv[++i];
  else{std::cerr<<"usage --repeat n --trace file\n";return 1;}
 }
 for(int n=0;n<repeat;n++){
  auto r=solve();
  std::printf("{\"seconds\":%.9f,\"elim\":%d,\"fill\":%d,\"counts\":%d,\"peak\":%d,\"steps\":%zu}\n",r.seconds,r.elim,r.fill,r.calls,r.peak,r.trace.size());
  if(n==0&&!tracePath.empty())writeTrace(tracePath,r);
 }
}
