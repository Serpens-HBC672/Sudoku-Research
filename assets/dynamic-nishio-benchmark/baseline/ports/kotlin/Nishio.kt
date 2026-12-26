import java.io.File
import java.util.Locale

/** Kotlin/JVM translation of the archived JavaScript Dynamic Nishio workload. */
private const val ALL=511
private const val LIMIT=6790
private const val GUARD=200
private const val PUZZLE="000000012000000003002300400001800005060070800000009000008500000900040500470006000"
private fun bit(d:Int)=1 shl (d-1)
private fun count(mask:Int):Int{
    var m=mask; var n=0
    while(m!=0){n+=m and 1;m=m shr 1}
    return n
}
private fun box(p:Int)=p/27*3+(p%9)/3
private fun at(u:Int,i:Int,j:Int)=when(u){0->i*9+j;1->j*9+i;else->(i/3*3+j/3)*9+i%3*3+j%3}
private fun unitIndex(p:Int,u:Int)=when(u){0->p/9;1->p%9;else->box(p)}
private fun pos(p:Int,u:Int)=when(u){0->p%9;1->p/9;else->(p/9)%3*3+p%3}
private val peers=Array(81){p->
    val out=IntArray(20);val seen=BooleanArray(81);seen[p]=true;var k=0
    for(u in 0..2)for(j in 0..8){val q=at(u,unitIndex(p,u),j);if(!seen[q]){seen[q]=true;out[k++]=q}}
    out
}
private fun raw(g:IntArray,p:Int):Int{
    if(g[p]!=0)return 0
    var used=0
    for(u in 0..2)for(j in 0..8){val d=g[at(u,unitIndex(p,u),j)];if(d!=0)used=used or bit(d)}
    return ALL and used.inv()
}
private class Finding(val fill:Int=-1,val digit:Int=0){
    val erase=ArrayList<Int>()
    fun add(p:Int,m:Int){for(d in 1..9)if(m and bit(d)!=0)erase.add(p*9+d-1)}
    fun nonempty()=if(erase.isEmpty())null else this
}
private fun one(p:Int,d:Int)=Finding().apply{erase.add(p*9+d-1)}
private fun naked(g:IntArray,m:IntArray):Finding?{
    for(p in 0..80)if(g[p]==0&&m[p]!=0&&m[p] and (m[p]-1)==0)return Finding(p,32-Integer.numberOfLeadingZeros(m[p]))
    return null
}
private fun hidden(g:IntArray,m:IntArray):Finding?{
    for(u in 0..2)for(i in 0..8){
        val present=BooleanArray(10)
        for(j in 0..8)present[g[at(u,i,j)]]=true
        for(d in 1..9){
            if(present[d])continue
            var found=-1;var n=0
            for(j in 0..8){
                val p=at(u,i,j);if(g[p]!=0)continue
                if(m[p] and bit(d)!=0){if(++n>1)break;found=p}
            }
            if(n==1)return Finding(found,d)
        }
    }
    return null
}
private fun locked(g:IntArray,m:IntArray):Finding?{
    for(b in 0..8)for(d in 1..9){
        var row=-1;var col=-1;var n=0
        for(j in 0..8){
            val p=at(2,b,j)
            if(g[p]==0&&m[p] and bit(d)!=0){
                if(n++==0){row=p/9;col=p%9}
                else{if(row!=p/9)row=-2;if(col!=p%9)col=-2}
            }
        }
        if(n<2)continue
        for(u in 0..1){
            val idx=if(u==0)row else col;if(idx<0)continue
            val f=Finding()
            for(j in 0..8){val p=at(u,idx,j);if(box(p)!=b&&g[p]==0&&m[p] and bit(d)!=0)f.add(p,bit(d))}
            if(f.nonempty()!=null)return f
        }
    }
    for(u in 0..1)for(i in 0..8)for(d in 1..9){
        var b=-1;var n=0
        for(j in 0..8){
            val p=at(u,i,j);if(g[p]!=0||m[p] and bit(d)==0)continue
            if(n++==0)b=box(p) else if(b!=box(p))b=-2
        }
        if(n<2||b<0)continue
        val f=Finding()
        for(j in 0..8){val p=at(2,b,j);if(unitIndex(p,u)!=i&&g[p]==0&&m[p] and bit(d)!=0)f.add(p,bit(d))}
        if(f.nonempty()!=null)return f
    }
    return null
}
// Lexicographic enumeration, materialized as in the JavaScript combinations() helper.
private fun combos(a:IntArray,n:Int,k:Int):ArrayList<IntArray>{
    val out=ArrayList<IntArray>()
    fun generate(start:Int,depth:Int,chosen:IntArray){
        if(depth==k){out.add(chosen.copyOf());return}
        for(i in start until n){chosen[depth]=a[i];generate(i+1,depth+1,chosen)}
    }
    generate(0,0,IntArray(k));return out
}
private fun nakedSubset(g:IntArray,m:IntArray,k:Int):Finding?{
    for(u in 0..2)for(i in 0..8){
        val eligible=IntArray(9);var n=0
        for(j in 0..8){val p=at(u,i,j);val c=count(m[p]);if(g[p]==0&&c>=2&&c<=k)eligible[n++]=p}
        if(n<k)continue
        for(combination in combos(eligible,n,k)){
            var union=0;for(p in combination)union=union or m[p];if(count(union)!=k)continue
            val f=Finding()
            for(j in 0..8){
                val p=at(u,i,j);if(g[p]!=0)continue
                var has=false;for(q in combination)if(q==p){has=true;break}
                if(!has)f.add(p,m[p] and union)
            }
            if(f.nonempty()!=null)return f
        }
    }
    return null
}
private fun hiddenSubset(g:IntArray,m:IntArray,k:Int):Finding?{
    for(u in 0..2)for(i in 0..8){
        val present=BooleanArray(10);for(j in 0..8)present[g[at(u,i,j)]]=true
        val positions=Array(10){IntArray(9)};val lengths=IntArray(10);val eligible=IntArray(9);var n=0
        for(d in 1..9)if(!present[d]){
            for(j in 0..8){val p=at(u,i,j);if(g[p]==0&&m[p] and bit(d)!=0)positions[d][lengths[d]++]=p}
            if(lengths[d]>=2&&lengths[d]<=k)eligible[n++]=d
        }
        if(n<k)continue
        for(combination in combos(eligible,n,k)){
            val cells=LinkedHashSet<Int>();var dm=0
            for(d in combination){dm=dm or bit(d);for(j in 0 until lengths[d])cells.add(positions[d][j])}
            if(cells.size!=k)continue
            val f=Finding();for(p in cells)f.add(p,m[p] and dm.inv())
            if(f.nonempty()!=null)return f
        }
    }
    return null
}
private fun fish(g:IntArray,m:IntArray,k:Int):Finding?{
    for(d in 1..9)for(u in 0..1){
        val positions=Array(9){IntArray(9)};val lengths=IntArray(9);val eligible=IntArray(9);var n=0
        for(i in 0..8){
            for(j in 0..8){val p=at(u,i,j);if(g[p]==0&&m[p] and bit(d)!=0)positions[i][lengths[i]++]=p}
            if(lengths[i]>=2&&lengths[i]<=k)eligible[n++]=i
        }
        if(n<k)continue
        for(combination in combos(eligible,n,k)){
            val covers=LinkedHashSet<Int>()
            for(i in combination)for(j in 0 until lengths[i])covers.add(unitIndex(positions[i][j],1-u))
            if(covers.size!=k)continue
            val f=Finding()
            for(cover in covers)for(j in 0..8){
                val p=at(1-u,cover,j);var base=false
                for(i in combination)if(unitIndex(p,u)==i){base=true;break}
                if(!base&&g[p]==0&&m[p] and bit(d)!=0)f.add(p,bit(d))
            }
            if(f.nonempty()!=null)return f
        }
    }
    return null
}
private class Budget(var calls:Int=0)
private class State(grid:IntArray,base:IntArray,p:Int,d:Int){
    val g=grid.copyOf()
    val masks=IntArray(81)
    private val positions=Array(27){IntArray(10)}
    private val placed=IntArray(27)
    private val trueSet=BooleanArray(729)
    private val falseSet=BooleanArray(729)
    private val touchedCells=BooleanArray(81){true}
    private val touchedTriples=BooleanArray(243){true}
    init{
        g[p]=d;trueSet[p*9+d-1]=true
        for(q in 0..80){val value=g[q];if(value!=0)for(u in 0..2){
            val i=u*9+unitIndex(q,u);placed[i]=placed[i] or bit(value)
        }}
        for(q in 0..80)if(g[q]==0){
            val c=raw(g,q) and base[q];masks[q]=c
            for(dd in 1..9)if(c and bit(dd)!=0)for(u in 0..2){
                val i=u*9+unitIndex(q,u)
                positions[i][dd]=positions[i][dd] or (1 shl pos(q,u))
            }
        }
    }
    private fun clearUnits(p:Int,d:Int){
        for(u in 0..2){
            val i=u*9+unitIndex(p,u);val b=1 shl pos(p,u)
            if(positions[i][d] and b!=0){positions[i][d]=positions[i][d] and b.inv();touchedTriples[(d-1)*27+i]=true}
        }
    }
    private fun clear(p:Int,d:Int){
        if(masks[p] and bit(d)==0)return
        masks[p]=masks[p] and bit(d).inv();touchedCells[p]=true;clearUnits(p,d)
    }
    fun markTrue(p:Int,d:Int):Boolean{
        val k=p*9+d-1
        if(trueSet[k])return true;if(falseSet[k])return false
        if(g[p]!=0)return g[p]==d;if(masks[p] and bit(d)==0)return false
        trueSet[k]=true
        for(dd in 1..9)if(masks[p] and bit(dd)!=0)clearUnits(p,dd)
        masks[p]=0;g[p]=d
        for(u in 0..2){val i=u*9+unitIndex(p,u);placed[i]=placed[i] or bit(d)}
        for(q in peers[p])if(g[q]==0)clear(q,d)
        return true
    }
    fun markFalse(p:Int,d:Int):Boolean{
        val k=p*9+d-1
        if(falseSet[k])return true;if(trueSet[k])return false;if(g[p]!=0)return true
        falseSet[k]=true;clear(p,d);return true
    }
    fun conflict():Boolean{
        for(p in 0..80)if(touchedCells[p]&&g[p]==0&&masks[p]==0)return true
        for(k in 0..242)if(touchedTriples[k]){
            val d=k/27+1;val i=k%27
            if(positions[i][d]==0&&placed[i] and bit(d)==0)return true
        }
        touchedCells.fill(false);touchedTriples.fill(false);return false
    }
}
private fun nested(s:State,b:Budget):Finding?{
    if(b.calls>LIMIT)return null
    val cand=ArrayList<IntArray>()
    for(p in 0..80)if(s.g[p]==0){
        val n=count(s.masks[p])
        for(d in 1..9)if(s.masks[p] and bit(d)!=0)cand.add(intArrayOf(p,d,n))
    }
    cand.sortBy{it[2]} // stable
    for(a in cand){
        if(b.calls>LIMIT)return null
        if(propagate(s.g,s.masks,a[0],a[1],false,b))return one(a[0],a[1])
    }
    return null
}
private fun propagate(grid:IntArray,base:IntArray,p:Int,d:Int,dynamic:Boolean,b:Budget):Boolean{
    if(++b.calls>LIMIT)return false
    val s=State(grid,base,p,d)
    for(round in 0 until GUARD){
        var f=naked(s.g,s.masks)
        if(f==null)f=hidden(s.g,s.masks)
        if(f==null)f=locked(s.g,s.masks)
        if(f==null&&dynamic){
            f=nakedSubset(s.g,s.masks,2)
            if(f==null)f=hiddenSubset(s.g,s.masks,2)
            if(f==null)f=nakedSubset(s.g,s.masks,3)
            if(f==null)f=hiddenSubset(s.g,s.masks,3)
            if(f==null)f=fish(s.g,s.masks,2)
            if(f==null)f=fish(s.g,s.masks,3)
            if(f==null)f=nested(s,b)
        }
        if(f==null)break
        if(f.fill>=0){if(!s.markTrue(f.fill,f.digit))return true}
        else for(k in f.erase)if(!s.markFalse(k/9,k%9+1))return true
        if(s.conflict())return true
    }
    return false
}
private fun dynamic(g:IntArray,m:IntArray,b:Budget):Finding?{
    for(p in 0..80)if(g[p]==0)for(d in 1..9)
        if(m[p] and bit(d)!=0&&propagate(g,m,p,d,true,b))return one(p,d)
    return null
}
private data class Trace(val step:Int,val kind:String,val cell:Int,val digit:Int,val calls:Int,val g:IntArray,val masks:IntArray)
private fun gridString(g:IntArray)=g.joinToString("")
fun main(args:Array<String>){
    val g=IntArray(81){PUZZLE[it]-'0'};val m=IntArray(81)
    val trace=ArrayList<Trace>();var step=0;var nDynamic=0;var nNaked=0;var calls=0;var peak=0;var finish=false
    val started=System.nanoTime()
    for(p in 0..80)m[p]=raw(g,p)
    while(true){
        var done=true;var allSingle=true
        for(p in 0..80)if(g[p]==0){done=false;if(count(m[p])!=1)allSingle=false}
        if(done)break
        if(allSingle)finish=true
        if(++step>800)error("guard")
        val p:Int;val d:Int;var c=0;val kind:String
        if(!finish){
            val b=Budget();val f=dynamic(g,m,b)?:error("stalled");c=b.calls
            check(f.erase.size==1);val k=f.erase[0];p=k/9;d=k%9+1
            check(g[p]==0&&m[p] and bit(d)!=0);m[p]=m[p] and bit(d).inv()
            calls+=c;peak=maxOf(peak,c);nDynamic++;kind="dynamic"
        }else{
            val f=naked(g,m)?:error("no single");p=f.fill;d=f.digit;g[p]=d
            for(q in 0..80)m[q]=m[q] and raw(g,q)
            nNaked++;kind="naked"
        }
        trace.add(Trace(step,kind,p,d,c,g.copyOf(),m.copyOf()))
    }
    val elapsed=(System.nanoTime()-started)/1e9
    if(args.isNotEmpty())File(args[0]).bufferedWriter().use{out->
        for(a in trace){out.write("${a.step}\t${a.kind}\t${a.cell}\t${a.digit}\t${a.calls}\t${gridString(a.g)}\t${a.masks.joinToString(",")}\n")}
    }
    System.out.printf(Locale.ROOT,"elapsed_s=%.9f dynamic=%d naked=%d calls=%d peak=%d grid=%s%n",elapsed,nDynamic,nNaked,calls,peak,gridString(g))
}
