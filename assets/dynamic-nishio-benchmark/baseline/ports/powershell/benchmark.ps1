param([string]$Trace = "trace.tsv", [double]$LimitSeconds = 120)
$ErrorActionPreference = 'Stop'
# Pure PowerShell translation. Int32 candidate/unit-position masks, 9 active bits.
# Classes are declared in PowerShell; no Add-Type, P/Invoke or external solver.
class Engine {
    [int[]]$Row = [int[]]::new(81)
    [int[]]$Col = [int[]]::new(81)
    [int[]]$Box = [int[]]::new(81)
    [int[]]$Pos = [int[]]::new(81)
    [int[]]$Bits = [int[]]::new(10)
    [object[]]$Units = [object[]]::new(27)
    [object[]]$Ids = [object[]]::new(81)
    [object[]]$UnitBits = [object[]]::new(81)
    [object[]]$Peers = [object[]]::new(81)
    [int]$Calls = 0
    [double]$LimitSeconds
    [System.Diagnostics.Stopwatch]$Watch
    Engine([double]$limit) {
        $this.LimitSeconds=$limit
        for($d=1;$d -le 9;$d++){ $this.Bits[$d]=1 -shl ($d-1) }
        for($i=0;$i -lt 81;$i++){
            $r=[int][Math]::Floor($i/9);$c=$i%9
            $b=[int][Math]::Floor($r/3)*3+[int][Math]::Floor($c/3)
            $p=($r%3)*3+$c%3
            $this.Row[$i]=$r;$this.Col[$i]=$c;$this.Box[$i]=$b;$this.Pos[$i]=$p
            $this.Ids[$i]=[int[]]@($r,(9+$c),(18+$b))
            $this.UnitBits[$i]=[int[]]@((1 -shl $c),(1 -shl $r),(1 -shl $p))
        }
        for($u=0;$u -lt 27;$u++){
            $cells=[System.Collections.Generic.List[int]]::new()
            for($i=0;$i -lt 81;$i++){if($this.Ids[$i].Contains($u)){$cells.Add($i)}}
            $this.Units[$u]=$cells.ToArray()
        }
        for($i=0;$i -lt 81;$i++){
            $ps=[System.Collections.Generic.List[int]]::new()
            foreach($u in $this.Ids[$i]){foreach($j in $this.Units[$u]){
                if($i -ne $j -and -not $ps.Contains($j)){$ps.Add($j)}
            }}
            $this.Peers[$i]=$ps.ToArray()
        }
    }
    [int] Pop([int]$mask) { return [System.Numerics.BitOperations]::PopCount([uint32]$mask) }
    [int] RawMask([int[]]$g,[int]$i) {
        if($g[$i] -ne 0){return 0}
        $r=$this.Row[$i];$c=$this.Col[$i];$b=$this.Box[$i];$used=0
        for($j=0;$j -lt 9;$j++) {
            $used=$used -bor $this.Bits[$g[$r*9+$j]] -bor $this.Bits[$g[$j*9+$c]]
        }
        foreach($j in $this.Units[18+$b]){$used=$used -bor $this.Bits[$g[$j]]}
        return 511 -band (-bnot $used)
    }
    [int[]] Naked([int[]]$g,[int[]]$m) {
        for($i=0;$i -lt 81;$i++){
            $x=$m[$i]
            if($g[$i] -eq 0 -and $x -ne 0 -and ($x -band ($x-1)) -eq 0){
                return [int[]]@(1,$i,(32-[System.Numerics.BitOperations]::LeadingZeroCount([uint32]$x)))
            }
        }
        return $null
    }
    [int[]] HiddenSingle([int[]]$g,[int[]]$m) {
        foreach($cells in $this.Units){
            $present=[System.Collections.Generic.HashSet[int]]::new()
            foreach($i in $cells){if($g[$i]){[void]$present.Add($g[$i])}}
            for($d=1;$d -le 9;$d++){
                if($present.Contains($d)){continue}
                $n=0;$spot=-1;$bit=$this.Bits[$d]
                foreach($i in $cells){
                    if($g[$i] -eq 0 -and ($m[$i] -band $bit) -ne 0){
                        $n++; if($n -gt 1){break};$spot=$i
                    }
                }
                if($n -eq 1){return [int[]]@(1,$spot,$d)}
            }
        }
        return $null
    }
    [int[]] Spots([int[]]$cells,[int[]]$g,[int[]]$m,[int]$bit) {
        $outList=[System.Collections.Generic.List[int]]::new()
        foreach($i in $cells){if($g[$i] -eq 0 -and ($m[$i] -band $bit) -ne 0){$outList.Add($i)}}
        return $outList.ToArray()
    }
    [int[]] Locked([int[]]$g,[int[]]$m) {
        for($b=0;$b -lt 9;$b++){
            $cells=$this.Units[18+$b]
            for($d=1;$d -le 9;$d++){
                $bit=$this.Bits[$d];$spots=$this.Spots($cells,$g,$m,$bit)
                if($spots.Length -lt 2){continue}
                $rows=[System.Collections.Generic.HashSet[int]]::new();$cols=[System.Collections.Generic.HashSet[int]]::new()
                foreach($i in $spots){[void]$rows.Add($this.Row[$i]);[void]$cols.Add($this.Col[$i])}
                if($rows.Count -eq 1){
                    $e=[System.Collections.Generic.List[int]]::new();$e.Add(0)
                    foreach($i in $this.Units[$this.Row[$spots[0]]]){
                        if($this.Box[$i] -ne $b -and $g[$i] -eq 0 -and ($m[$i] -band $bit) -ne 0){$e.Add($i);$e.Add($d)}
                    }
                    if($e.Count -gt 1){return $e.ToArray()}
                }
                if($cols.Count -eq 1){
                    $e=[System.Collections.Generic.List[int]]::new();$e.Add(0)
                    foreach($i in $this.Units[9+$this.Col[$spots[0]]]){
                        if($this.Box[$i] -ne $b -and $g[$i] -eq 0 -and ($m[$i] -band $bit) -ne 0){$e.Add($i);$e.Add($d)}
                    }
                    if($e.Count -gt 1){return $e.ToArray()}
                }
            }
        }
        for($axis=0;$axis -lt 2;$axis++){
            $axisMap=$this.Row;if($axis -eq 1){$axisMap=$this.Col}
            for($u=0;$u -lt 9;$u++){
                $cells=$this.Units[$axis*9+$u]
                for($d=1;$d -le 9;$d++){
                    $bit=$this.Bits[$d];$spots=$this.Spots($cells,$g,$m,$bit)
                    if($spots.Length -lt 2){continue}
                    $boxes=[System.Collections.Generic.HashSet[int]]::new()
                    foreach($i in $spots){[void]$boxes.Add($this.Box[$i])}
                    if($boxes.Count -ne 1){continue}
                    $e=[System.Collections.Generic.List[int]]::new();$e.Add(0)
                    foreach($i in $this.Units[18+$this.Box[$spots[0]]]){
                        if($axisMap[$i] -ne $u -and $g[$i] -eq 0 -and ($m[$i] -band $bit) -ne 0){$e.Add($i);$e.Add($d)}
                    }
                    if($e.Count -gt 1){return $e.ToArray()}
                }
            }
        }
        return $null
    }
    [System.Collections.Generic.List[int[]]] Combinations([System.Collections.Generic.List[int]]$a,[int]$k) {
        $result=[System.Collections.Generic.List[int[]]]::new()
        for($i=0;$i -lt $a.Count;$i++){
            for($j=$i+1;$j -lt $a.Count;$j++){
                if($k -eq 2){$result.Add([int[]]@($a[$i],$a[$j]))}
                else {for($l=$j+1;$l -lt $a.Count;$l++){$result.Add([int[]]@($a[$i],$a[$j],$a[$l]))}}
            }
        }
        return $result
    }
    [void] AddBits([System.Collections.Generic.List[int]]$e,[int]$i,[int]$mask){
        for($d=1;$d -le 9;$d++){if(($mask -band $this.Bits[$d]) -ne 0){$e.Add($i);$e.Add($d)}}
    }
    [int[]] NakedSubset([int[]]$g,[int[]]$m,[int]$k) {
        foreach($cells in $this.Units){
            $eligible=[System.Collections.Generic.List[int]]::new()
            foreach($i in $cells){if($g[$i] -eq 0){$n=$this.Pop($m[$i]);if($n -ge 2 -and $n -le $k){$eligible.Add($i)}}}
            if($eligible.Count -lt $k){continue}
            foreach($combo in $this.Combinations($eligible,$k)){
                $union=0;foreach($i in $combo){$union=$union -bor $m[$i]}
                if($this.Pop($union) -ne $k){continue}
                $e=[System.Collections.Generic.List[int]]::new();$e.Add(0)
                foreach($i in $cells){if($g[$i] -eq 0 -and -not $combo.Contains($i)){$this.AddBits($e,$i,($m[$i] -band $union))}}
                if($e.Count -gt 1){return $e.ToArray()}
            }
        }
        return $null
    }
    [int[]] HiddenSubset([int[]]$g,[int[]]$m,[int]$k){
        foreach($cells in $this.Units){
            $present=[System.Collections.Generic.HashSet[int]]::new()
            foreach($i in $cells){if($g[$i]){[void]$present.Add($g[$i])}}
            $posList=[object[]]::new(10);$eligible=[System.Collections.Generic.List[int]]::new()
            for($d=1;$d -le 9;$d++){
                if($present.Contains($d)){continue}
                $spots=$this.Spots($cells,$g,$m,$this.Bits[$d]);$posList[$d]=$spots
                if($spots.Length -ge 2 -and $spots.Length -le $k){$eligible.Add($d)}
            }
            if($eligible.Count -lt $k){continue}
            foreach($combo in $this.Combinations($eligible,$k)){
                $ordered=[System.Collections.Generic.List[int]]::new();$dm=0
                foreach($d in $combo){
                    $dm=$dm -bor $this.Bits[$d]
                    foreach($i in $posList[$d]){if(-not $ordered.Contains($i)){$ordered.Add($i)}}
                }
                if($ordered.Count -ne $k){continue}
                $e=[System.Collections.Generic.List[int]]::new();$e.Add(0)
                foreach($i in $ordered){$this.AddBits($e,$i,($m[$i] -band (-bnot $dm)))}
                if($e.Count -gt 1){return $e.ToArray()}
            }
        }
        return $null
    }
    [int[]] Fish([int[]]$g,[int[]]$m,[int]$k){
        for($d=1;$d -le 9;$d++){ $bit=$this.Bits[$d]
            for($axis=0;$axis -lt 2;$axis++){
                $bm=$this.Row;$cm=$this.Col;if($axis -eq 1){$bm=$this.Col;$cm=$this.Row}
                $posList=[object[]]::new(9);$eligible=[System.Collections.Generic.List[int]]::new()
                for($u=0;$u -lt 9;$u++){
                    $spots=$this.Spots($this.Units[$axis*9+$u],$g,$m,$bit)
                    if($spots.Length -ge 2 -and $spots.Length -le $k){$eligible.Add($u);$posList[$u]=$spots}
                }
                if($eligible.Count -lt $k){continue}
                foreach($combo in $this.Combinations($eligible,$k)){
                    $cover=[System.Collections.Generic.List[int]]::new()
                    foreach($u in $combo){foreach($i in $posList[$u]){if(-not $cover.Contains($cm[$i])){$cover.Add($cm[$i])}}}
                    if($cover.Count -ne $k){continue}
                    $e=[System.Collections.Generic.List[int]]::new();$e.Add(0)
                    foreach($u in $cover){foreach($i in $this.Units[(1-$axis)*9+$u]){
                        if($g[$i] -eq 0 -and -not $combo.Contains($bm[$i]) -and ($m[$i] -band $bit) -ne 0){$e.Add($i);$e.Add($d)}
                    }}
                    if($e.Count -gt 1){return $e.ToArray()}
                }
            }
        }
        return $null
    }
    [void] ClearUnit([int[]]$ud,[System.Collections.Generic.HashSet[int]]$tr,[int]$i,[int]$d){
        $us=$this.Ids[$i];$ps=$this.UnitBits[$i]
        for($t=0;$t -lt 3;$t++){
            $key=($d-1)*27+$us[$t];$bit=$ps[$t]
            if(($ud[$key] -band $bit) -ne 0){$ud[$key]=$ud[$key] -band (-bnot $bit);[void]$tr.Add($key)}
        }
    }
    [void] ClearCandidate([int[]]$m,[int[]]$ud,[System.Collections.Generic.HashSet[int]]$touched,[System.Collections.Generic.HashSet[int]]$tr,[int]$i,[int]$d){
        $bit=$this.Bits[$d]
        if(($m[$i] -band $bit) -ne 0){$m[$i]=$m[$i] -band (-bnot $bit);[void]$touched.Add($i);$this.ClearUnit($ud,$tr,$i,$d)}
    }
    [int[]] Nested([int[]]$g,[int[]]$m){
        if($this.Calls -gt 6790){return $null}
        $cand=[System.Collections.Generic.List[int]]::new()
        # Stable MRV sort equivalence: iterate candidate-count buckets in order.
        $sizes=[int[]]::new(81)
        for($i=0;$i -lt 81;$i++){if($g[$i] -eq 0){$sizes[$i]=$this.Pop($m[$i])}}
        for($n=1;$n -le 9;$n++){for($i=0;$i -lt 81;$i++){
            if($g[$i] -ne 0 -or $sizes[$i] -ne $n){continue}
            for($d=1;$d -le 9;$d++){if(($m[$i] -band $this.Bits[$d]) -ne 0){$cand.Add($i*9+$d-1)}}
        }}
        foreach($fact in $cand){
            if($this.Calls -gt 6790){return $null}
            $d=$fact%9+1;$i=[int][Math]::Floor($fact/9)
            if($this.Propagate($g,$m,$i,$d,$false)){return [int[]]@(0,$i,$d)}
        }
        return $null
    }
    [bool] Propagate([int[]]$grid,[int[]]$base,[int]$i0,[int]$d0,[bool]$dynamic){
        if($this.Watch.Elapsed.TotalSeconds -ge $this.LimitSeconds -and $this.LimitSeconds -gt 0){throw [System.TimeoutException]::new("Time limit")}
        $this.Calls++;if($this.Calls -gt 6790){return $false}
        $g=[int[]]$grid.Clone();$g[$i0]=$d0
        $trueSet=[System.Collections.Generic.HashSet[int]]::new();[void]$trueSet.Add($i0*9+$d0-1)
        $falseSet=[System.Collections.Generic.HashSet[int]]::new()
        $m=[int[]]::new(81);$ud=[int[]]::new(243);$placed=[int[]]::new(27)
        for($i=0;$i -lt 81;$i++){
            $v=$g[$i]
            if($v){foreach($u in $this.Ids[$i]){$placed[$u]=$placed[$u] -bor $this.Bits[$v]}}
        }
        for($i=0;$i -lt 81;$i++){if($g[$i] -eq 0){$m[$i]=$this.RawMask($g,$i) -band $base[$i]}}
        for($i=0;$i -lt 81;$i++){
            if($m[$i] -eq 0){continue}
            $us=$this.Ids[$i];$ps=$this.UnitBits[$i]
            for($d=1;$d -le 9;$d++){if(($m[$i] -band $this.Bits[$d]) -ne 0){
                for($t=0;$t -lt 3;$t++){$key=($d-1)*27+$us[$t];$ud[$key]=$ud[$key] -bor $ps[$t]}
            }}
        }
        $touched=[System.Collections.Generic.HashSet[int]]::new(); $tr=[System.Collections.Generic.HashSet[int]]::new()
        for($i=0;$i -lt 81;$i++){[void]$touched.Add($i)}
        for($i=0;$i -lt 243;$i++){[void]$tr.Add($i)}
        for($guard=0;$guard -lt 200;$guard++){
            if($this.Watch.Elapsed.TotalSeconds -ge $this.LimitSeconds -and $this.LimitSeconds -gt 0){throw [System.TimeoutException]::new("Time limit")}
            $f=$this.Naked($g,$m)
            if($null -eq $f){$f=$this.HiddenSingle($g,$m)}
            if($null -eq $f){$f=$this.Locked($g,$m)}
            if($dynamic){
                if($null -eq $f){$f=$this.NakedSubset($g,$m,2)}
                if($null -eq $f){$f=$this.HiddenSubset($g,$m,2)}
                if($null -eq $f){$f=$this.NakedSubset($g,$m,3)}
                if($null -eq $f){$f=$this.HiddenSubset($g,$m,3)}
                if($null -eq $f){$f=$this.Fish($g,$m,2)}
                if($null -eq $f){$f=$this.Fish($g,$m,3)}
                if($null -eq $f){$f=$this.Nested($g,$m)}
            }
            if($null -eq $f){break}
            for($a=1;$a -lt $f.Length;$a+=2){
                $i=$f[$a];$d=$f[$a+1];$key=$i*9+$d-1;$bit=$this.Bits[$d]
                if($f[0]){
                    if($trueSet.Contains($key)){continue}
                    if($falseSet.Contains($key)){return $true}
                    if($g[$i] -ne 0){if($g[$i] -ne $d){return $true};continue}
                    if(($m[$i] -band $bit) -eq 0){return $true}
                    [void]$trueSet.Add($key)
                    for($dd=1;$dd -le 9;$dd++){if(($m[$i] -band $this.Bits[$dd]) -ne 0){$this.ClearUnit($ud,$tr,$i,$dd)}}
                    $m[$i]=0;$g[$i]=$d
                    foreach($u in $this.Ids[$i]){$placed[$u]=$placed[$u] -bor $bit}
                    foreach($j in $this.Peers[$i]){if($g[$j] -eq 0){$this.ClearCandidate($m,$ud,$touched,$tr,$j,$d)}}
                } else {
                    if($falseSet.Contains($key)){continue}
                    if($trueSet.Contains($key)){return $true}
                    if($g[$i] -ne 0){continue}
                    [void]$falseSet.Add($key);$this.ClearCandidate($m,$ud,$touched,$tr,$i,$d)
                }
            }
            $sortedCells=[int[]]::new($touched.Count);$touched.CopyTo($sortedCells);[Array]::Sort($sortedCells)
            foreach($i in $sortedCells){if($g[$i] -eq 0 -and $m[$i] -eq 0){return $true}}
            $sortedTriples=[int[]]::new($tr.Count);$tr.CopyTo($sortedTriples);[Array]::Sort($sortedTriples)
            foreach($key in $sortedTriples){
                $d=[int][Math]::Floor($key/27)+1;$u=$key%27
                if($ud[$key] -eq 0 -and ($placed[$u] -band $this.Bits[$d]) -eq 0){return $true}
            }
            $touched.Clear();$tr.Clear()
        }
        return $false
    }
    [int[]] DynamicNishio([int[]]$g,[int[]]$m){
        $this.Calls=0
        for($i=0;$i -lt 81;$i++){
            if($g[$i] -ne 0){continue}
            for($d=1;$d -le 9;$d++){
                if(($m[$i] -band $this.Bits[$d]) -ne 0 -and $this.Propagate($g,$m,$i,$d,$true)){return [int[]]@(0,$i,$d)}
            }
        }
        return $null
    }
    [bool] AllSingles([int[]]$g,[int[]]$m){
        for($i=0;$i -lt 81;$i++){if($g[$i] -eq 0 -and $this.Pop($m[$i]) -ne 1){return $false}}
        return $true
    }
}
$engine=[Engine]::new($LimitSeconds)
$puzzle='000000012000000003002300400001800005060070800000009000008500000900040500470006000'
$g=[int[]]::new(81);for($i=0;$i -lt 81;$i++){$g[$i]=[int]$puzzle[$i]-48}
$m=[int[]]::new(81);for($i=0;$i -lt 81;$i++){$m[$i]=$engine.RawMask($g,$i)}
$deletions=0;$fills=0;$calls=0;$peak=0;$finish=$false;$status='solved';$inflight=0
$writer=$null
if($Trace){$writer=[System.IO.StreamWriter]::new($Trace);$writer.AutoFlush=$true}
$engine.Watch=[System.Diagnostics.Stopwatch]::StartNew()
try{
    while($g.Contains(0)){
        if($engine.AllSingles($g,$m)){$finish=$true}
        if($finish){$f=$engine.Naked($g,$m);$engine.Calls=0}
        else{$f=$engine.DynamicNishio($g,$m)}
        if($null -eq $f){$status='stalled';break}
        $i=$f[1];$d=$f[2];$bit=$engine.Bits[$d]
        if($f[0]){
            if($g[$i] -ne 0 -or $m[$i] -ne $bit){throw 'Invalid single'}
            $g[$i]=$d
            for($j=0;$j -lt 81;$j++){$m[$j]=$m[$j] -band $engine.RawMask($g,$j)}
            $fills++;$kind='F'
        }else{
            if($g[$i] -ne 0 -or ($m[$i] -band $bit) -eq 0){throw 'Invalid elimination'}
            $m[$i]=$m[$i] -band (-bnot $bit)
            $deletions++;$calls+=$engine.Calls;$peak=[Math]::Max($peak,$engine.Calls);$kind='E'
        }
        if($writer){$writer.WriteLine((@(($deletions+$fills),$kind,$i,$d,$engine.Calls,($g -join ''),($m -join ',')) -join "`t"))}
    }
}catch [System.TimeoutException]{$status='timeout';$inflight=$engine.Calls}
finally{$engine.Watch.Stop();if($writer){$writer.Dispose()}}
[ordered]@{status=$status;seconds=$engine.Watch.Elapsed.TotalSeconds;dynamic=$deletions;naked=$fills;calls=$calls;peak=$peak;inflight=$inflight;grid=($g -join '')} | ConvertTo-Json -Compress
