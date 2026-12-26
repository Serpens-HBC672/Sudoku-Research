using System.Diagnostics;
using System.Numerics;

// Dynamic Nishio, a direct algorithmic translation of the archived JS engine.
// Every candidate/position mask has nine effective bits, stored as Int32.
// Branch order, combinations, first-found actions, and the budget are preserved.
// UI/proof payloads and unused outward true/false string sets are omitted.
static class Program
{
    const int Limit = 6790;
    const string Puzzle = "000000012000000003002300400001800005060070800000009000008500000900040500470006000";
    static int Box(int i) => i / 27 * 3 + i % 9 / 3;
    static int Bit(int d) => 1 << (d - 1);
    static int Pop(int m) { int n = 0; while (m != 0) { n += m & 1; m >>= 1; } return n; }
    static int Fact(int i, int d) => 9 * i + d - 1;
    static int Unit(int type, int i) => type == 0 ? i / 9 : type == 1 ? i % 9 : Box(i);
    static int Pos(int type, int i) => type == 0 ? i % 9 : type == 1 ? i / 9 : i / 9 % 3 * 3 + i % 3;
    static int Key(int type, int unit, int d) => (d - 1) * 27 + type * 9 + unit;
    static int[] UnitCells(int type, int idx)
    {
        int[] cells = new int[9];
        for (int j = 0; j < 9; j++)
            cells[j] = type == 0 ? 9 * idx + j : type == 1 ? 9 * j + idx
                : 27 * (idx / 3) + 3 * (idx % 3) + (j / 3) * 9 + j % 3;
        return cells;
    }
    static readonly int[][] Peers = Enumerable.Range(0,81).Select(i =>
        Enumerable.Range(0,3).SelectMany(t => UnitCells(t,Unit(t,i))).Where(j => j != i).Distinct().ToArray()).ToArray();
    static int RawMask(int[] g,int i)
    {
        if (g[i]!=0) return 0;
        int used=0, r=i/9,c=i%9;
        for(int j=0;j<9;j++){if(g[9*r+j]!=0) used|=Bit(g[9*r+j]);if(g[j*9+c]!=0)used|=Bit(g[j*9+c]);}
        int br=r/3*3,bc=c/3*3;
        for(int rr=br;rr<br+3;rr++)for(int cc=bc;cc<bc+3;cc++)if(g[9*rr+cc]!=0)used|=Bit(g[9*rr+cc]);
        return 511&~used;
    }
    static List<int[]> Combinations(List<int> a,int k)
    {
        var res=new List<int[]>(); int[] chosen=new int[k];
        void Walk(int start,int depth){if(depth==k){res.Add((int[])chosen.Clone());return;}for(int i=start;i<a.Count;i++){chosen[depth]=a[i];Walk(i+1,depth+1);}}
        Walk(0,0);return res;
    }
    readonly record struct Action(int Cell,int Digit);
    sealed record Finding(bool Fill,List<Action> Actions);
    static Finding SingleFill(int i,int d) => new(true,new(){new(i,d)});
    static Finding SingleErase(int i,int d) => new(false,new(){new(i,d)});
    static Finding? NakedSingle(int[] g,int[] m)
    {
        for(int i=0;i<81;i++)if(g[i]==0&&m[i]!=0&&(m[i]&(m[i]-1))==0)return SingleFill(i,32-BitOperations.LeadingZeroCount((uint)m[i]));
        return null;
    }
    static Finding? HiddenSingle(int[] g,int[] m)
    {
        for(int type=0;type<3;type++)for(int u=0;u<9;u++)
        {
            var cells=UnitCells(type,u);var present=new HashSet<int>();
            foreach(int i in cells)if(g[i]!=0)present.Add(g[i]);
            for(int d=1;d<=9;d++)
            {
                if(present.Contains(d))continue;
                int spot=-1,n=0,b=Bit(d);
                foreach(int i in cells)
                    if(g[i]==0&&(m[i]&b)!=0){n++;if(n>1)break;spot=i;}
                if(n==1)return SingleFill(spot,d);
            }
        }
        return null;
    }
    static List<int> Spots(int[] cells,int[] g,int[] m,int b)
    {
        var v=new List<int>();foreach(var i in cells)if(g[i]==0&&(m[i]&b)!=0)v.Add(i);return v;
    }
    static Finding? Locked(int[] g,int[] m)
    {
        for(int box=0;box<9;box++)
        {
            int[] cells=UnitCells(2,box);
            for(int d=1;d<=9;d++)
            {
                int b=Bit(d);var spots=Spots(cells,g,m,b);if(spots.Count<2)continue;
                var rows=spots.Select(i=>i/9).ToHashSet();var cols=spots.Select(i=>i%9).ToHashSet();
                if(rows.Count==1)
                {
                    var erase=new List<Action>();foreach(int i in UnitCells(0,spots[0]/9))if(Box(i)!=box&&g[i]==0&&(m[i]&b)!=0)erase.Add(new(i,d));
                    if(erase.Count>0)return new(false,erase);
                }
                if(cols.Count==1)
                {
                    var erase=new List<Action>();foreach(int i in UnitCells(1,spots[0]%9))if(Box(i)!=box&&g[i]==0&&(m[i]&b)!=0)erase.Add(new(i,d));
                    if(erase.Count>0)return new(false,erase);
                }
            }
        }
        for(int type=0;type<2;type++)for(int u=0;u<9;u++)
        {
            int[] cells=UnitCells(type,u);
            for(int d=1;d<=9;d++)
            {
                int b=Bit(d);var spots=Spots(cells,g,m,b);if(spots.Count<2)continue;
                var boxes=spots.Select(Box).ToHashSet();if(boxes.Count!=1)continue;
                var erase=new List<Action>();foreach(int i in UnitCells(2,Box(spots[0])))if(Unit(type,i)!=u&&g[i]==0&&(m[i]&b)!=0)erase.Add(new(i,d));
                if(erase.Count>0)return new(false,erase);
            }
        }
        return null;
    }
    static void AddBits(List<Action> erase,int i,int mask)
    {
        for(int d=1;d<=9;d++)if((mask&Bit(d))!=0)erase.Add(new(i,d));
    }
    static Finding? NakedSubset(int[] g,int[] m,int k)
    {
        for(int t=0;t<3;t++)for(int u=0;u<9;u++)
        {
            var cells=UnitCells(t,u);
            var cand=new List<int>();
            foreach(int i in cells)if(g[i]==0){int n=Pop(m[i]);if(n>=2&&n<=k)cand.Add(i);}
            if(cand.Count<k)continue;
            foreach(var combo in Combinations(cand,k))
            {
                int union=0;foreach(int i in combo)union|=m[i];if(Pop(union)!=k)continue;
                var members=combo.ToHashSet();var erase=new List<Action>();
                foreach(int i in cells)if(g[i]==0&&!members.Contains(i))AddBits(erase,i,m[i]&union);
                if(erase.Count>0)return new(false,erase);
            }
        }
        return null;
    }
    static Finding? HiddenSubset(int[] g,int[] m,int k)
    {
        for(int t=0;t<3;t++)for(int u=0;u<9;u++)
        {
            var cells=UnitCells(t,u);var present=cells.Where(i=>g[i]!=0).Select(i=>g[i]).ToHashSet();
            List<int>[] pos=new List<int>[10];var elig=new List<int>();
            for(int d=1;d<=9;d++)if(!present.Contains(d))
            {
                pos[d]=Spots(cells,g,m,Bit(d));if(pos[d].Count>=2&&pos[d].Count<=k)elig.Add(d);
            }
            if(elig.Count<k)continue;
            foreach(var combo in Combinations(elig,k))
            {
                var set=new HashSet<int>();var ordered=new List<int>();
                foreach(int d in combo)foreach(int i in pos[d])if(set.Add(i))ordered.Add(i);
                if(ordered.Count!=k)continue;
                int dm=0;foreach(int d in combo)dm|=Bit(d);
                var erase=new List<Action>();foreach(int i in ordered)AddBits(erase,i,m[i]&~dm);
                if(erase.Count>0)return new(false,erase);
            }
        }
        return null;
    }
    static Finding? Fish(int[] g,int[] m,int k)
    {
        for(int d=1;d<=9;d++)for(int t=0;t<2;t++)
        {
            int b=Bit(d);var bases=new List<int>();var pos=new List<int>[9];
            for(int u=0;u<9;u++)
            {
                var spots=Spots(UnitCells(t,u),g,m,b);
                if(spots.Count>=2&&spots.Count<=k){bases.Add(u);pos[u]=spots;}
            }
            if(bases.Count<k)continue;
            foreach(var combo in Combinations(bases,k))
            {
                var set=new HashSet<int>();var cover=new List<int>();
                foreach(int u in combo)foreach(int i in pos[u])
                {
                    int v=Unit(1-t,i);if(set.Add(v))cover.Add(v);
                }
                if(cover.Count!=k)continue;
                var baseSet=combo.ToHashSet();var erase=new List<Action>();
                foreach(int v in cover)foreach(int i in UnitCells(1-t,v))
                    if(!baseSet.Contains(Unit(t,i))&&g[i]==0&&(m[i]&b)!=0)erase.Add(new(i,d));
                if(erase.Count>0)return new(false,erase);
            }
        }
        return null;
    }
    sealed class Budget{public int Calls;}
    sealed class Propagation
    {
        public readonly int[] G,M=new int[81];
        readonly int[] UnitDigits=new int[243], Placed=new int[27];
        readonly HashSet<int> True=new(), False=new(), Erased=new(), TouchCells=new(), TouchTriples=new();
        public Propagation(int[] grid,int[] @base,int i,int d)
        {
            G=(int[])grid.Clone();True.Add(Fact(i,d));G[i]=d;
            for(int j=0;j<81;j++)if(G[j]!=0)
                for(int t=0;t<3;t++)Placed[t*9+Unit(t,j)]|=Bit(G[j]);
            for(int j=0;j<81;j++)if(G[j]==0)
            {
                int erased=0;for(int e=1;e<=9;e++)if(Erased.Contains(Fact(j,e)))erased|=Bit(e);
                M[j]=RawMask(G,j)&@base[j]&~erased;
            }
            for(int j=0;j<81;j++)if(M[j]!=0)
                for(int e=1;e<=9;e++)if((M[j]&Bit(e))!=0)
                    for(int t=0;t<3;t++)UnitDigits[Key(t,Unit(t,j),e)]|=1<<Pos(t,j);
            for(int j=0;j<81;j++)TouchCells.Add(j);
            for(int key=0;key<243;key++)TouchTriples.Add(key);
        }
        void ClearUnit(int i,int d)
        {
            for(int t=0;t<3;t++)
            {
                int key=Key(t,Unit(t,i),d), b=1<<Pos(t,i);
                if((UnitDigits[key]&b)!=0){UnitDigits[key]&=~b;TouchTriples.Add(key);}
            }
        }
        void Clear(int i,int d)
        {
            int b=Bit(d);if((M[i]&b)==0)return;
            M[i]&=~b;TouchCells.Add(i);ClearUnit(i,d);
        }
        void Place(int i,int d)
        {
            int old=M[i];for(int e=1;e<=9;e++)if((old&Bit(e))!=0)ClearUnit(i,e);
            M[i]=0;G[i]=d;for(int t=0;t<3;t++)Placed[t*9+Unit(t,i)]|=Bit(d);
            foreach(int j in Peers[i])if(G[j]==0)Clear(j,d);
        }
        bool MarkTrue(int i,int d)
        {
            int k=Fact(i,d);if(True.Contains(k))return true;if(False.Contains(k))return false;
            if(G[i]!=0)return G[i]==d;
            if((M[i]&Bit(d))==0)return false;True.Add(k);Place(i,d);return true;
        }
        bool MarkFalse(int i,int d)
        {
            int k=Fact(i,d);if(False.Contains(k))return true;if(True.Contains(k))return false;
            if(G[i]!=0)return true;False.Add(k);Erased.Add(k);Clear(i,d);return true;
        }
        public bool Run(bool dynamic,Budget budget)
        {
            for(int guard=0;guard<200;guard++)
            {
                Finding? f=NakedSingle(G,M)??HiddenSingle(G,M)??Locked(G,M);
                if(dynamic&&f==null)f=NakedSubset(G,M,2)??HiddenSubset(G,M,2)??NakedSubset(G,M,3)??HiddenSubset(G,M,3)??Fish(G,M,2)??Fish(G,M,3)??Nested(G,M,budget);
                if(f==null)break;
                foreach(var a in f.Actions)if(!(f.Fill?MarkTrue(a.Cell,a.Digit):MarkFalse(a.Cell,a.Digit)))return true;
                var cs=TouchCells.ToArray();Array.Sort(cs);foreach(int i in cs)if(G[i]==0&&M[i]==0)return true;
                var ts=TouchTriples.ToArray();Array.Sort(ts);foreach(int key in ts)
                    if(UnitDigits[key]==0&&(Placed[key%27]&1<<(key/27))==0)return true;
                TouchCells.Clear();TouchTriples.Clear();
            }
            return false;
        }
    }
    static bool Propagate(int[] g,int[] m,int i,int d,bool dynamic,Budget budget)
    {
        if(++budget.Calls>Limit)return false;
        if(g[i]!=0)return g[i]!=d;
        return new Propagation(g,m,i,d).Run(dynamic,budget);
    }
    static Finding? Nested(int[] g,int[] m,Budget b)
    {
        if(b.Calls>Limit)return null;
        var list=new List<(int i,int d,int n)>();
        for(int i=0;i<81;i++)if(g[i]==0)
        {
            int n=Pop(m[i]);for(int d=1;d<=9;d++)if((m[i]&Bit(d))!=0)list.Add((i,d,n));
        }
        // Enumerable.OrderBy is stable, just as the JS sort on candidate count.
        foreach(var a in list.OrderBy(x=>x.n))
        {
            if(b.Calls>Limit)return null;
            if(Propagate(g,m,a.i,a.d,false,b))return SingleErase(a.i,a.d);
        }
        return null;
    }
    static Finding? Dynamic(int[] g,int[] m,Budget b)
    {
        for(int i=0;i<81;i++)if(g[i]==0)
            for(int d=1;d<=9;d++)if((m[i]&Bit(d))!=0&&Propagate(g,m,i,d,true,b))return SingleErase(i,d);
        return null;
    }
    static string GridString(int[] g)=>string.Concat(g);
    static bool AllSingles(int[] g,int[] m)
    {
        for(int i=0;i<81;i++)if(g[i]==0&&Pop(m[i])!=1)return false;return true;
    }
    static void Main(string[] args)
    {
        string? path=args.Length>0?args[0]:null;var trace=new List<(int Step,string Kind,int Cell,int Digit,int Calls,int[] Grid,int[] Masks)>();
        var sw=Stopwatch.StartNew();
        var g=Puzzle.Select(c=>c-'0').ToArray();var m=Enumerable.Range(0,81).Select(i=>RawMask(g,i)).ToArray();
        int elim=0,fill=0,calls=0,peak=0;bool finished=false;
        while(g.Any(d=>d==0))
        {
            if(AllSingles(g,m))finished=true;
            var budget=new Budget();var f=finished?NakedSingle(g,m):Dynamic(g,m,budget);
            if(f==null){Console.Error.WriteLine("Stalled");Environment.Exit(1);}
            var a=f!.Actions.Single();int i=a.Cell,d=a.Digit;
            if(f.Fill)
            {
                if(g[i]!=0||m[i]!=Bit(d))throw new Exception("Invalid naked single");
                g[i]=d;for(int j=0;j<81;j++)m[j]&=RawMask(g,j);fill++;
            }
            else
            {
                if(g[i]!=0||(m[i]&Bit(d))==0)throw new Exception("Invalid elimination");
                m[i]&=~Bit(d);elim++;calls+=budget.Calls;peak=Math.Max(peak,budget.Calls);
            }
            trace.Add((elim+fill,f.Fill?"naked":"dynamic",i,d,budget.Calls,(int[])g.Clone(),(int[])m.Clone()));
        }
        sw.Stop();
        if(path!=null)File.WriteAllLines(path,trace.Select(t=>$"{t.Step}\t{t.Kind}\t{t.Cell}\t{t.Digit}\t{t.Calls}\t{GridString(t.Grid)}\t{string.Join(',',t.Masks)}"));
        Console.WriteLine($"status=solved eliminations={elim} fills={fill} calls={calls} peak={peak} elapsed_ms={sw.Elapsed.TotalMilliseconds:F3} solution={GridString(g)}");
    }
}
