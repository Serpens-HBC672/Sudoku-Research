/*
 * Portable C/C++ implementation of the archived JS Dynamic Nishio subset.
 * Source: Sudoku-Research archived 1338524, wasm-migration/oracle/sudoku.html.
 * Fixed ordinary arrays for board, membership and candidate positions.
 * Only 9 low bits are meaningful in 32-bit candidate/unit masks.
 * DFC needs the contradiction result only, not UI proof objects/string sets.
 */
#define _POSIX_C_SOURCE 200809L
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#ifdef __cplusplus
#include <algorithm>
#include <chrono>
#endif

typedef uint32_t Mask;
typedef uint8_t Digit;
typedef struct { Digit g[81]; Mask m[81]; } Board;
typedef struct {
    Board board;
    Mask unit[3][9][10], placed[3][9];
    uint8_t true_fact[729], false_fact[729], erased[729];
    uint8_t touched_cell[81], touched_triple[243];
} Prop;
typedef struct { int i, d; } Fact;
typedef struct { int fill, n; Fact f[81]; } Action;
typedef struct { int v[3]; } Combo;
typedef struct { int i,d,n,order; } Candidate;
typedef struct { Board before,after; int step,kind,calls,i,d; } Trace;
typedef struct { int dynamic,naked,calls,peak,steps; double elapsed_ms; Board final; Trace trace[800]; } Result;

static int peers[81][20], cells[3][9][9];
static int box(int i) { return (i/27)*3+(i%9)/3; }
static int unitidx(int t,int i){ return t==0?i/9:t==1?i%9:box(i); }
static int position(int t,int i){ return t==0?i%9:t==1?i/9:(i/9%3)*3+i%3; }
static Mask bit(int d){return (Mask)1<<(d-1);}
static int count(Mask m){int n=0;while(m){n+=m&1U;m>>=1;}return n;}
static int single_digit(Mask m){ return 32-__builtin_clz(m); }
static void init_geometry(void){
    for(int t=0;t<3;t++)for(int u=0;u<9;u++)for(int j=0;j<9;j++)
        cells[t][u][j]=t==0?u*9+j:t==1?j*9+u:(u/3*3+j/3)*9+u%3*3+j%3;
    for(int i=0;i<81;i++){
        uint8_t seen[81]={0}; int n=0;
        seen[i]=1;
        for(int t=0;t<3;t++)for(int j=0;j<9;j++){
            int p=cells[t][unitidx(t,i)][j];
            if(!seen[p]){ seen[p]=1; peers[i][n++]=p; }
        }
        if(n!=20)abort();
    }
}
static Mask raw_mask(const Board *b,int i){
    if(b->g[i])return 0;
    Mask used=0; int r=i/9,c=i%9,bc=box(i);
    for(int j=0;j<9;j++){
        Digit d=b->g[r*9+j]; if(d)used|=bit(d);
        d=b->g[j*9+c];if(d)used|=bit(d);
    }
    for(int j=0;j<9;j++){Digit d=b->g[cells[2][bc][j]];if(d)used|=bit(d);}
    return 511U & ~used;
}
static void add(Action*a,int i,int d){if(a->n>=81)abort();a->f[a->n].i=i;a->f[a->n++].d=d;}
static void add_mask(Action*a,int i,Mask m){for(int d=1;d<=9;d++)if(m&bit(d))add(a,i,d);}
static int find_naked_single(const Board*b,Action*a){
    a->n=0;a->fill=1;
    for(int i=0;i<81;i++)if(!b->g[i]){
        Mask m=b->m[i];
        if(m && !(m&(m-1))){add(a,i,single_digit(m));return 1;}
    }return 0;
}
static void present(const Board*b,int t,int u,uint8_t p[10]){
    memset(p,0,10);
    for(int j=0;j<9;j++)if(b->g[cells[t][u][j]])p[b->g[cells[t][u][j]]]=1;
}
static int find_hidden_single(const Board*b,Action*a){
    a->n=0;a->fill=1;
    for(int t=0;t<3;t++)for(int u=0;u<9;u++){
        uint8_t p[10];present(b,t,u,p);
        for(int d=1;d<=9;d++)if(!p[d]){
            int n=0,spot=-1; Mask m=bit(d);
            for(int j=0;j<9;j++){
                int i=cells[t][u][j];
                if(!b->g[i]&&(b->m[i]&m)){if(++n>1)break;spot=i;}
            }if(n==1){add(a,spot,d);return 1;}
        }
    }return 0;
}
static int find_locked(const Board*b,Action*a){
    a->n=0;a->fill=0;
    for(int u=0;u<9;u++)for(int d=1;d<=9;d++){
        Mask m=bit(d); int n=0,row=-1,col=-1;int same_row=1,same_col=1;
        for(int j=0;j<9;j++){int i=cells[2][u][j];
            if(!b->g[i]&&(b->m[i]&m)){
                if(!n){row=i/9;col=i%9;}
                else {if(row!=i/9)same_row=0;if(col!=i%9)same_col=0;}
                n++;
            }
        }
        if(n<2)continue;
        if(same_row){
            for(int j=0;j<9;j++){int i=cells[0][row][j];if(box(i)!=u&&!b->g[i]&&(b->m[i]&m))add(a,i,d);}
            if(a->n)return 1;
        }
        if(same_col){
            for(int j=0;j<9;j++){int i=cells[1][col][j];if(box(i)!=u&&!b->g[i]&&(b->m[i]&m))add(a,i,d);}
            if(a->n)return 1;
        }
    }
    for(int t=0;t<2;t++)for(int u=0;u<9;u++)for(int d=1;d<=9;d++){
        Mask m=bit(d);int n=0,bc=-1,same=1;
        for(int j=0;j<9;j++){
            int i=cells[t][u][j];if(!b->g[i]&&(b->m[i]&m)){
                if(!n)bc=box(i);else if(bc!=box(i))same=0;n++;
            }
        }
        if(n>=2&&same){
            for(int j=0;j<9;j++){int i=cells[2][bc][j];
                if(unitidx(t,i)!=u&&!b->g[i]&&(b->m[i]&m))add(a,i,d);}
            if(a->n)return 1;
        }
    }return 0;
}
static void combinations(int n,int k,int start,int depth,Combo*current,Combo out[84],int*used){
    if(depth==k){out[(*used)++]=*current;return;}
    for(int i=start;i<n;i++){current->v[depth]=i;combinations(n,k,i+1,depth+1,current,out,used);}
}
static int get_combos(int n,int k,Combo out[84]){
    Combo current={{0,0,0}};int used=0;combinations(n,k,0,0,&current,out,&used);return used;
}
static int find_naked_subset(const Board*b,Action*a,int k){
    a->n=0;a->fill=0;
    for(int t=0;t<3;t++)for(int u=0;u<9;u++){
        int eligible[9],n=0;
        for(int j=0;j<9;j++){int i=cells[t][u][j],z=count(b->m[i]);
            if(!b->g[i]&&z>=2&&z<=k)eligible[n++]=i;
        }
        if(n<k)continue;
        Combo combos[84];int nc=get_combos(n,k,combos);
        for(int q=0;q<nc;q++){
            Mask union_mask=0;int selected[3];
            for(int j=0;j<k;j++){selected[j]=eligible[combos[q].v[j]];union_mask|=b->m[selected[j]];}
            if(count(union_mask)!=k)continue;
            for(int j=0;j<9;j++){
                int i=cells[t][u][j],member=0;
                for(int l=0;l<k;l++)if(selected[l]==i)member=1;
                if(!member&&!b->g[i])add_mask(a,i,b->m[i]&union_mask);
            }if(a->n)return 1;
        }
    }return 0;
}
static int find_hidden_subset(const Board*b,Action*a,int k){
    a->n=0;a->fill=0;
    for(int t=0;t<3;t++)for(int u=0;u<9;u++){
        uint8_t p[10];present(b,t,u,p);
        int pos[10][9],np[10]={0},eligible[9],n=0;
        for(int d=1;d<=9;d++)if(!p[d]){
            for(int j=0;j<9;j++){int i=cells[t][u][j];if(!b->g[i]&&(b->m[i]&bit(d)))pos[d][np[d]++]=i;}
            if(np[d]>=2&&np[d]<=k)eligible[n++]=d;
        }
        if(n<k)continue;
        Combo combos[84];int nc=get_combos(n,k,combos);
        for(int q=0;q<nc;q++){
            uint8_t seen[81]={0};int ordered[9],no=0;Mask dm=0;
            for(int j=0;j<k;j++){
                int d=eligible[combos[q].v[j]];dm|=bit(d);
                for(int l=0;l<np[d];l++){int i=pos[d][l];if(!seen[i]){seen[i]=1;ordered[no++]=i;}}
            }
            if(no!=k)continue;
            for(int j=0;j<no;j++){int i=ordered[j];add_mask(a,i,b->m[i]&~dm);}
            if(a->n)return 1;
        }
    }return 0;
}
static int find_fish(const Board*b,Action*a,int k){
    a->n=0;a->fill=0;
    for(int d=1;d<=9;d++)for(int t=0;t<2;t++){
        Mask m=bit(d);int positions[9][9],np[9]={0},eligible[9],n=0;
        for(int u=0;u<9;u++){
            for(int j=0;j<9;j++){int i=cells[t][u][j];if(!b->g[i]&&(b->m[i]&m))positions[u][np[u]++]=i;}
            if(np[u]>=2&&np[u]<=k)eligible[n++]=u;
        }
        if(n<k)continue;
        Combo combos[84];int nc=get_combos(n,k,combos);
        for(int q=0;q<nc;q++){
            uint8_t base[9]={0},cover[9]={0};int order[9],no=0;
            for(int j=0;j<k;j++){
                int u=eligible[combos[q].v[j]];base[u]=1;
                for(int l=0;l<np[u];l++){
                    int v=unitidx(1-t,positions[u][l]);if(!cover[v]){cover[v]=1;order[no++]=v;}
                }
            }
            if(no!=k)continue;
            for(int j=0;j<no;j++)for(int l=0;l<9;l++){
                int i=cells[1-t][order[j]][l];if(!base[unitidx(t,i)]&&!b->g[i]&&(b->m[i]&m))add(a,i,d);
            }if(a->n)return 1;
        }
    }return 0;
}
static void clear_unit_positions(Prop*s,int i,int d){
    for(int t=0;t<3;t++){
        int u=unitidx(t,i);Mask p=(Mask)1<<position(t,i);
        if(s->unit[t][u][d]&p){s->unit[t][u][d]&=~p;s->touched_triple[(d-1)*27+t*9+u]=1;}
    }
}
static void clear_candidate(Prop*s,int i,int d){
    if(!(s->board.m[i]&bit(d)))return;
    s->board.m[i]&=~bit(d);s->touched_cell[i]=1;clear_unit_positions(s,i,d);
}
static void place(Prop*s,int i,int d){
    Mask old=s->board.m[i];
    for(int j=1;j<=9;j++)if(old&bit(j))clear_unit_positions(s,i,j);
    s->board.m[i]=0;s->board.g[i]=(Digit)d;
    for(int t=0;t<3;t++)s->placed[t][unitidx(t,i)]|=bit(d);
    for(int j=0;j<20;j++){int p=peers[i][j];if(!s->board.g[p])clear_candidate(s,p,d);}
}
static void init_masks(Prop*s,const Board*base){
    for(int i=0;i<81;i++)if(s->board.g[i]){
        for(int t=0;t<3;t++)s->placed[t][unitidx(t,i)]|=bit(s->board.g[i]);
    }
    for(int i=0;i<81;i++){
        if(s->board.g[i]){s->board.m[i]=0;continue;}
        Mask erased=0;
        for(int d=1;d<=9;d++)if(s->erased[i*9+d-1])erased|=bit(d);
        s->board.m[i]=raw_mask(&s->board,i)&base->m[i]&~erased;
    }
    for(int i=0;i<81;i++)for(int d=1;d<=9;d++)if(s->board.m[i]&bit(d)){
        for(int t=0;t<3;t++)s->unit[t][unitidx(t,i)][d]|=(Mask)1<<position(t,i);
    }
    memset(s->touched_cell,1,sizeof(s->touched_cell));
    memset(s->touched_triple,1,sizeof(s->touched_triple));
}
static int mark_true(Prop*s,int i,int d,int initialized){
    int f=i*9+d-1;
    if(s->true_fact[f])return 1;
    if(s->false_fact[f])return 0;
    if(s->board.g[i])return s->board.g[i]==d;
    if(initialized&&!(s->board.m[i]&bit(d)))return 0;
    s->true_fact[f]=1;
    if(initialized)place(s,i,d);else s->board.g[i]=(Digit)d;
    return 1;
}
static int mark_false(Prop*s,int i,int d){
    int f=i*9+d-1;
    if(s->false_fact[f])return 1;
    if(s->true_fact[f])return 0;
    if(s->board.g[i])return 1;
    s->false_fact[f]=1;s->erased[f]=1;clear_candidate(s,i,d);
    return 1;
}
static int contradiction(Prop*s){
    for(int i=0;i<81;i++)if(s->touched_cell[i]&&!s->board.g[i]&&!s->board.m[i])return 1;
    for(int q=0;q<243;q++)if(s->touched_triple[q]){
        int d=q/27+1,t=q%27/9,u=q%9;
        if(s->unit[t][u][d]==0&&!(s->placed[t][u]&bit(d)))return 1;
    }
    memset(s->touched_cell,0,sizeof(s->touched_cell));
    memset(s->touched_triple,0,sizeof(s->touched_triple));return 0;
}
static int propagate(const Board*,int,int,int,int*);
#ifndef __cplusplus
static int cmp_candidate(const void *x,const void *y){
    const Candidate*a=(const Candidate*)x,*b=(const Candidate*)y;
    return a->n==b->n?a->order-b->order:a->n-b->n;
}
#endif
static int nested(const Board*b,Action*a,int*calls){
    a->n=0;a->fill=0;if(*calls>6790)return 0;
    Candidate c[729];int n=0;
    for(int i=0;i<81;i++)if(!b->g[i]){
        Mask m=b->m[i];int z=count(m);
        for(int d=1;d<=9;d++)if(m&bit(d)){c[n].i=i;c[n].d=d;c[n].n=z;c[n].order=n;n++;}
    }
#ifdef __cplusplus
    std::stable_sort(c,c+n,[](const Candidate&a,const Candidate&b){return a.n<b.n;});
#else
    qsort(c,(size_t)n,sizeof(c[0]),cmp_candidate);
#endif
    for(int j=0;j<n;j++){
        if(*calls>6790)return 0;
        if(propagate(b,c[j].i,c[j].d,0,calls)){add(a,c[j].i,c[j].d);return 1;}
    }return 0;
}
static int propagate(const Board*base,int i,int d,int dynamic,int*calls){
    if(++*calls>6790)return 0;
    Prop s;memset(&s,0,sizeof(s));s.board=*base;
    if(!mark_true(&s,i,d,0))return 1;
    init_masks(&s,base);
    for(int guard=0;guard<200;guard++){
        Action a;const Board*b=&s.board;
        int found=find_naked_single(b,&a)||find_hidden_single(b,&a)||find_locked(b,&a);
        if(!found&&dynamic)found=find_naked_subset(b,&a,2)||find_hidden_subset(b,&a,2)
            ||find_naked_subset(b,&a,3)||find_hidden_subset(b,&a,3)
            ||find_fish(b,&a,2)||find_fish(b,&a,3)||nested(b,&a,calls);
        if(!found)break;
        for(int j=0;j<a.n;j++){
            int pi=a.f[j].i,pd=a.f[j].d;
            if(!(a.fill?mark_true(&s,pi,pd,1):mark_false(&s,pi,pd)))return 1;
        }
        if(contradiction(&s))return 1;
    }return 0;
}
static int dynamic_nishio(const Board*b,Action*a,int*calls){
    *calls=0;a->n=0;a->fill=0;
    for(int i=0;i<81;i++)if(!b->g[i])for(int d=1;d<=9;d++)if(b->m[i]&bit(d)){
        if(propagate(b,i,d,1,calls)){add(a,i,d);return 1;}
    }return 0;
}
static double now_ms(void){
#ifdef __cplusplus
    return std::chrono::duration<double,std::milli>(std::chrono::steady_clock::now().time_since_epoch()).count();
#else
    struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return t.tv_sec*1000.0+t.tv_nsec/1000000.0;
#endif
}
static const char puzzle[]="000000012000000003002300400001800005060070800000009000008500000900040500470006000";
static const char expected[]="839465712146782953752391486391824675564173829287659341628537194913248567475916238";
static int done(const Board*b){for(int i=0;i<81;i++)if(!b->g[i])return 0;return 1;}
static int singles(const Board*b){for(int i=0;i<81;i++)if(!b->g[i]&&count(b->m[i])!=1)return 0;return 1;}
static void run(Result*r){
    memset(r,0,sizeof(*r));Board b;
    for(int i=0;i<81;i++)b.g[i]=(Digit)(puzzle[i]-'0');
    for(int i=0;i<81;i++)b.m[i]=raw_mask(&b,i);
    double start=now_ms();int finishing=0;
    while(!done(&b)&&r->steps<800){
        Trace*t=&r->trace[r->steps];Action a;int calls=0;
        t->before=b;
        if(!finishing&&singles(&b))finishing=1;
        int hit=finishing?find_naked_single(&b,&a):dynamic_nishio(&b,&a,&calls);
        r->calls+=calls;if(calls>r->peak)r->peak=calls;
        if(!hit&&!finishing){finishing=1;hit=find_naked_single(&b,&a);}
        if(!hit)break;
        if(a.n!=1)abort();
        int i=a.f[0].i,d=a.f[0].d;
        if(a.fill){if(b.m[i]!=bit(d)||b.g[i])abort();b.g[i]=(Digit)d;for(int j=0;j<81;j++)b.m[j]&=raw_mask(&b,j);r->naked++;}
        else{if(b.g[i]||!(b.m[i]&bit(d)))abort();b.m[i]&=~bit(d);r->dynamic++;}
        t->after=b;t->step=++r->steps;t->kind=a.fill;t->calls=calls;t->i=i;t->d=d;
    }
    r->elapsed_ms=now_ms()-start;r->final=b;
}
static void print_grid(const Board*b){for(int i=0;i<81;i++)putchar('0'+b->g[i]);}
static void print_masks(const Board*b){for(int i=0;i<81;i++){if(i)putchar(',');printf("%u",(unsigned)b->m[i]);}}
static int verify(const Result*r){
    if(!done(&r->final))return 0;
    for(int s=0;s<r->steps;s++){
        const Trace*t=&r->trace[s];for(int i=0;i<81;i++){
            int d=expected[i]-'0';
            if(t->after.g[i]?(t->after.g[i]!=d):!(t->after.m[i]&bit(d)))return 0;
        }
    }
    return 1;
}
int main(int argc,char**argv){
    init_geometry();static Result result;
    int repeat=1,trace=0;
    for(int i=1;i<argc;i++)if(strcmp(argv[i],"--trace")==0)trace=1;else repeat=atoi(argv[i]);
    if(repeat<1)return 2;
    for(int q=0;q<repeat;q++){
        run(&result);
        int valid=verify(&result);
        printf("result\t%s\t%.6f\t%d\t%d\t%d\t%d\t%d\t",valid?"solved":"FAILED",result.elapsed_ms,result.dynamic,result.naked,result.calls,result.peak,result.steps);
        print_grid(&result.final);putchar('\n');
        if(!valid)return 1;
    }
    if(trace)for(int j=0;j<result.steps;j++){
        Trace*t=&result.trace[j];
        printf("%d\t%s\t%d\t%d\t%d\t",t->step,t->kind?"naked":"dynamic",t->calls,t->i,t->d);
        print_grid(&t->before);putchar('\t');print_masks(&t->before);putchar('\t');
        print_grid(&t->after);putchar('\t');print_masks(&t->after);putchar('\n');
    }
    return 0;
}
