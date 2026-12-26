import java.util.*;
import java.util.function.*;
import java.io.*;

/** Translated from the archived JavaScript oracle, Dynamic Nishio only. */
public class Nishio {
    static final int ALL=511, LIMIT=6790, GUARD=200;
    static final String PUZZLE="000000012000000003002300400001800005060070800000009000008500000900040500470006000";
    static int bit(int d){return 1<<(d-1);}
    static int count(int m){int n=0;while(m!=0){n+=m&1;m>>=1;}return n;}
    static int box(int p){return (p/27)*3+(p%9)/3;}
    static int at(int u,int idx,int j){return u==0?idx*9+j:u==1?j*9+idx:(idx/3*3+j/3)*9+(idx%3*3+j%3);}
    static int unitIndex(int p,int u){return u==0?p/9:u==1?p%9:box(p);}
    static int pos(int p,int u){return u==0?p%9:u==1?p/9:((p/9)%3)*3+p%3;}
    static final int[][] peers=new int[81][20];
    static {
        for(int p=0;p<81;p++){
            boolean[] seen=new boolean[81];seen[p]=true;int k=0;
            for(int u=0;u<3;u++)for(int j=0;j<9;j++){
                int q=at(u,unitIndex(p,u),j);
                if(!seen[q]){seen[q]=true;peers[p][k++]=q;}
            }
        }
    }
    static int raw(int[] g,int p){
        if(g[p]!=0)return 0;
        int used=0;for(int u=0;u<3;u++)for(int j=0;j<9;j++){
            int d=g[at(u,unitIndex(p,u),j)];if(d!=0)used|=bit(d);
        }return ALL&~used;
    }
    static class Finding {
        int fill=-1,digit;
        ArrayList<Integer> erase=new ArrayList<>();
        Finding(){}
        Finding(int p,int d){fill=p;digit=d;}
        static Finding one(int p,int d){Finding f=new Finding();f.erase.add(p*9+d-1);return f;}
        void add(int p,int m){for(int d=1;d<=9;d++)if((m&bit(d))!=0)erase.add(p*9+d-1);}
        Finding nonempty(){return erase.isEmpty()?null:this;}
    }
    static Finding naked(int[] g,int[] m){
        for(int p=0;p<81;p++)if(g[p]==0 && m[p]!=0 && (m[p]&(m[p]-1))==0)return new Finding(p,32-Integer.numberOfLeadingZeros(m[p]));
        return null;
    }
    static Finding hidden(int[] g,int[] m){
        for(int u=0;u<3;u++)for(int i=0;i<9;i++){
            boolean[] present=new boolean[10];
            for(int j=0;j<9;j++)present[g[at(u,i,j)]]=true;
            for(int d=1;d<=9;d++){
                if(present[d])continue;
                int found=-1,n=0;
                for(int j=0;j<9;j++){
                    int p=at(u,i,j);if(g[p]!=0)continue;
                    if((m[p]&bit(d))!=0){if(++n>1)break;found=p;}
                }
                if(n==1)return new Finding(found,d);
            }
        }return null;
    }
    static Finding locked(int[] g,int[] m){
        // Box pointing: row before column.
        for(int b=0;b<9;b++)for(int d=1;d<=9;d++){
            int row=-1,col=-1,n=0;
            for(int j=0;j<9;j++){
                int p=at(2,b,j);
                if(g[p]==0 && (m[p]&bit(d))!=0){
                    if(n++==0){row=p/9;col=p%9;}
                    else{if(row!=p/9)row=-2;if(col!=p%9)col=-2;}
                }
            }
            if(n<2)continue;
            for(int u=0;u<2;u++){
                int idx=u==0?row:col;if(idx<0)continue;
                Finding f=new Finding();
                for(int j=0;j<9;j++){
                    int p=at(u,idx,j);if(box(p)!=b && g[p]==0 && (m[p]&bit(d))!=0)f.add(p,bit(d));
                }
                if(f.nonempty()!=null)return f;
            }
        }
        // Line claiming: rows then columns.
        for(int u=0;u<2;u++)for(int i=0;i<9;i++)for(int d=1;d<=9;d++){
            int b=-1,n=0;
            for(int j=0;j<9;j++){
                int p=at(u,i,j);if(g[p]!=0 || (m[p]&bit(d))==0)continue;
                if(n++==0)b=box(p);else if(b!=box(p))b=-2;
            }
            if(n<2||b<0)continue;
            Finding f=new Finding();
            for(int j=0;j<9;j++){
                int p=at(2,b,j);
                if(unitIndex(p,u)!=i && g[p]==0 && (m[p]&bit(d))!=0)f.add(p,bit(d));
            }
            if(f.nonempty()!=null)return f;
        }return null;
    }
    // Same lexicographic combination enumeration and materialization as JS.
    static ArrayList<int[]> combos(int[] a,int n,int k){
        ArrayList<int[]> out=new ArrayList<>();generate(a,n,k,0,0,new int[k],out);return out;
    }
    static void generate(int[] a,int n,int k,int start,int depth,int[] chosen,ArrayList<int[]> out){
        if(depth==k){out.add(chosen.clone());return;}
        for(int i=start;i<n;i++){chosen[depth]=a[i];generate(a,n,k,i+1,depth+1,chosen,out);}
    }
    static Finding nakedSubset(int[] g,int[] m,int k){
        for(int u=0;u<3;u++)for(int i=0;i<9;i++){
            int[] eligible=new int[9];int n=0;
            for(int j=0;j<9;j++){int p=at(u,i,j),c=count(m[p]);if(g[p]==0 && c>=2 && c<=k)eligible[n++]=p;}
            if(n<k)continue;
            for(int[] combination:combos(eligible,n,k)){
                int union=0;for(int p:combination)union|=m[p];if(count(union)!=k)continue;
                Finding f=new Finding();
                for(int j=0;j<9;j++){
                    int p=at(u,i,j);if(g[p]!=0)continue;
                    boolean has=false;for(int q:combination)if(q==p){has=true;break;}
                    if(!has)f.add(p,m[p]&union);
                }
                if(f.nonempty()!=null)return f;
            }
        }return null;
    }
    static Finding hiddenSubset(int[] g,int[] m,int k){
        for(int u=0;u<3;u++)for(int i=0;i<9;i++){
            boolean[] present=new boolean[10];for(int j=0;j<9;j++)present[g[at(u,i,j)]]=true;
            int[][] positions=new int[10][9];int[] lengths=new int[10],eligible=new int[9];int n=0;
            for(int d=1;d<=9;d++)if(!present[d]){
                for(int j=0;j<9;j++){int p=at(u,i,j);if(g[p]==0&&(m[p]&bit(d))!=0)positions[d][lengths[d]++]=p;}
                if(lengths[d]>=2&&lengths[d]<=k)eligible[n++]=d;
            }
            if(n<k)continue;
            for(int[] combination:combos(eligible,n,k)){
                LinkedHashSet<Integer> cells=new LinkedHashSet<>();int dm=0;
                for(int d:combination){dm|=bit(d);for(int j=0;j<lengths[d];j++)cells.add(positions[d][j]);}
                if(cells.size()!=k)continue;
                Finding f=new Finding();for(int p:cells)f.add(p,m[p]&~dm);
                if(f.nonempty()!=null)return f;
            }
        }return null;
    }
    static Finding fish(int[] g,int[] m,int k){
        for(int d=1;d<=9;d++)for(int u=0;u<2;u++){
            int[][] positions=new int[9][9];int[] lengths=new int[9],eligible=new int[9];int n=0;
            for(int i=0;i<9;i++){
                for(int j=0;j<9;j++){int p=at(u,i,j);if(g[p]==0&&(m[p]&bit(d))!=0)positions[i][lengths[i]++]=p;}
                if(lengths[i]>=2&&lengths[i]<=k)eligible[n++]=i;
            }if(n<k)continue;
            for(int[] combination:combos(eligible,n,k)){
                LinkedHashSet<Integer> covers=new LinkedHashSet<>();
                for(int i:combination)for(int j=0;j<lengths[i];j++)covers.add(unitIndex(positions[i][j],1-u));
                if(covers.size()!=k)continue;
                Finding f=new Finding();for(int cover:covers)for(int j=0;j<9;j++){
                    int p=at(1-u,cover,j);boolean base=false;
                    for(int i:combination)if(unitIndex(p,u)==i){base=true;break;}
                    if(!base&&g[p]==0&&(m[p]&bit(d))!=0)f.add(p,bit(d));
                }
                if(f.nonempty()!=null)return f;
            }
        }return null;
    }
    static class Budget {int calls;}
    static class State {
        final int[] g, masks=new int[81];
        final int[][] positions=new int[27][10];
        final int[] placed=new int[27];
        final boolean[] trueSet=new boolean[729], falseSet=new boolean[729], touchedCells=new boolean[81], touchedTriples=new boolean[243];
        State(int[] grid,int[] base,int p,int d){
            g=grid.clone();g[p]=d;trueSet[p*9+d-1]=true;
            for(int q=0;q<81;q++){
                int value=g[q];
                if(value!=0)for(int u=0;u<3;u++)placed[u*9+unitIndex(q,u)]|=bit(value);
            }
            for(int q=0;q<81;q++)if(g[q]==0){
                int c=raw(g,q)&base[q];masks[q]=c;
                for(int dd=1;dd<=9;dd++)if((c&bit(dd))!=0)for(int u=0;u<3;u++)
                    positions[u*9+unitIndex(q,u)][dd]|=1<<pos(q,u);
            }
            Arrays.fill(touchedCells,true);Arrays.fill(touchedTriples,true);
        }
        void clearUnits(int p,int d){
            for(int u=0;u<3;u++){
                int i=u*9+unitIndex(p,u),b=1<<pos(p,u);
                if((positions[i][d]&b)!=0){positions[i][d]&=~b;touchedTriples[(d-1)*27+i]=true;}
            }
        }
        void clear(int p,int d){
            if((masks[p]&bit(d))==0)return;
            masks[p]&=~bit(d);touchedCells[p]=true;clearUnits(p,d);
        }
        boolean markTrue(int p,int d){
            int k=p*9+d-1;
            if(trueSet[k])return true;if(falseSet[k])return false;
            if(g[p]!=0)return g[p]==d;if((masks[p]&bit(d))==0)return false;
            trueSet[k]=true;
            for(int dd=1;dd<=9;dd++)if((masks[p]&bit(dd))!=0)clearUnits(p,dd);
            masks[p]=0;g[p]=d;
            for(int u=0;u<3;u++)placed[u*9+unitIndex(p,u)]|=bit(d);
            for(int q:peers[p])if(g[q]==0)clear(q,d);
            return true;
        }
        boolean markFalse(int p,int d){
            int k=p*9+d-1;
            if(falseSet[k])return true;if(trueSet[k])return false;if(g[p]!=0)return true;
            falseSet[k]=true;clear(p,d);return true;
        }
        boolean conflict(){
            for(int p=0;p<81;p++)if(touchedCells[p]&&g[p]==0&&masks[p]==0)return true;
            for(int k=0;k<243;k++)if(touchedTriples[k]){
                int d=k/27+1,i=k%27;
                if(positions[i][d]==0&&(placed[i]&bit(d))==0)return true;
            }
            Arrays.fill(touchedCells,false);Arrays.fill(touchedTriples,false);return false;
        }
    }
    static Finding nested(State s,Budget b){
        if(b.calls>LIMIT)return null;
        ArrayList<int[]> cand=new ArrayList<>();
        for(int p=0;p<81;p++)if(s.g[p]==0){
            int n=count(s.masks[p]);
            for(int d=1;d<=9;d++)if((s.masks[p]&bit(d))!=0)cand.add(new int[]{p,d,n});
        }
        cand.sort(Comparator.comparingInt(a->a[2])); // stable
        for(int[] a:cand){
            if(b.calls>LIMIT)return null;
            if(propagate(s.g,s.masks,a[0],a[1],false,b))return Finding.one(a[0],a[1]);
        }return null;
    }
    static boolean propagate(int[] grid,int[] base,int p,int d,boolean dynamic,Budget b){
        if(++b.calls>LIMIT)return false;
        State s=new State(grid,base,p,d);
        for(int round=0;round<GUARD;round++){
            Finding f=naked(s.g,s.masks);
            if(f==null)f=hidden(s.g,s.masks);
            if(f==null)f=locked(s.g,s.masks);
            if(f==null&&dynamic){
                f=nakedSubset(s.g,s.masks,2);
                if(f==null)f=hiddenSubset(s.g,s.masks,2);
                if(f==null)f=nakedSubset(s.g,s.masks,3);
                if(f==null)f=hiddenSubset(s.g,s.masks,3);
                if(f==null)f=fish(s.g,s.masks,2);
                if(f==null)f=fish(s.g,s.masks,3);
                if(f==null)f=nested(s,b);
            }
            if(f==null)break;
            if(f.fill>=0){if(!s.markTrue(f.fill,f.digit))return true;}
            else for(int k:f.erase)if(!s.markFalse(k/9,k%9+1))return true;
            if(s.conflict())return true;
        }return false;
    }
    static Finding dynamic(int[] grid,int[] masks,Budget b){
        for(int p=0;p<81;p++)if(grid[p]==0)for(int d=1;d<=9;d++)
            if((masks[p]&bit(d))!=0&&propagate(grid,masks,p,d,true,b))return Finding.one(p,d);
        return null;
    }
    record Trace(int step,String kind,int cell,int digit,int calls,int[] g,int[] masks){}
    static String gridString(int[] g){StringBuilder s=new StringBuilder();for(int d:g)s.append(d);return s.toString();}
    static String maskString(int[] m){StringJoiner j=new StringJoiner(",");for(int a:m)j.add(Integer.toString(a));return j.toString();}
    public static void main(String[] args)throws Exception{
        int[] g=PUZZLE.chars().map(x->x-'0').toArray(),m=new int[81];
        ArrayList<Trace> trace=new ArrayList<>();int step=0,nDynamic=0,nNaked=0,calls=0,peak=0;boolean finish=false;
        long started=System.nanoTime();
        for(int p=0;p<81;p++)m[p]=raw(g,p);
        while(true){
            boolean done=true,allSingle=true;for(int p=0;p<81;p++)if(g[p]==0){done=false;if(count(m[p])!=1)allSingle=false;}
            if(done)break;
            if(allSingle)finish=true;
            if(++step>800)throw new IllegalStateException("guard");
            int p,d,c=0;String kind;
            if(!finish){
                Budget b=new Budget();Finding f=dynamic(g,m,b);c=b.calls;
                if(f==null||f.erase.size()!=1)throw new IllegalStateException("stalled");
                int k=f.erase.get(0);p=k/9;d=k%9+1;
                if(g[p]!=0||(m[p]&bit(d))==0)throw new IllegalStateException("no progress");
                m[p]&=~bit(d);calls+=c;peak=Math.max(peak,c);nDynamic++;kind="dynamic";
            }else{
                Finding f=naked(g,m);if(f==null)throw new IllegalStateException("no single");
                p=f.fill;d=f.digit;g[p]=d;for(int q=0;q<81;q++)m[q]&=raw(g,q);nNaked++;kind="naked";
            }
            trace.add(new Trace(step,kind,p,d,c,g.clone(),m.clone()));
        }
        double elapsed=(System.nanoTime()-started)/1e9;
        if(args.length>0)try(PrintWriter out=new PrintWriter(args[0])){
            for(Trace a:trace)out.println(a.step+"\t"+a.kind+"\t"+a.cell+"\t"+a.digit+"\t"+a.calls+"\t"+gridString(a.g)+"\t"+maskString(a.masks));
        }
        System.out.printf(Locale.ROOT,"elapsed_s=%.9f dynamic=%d naked=%d calls=%d peak=%d grid=%s%n",elapsed,nDynamic,nNaked,calls,peak,gridString(g));
    }
}
