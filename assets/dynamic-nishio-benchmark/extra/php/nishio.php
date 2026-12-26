<?php
// Port of archived Dynamic Nishio (1338524), strict deferred fills.
// Native PHP packed arrays and associative sets; candidate masks have 9 active bits.
// No other solver or known solution is used by the search.
declare(strict_types=1);

const ALL = 511;
const BUDGET = 6790;
const PUZZLE = '000000012000000003002300400001800005060070800000009000008500000900040500470006000';

$ROW=$COL=$BOX=$POS=[];$UNITS=array_fill(0,27,[]);$UNIT_IDS=$UNIT_BITS=$PEERS=[];
$BITS=[0];
for($d=1;$d<=9;++$d)$BITS[]=1<<($d-1);
for($i=0;$i<81;++$i){
    $r=intdiv($i,9);$c=$i%9;$b=intdiv($r,3)*3+intdiv($c,3);$p=($r%3)*3+$c%3;
    $ROW[]=$r;$COL[]=$c;$BOX[]=$b;$POS[]=$p;
    $ids=[$r,9+$c,18+$b];$UNIT_IDS[]=$ids;$UNIT_BITS[]=[1<<$c,1<<$r,1<<$p];
    foreach($ids as $u)$UNITS[$u][]=$i;
}
for($i=0;$i<81;++$i){
    $seen=[];
    foreach($UNIT_IDS[$i] as $u)foreach($UNITS[$u] as $j)if($i!==$j)$seen[$j]=true;
    $PEERS[]=array_keys($seen);
}

function countBits(int $m):int {
    $n=0;
    while($m){$n+=$m&1;$m>>=1;}
    return $n;
}
function digits(int $mask):array {
    global $BITS;$out=[];
    for($d=1;$d<=9;++$d)if($mask&$BITS[$d])$out[]=$d;
    return $out;
}
function visitCombinations(array $a,int $k,int $start,array &$chosen,array &$out):void {
    if(count($chosen)===$k){$out[]=$chosen;return;}
    for($i=$start,$n=count($a);$i<$n;++$i){
        $chosen[]=$a[$i];visitCombinations($a,$k,$i+1,$chosen,$out);array_pop($chosen);
    }
}
function combinations(array $a,int $k):array {
    $out=[];$chosen=[];
    visitCombinations($a,$k,0,$chosen,$out);
    return $out;
}
function naked(array $g,array $m):?array {
    for($i=0;$i<81;++$i)if(!$g[$i]&&$m[$i]&&!($m[$i]&($m[$i]-1))){
        $d=1;$b=$m[$i];
        while($b>1){++$d;$b>>=1;}
        return [true,[[$i,$d]]];
    }
    return null;
}
function hidden(array $g,array $m):?array {
    global $UNITS,$BITS;
    foreach($UNITS as $cells){
        $present=[];foreach($cells as $i)if($g[$i])$present[$g[$i]]=true;
        for($d=1;$d<=9;++$d){
            if(isset($present[$d]))continue;
            $bit=$BITS[$d];$spot=-1;$n=0;
            foreach($cells as $i)if(!$g[$i]&&($m[$i]&$bit)){++$n;if($n>1)break;$spot=$i;}
            if($n===1)return [true,[[$spot,$d]]];
        }
    }
    return null;
}
function locked(array $g,array $m):?array {
    global $UNITS,$BITS,$ROW,$COL,$BOX;
    for($b=0;$b<9;++$b)for($d=1;$d<=9;++$d){
        $bit=$BITS[$d];$spots=[];
        foreach($UNITS[18+$b] as $i)if(!$g[$i]&&($m[$i]&$bit))$spots[]=$i;
        if(count($spots)<2)continue;
        $rows=$cols=[];foreach($spots as $i){$rows[$ROW[$i]]=true;$cols[$COL[$i]]=true;}
        if(count($rows)===1){
            $r=array_key_first($rows);$e=[];
            foreach($UNITS[$r] as $i)if($BOX[$i]!==$b&&!$g[$i]&&($m[$i]&$bit))$e[]=[$i,$d];
            if($e)return [false,$e];
        }
        if(count($cols)===1){
            $c=array_key_first($cols);$e=[];
            foreach($UNITS[9+$c] as $i)if($BOX[$i]!==$b&&!$g[$i]&&($m[$i]&$bit))$e[]=[$i,$d];
            if($e)return [false,$e];
        }
    }
    foreach([[0,$ROW],[9,$COL]] as [$offset,$axis]){
        for($j=0;$j<9;++$j)for($d=1;$d<=9;++$d){
            $bit=$BITS[$d];$spots=[];
            foreach($UNITS[$offset+$j] as $i)if(!$g[$i]&&($m[$i]&$bit))$spots[]=$i;
            if(count($spots)<2)continue;
            $boxes=[];foreach($spots as $i)$boxes[$BOX[$i]]=true;
            if(count($boxes)===1){
                $b=array_key_first($boxes);$e=[];
                foreach($UNITS[18+$b] as $i)if($axis[$i]!==$j&&!$g[$i]&&($m[$i]&$bit))$e[]=[$i,$d];
                if($e)return [false,$e];
            }
        }
    }
    return null;
}
function nakedSubset(array $g,array $m,int $k):?array {
    global $UNITS;
    foreach($UNITS as $cells){
        $eligible=[];
        foreach($cells as $i)if(!$g[$i]){
            $n=countBits($m[$i]);if($n>=2&&$n<=$k)$eligible[]=$i;
        }
        if(count($eligible)<$k)continue;
        foreach(combinations($eligible,$k) as $combo){
            $mask=0;foreach($combo as $i)$mask|=$m[$i];
            if(countBits($mask)!==$k)continue;
            $cs=array_fill_keys($combo,true);$e=[];
            foreach($cells as $i)if(!isset($cs[$i])&&!$g[$i])foreach(digits($m[$i]&$mask) as $d)$e[]=[$i,$d];
            if($e)return [false,$e];
        }
    }
    return null;
}
function hiddenSubset(array $g,array $m,int $k):?array {
    global $UNITS,$BITS;
    foreach($UNITS as $cells){
        $present=[];foreach($cells as $i)if($g[$i])$present[$g[$i]]=true;
        $pos=[];$eligible=[];
        for($d=1;$d<=9;++$d){
            if(isset($present[$d]))continue;
            $p=[];foreach($cells as $i)if(!$g[$i]&&($m[$i]&$BITS[$d]))$p[]=$i;
            $pos[$d]=$p;$n=count($p);
            if($n>=2&&$n<=$k)$eligible[]=$d;
        }
        if(count($eligible)<$k)continue;
        foreach(combinations($eligible,$k) as $dc){
            $cs=[];$mask=0;
            foreach($dc as $d){$mask|=$BITS[$d];foreach($pos[$d] as $i)$cs[$i]=true;}
            if(count($cs)!==$k)continue;
            $e=[];
            foreach($cs as $i=>$_)foreach(digits($m[$i]&(~$mask)) as $d)$e[]=[$i,$d];
            if($e)return [false,$e];
        }
    }
    return null;
}
function fish(array $g,array $m,int $k):?array {
    global $UNITS,$BITS,$ROW,$COL;
    for($d=1;$d<=9;++$d){
        $bit=$BITS[$d];
        foreach([[0,9,$ROW,$COL],[9,0,$COL,$ROW]] as [$bo,$co,$ba,$ca]){
            $units=[];
            for($j=0;$j<9;++$j){
                $p=[];foreach($UNITS[$bo+$j] as $i)if(!$g[$i]&&($m[$i]&$bit))$p[]=$i;
                $n=count($p);if($n>=2&&$n<=$k)$units[]=[$j,$p];
            }
            if(count($units)<$k)continue;
            foreach(combinations($units,$k) as $combo){
                $covers=[];$bases=[];
                foreach($combo as [$j,$ps]){$bases[$j]=true;foreach($ps as $i)$covers[$ca[$i]]=true;}
                if(count($covers)!==$k)continue;
                $e=[];
                foreach($covers as $j=>$_)foreach($UNITS[$co+$j] as $i)
                    if(!isset($bases[$ba[$i]])&&!$g[$i]&&($m[$i]&$bit))$e[]=[$i,$d];
                if($e)return [false,$e];
            }
        }
    }
    return null;
}

function rawMask(array $g,int $i):int {
    global $ROW,$COL,$BOX,$UNITS,$BITS;
    if($g[$i])return 0;
    $r=$ROW[$i];$c=$COL[$i];$b=$BOX[$i];$used=0;
    for($j=0;$j<9;++$j){$used|=$BITS[$g[$r*9+$j]];$used|=$BITS[$g[$j*9+$c]];}
    foreach($UNITS[18+$b] as $j)$used|=$BITS[$g[$j]];
    return ALL&(~$used);
}

class Propagation {
    public array $g;
    public array $m;
    public array $ud;
    public array $placed;
    public array $trueSet;
    public array $falseSet=[];
    public array $touch;
    public array $triples;
    public function __construct(array $grid,array $base,int $i0,int $d0){
        global $UNIT_IDS,$UNIT_BITS,$BITS;
        $this->g=$grid;$this->g[$i0]=$d0;$this->trueSet=[$i0*9+$d0-1=>true];
        $this->m=array_fill(0,81,0);$this->ud=array_fill(0,27,array_fill(0,10,0));$this->placed=array_fill(0,27,0);
        foreach($this->g as $i=>$v)if($v)foreach($UNIT_IDS[$i] as $u)$this->placed[$u]|=$BITS[$v];
        foreach($this->g as $i=>$v)if(!$v)$this->m[$i]=rawMask($this->g,$i)&$base[$i];
        foreach($this->m as $i=>$mask)foreach(digits($mask) as $d){
            foreach($UNIT_IDS[$i] as $k=>$u)$this->ud[$u][$d]|=$UNIT_BITS[$i][$k];
        }
        $this->touch=array_fill(0,81,true);$this->triples=array_fill(0,243,true);
    }
    public function clearPositions(int $i,int $d):void {
        global $UNIT_IDS,$UNIT_BITS;
        foreach($UNIT_IDS[$i] as $k=>$u){
            $p=$UNIT_BITS[$i][$k];
            if($this->ud[$u][$d]&$p){$this->ud[$u][$d]&=~$p;$this->triples[($d-1)*27+$u]=true;}
        }
    }
    public function clearCandidate(int $i,int $d):void {
        global $BITS;
        if($this->m[$i]&$BITS[$d]){
            $this->m[$i]&=~$BITS[$d];$this->touch[$i]=true;$this->clearPositions($i,$d);
        }
    }
    public function markTrue(int $i,int $d):bool {
        global $BITS,$UNIT_IDS,$PEERS;
        $f=$i*9+$d-1;
        if(isset($this->trueSet[$f]))return true;
        if(isset($this->falseSet[$f]))return false;
        if($this->g[$i])return $this->g[$i]===$d;
        if(!($this->m[$i]&$BITS[$d]))return false;
        $this->trueSet[$f]=true;
        foreach(digits($this->m[$i]) as $dd)$this->clearPositions($i,$dd);
        $this->m[$i]=0;$this->g[$i]=$d;
        foreach($UNIT_IDS[$i] as $u)$this->placed[$u]|=$BITS[$d];
        foreach($PEERS[$i] as $j)if(!$this->g[$j])$this->clearCandidate($j,$d);
        return true;
    }
    public function markFalse(int $i,int $d):bool {
        $f=$i*9+$d-1;
        if(isset($this->falseSet[$f]))return true;
        if(isset($this->trueSet[$f]))return false;
        if($this->g[$i])return true;
        $this->falseSet[$f]=true;
        $this->clearCandidate($i,$d);
        return true;
    }
    public function contradiction():bool {
        global $BITS;
        $cells=array_keys($this->touch);sort($cells,SORT_NUMERIC);
        foreach($cells as $i)if(!$this->g[$i]&&!$this->m[$i])return true;
        $ts=array_keys($this->triples);sort($ts,SORT_NUMERIC);
        foreach($ts as $key){
            $d=intdiv($key,27)+1;$u=$key%27;
            if(!$this->ud[$u][$d]&&!($this->placed[$u]&$BITS[$d]))return true;
        }
        $this->touch=[];$this->triples=[];
        return false;
    }
}
function nested(array $g,array $m,int &$budget):?array {
    if($budget>BUDGET)return null;
    $cand=[];
    for($i=0;$i<81;++$i)if(!$g[$i]){
        $n=countBits($m[$i]);foreach(digits($m[$i]) as $d)$cand[]=[$i,$d,$n];
    }
    // PHP >=8 stable sort: equal candidate counts retain row-major/digit order.
    usort($cand,static fn(array $a,array $b):int=>$a[2]<=>$b[2]);
    foreach($cand as [$i,$d,$n]){
        if($budget>BUDGET)return null;
        if(propagate($g,$m,$i,$d,false,$budget))return [false,[[$i,$d]]];
    }
    return null;
}
function propagate(array $grid,array $base,int $i0,int $d0,bool $dynamic,int &$budget):bool {
    ++$budget;if($budget>BUDGET)return false;
    $s=new Propagation($grid,$base,$i0,$d0);
    for($guard=0;$guard<200;++$guard){
        $g=$s->g;$m=$s->m;
        $f=naked($g,$m)??hidden($g,$m)??locked($g,$m);
        unset($g,$m);
        if($f===null&&$dynamic){
            $g=$s->g;$m=$s->m;
            $f=nakedSubset($g,$m,2)??hiddenSubset($g,$m,2)??nakedSubset($g,$m,3)
                ??hiddenSubset($g,$m,3)??fish($g,$m,2)??fish($g,$m,3)??nested($g,$m,$budget);
            unset($g,$m);
        }
        if($f===null)break;
        [$fill,$actions]=$f;
        foreach($actions as [$i,$d])if(!($fill?$s->markTrue($i,$d):$s->markFalse($i,$d)))return true;
        if($s->contradiction())return true;
    }
    return false;
}
function dynamicNishio(array $g,array $m):array {
    $budget=0;
    for($i=0;$i<81;++$i)if(!$g[$i])foreach(digits($m[$i]) as $d)
        if(propagate($g,$m,$i,$d,true,$budget))return [$i,$d,$budget];
    return [-1,-1,$budget];
}
function benchmark(bool $progress):array {
    global $BITS;
    $g=array_map('intval',str_split(PUZZLE));$m=[];
    foreach($g as $i=>$v)$m[]=rawMask($g,$i);
    $trace=[];$deletions=$fills=$calls=$peak=0;$start=hrtime(true);
    while(true){
        $allSingle=true;
        foreach($g as $i=>$v)if(!$v&&countBits($m[$i])!==1){$allSingle=false;break;}
        if($allSingle)break;
        [$i,$d,$c]=dynamicNishio($g,$m);$calls+=$c;$peak=max($peak,$c);
        if($i<0)throw new RuntimeException('stalled');
        if($g[$i]||!($m[$i]&$BITS[$d]))throw new RuntimeException('bad elimination');
        $m[$i]&=~$BITS[$d];++$deletions;
        $trace[]=[$deletions,'dynamic',$i,$d,$c,$g,$m];
        if($progress&&$deletions<=20)fprintf(STDERR,"progress %d %d %d %d %.3fs\n",$deletions,$i,$d,$c,(hrtime(true)-$start)/1e9);
    }
    while(in_array(0,$g,true)){
        $f=naked($g,$m);
        if($f===null)throw new RuntimeException('naked single stalled');
        [$i,$d]=$f[1][0];$g[$i]=$d;
        foreach($m as $j=>$mask)$m[$j]=$mask&rawMask($g,$j);
        ++$fills;
        $trace[]=[$deletions+$fills,'naked',$i,$d,0,$g,$m];
    }
    $elapsed=(hrtime(true)-$start)/1e9;
    echo json_encode(['seconds'=>$elapsed,'dynamic'=>$deletions,'naked'=>$fills,'calls'=>$calls,'peak'=>$peak,'grid'=>implode('',$g)],JSON_THROW_ON_ERROR),PHP_EOL;
    return $trace;
}
function emitTrace(string $path,array $trace):void {
    $w=fopen($path,'wb');
    if($w===false)throw new RuntimeException('cannot open trace');
    foreach($trace as [$n,$k,$i,$d,$c,$g,$m])
        fwrite($w,implode("\t",[$n,$k,$i,$d,$c,implode('',$g),implode(',',$m)])."\n");
    fclose($w);
}
$options=getopt('', ['trace:','repeat:','progress']);
$repeat=(int)($options['repeat']??1);
if($repeat<1)throw new RuntimeException('repeat must be positive');
for($rep=0;$rep<$repeat;++$rep){
    $trace=benchmark(isset($options['progress']));
    if($rep===0&&isset($options['trace']))emitTrace($options['trace'],$trace);
}
