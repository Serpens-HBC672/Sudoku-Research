/* Independent exact-cover / Algorithm X uniqueness oracle; not a component of SS. */
#include <stdio.h>
#include <string.h>
#define COLS 324
#define MAXN (COLS+1+729*4)
static int L[MAXN],R[MAXN],U[MAXN],D[MAXN],C[MAXN],S[COLS+1],RID[MAXN];
static int used[81],answer[81],nodes,solutions;
static void init(void){
  nodes=COLS+1; solutions=0;
  for(int i=0;i<=COLS;i++){L[i]=i-1;R[i]=i+1;U[i]=D[i]=i;C[i]=i;S[i]=0;}
  L[0]=COLS;R[COLS]=0;
}
static void addrow(int r,int c,int d){
  int cols[4]={1+9*r+c,82+9*r+d,163+9*c+d,244+9*(3*(r/3)+c/3)+d};
  int first=nodes;
  for(int k=0;k<4;k++){
    int n=nodes++,col=cols[k];C[n]=col;RID[n]=81*r+9*c+d;
    U[n]=U[col];D[n]=col;D[U[n]]=n;U[col]=n;S[col]++;
    L[n]=first+(k+3)%4;R[n]=first+(k+1)%4;
  }
}
static void cover(int c){
  R[L[c]]=R[c];L[R[c]]=L[c];
  for(int i=D[c];i!=c;i=D[i])for(int j=R[i];j!=i;j=R[j]){
    D[U[j]]=D[j];U[D[j]]=U[j];S[C[j]]--;
  }
}
static void uncover(int c){
  for(int i=U[c];i!=c;i=U[i])for(int j=L[i];j!=i;j=L[j]){
    S[C[j]]++;D[U[j]]=j;U[D[j]]=j;
  }
  R[L[c]]=c;L[R[c]]=c;
}
static void search(int depth){
  if(solutions>=2)return;
  if(R[0]==0){if(depth!=81)return;solutions++;if(solutions==1)memcpy(answer,used,sizeof answer);return;}
  int c=R[0];for(int q=R[c];q!=0;q=R[q])if(S[q]<S[c])c=q;
  if(S[c]==0)return;
  cover(c);
  for(int i=D[c];i!=c&&solutions<2;i=D[i]){
    used[depth]=RID[i];for(int j=R[i];j!=i;j=R[j])cover(C[j]);
    search(depth+1);for(int j=L[i];j!=i;j=L[j])uncover(C[j]);
  }
  uncover(c);
}
int main(void){
  char puzzle[128];int id;
  while(scanf("%d %127s",&id,puzzle)==2){
    if(strlen(puzzle)!=81)return 2;
    init();
    for(int r=0;r<9;r++)for(int c=0;c<9;c++){
      char ch=puzzle[9*r+c]; if(ch!='0'&&ch!='.'&&(ch<'1'||ch>'9'))return 2;
      for(int d=0;d<9;d++)if(ch=='0'||ch=='.'||ch=='1'+d)addrow(r,c,d);
    }
    search(0);char sol[82];memset(sol,'0',81);sol[81]=0;
    if(solutions)for(int k=0;k<81;k++)sol[answer[k]/9]='1'+answer[k]%9;
    printf("%d %d %s\n",id,solutions,sol);fflush(stdout);
  }
  return 0;
}
