/*
 * Optimized single-threaded C implementation of the archived Dynamic Nishio.
 * Exact original first-match order, 197 eliminations then 60 naked fills,
 * 6790 shared propagation-call budget, 200 iterations per branch.
 * Geometry/subset/confine tables are puzzle-independent.
 * Compact incrementally maintained board, unit/digit masks and single indexes;
 * no proof-object serialization, no result caching and no answer lookup.
 */
#define _POSIX_C_SOURCE 200809L
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdbool.h>
#include <time.h>
#include <limits.h>
#if defined(LOCK_SIMD) || defined(SUBSET_SIMD) || defined(NESTED_SIMD)
#include <immintrin.h>
#endif

#define FULL 511u
#define LIMIT 6790
#define ROUND_LIMIT 200
#define INLINE static inline __attribute__((always_inline))
#define LIKELY(x) __builtin_expect(!!(x),1)
#define UNLIKELY(x) __builtin_expect(!!(x),0)
typedef uint16_t Mask;
typedef uint8_t Digit;
typedef struct { uint8_t r,c,b,pos;uint16_t u0,u1,u2,p0,p1,p2; } Cell;
typedef struct {
    Mask m[81],u[243],p[27];
    uint64_t ns[2],hs[4];
    Digit g[81];
    uint8_t bad;
} Position;
/*
 * NO_FACT_HISTORY is valid for this restricted finder set: assumptions and
 * the naked/hidden-single fill indexes always target current candidates of
 * empty cells; placements immediately clear their own candidate mask and
 * peer positions. Locked/fish targets originate in unfilled unit positions,
 * subset targets intersect the current candidate mask, and nested Nishio
 * works on a child copy before removing one current outer candidate. Hence
 * the true/false fact-history cross-checks cannot newly detect a conflict
 * that current masks/filled values and unit exhaustion would not already
 * detect. Duplicate clears, if any, are idempotent. Keep the optional
 * history arrays for a diagnostic comparison or if adding new techniques.
 */
typedef struct {
    Position data;
#ifndef NO_FACT_HISTORY
    Mask t[81],f[81];
#endif
} State;
typedef struct { int step,kind,i,d,calls; Digit g[81]; Mask m[81]; } Trace;
typedef struct { double sec;int steps,dynamic,naked,calls,peak;Trace tr[800]; } Result;

static Cell cell[81];
static uint8_t cells[243],peer[81][20],row_target[9][3],col_target[9][3],claim_target[18][3];
static uint8_t gclass[512],cclass[512];
static Mask row_out[9],col_out[9],claim_out[18];
static uint16_t pair_tab[4608],triple_tab[5376],pair_off[513],triple_off[513];
static const Mask group[3]={7,56,448},boxcol[3]={73,146,292};
#ifndef NESTED_SIMD
static uint8_t bucket[10][81],length[10];
#endif
static int calls;
#ifdef SUBSET_SIMD
static uint64_t houses_lo[27],houses_hi[27],fish_masks[2][9][3];
static uint8_t houses_n[27],fish_offsets[2][9][3];
#endif
static State root,outer,inner;
static const char puzzle[]="000000012000000003002300400001800005060070800000009000008500000900040500470006000";
static const char expected[]="839465712146782953752391486391824675564173829287659341628537194913248567475916238";
INLINE unsigned bits(unsigned x){return __builtin_popcount(x);}
INLINE unsigned first(unsigned x){return __builtin_ctz(x);}
INLINE unsigned bit(unsigned d){return 1u<<d;}
INLINE int one(unsigned x){return x&&(x&(x-1))==0;}
INLINE void push(uint64_t *a,unsigned i){a[i>>6]|=1ull<<(i&63);}
INLINE void erase(uint64_t *a,unsigned i){a[i>>6]&=~(1ull<<(i&63));}
static void geometry(void){
    for(int i=0;i<81;i++){
        unsigned r=i/9,c=i%9,b=r/3*3+c/3,p=r%3*3+c%3;
        cell[i]=(Cell){r,c,b,p,r*9,(9+c)*9,(18+b)*9,bit(c),bit(r),bit(p)};
        cells[r*9+c]=i;cells[(9+c)*9+r]=i;cells[(18+b)*9+p]=i;
    }
#ifdef SUBSET_SIMD
    for(unsigned u=0;u<27;u++){
        for(unsigned j=0;j<9;j++){
            unsigned i=cells[u*9+j];
            if(i<64)houses_lo[u]|=1ull<<i;else houses_hi[u]|=1ull<<(i-64);
        }
        houses_n[u]=__builtin_popcountll(houses_lo[u]);
    }
    for(unsigned t=0;t<2;t++)for(unsigned d=0;d<9;d++){
        for(unsigned j=0;j<9;j++){unsigned q=(t*9+j)*9+d;fish_masks[t][d][q>>6]|=1ull<<(q&63);}
        for(unsigned j=1;j<3;j++)fish_offsets[t][d][j]=fish_offsets[t][d][j-1]+__builtin_popcountll(fish_masks[t][d][j-1]);
    }
#endif
    for(int i=0;i<81;i++){
        int n=0;
        for(int j=0;j<81;j++)if(i!=j&&(cell[i].r==cell[j].r||cell[i].c==cell[j].c||cell[i].b==cell[j].b))peer[i][n++]=j;
        if(n!=20)abort();
    }
    memset(gclass,255,sizeof(gclass));memset(cclass,255,sizeof(cclass));
    int np=0,nt=0;
    for(unsigned m=0;m<=FULL;m++){
        if(bits(m)>=2)for(int q=0;q<3;q++){
            if(!(m&~group[q]))gclass[m]=q;
            if(!(m&~boxcol[q]))cclass[m]=q;
        }
        pair_off[m]=np;triple_off[m]=nt;
        for(unsigned x=0;x<9;x++)if(m&bit(x))for(unsigned y=x+1;y<9;y++)if(m&bit(y)){
            unsigned v=bit(x)|bit(y);pair_tab[np++]=v;
            for(unsigned z=y+1;z<9;z++)if(m&bit(z))triple_tab[nt++]=v|bit(z);
        }
    }
    pair_off[512]=np;triple_off[512]=nt;
    if(np!=4608||nt!=5376)abort();
    for(unsigned b=0;b<9;b++){
        row_out[b]=FULL^group[b%3];col_out[b]=FULL^group[b/3];
        for(unsigned q=0;q<3;q++){
            row_target[b][q]=b/3*3+q;
            col_target[b][q]=9+b%3*3+q;
        }
    }
    for(unsigned u=0;u<18;u++){
        claim_out[u]=FULL^(u<9?group[u%3]:boxcol[u%3]);
        for(unsigned q=0;q<3;q++)claim_target[u][q]=18+(u<9?u/3*3+q:q*3+(u-9)/3);
    }
}
INLINE void unit_clear(Position *s,unsigned q,unsigned bm,unsigned u,unsigned db){
    unsigned x=s->u[q]&~bm;
    s->u[q]=x;
    if(!(x&(x-1))){
        if(x&&!(s->p[u]&db))push(s->hs,q);
        else{erase(s->hs,q);if(!x&&!(s->p[u]&db))s->bad=1;}
    }
}
INLINE void clear_unit(Position*s,unsigned i,unsigned d){
    const Cell *c=&cell[i];unsigned db=bit(d);
    unit_clear(s,c->u0+d,c->p0,c->r,db);
    unit_clear(s,c->u1+d,c->p1,9+c->c,db);
    unit_clear(s,c->u2+d,c->p2,18+c->b,db);
}
INLINE void clear(Position*s,unsigned i,unsigned d){
    unsigned old=s->m[i],db=bit(d);
    if(!(old&db))return;
    unsigned m=old&~db;s->m[i]=m;
    // Deletion transitions are monotonic: only 2->1 or 1->0 affect ns.
    if(!(m&(m-1))){
        if(m)push(s->ns,i);else{erase(s->ns,i);s->bad=1;}
    }
    clear_unit(s,i,d);
}
INLINE void clear_positions(Position*s,unsigned u,unsigned m,unsigned d){
    unsigned base=u*9;
    while(m){
        unsigned j=first(m);m&=m-1;
        clear(s,cells[base+j],d);
    }
}
INLINE void place(Position*s,unsigned i,unsigned d){
    const Cell *c=&cell[i];unsigned db=bit(d);
    s->p[c->r]|=db;s->p[9+c->c]|=db;s->p[18+c->b]|=db;
    for(unsigned x=s->m[i];x;x&=x-1)clear_unit(s,i,first(x));
    s->m[i]=0;s->g[i]=d+1;erase(s->ns,i);
#ifdef SCAN_PEERS
    for(int j=0;j<20;j++)clear(s,peer[i][j],d);
#else
    // Enumerate only actual candidate positions; duplicate peers vanish when
    // the previous house updates the shared masks. Row, column, box order.
    clear_positions(s,c->r,s->u[c->u0+d],d);
    clear_positions(s,9+c->c,s->u[c->u1+d],d);
    clear_positions(s,18+c->b,s->u[c->u2+d],d);
#endif
}
INLINE int mark_true(State*s,unsigned i,unsigned d){
    unsigned b=bit(d);
#ifndef NO_FACT_HISTORY
    if(s->t[i]&b)return 1;
    if(s->f[i]&b)return 0;
#endif
    if(s->data.g[i])return s->data.g[i]==d+1;
    if(!(s->data.m[i]&b))return 0;
#ifndef NO_FACT_HISTORY
    s->t[i]|=b;
#endif
    place(&s->data,i,d);
    return 1;
}
INLINE int mark_false(State*s,unsigned i,unsigned d){
#ifndef NO_FACT_HISTORY
    unsigned b=bit(d);
    if(s->f[i]&b)return 1;
    if(s->t[i]&b)return 0;
#endif
    if(s->data.g[i])return 1;
#ifndef NO_FACT_HISTORY
    s->f[i]|=b;
#endif
    clear(&s->data,i,d);return 1;
}
static void root_init(const char*p){
    memset(&root,0,sizeof(root));
    Position*s=&root.data;
    for(unsigned i=0;i<81;i++){
        unsigned d=p[i]-'0';
        s->g[i]=d;
        if(d){
            const Cell*c=&cell[i];unsigned b=bit(d-1);
            s->p[c->r]|=b;s->p[9+c->c]|=b;s->p[18+c->b]|=b;
        }
    }
    for(unsigned i=0;i<81;i++)if(!s->g[i]){
        const Cell*c=&cell[i];
        unsigned m=FULL&~(s->p[c->r]|s->p[9+c->c]|s->p[18+c->b]);
        s->m[i]=m;if(!m)s->bad=1;if(one(m))push(s->ns,i);
        for(unsigned x=m;x;x&=x-1){
            unsigned d=first(x);
            s->u[c->u0+d]|=c->p0;s->u[c->u1+d]|=c->p1;s->u[c->u2+d]|=c->p2;
        }
    }
    for(unsigned u=0;u<27;u++)for(unsigned d=0;d<9;d++)if(!(s->p[u]&bit(d))){
        unsigned q=u*9+d,m=s->u[q];
        if(!m)s->bad=1;else if(one(m))push(s->hs,q);
    }
}
INLINE void branch_copy(const State*src,State*dst){
    dst->data=src->data;
#ifndef NO_FACT_HISTORY
    memset(dst->t,0,sizeof(dst->t));memset(dst->f,0,sizeof(dst->f));
#endif
}
INLINE int remove_mask(State*s,unsigned i,unsigned m){
    for(;m;m&=m-1)if(!mark_false(s,i,first(m)))return -1;
    return 1;
}
INLINE int remove_positions(State*s,unsigned u,unsigned m,unsigned d){
    unsigned base=u*9;
    for(;m;m&=m-1)if(!mark_false(s,cells[base+first(m)],d))return -1;
    return 1;
}
INLINE int do_naked(State*s){
    const uint64_t *n=s->data.ns;
    unsigned i;
    if(n[0])i=__builtin_ctzll(n[0]);
    else if(n[1])i=64+__builtin_ctzll(n[1]);
    else return 0;
    return mark_true(s,i,first(s->data.m[i]))?1:-1;
}
INLINE int do_hidden(State*s){
    const uint64_t *h=s->data.hs;
    unsigned q;
    if(h[0])q=__builtin_ctzll(h[0]);
    else if(h[1])q=64+__builtin_ctzll(h[1]);
    else if(h[2])q=128+__builtin_ctzll(h[2]);
    else if(h[3])q=192+__builtin_ctzll(h[3]);
    else return 0;
    unsigned i=cells[q-q%9+first(s->data.u[q])],d=q%9;
    return mark_true(s,i,d)?1:-1;
}
#ifdef LOCK_SIMD
// Explicit AVX-512BW lane tests reduce the locked-candidate scan to
// positions with at least two bits, all in a single row/column group.
INLINE uint32_t multiple_mask(__m512i v){
    return _mm512_test_epi16_mask(v,_mm512_sub_epi16(v,_mm512_set1_epi16(1)));
}
INLINE uint32_t row_group_mask(__m512i v){
    return ~(_mm512_test_epi16_mask(v,_mm512_set1_epi16((short)~7)) &
             _mm512_test_epi16_mask(v,_mm512_set1_epi16((short)~56)) &
             _mm512_test_epi16_mask(v,_mm512_set1_epi16((short)~448)));
}
INLINE uint32_t col_group_mask(__m512i v){
    return ~(_mm512_test_epi16_mask(v,_mm512_set1_epi16((short)~73)) &
             _mm512_test_epi16_mask(v,_mm512_set1_epi16((short)~146)) &
             _mm512_test_epi16_mask(v,_mm512_set1_epi16((short)~292)));
}
static int do_locked(State*s){
    const Mask *ud=s->data.u;
    // Scan pointing in (box,digit) order, preserving row before column.
    for(unsigned base=162;base<243;base+=32){
        uint32_t valid=base+32<=243?UINT32_MAX:((1u<<(243-base))-1u);
        __m512i v=_mm512_maskz_loadu_epi16(valid,ud+base);
        uint32_t rows=row_group_mask(v),cols=col_group_mask(v);
        uint32_t candidates=valid&multiple_mask(v)&(rows|cols);
        while(candidates){
            unsigned j=first(candidates),q=base+j,d=q%9,b=q/9-18;
            uint32_t lane=1u<<j;
            candidates&=candidates-1;
            unsigned m=ud[q];
            if(rows&lane){
                unsigned u=row_target[b][gclass[m]],targets=ud[u*9+d]&row_out[b];
                if(targets)return remove_positions(s,u,targets,d);
            }
            if(cols&lane){
                unsigned u=col_target[b][cclass[m]],targets=ud[u*9+d]&col_out[b];
                if(targets)return remove_positions(s,u,targets,d);
            }
        }
    }
    // Scan claiming in the original row, column, unit index, digit order.
    for(unsigned base=0;base<162;base+=32){
        uint32_t valid=base+32<=162?UINT32_MAX:((1u<<(162-base))-1u);
        __m512i v=_mm512_maskz_loadu_epi16(valid,ud+base);
        uint32_t candidates=valid&multiple_mask(v)&row_group_mask(v);
        while(candidates){
            unsigned j=first(candidates),q=base+j,u=q/9,d=q%9;
            candidates&=candidates-1;
            unsigned b=claim_target[u][gclass[ud[q]]],targets=ud[b*9+d]&claim_out[u];
            if(targets)return remove_positions(s,b,targets,d);
        }
    }
    return 0;
}
#else
static int do_locked(State*s){
    const Mask *ud=s->data.u;
    for(unsigned b=0;b<9;b++){
        unsigned base=(18+b)*9;
        for(unsigned d=0;d<9;d++){
            unsigned m=ud[base+d],rg=gclass[m],cg=cclass[m];
            if(rg!=255){
                unsigned u=row_target[b][rg],targets=ud[u*9+d]&row_out[b];
                if(targets)return remove_positions(s,u,targets,d);
            }
            if(cg!=255){
                unsigned u=col_target[b][cg],targets=ud[u*9+d]&col_out[b];
                if(targets)return remove_positions(s,u,targets,d);
            }
        }
    }
    for(unsigned u=0;u<18;u++)for(unsigned d=0;d<9;d++){
        unsigned q=gclass[ud[u*9+d]];
        if(q!=255){
            unsigned b=claim_target[u][q],targets=ud[b*9+d]&claim_out[u];
            if(targets)return remove_positions(s,b,targets,d);
        }
    }
    return 0;
}
#endif
INLINE const Mask *combos(unsigned k,unsigned m,unsigned*n){
    const uint16_t *off=k==2?pair_off:triple_off;
    const Mask *tab=k==2?pair_tab:triple_tab;
    unsigned q=off[m];*n=off[m+1]-q;return tab+q;
}
#ifdef SUBSET_SIMD
// AVX-512 BITALG word popcount; bit masks represent exact eligible cells.
// BMI2 PEXT extracts 9 house positions in their normal ascending order.
INLINE uint32_t eligible32(const Mask *ptr,uint32_t valid,unsigned k){
    __m512i p=_mm512_popcnt_epi16(_mm512_maskz_loadu_epi16(valid,ptr));
    return valid&_mm512_cmp_epu16_mask(p,_mm512_set1_epi16(2),_MM_CMPINT_GE)
                &_mm512_cmp_epu16_mask(p,_mm512_set1_epi16((short)k),_MM_CMPINT_LE);
}
INLINE void unit_elig(const Mask *p,uint64_t q[4],unsigned k){
    for(unsigned j=0;j<4;j++){
        unsigned base=j*64;
        uint32_t valid=base+64<=243?UINT32_MAX:0x7ffffu;
        uint32_t upper=base+64<=243?UINT32_MAX:0x7ffffu;
        // Last 51 words: low 32, upper 19. No out-of-bounds read.
        (void)valid;
        q[j]=(uint64_t)eligible32(p+base,UINT32_MAX,k)|((uint64_t)eligible32(p+base+32,upper,k)<<32);
    }
}
INLINE unsigned extract9(const uint64_t q[4],unsigned i){
    unsigned w=i>>6,off=i&63;
    uint64_t x=q[w]>>off;
    if(off>55&&w<3)x|=q[w+1]<<(64-off);
    return x&511u;
}
#endif
static int naked_subset(State*s,unsigned k){
    const Mask *m=s->data.m;
#ifdef SUBSET_SIMD
    uint64_t lo=(uint64_t)eligible32(m,UINT32_MAX,k)|((uint64_t)eligible32(m+32,UINT32_MAX,k)<<32);
    uint64_t hi=eligible32(m+64,0x1ffffu,k);
#endif
    for(unsigned u=0;u<27;u++){
        unsigned base=u*9,eligible=0;
#ifdef SUBSET_SIMD
        eligible=(unsigned)(_pext_u64(lo,houses_lo[u])|(_pext_u64(hi,houses_hi[u])<<houses_n[u]));
#else
        for(unsigned j=0;j<9;j++){unsigned n=bits(m[cells[base+j]]);if(n>=2&&n<=k)eligible|=bit(j);}
#endif
        unsigned n;const Mask *cs=combos(k,eligible,&n);
        for(unsigned j=0;j<n;j++){
            unsigned sel=cs[j],un=0;
            for(unsigned x=sel;x;x&=x-1)un|=m[cells[base+first(x)]];
            if(bits(un)!=k)continue;
            int changed=0;
            for(unsigned x=FULL^sel;x;x&=x-1){
                unsigned i=cells[base+first(x)],a=m[i]&un;
                if(a){changed=1;if(remove_mask(s,i,a)<0)return -1;}
            }
            if(changed)return 1;
        }
    }return 0;
}
static int hidden_subset(State*s,unsigned k){
    const Mask *ud=s->data.u,*m=s->data.m;
#ifdef SUBSET_SIMD
    uint64_t elig[4];unit_elig(ud,elig,k);
#endif
    for(unsigned u=0;u<27;u++){
        unsigned base=u*9,eligible=0;
#ifdef SUBSET_SIMD
        eligible=extract9(elig,base)&~s->data.p[u];
#else
        for(unsigned d=0;d<9;d++)if(!(s->data.p[u]&bit(d))){unsigned n=bits(ud[base+d]);if(n>=2&&n<=k)eligible|=bit(d);}
#endif
        unsigned n;const Mask *cs=combos(k,eligible,&n);
        for(unsigned j=0;j<n;j++){
            unsigned sel=cs[j],un=0;
            for(unsigned x=sel;x;x&=x-1)un|=ud[base+first(x)];
            if(bits(un)!=k)continue;
            unsigned seen=0;int changed=0;
            for(unsigned x=sel;x;x&=x-1){
                unsigned y=ud[base+first(x)]&~seen;seen|=y;
                for(;y;y&=y-1){
                    unsigned i=cells[base+first(y)],a=m[i]&~sel;
                    if(a){changed=1;if(remove_mask(s,i,a)<0)return -1;}
                }
            }
            if(changed)return 1;
        }
    }return 0;
}
static int fish(State*s,unsigned k){
    const Mask *ud=s->data.u;
#ifdef SUBSET_SIMD
    uint64_t elig[4];unit_elig(ud,elig,k);
#endif
    for(unsigned d=0;d<9;d++)for(unsigned t=0;t<2;t++){
        unsigned base=t*9,op=(1-t)*9,eligible=0;
#ifdef SUBSET_SIMD
        eligible=(unsigned)(_pext_u64(elig[0],fish_masks[t][d][0])
                       |(_pext_u64(elig[1],fish_masks[t][d][1])<<fish_offsets[t][d][1])
                       |(_pext_u64(elig[2],fish_masks[t][d][2])<<fish_offsets[t][d][2]));
#else
        for(unsigned j=0;j<9;j++){unsigned n=bits(ud[(base+j)*9+d]);if(n>=2&&n<=k)eligible|=bit(j);}
#endif
        unsigned n;const Mask *cs=combos(k,eligible,&n);
        for(unsigned j=0;j<n;j++){
            unsigned sel=cs[j],un=0;
            for(unsigned x=sel;x;x&=x-1)un|=ud[(base+first(x))*9+d];
            if(bits(un)!=k)continue;
            unsigned seen=0;int changed=0;
            for(unsigned x=sel;x;x&=x-1){
                unsigned y=ud[(base+first(x))*9+d]&~seen;seen|=y;
                for(;y;y&=y-1){
                    unsigned v=first(y),targets=ud[(op+v)*9+d]&~sel;
                    if(targets){changed=1;if(remove_positions(s,op+v,targets,d)<0)return -1;}
                }
            }
            if(changed)return 1;
        }
    }return 0;
}
static int propagate_static(const State*,unsigned,unsigned);
static int nested(State*s){
    if(calls>LIMIT)return 0;
#ifdef NESTED_SIMD
    // Immutable outer-state candidate counts, grouped by cardinality and
    // enumerated in ascending cell order to preserve stable MRV sort.
    const Mask*m=s->data.m;
    __m512i pa=_mm512_popcnt_epi16(_mm512_loadu_si512(m));
    __m512i pb=_mm512_popcnt_epi16(_mm512_loadu_si512(m+32));
    __m512i pc=_mm512_popcnt_epi16(_mm512_maskz_loadu_epi16(0x1ffffu,m+64));
    for(unsigned n=1;n<=9;n++){
        __m512i v=_mm512_set1_epi16((short)n);
        uint64_t lo=(uint64_t)_mm512_cmpeq_epi16_mask(pa,v)|((uint64_t)_mm512_cmpeq_epi16_mask(pb,v)<<32);
        uint32_t hi=_mm512_cmpeq_epi16_mask(pc,v);
        while(lo){
            unsigned i=__builtin_ctzll(lo);lo&=lo-1;
            for(unsigned x=m[i];x;x&=x-1){
                unsigned d=first(x);
                if(calls>LIMIT)return 0;
                if(propagate_static(s,i,d))return mark_false(s,i,d)?1:-1;
            }
        }
        while(hi){
            unsigned i=64+first(hi);hi&=hi-1;
            for(unsigned x=m[i];x;x&=x-1){
                unsigned d=first(x);
                if(calls>LIMIT)return 0;
                if(propagate_static(s,i,d))return mark_false(s,i,d)?1:-1;
            }
        }
    }
#else
    memset(length,0,sizeof(length));
    for(unsigned i=0;i<81;i++){
        unsigned n=bits(s->data.m[i]);if(n)bucket[n][length[n]++]=i;
    }
    for(unsigned n=1;n<=9;n++)for(unsigned j=0;j<length[n];j++){
        unsigned i=bucket[n][j];
        for(unsigned m=s->data.m[i];m;m&=m-1){
            unsigned d=first(m);
            if(calls>LIMIT)return 0;
            if(propagate_static(s,i,d))return mark_false(s,i,d)?1:-1;
        }
    }
#endif
    return 0;
}
INLINE int propagate(const State*base,State*s,unsigned i,unsigned d,int dynamic){
    if(++calls>LIMIT)return 0;
    branch_copy(base,s);
    if(!mark_true(s,i,d))return 1;
    for(unsigned guard=0;guard<ROUND_LIMIT;guard++){
        int r=do_naked(s);
        if(!r)r=do_hidden(s);
        if(!r)r=do_locked(s);
        if(dynamic){
            if(!r)r=naked_subset(s,2);
            if(!r)r=hidden_subset(s,2);
            if(!r)r=naked_subset(s,3);
            if(!r)r=hidden_subset(s,3);
            if(!r)r=fish(s,2);
            if(!r)r=fish(s,3);
            if(!r)r=nested(s);
        }
        if(!r)break;
        if(r<0||s->data.bad)return 1;
    }
    return 0;
}
static int propagate_static(const State*base,unsigned i,unsigned d){
    return propagate(base,&inner,i,d,0);
}
static int dynamic_nishio(void){
    calls=0;
    for(unsigned i=0;i<81;i++)for(unsigned m=root.data.m[i];m;m&=m-1){
        unsigned d=first(m);
        if(propagate(&root,&outer,i,d,1))return i*9+d;
    }
    return -1;
}
static double seconds(void){
    struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return t.tv_sec+t.tv_nsec/1e9;
}
static int solve(Result*r){
    root_init(puzzle);memset(r,0,sizeof(*r));
    double start=seconds();int phase=0;
    while(r->naked<60&&r->steps<800){
        Position*s=&root.data;unsigned i,d,used=0;
        if(!phase){
            phase=1;
            for(unsigned j=0;j<81;j++)if(!s->g[j]&&!one(s->m[j])){phase=0;break;}
        }
        if(!phase){
            int f=dynamic_nishio();
            if(f<0)return 0;
            i=f/9;d=f%9;used=calls;
            r->dynamic++;r->calls+=used;if((int)used>r->peak)r->peak=used;
            clear(s,i,d);
        }else{
            for(i=0;i<81;i++)if(!s->g[i]&&one(s->m[i]))break;
            if(i==81)return 0;
            d=first(s->m[i]);place(s,i,d);r->naked++;
        }
        Trace*t=&r->tr[r->steps];t->step=++r->steps;t->kind=phase;t->i=i;t->d=d+1;t->calls=used;
        memcpy(t->g,s->g,sizeof(t->g));memcpy(t->m,s->m,sizeof(t->m));
    }
    r->sec=seconds()-start;
    for(unsigned i=0;i<81;i++)if(root.data.g[i]!=(unsigned)(expected[i]-'0'))return 0;
    return 1;
}
int main(int argc,char**argv){
    geometry();static Result r;
    int repeat=1,trace=0;
    for(int i=1;i<argc;i++)if(strcmp(argv[i],"--trace")==0)trace=1;else repeat=atoi(argv[i]);
    if(repeat<1)return 2;
    for(int n=0;n<repeat;n++){
        if(!solve(&r)){fprintf(stderr,"FAILED step=%d calls=%d\n",r.steps,r.calls);return 1;}
        fprintf(stderr,"%.9f\t%d\t%d\t%d\t%d\t%d\n",r.sec,r.dynamic,r.naked,r.calls,r.peak,r.steps);
    }
    if(trace)for(int j=0;j<r.steps;j++){
        Trace*t=&r.tr[j];printf("%d\t%c\t%d\t%d\t%d\t",t->step,t->kind?'F':'E',t->i,t->d,t->calls);
        for(int i=0;i<81;i++)putchar('0'+t->g[i]);
        putchar('\t');for(int i=0;i<81;i++)printf("%s%u",i?",":"",(unsigned)t->m[i]);
        putchar('\n');
    }
    return 0;
}
