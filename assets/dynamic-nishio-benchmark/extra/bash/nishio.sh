#!/usr/bin/env bash
# GNU Bash 5.2; only builtins/arithmetic/indexed arrays in timed solve.
# Original deferred-fill Dynamic Nishio algorithm. Candidate masks use 9 bits
# in Bash's signed 64-bit arithmetic. Stable MRV via count buckets.
# No solution/trace lookup in search, external timeout only bounds execution.
LC_ALL=C
export LC_ALL
declare -a cells=() units=() pos=() peers=() pop=() singleton=()
declare -a g=() m=() ai=() ad=()
puzzle=000000012000000003002300400001800005060070800000009000008500000900040500470006000
expected=839465712146782953752391486391824675564173829287659341628537194913248567475916238
BUDGET=6790
calls=0 total_calls=0 peak=0 step=0 dyn=0 naked=0 mode=E fill=0
# Geometry and popcount tables contain only fixed structural information.
geometry(){
 local i t u j k p n z x
 for ((t=0;t<3;t++)); do
  for ((u=0;u<9;u++)); do
   for ((j=0;j<9;j++)); do
    case $t in
     0) ((i=u*9+j));;
     1) ((i=j*9+u));;
     2) ((i=(u/3*3+j/3)*9+u%3*3+j%3));;
    esac
    ((cells[(t*9+u)*9+j]=i,units[t*81+i]=u,pos[t*81+i]=j))
   done
  done
 done
 local -a seen
 for ((i=0;i<81;i++)); do
  seen=(); seen[i]=1; n=0
  for ((t=0;t<3;t++)); do
   ((u=units[t*81+i]))
   for ((j=0;j<9;j++)); do
    ((p=cells[(t*9+u)*9+j]))
    if ((!seen[p])); then ((seen[p]=1,peers[i*20+n++]=p)); fi
   done
  done
 done
 for ((i=0;i<512;i++)); do
  z=0; x=$i
  while ((x)); do ((z+=x&1,x>>=1)); done
  pop[i]=$z
  if ((z==1)); then
   for ((j=1;j<=9;j++)); do if ((i==1<<(j-1))); then singleton[i]=$j; break;fi; done
  fi
 done
}
# raw returned through raw, never subprocess or command substitution.
raw_mask(){
 local i=$1 j r c b used=0 d
 if ((g[i])); then raw=0;return; fi
 ((r=i/9,c=i%9,b=units[162+i]))
 for ((j=0;j<9;j++));do
  ((d=g[r*9+j]));if ((d));then ((used|=1<<(d-1)));fi
  ((d=g[j*9+c]));if ((d));then ((used|=1<<(d-1)));fi
 done
 for ((j=0;j<9;j++));do
  ((d=g[cells[(18+b)*9+j]]));if ((d));then ((used|=1<<(d-1)));fi
 done
 ((raw=511&~used));return 0
}
add_mask(){
 local i=$1 mm=$2 d
 for ((d=1;d<=9;d++)); do
  if ((mm&(1<<(d-1))));then ai+=("$i");ad+=("$d");fi
 done
}
find_naked(){
 ai=();ad=();fill=1; local i mm
 for ((i=0;i<81;i++)); do
  ((mm=m[i]))
  if ((!g[i]&&mm&&!(mm&(mm-1)))); then ai=("$i");ad=("${singleton[mm]}");return 0;fi
 done
 return 1
}
find_hidden(){
 ai=();ad=();fill=1;local t u j d i p n spot bit
 for ((t=0;t<3;t++));do
  for ((u=0;u<9;u++));do
   p=0
   for ((j=0;j<9;j++));do
    ((i=cells[(t*9+u)*9+j],d=g[i]));if ((d));then ((p|=1<<(d-1)));fi
   done
   for ((d=1;d<=9;d++));do
    ((bit=1<<(d-1)));if ((p&bit));then continue;fi
    n=0;spot=-1
    for ((j=0;j<9;j++));do
     ((i=cells[(t*9+u)*9+j]))
     if ((!g[i]&&(m[i]&bit)));then ((n++)); if ((n>1));then break;fi; spot=$i;fi
    done
    if ((n==1));then ai=("$spot");ad=("$d");return 0;fi
   done
  done
 done
 return 1
}
find_locked(){
 ai=();ad=();fill=0;local u d bit n row col sr sc j i t bc same
 for ((u=0;u<9;u++));do
  for ((d=1;d<=9;d++));do
   ((bit=1<<(d-1)));n=0;row=-1;col=-1;sr=1;sc=1
   for ((j=0;j<9;j++));do
    ((i=cells[(18+u)*9+j]))
    if ((!g[i]&&(m[i]&bit)));then
     if ((!n));then ((row=i/9,col=i%9));else
      if ((row!=i/9));then sr=0;fi
      if ((col!=i%9));then sc=0;fi
     fi
     ((n++))
    fi
   done
   if ((n<2));then continue;fi
   if ((sr));then
    for ((j=0;j<9;j++));do
     ((i=cells[row*9+j]));if ((units[162+i]!=u&&!g[i]&&(m[i]&bit)));then ai+=("$i");ad+=("$d");fi
    done
    if ((${#ai[@]}));then return 0;fi
   fi
   if ((sc));then
    for ((j=0;j<9;j++));do
     ((i=cells[(9+col)*9+j]));if ((units[162+i]!=u&&!g[i]&&(m[i]&bit)));then ai+=("$i");ad+=("$d");fi
    done
    if ((${#ai[@]}));then return 0;fi
   fi
  done
 done
 for ((t=0;t<2;t++));do
  for ((u=0;u<9;u++));do
   for ((d=1;d<=9;d++));do
    ((bit=1<<(d-1)));n=0;bc=-1;same=1
    for ((j=0;j<9;j++));do
     ((i=cells[(t*9+u)*9+j]));if ((!g[i]&&(m[i]&bit)));then
      if ((!n));then ((bc=units[162+i]));elif ((bc!=units[162+i]));then same=0;fi
      ((n++))
     fi
    done
    if ((n>=2&&same));then
     for ((j=0;j<9;j++));do
      ((i=cells[(18+bc)*9+j]));if ((units[t*81+i]!=u&&!g[i]&&(m[i]&bit)));then ai+=("$i");ad+=("$d");fi
     done
     if ((${#ai[@]}));then return 0;fi
    fi
   done
  done
 done
 return 1
}
# Generate all combinations first, same lexicographic order as JS.
combos_for(){
 local n=$1 k=$2 x y z
 combos=()
 for ((x=0;x<n;x++));do
  for ((y=x+1;y<n;y++));do
   if ((k==2));then combos+=("$x" "$y" 0);else
    for ((z=y+1;z<n;z++));do combos+=("$x" "$y" "$z");done
   fi
  done
 done
}
find_naked_subset(){
 ai=();ad=();fill=0;local k=$1 t u j i z n q union l member mm
 local -a eligible combos sel
 for ((t=0;t<3;t++));do
  for ((u=0;u<9;u++));do
   eligible=()
   for ((j=0;j<9;j++));do
    ((i=cells[(t*9+u)*9+j],z=pop[m[i]]));if ((!g[i]&&z>=2&&z<=k));then eligible+=("$i");fi
   done
   n=${#eligible[@]};if ((n<k));then continue;fi
   combos_for "$n" "$k"
   for ((q=0;q<${#combos[@]};q+=3));do
    union=0;sel=()
    for ((j=0;j<k;j++));do ((i=eligible[combos[q+j]],union|=m[i]));sel+=("$i");done
    if ((pop[union]!=k));then continue;fi
    for ((j=0;j<9;j++));do
     ((i=cells[(t*9+u)*9+j]));member=0
     for ((l=0;l<k;l++));do if ((sel[l]==i));then member=1;fi;done
     if ((!member&&!g[i]));then ((mm=m[i]&union));if ((mm));then add_mask "$i" "$mm";fi;fi
    done
    if ((${#ai[@]}));then return 0;fi
   done
  done
 done
 return 1
}
find_hidden_subset(){
 ai=();ad=();fill=0;local k=$1 t u j i d p bit n q dm l no mm
 local -a eligible combos np positions seen ord
 for ((t=0;t<3;t++));do
  for ((u=0;u<9;u++));do
   p=0;eligible=();np=();positions=()
   for ((j=0;j<9;j++));do ((i=cells[(t*9+u)*9+j],d=g[i]));if ((d));then ((p|=1<<(d-1)));fi;done
   for ((d=1;d<=9;d++));do
    ((bit=1<<(d-1)));if ((p&bit));then continue;fi
    np[d]=0
    for ((j=0;j<9;j++));do
     ((i=cells[(t*9+u)*9+j]));if ((!g[i]&&(m[i]&bit)));then ((positions[d*9+np[d]++]=i));fi
    done
    if ((np[d]>=2&&np[d]<=k));then eligible+=("$d");fi
   done
   n=${#eligible[@]};if ((n<k));then continue;fi
   combos_for "$n" "$k"
   for ((q=0;q<${#combos[@]};q+=3));do
    seen=();ord=();dm=0
    for ((j=0;j<k;j++));do
     ((d=eligible[combos[q+j]],dm|=1<<(d-1)))
     for ((l=0;l<np[d];l++));do
      ((i=positions[d*9+l]));if ((!seen[i]));then seen[i]=1;ord+=("$i");fi
     done
    done
    no=${#ord[@]};if ((no!=k));then continue;fi
    for i in "${ord[@]}";do ((mm=m[i]&~dm));if ((mm));then add_mask "$i" "$mm";fi;done
    if ((${#ai[@]}));then return 0;fi
   done
  done
 done
 return 1
}
find_fish(){
 ai=();ad=();fill=0;local k=$1 d t u j i bit n q l v no
 local -a eligible combos np positions base cover ord
 for ((d=1;d<=9;d++));do
  ((bit=1<<(d-1)))
  for ((t=0;t<2;t++));do
   eligible=();np=();positions=()
   for ((u=0;u<9;u++));do
    np[u]=0
    for ((j=0;j<9;j++));do
     ((i=cells[(t*9+u)*9+j]));if ((!g[i]&&(m[i]&bit)));then ((positions[u*9+np[u]++]=i));fi
    done
    if ((np[u]>=2&&np[u]<=k));then eligible+=("$u");fi
   done
   n=${#eligible[@]};if ((n<k));then continue;fi
   combos_for "$n" "$k"
   for ((q=0;q<${#combos[@]};q+=3));do
    base=();cover=();ord=()
    for ((j=0;j<k;j++));do
     ((u=eligible[combos[q+j]]));base[u]=1
     for ((l=0;l<np[u];l++));do
      ((v=units[(1-t)*81+positions[u*9+l]]));if ((!cover[v]));then cover[v]=1;ord+=("$v");fi
     done
    done
    no=${#ord[@]};if ((no!=k));then continue;fi
    for v in "${ord[@]}";do
     for ((l=0;l<9;l++));do
      ((i=cells[((1-t)*9+v)*9+l]));if ((!base[units[t*81+i]]&&!g[i]&&(m[i]&bit)));then ai+=("$i");ad+=("$d");fi
     done
    done
    if ((${#ai[@]}));then return 0;fi
   done
  done
 done
 return 1
}
clear_unit(){
 local i=$1 d=$2 t u p key
 for ((t=0;t<3;t++));do
  ((u=units[t*81+i],p=1<<pos[t*81+i],key=(t*9+u)*10+d))
  if ((unit[key]&p));then ((unit[key]&=~p,tt[(d-1)*27+t*9+u]=1));fi
 done
}
clear_candidate(){
 local i=$1 d=$2 bit=$((1<<($2-1)))
 if ((m[i]&bit));then ((m[i]&=~bit,tc[i]=1));clear_unit "$i" "$d";fi
}
place(){
 local i=$1 d=$2 old=${m[$1]} j t p
 for ((j=1;j<=9;j++));do if ((old&(1<<(j-1))));then clear_unit "$i" "$j";fi;done
 ((m[i]=0,g[i]=d))
 for ((t=0;t<3;t++));do ((placed[t*9+units[t*81+i]]|=1<<(d-1)));done
 for ((j=0;j<20;j++));do ((p=peers[i*20+j]));if ((!g[p]));then clear_candidate "$p" "$d";fi;done
}
init_masks(){
 local i t d erased raw u
 for ((i=0;i<81;i++));do
  if ((g[i]));then
   ((d=g[i]))
   for ((t=0;t<3;t++));do ((placed[t*9+units[t*81+i]]|=1<<(d-1)));done
  fi
 done
 for ((i=0;i<81;i++));do
  if ((g[i]));then m[i]=0;continue;fi
  erased=0
  for ((d=1;d<=9;d++));do if ((er[i*9+d-1]));then ((erased|=1<<(d-1)));fi;done
  raw_mask "$i";((m[i]=raw&basem[i]&~erased))
 done
 for ((i=0;i<81;i++));do
  if ((!m[i]));then continue;fi
  for ((d=1;d<=9;d++));do
   if ((m[i]&(1<<(d-1))));then
    for ((t=0;t<3;t++));do ((unit[(t*9+units[t*81+i])*10+d]|=1<<pos[t*81+i]));done
   fi
  done
 done
 for ((i=0;i<81;i++));do tc[i]=1;done
 for ((i=0;i<243;i++));do tt[i]=1;done
}
mark_true(){
 local i=$1 d=$2 initialized=$3 f=$(($1*9+$2-1))
 if ((tf[f]));then return 0;fi
 if ((ff[f]));then return 1;fi
 if ((g[i]));then ((g[i]==d));return;fi
 if ((initialized&&!(m[i]&(1<<(d-1)))));then return 1;fi
 tf[f]=1
 if ((initialized));then place "$i" "$d";else g[i]=$d;fi
 return 0
}
mark_false(){
 local i=$1 d=$2 f=$(($1*9+$2-1))
 if ((ff[f]));then return 0;fi
 if ((tf[f]));then return 1;fi
 if ((g[i]));then return 0;fi
 ff[f]=1;er[f]=1;clear_candidate "$i" "$d";return 0
}
contradiction(){
 local i q d t u
 # Bash indexed-array key iteration is increasing numerical order.
 for i in "${!tc[@]}";do if ((!g[i]&&!m[i]));then return 0;fi;done
 for q in "${!tt[@]}";do
  ((d=q/27+1,t=q%27/9,u=q%9))
  if ((!unit[(t*9+u)*10+d]&&!(placed[t*9+u]&(1<<(d-1)))));then return 0;fi
 done
 tc=();tt=();return 1
}
nested(){
 ai=();ad=();fill=0
 if ((calls>BUDGET));then return 1;fi
 local i d n mm j k
 local -a ci cd cn
 # Stable counting sort: each bucket keeps row-major then digit order.
 for ((i=0;i<81;i++));do
  if ((g[i]));then continue;fi
  ((mm=m[i],n=pop[mm]))
  for ((d=1;d<=9;d++));do if ((mm&(1<<(d-1))));then ci+=("$i");cd+=("$d");cn+=("$n");fi;done
 done
 for ((k=1;k<=9;k++));do
  for ((j=0;j<${#ci[@]};j++));do
   if ((cn[j]!=k));then continue;fi
   if ((calls>BUDGET));then return 1;fi
   if propagate "${ci[j]}" "${cd[j]}" 0;then ai=("${ci[j]}");ad=("${cd[j]}");return 0;fi
  done
 done
 return 1
}
# Exit code 0 = contradiction, 1 = none or budget exhaustion.
propagate(){
 local assumption=$1 digit=$2 dynamic=$3 guard j fill
 ((calls++))
 if ((calls%100==0));then printf 'progress step=%s inflight_calls=%s elapsed_s=%s\n' "$((step+1))" "$calls" "$SECONDS" >&2;fi
 if ((calls>BUDGET));then return 1;fi
 local -a baseg=("${g[@]}") basem=("${m[@]}")
 local -a g=("${baseg[@]}") m=("${basem[@]}") unit=() placed=() tf=() ff=() er=() tc=() tt=() ai=() ad=()
 if ! mark_true "$assumption" "$digit" 0;then return 0;fi
 init_masks
 for ((guard=0;guard<200;guard++));do
  if find_naked || find_hidden || find_locked;then :
  elif ((dynamic)) && { find_naked_subset 2 || find_hidden_subset 2 || find_naked_subset 3 || find_hidden_subset 3 || find_fish 2 || find_fish 3 || nested; };then :
  else break;fi
  for ((j=0;j<${#ai[@]};j++));do
   if ((fill));then if ! mark_true "${ai[j]}" "${ad[j]}" 1;then return 0;fi
   else if ! mark_false "${ai[j]}" "${ad[j]}";then return 0;fi;fi
  done
  if contradiction;then return 0;fi
 done
 return 1
}
dynamic_nishio(){
 local i d
 calls=0;ai=();ad=();fill=0
 for ((i=0;i<81;i++));do
  if ((g[i]));then continue;fi
  for ((d=1;d<=9;d++));do
   if ((m[i]&(1<<(d-1)))) && propagate "$i" "$d" 1;then ai=("$i");ad=("$d");return 0;fi
  done
 done
 return 1
}
print_step(){
 local i str='' ms='' sep=''
 for ((i=0;i<81;i++));do str+=${g[i]};ms+="$sep${m[i]}";sep=',';done
 printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$step" "$mode" "${ai[0]}" "${ad[0]}" "$calls" "$str" "$ms"
}
report_timeout(){
 printf 'TIMEOUT completed=%s dynamic=%s naked=%s completed_calls=%s peak=%s inflight_calls=%s elapsed_s=%s\n' "$step" "$dyn" "$naked" "$total_calls" "$peak" "$calls" "$SECONDS" >&2
 exit 124
}
geometry
if [[ ${1-} == --seed-after ]];then
 # Separate diagnostic only: start at a single externally supplied snapshot.
 # Reads one row, closes input, and computes all subsequent actions natively.
 seed_step=$2; seed_file=$3
 seed_grid='';seed_masks=''
 while IFS=$'\t' read -r sn sk si sd sc sg sm;do
  if [[ $sn == "$seed_step" ]];then seed_grid=$sg;seed_masks=$sm;break;fi
 done < "$seed_file"
 if [[ ${#seed_grid} != 81 ]];then printf 'invalid diagnostic seed\n' >&2;exit 2;fi
 for ((i=0;i<81;i++));do g[i]=${seed_grid:i:1};done
 IFS=',' read -r -a m <<< "$seed_masks"
 if ((${#m[@]}!=81));then printf 'invalid seed masks\n' >&2;exit 2;fi
 step=$seed_step
 printf 'DIAGNOSTIC start_after_step=%s (not original-board benchmark)\n' "$step" >&2
else
 for ((i=0;i<81;i++));do g[i]=${puzzle:i:1};done
 for ((i=0;i<81;i++));do raw_mask "$i";m[i]=$raw;done
fi
SECONDS=0
start=$EPOCHREALTIME
trap report_timeout TERM INT
while ((step<800));do
 blanks=0;all_single=1
 for ((i=0;i<81;i++));do
  if ((!g[i]));then ((blanks++));if ((pop[m[i]]!=1));then all_single=0;fi;fi
 done
 if ((!blanks));then break;fi
 if ((all_single));then mode=F;fi
 if [[ $mode == E ]];then
  if ! dynamic_nishio;then printf 'STALLED step=%s calls=%s\n' "$step" "$calls" >&2;break;fi
  ((i=ai[0],d=ad[0],m[i]&=~(1<<(d-1)),dyn++,total_calls+=calls))
  if ((calls>peak));then peak=$calls;fi
 else
  calls=0
  if ! find_naked;then printf 'STALLED step=%s\n' "$step" >&2;break;fi
  ((i=ai[0],d=ad[0],g[i]=d,naked++))
  for ((i=0;i<81;i++));do raw_mask "$i";((m[i]&=raw));done
 fi
 ((step++));print_step
 printf 'completed step=%s mode=%s calls=%s elapsed_s=%s\n' "$step" "$mode" "$calls" "$SECONDS" >&2
done
finish=$EPOCHREALTIME
grid='';for ((i=0;i<81;i++));do grid+=${g[i]};done
printf 'RESULT grid=%s steps=%s dynamic=%s naked=%s calls=%s peak=%s start=%s finish=%s\n' "$grid" "$step" "$dyn" "$naked" "$total_calls" "$peak" "$start" "$finish" >&2
[[ $grid == "$expected" ]]
