/* Only geometry, clock, output and post-run verification. Solver is core.S. */
#define _POSIX_C_SOURCE 200809L
#include <stdint.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
typedef struct {int g[81],m[81];} Board;
typedef struct {int step,kind,i,d,calls; Board after;} Trace;
typedef struct {int steps,dynamic,naked,calls,peak,status; Board final; Trace trace[800];} Result;
_Static_assert(sizeof(Board)==648 && sizeof(Trace)==668 && offsetof(Result,trace)==672, "ASM ABI");
int cells[27][9], ids[81][3], pos[81][3], peers[81][20], combos2[36],combos3[84];
unsigned char gclass[512],cclass[512];
int row_target[27],col_target[27],claim_target[54],row_outside[9],col_outside[9],claim_outside[18];
const char puzzle[]="000000012000000003002300400001800005060070800000009000008500000900040500470006000";
static const char solution[]="839465712146782953752391486391824675564173829287659341628537194913248567475916238";
extern void asm_solve(Result *r,const char *p);
extern int asm_probe(Result *r,const char *p);
static void geometry(void){
    // Position-mask-only confinement classes: geometry, not puzzle deductions.
    memset(gclass,255,sizeof(gclass));memset(cclass,255,sizeof(cclass));
    for(int m=0;m<512;m++)if(__builtin_popcount((unsigned)m)>=2)for(int q=0;q<3;q++){
        if(!(m&~(7<<(q*3))))gclass[m]=q;
        if(!(m&~(73<<q)))cclass[m]=q;
    }
    for(int b=0;b<9;b++){
      row_outside[b]=511^(7<<((b%3)*3));col_outside[b]=511^(7<<((b/3)*3));
      for(int q=0;q<3;q++){row_target[b*3+q]=b/3*3+q;col_target[b*3+q]=9+b%3*3+q;}
    }
    for(int u=0;u<18;u++){claim_outside[u]=511^(u<9?(7<<((u%3)*3)):(73<<(u%3)));
      for(int q=0;q<3;q++)claim_target[u*3+q]=18+(u<9?(u/3)*3+q:q*3+(u-9)/3);
    }
    for(int i=0;i<81;i++){int r=i/9,c=i%9,b=r/3*3+c/3;ids[i][0]=r;ids[i][1]=9+c;ids[i][2]=18+b;pos[i][0]=1<<c;pos[i][1]=1<<r;pos[i][2]=1<<(r%3*3+c%3);}
    for(int u=0;u<27;u++){int n=0;for(int i=0;i<81;i++)for(int t=0;t<3;t++)if(ids[i][t]==u)cells[u][n++]=i;if(n!=9)abort();}
    for(int i=0;i<81;i++){int n=0;unsigned char seen[81]={0};seen[i]=1;for(int t=0;t<3;t++)for(int j=0;j<9;j++){int q=cells[ids[i][t]][j];if(!seen[q]){seen[q]=1;peers[i][n++]=q;}}if(n!=20)abort();}
    int n2=0,n3=0;for(int i=0;i<9;i++)for(int j=i+1;j<9;j++){combos2[n2++]=(1<<i)|(1<<j);for(int k=j+1;k<9;k++)combos3[n3++]=(1<<i)|(1<<j)|(1<<k);}
}
static double now(void){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return 1000.*t.tv_sec+t.tv_nsec/1000000.;}
static void print_grid(const Board *b){for(int i=0;i<81;i++)putchar('0'+b->g[i]);}
static void print_masks(const Board *b){for(int i=0;i<81;i++){if(i)putchar(',');printf("%d",b->m[i]);}}
int main(int argc,char **argv){
    geometry(); static struct {uint64_t before[8];Result result;uint64_t after[8];} guarded;
#define r guarded.result
    for(int i=0;i<8;i++){guarded.before[i]=0x123456789abcedf0ULL+i;guarded.after[i]=0xfedcba9876543210ULL-i;}
    int repeat=1,trace=0,probe=0;
    for(int i=1;i<argc;i++)if(!strcmp(argv[i],"--trace"))trace=1;else if(!strcmp(argv[i],"--abi-probe"))probe=1;else repeat=atoi(argv[i]);
    for(int q=0;q<repeat;q++){
        double t=now();if(probe){if(!asm_probe(&r,puzzle)){fputs("ABI preserved-register test failed\n",stderr);return 4;}}else asm_solve(&r,puzzle);double ms=now()-t;
        for(int i=0;i<8;i++)if(guarded.before[i]!=0x123456789abcedf0ULL+i||guarded.after[i]!=0xfedcba9876543210ULL-i){fputs("Result canary corrupted\n",stderr);return 3;}
        int valid=r.status==1&&r.steps==257&&r.dynamic==197&&r.naked==60&&r.calls==45312&&r.peak==6783;
        for(int i=0;i<81;i++)if(r.final.g[i]!=solution[i]-'0'||r.final.m[i]!=0)valid=0;
        printf("result\t%s\t%.6f\t%d\t%d\t%d\t%d\t%d\t",valid?"solved":"FAILED",ms,r.dynamic,r.naked,r.calls,r.peak,r.steps);print_grid(&r.final);putchar('\n');fflush(stdout);
        if(!valid){if(!trace)return 1;break;}
    }
    if(probe)fputs("ABI callee-saved GPRs, stack pointer and guard canaries: PASS\n",stderr);
    if(trace)for(int j=0;j<r.steps;j++){Trace *s=r.trace+j;printf("%d\t%s\t%d\t%d\t%d\t",s->step,s->kind?"F":"E",s->i,s->d,s->calls);print_grid(&s->after);putchar('\t');print_masks(&s->after);putchar('\n');}
    return r.status!=1;
}
