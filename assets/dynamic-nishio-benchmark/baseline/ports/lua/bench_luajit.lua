-- Strict deferred Dynamic Nishio port; Lua 5.4, no external libraries.
-- Nine effective mask bits in LuaJIT bit.* signed 32-bit operands.
local band,bor,bnot,lshift,rshift=bit.band,bit.bor,bit.bnot,bit.lshift,bit.rshift
local floor=math.floor
local ALL, BUDGET = 511, 6790
local PUZZLE = "000000012000000003002300400001800005060070800000009000008500000900040500470006000"
local ROW,COL,BOX,POS,UNITS,UIDS,UBITS,PEERS,BITS={},{},{},{},{},{},{},{},{[0]=0}
for d=1,9 do BITS[d]=lshift(1,d-1) end
for u=1,27 do UNITS[u]={} end
for i=1,81 do
    local r,c=floor((i-1)/9)+1,(i-1)%9+1
    local b=floor((r-1)/3)*3+floor((c-1)/3)+1
    local p=(r-1)%3*3+(c-1)%3
    ROW[i],COL[i],BOX[i],POS[i]=r,c,b,p
    UIDS[i],UBITS[i]={r,9+c,18+b},{lshift(1,c-1),lshift(1,r-1),lshift(1,p)}
    for _,u in ipairs(UIDS[i]) do UNITS[u][#UNITS[u]+1]=i end
end
for i=1,81 do
    local peers,seen={},{}
    for _,u in ipairs(UIDS[i]) do
        for _,j in ipairs(UNITS[u]) do
            if j~=i and not seen[j] then seen[j]=true; peers[#peers+1]=j end
        end
    end
    PEERS[i]=peers
end
local function copy(t) local a={} for i=1,#t do a[i]=t[i] end return a end
local function zeros(n) local t={} for i=1,n do t[i]=0 end return t end
local function countBits(m)
    local n=0
    while m~=0 do n=n+band(m,1);m=rshift(m,1) end
    return n
end
local function digits(m)
    local a={}
    for d=1,9 do if band(m,BITS[d])~=0 then a[#a+1]=d end end
    return a
end
local function combos(a,k)
    local out={}
    local function visit(start,chosen)
        if #chosen==k then out[#out+1]=copy(chosen);return end
        for j=start,#a do
            chosen[#chosen+1]=a[j];visit(j+1,chosen);chosen[#chosen]=nil
        end
    end
    visit(1,{})
    return out
end
local function finding(fill,actions) return {fill=fill, actions=actions} end
local function naked(g,m)
    for i=1,81 do
        if g[i]==0 and m[i]~=0 and band(m[i],m[i]-1)==0 then
            return finding(true,{{i,digits(m[i])[1]}})
        end
    end
end
local function hidden(g,m)
    for _,cells in ipairs(UNITS) do
        local present={}
        for _,i in ipairs(cells) do if g[i]~=0 then present[g[i]]=true end end
        for d=1,9 do
            if not present[d] then
                local spot,n=0,0
                for _,i in ipairs(cells) do
                    if g[i]==0 and band(m[i],BITS[d])~=0 then
                        n=n+1
                        if n>1 then break end
                        spot=i
                    end
                end
                if n==1 then return finding(true,{{spot,d}}) end
            end
        end
    end
end
local function spots_for(g,m,cells,d)
    local p={}
    for _,i in ipairs(cells) do
        if g[i]==0 and band(m[i],BITS[d])~=0 then p[#p+1]=i end
    end
    return p
end
local function locked(g,m)
    for b=1,9 do
        for d=1,9 do
            local spots=spots_for(g,m,UNITS[18+b],d)
            if #spots>=2 then
                local r,c=ROW[spots[1]],COL[spots[1]]
                local samer,samec=true,true
                for _,i in ipairs(spots) do
                    if ROW[i]~=r then samer=false end
                    if COL[i]~=c then samec=false end
                end
                if samer then
                    local e={}
                    for _,i in ipairs(UNITS[r]) do
                        if BOX[i]~=b and g[i]==0 and band(m[i],BITS[d])~=0 then e[#e+1]={i,d} end
                    end
                    if #e>0 then return finding(false,e) end
                end
                if samec then
                    local e={}
                    for _,i in ipairs(UNITS[9+c]) do
                        if BOX[i]~=b and g[i]==0 and band(m[i],BITS[d])~=0 then e[#e+1]={i,d} end
                    end
                    if #e>0 then return finding(false,e) end
                end
            end
        end
    end
    for axis=1,2 do
        local offset,lines=(axis-1)*9,axis==1 and ROW or COL
        for j=1,9 do
            for d=1,9 do
                local spots=spots_for(g,m,UNITS[offset+j],d)
                if #spots>=2 then
                    local b,same=BOX[spots[1]],true
                    for _,i in ipairs(spots) do if BOX[i]~=b then same=false end end
                    if same then
                        local e={}
                        for _,i in ipairs(UNITS[18+b]) do
                            if lines[i]~=j and g[i]==0 and band(m[i],BITS[d])~=0 then e[#e+1]={i,d} end
                        end
                        if #e>0 then return finding(false,e) end
                    end
                end
            end
        end
    end
end
local function naked_subset(g,m,k)
    for _,cells in ipairs(UNITS) do
        local eligible={}
        for _,i in ipairs(cells) do
            if g[i]==0 then
                local n=countBits(m[i])
                if n>=2 and n<=k then eligible[#eligible+1]=i end
            end
        end
        if #eligible>=k then
            for _,combo in ipairs(combos(eligible,k)) do
                local mask=0
                for _,i in ipairs(combo) do mask=bor(mask,m[i]) end
                if countBits(mask)==k then
                    local cs,e={},{}
                    for _,i in ipairs(combo) do cs[i]=true end
                    for _,i in ipairs(cells) do
                        if not cs[i] and g[i]==0 then
                            for _,d in ipairs(digits(band(m[i],mask))) do e[#e+1]={i,d} end
                        end
                    end
                    if #e>0 then return finding(false,e) end
                end
            end
        end
    end
end
local function hidden_subset(g,m,k)
    for _,cells in ipairs(UNITS) do
        local present,pos,eligible={},{},{}
        for _,i in ipairs(cells) do if g[i]~=0 then present[g[i]]=true end end
        for d=1,9 do
            if not present[d] then
                pos[d]=spots_for(g,m,cells,d)
                if #pos[d]>=2 and #pos[d]<=k then eligible[#eligible+1]=d end
            end
        end
        if #eligible>=k then
            for _,dc in ipairs(combos(eligible,k)) do
                local cs,seen,mask={},{},0
                for _,d in ipairs(dc) do
                    for _,i in ipairs(pos[d]) do
                        if not seen[i] then seen[i]=true;cs[#cs+1]=i end
                    end
                    mask=bor(mask,BITS[d])
                end
                if #cs==k then
                    local e={}
                    for _,i in ipairs(cs) do
                        for _,d in ipairs(digits(band(m[i],bnot(mask)))) do e[#e+1]={i,d} end
                    end
                    if #e>0 then return finding(false,e) end
                end
            end
        end
    end
end
local function fish(g,m,k)
    for d=1,9 do
        for axis=1,2 do
            local bo,co=(axis-1)*9,(2-axis)*9
            local ba,ca=axis==1 and ROW or COL,axis==1 and COL or ROW
            local units={}
            for j=1,9 do
                local p=spots_for(g,m,UNITS[bo+j],d)
                if #p>=2 and #p<=k then units[#units+1]={j,p} end
            end
            if #units>=k then
                for _,combo in ipairs(combos(units,k)) do
                    local covers,seen,bases={},{},{}
                    for _,entry in ipairs(combo) do
                        bases[entry[1]]=true
                        for _,i in ipairs(entry[2]) do
                            if not seen[ca[i]] then seen[ca[i]]=true;covers[#covers+1]=ca[i] end
                        end
                    end
                    if #covers==k then
                        local e={}
                        for _,j in ipairs(covers) do
                            for _,i in ipairs(UNITS[co+j]) do
                                if not bases[ba[i]] and g[i]==0 and band(m[i],BITS[d])~=0 then e[#e+1]={i,d} end
                            end
                        end
                        if #e>0 then return finding(false,e) end
                    end
                end
            end
        end
    end
end
local function sorted_keys(t)
    local a={}
    for i in pairs(t) do a[#a+1]=i end
    table.sort(a)
    return a
end
local function propagate(grid,base,i0,d0,dynamic,budget)
    budget[1]=budget[1]+1
    if budget[1]>BUDGET then return false end
    local g=copy(grid)
    local yes,no={[9*(i0-1)+d0]=true},{}
    g[i0]=d0
    local m,ud,placed=zeros(81),{},zeros(27)
    for u=1,27 do ud[u]=zeros(9) end
    for i,v in ipairs(g) do
        if v~=0 then for _,u in ipairs(UIDS[i]) do placed[u]=bor(placed[u],BITS[v]) end end
    end
    for i,v in ipairs(g) do
        if v==0 then
            local r,c,b=ROW[i],COL[i],BOX[i]
            local used=0
            -- Preserve literal source row/column interleaving and box scan.
            for j=1,9 do
                local rv,cv=g[(r-1)*9+j],g[(j-1)*9+c]
                if rv~=0 then used=bor(used,BITS[rv]) end
                if cv~=0 then used=bor(used,BITS[cv]) end
            end
            for _,j in ipairs(UNITS[18+b]) do if g[j]~=0 then used=bor(used,BITS[g[j]]) end end
            m[i]=band(ALL,bnot(used),base[i])
        end
    end
    for i,mask in ipairs(m) do
        for _,d in ipairs(digits(mask)) do
            for k=1,3 do local u=UIDS[i][k];ud[u][d]=bor(ud[u][d],UBITS[i][k]) end
        end
    end
    local touched,tr={},{}
    for i=1,81 do touched[i]=true end
    for k=1,243 do tr[k]=true end
    local function clear_positions(i,d)
        for k=1,3 do
            local u,p=UIDS[i][k],UBITS[i][k]
            if band(ud[u][d],p)~=0 then
                ud[u][d]=band(ud[u][d],bnot(p));tr[(d-1)*27+u]=true
            end
        end
    end
    local function clear_candidate(i,d)
        if band(m[i],BITS[d])~=0 then
            m[i]=band(m[i],bnot(BITS[d]));touched[i]=true;clear_positions(i,d)
        end
    end
    local function mark_true(i,d)
        local f=9*(i-1)+d
        if yes[f] then return true end
        if no[f] then return false end
        if g[i]~=0 then return g[i]==d end
        if band(m[i],BITS[d])==0 then return false end
        yes[f]=true
        for _,dd in ipairs(digits(m[i])) do clear_positions(i,dd) end
        m[i]=0;g[i]=d
        for _,u in ipairs(UIDS[i]) do placed[u]=bor(placed[u],BITS[d]) end
        for _,j in ipairs(PEERS[i]) do if g[j]==0 then clear_candidate(j,d) end end
        return true
    end
    local function mark_false(i,d)
        local f=9*(i-1)+d
        if no[f] then return true end
        if yes[f] then return false end
        if g[i]~=0 then return true end
        no[f]=true;clear_candidate(i,d);return true
    end
    local function nested()
        if budget[1]>BUDGET then return end
        local cand={}
        for i=1,81 do
            if g[i]==0 then
                local n=countBits(m[i])
                for _,d in ipairs(digits(m[i])) do cand[#cand+1]={i,d,n} end
            end
        end
        -- Lua sort is not stable; tie-break by original (cell,digit) order.
        table.sort(cand,function(a,b)
            if a[3]~=b[3] then return a[3]<b[3] end
            if a[1]~=b[1] then return a[1]<b[1] end
            return a[2]<b[2]
        end)
        for _,c in ipairs(cand) do
            if budget[1]>BUDGET then return end
            if propagate(g,m,c[1],c[2],false,budget) then return finding(false,{{c[1],c[2]}}) end
        end
    end
    for _=1,200 do
        local f=naked(g,m) or hidden(g,m) or locked(g,m)
        if not f and dynamic then
            f=naked_subset(g,m,2) or hidden_subset(g,m,2) or naked_subset(g,m,3)
              or hidden_subset(g,m,3) or fish(g,m,2) or fish(g,m,3) or nested()
        end
        if not f then break end
        for _,a in ipairs(f.actions) do
            local ok
            if f.fill then ok=mark_true(a[1],a[2]) else ok=mark_false(a[1],a[2]) end
            if not ok then return true end
        end
        for _,i in ipairs(sorted_keys(touched)) do if g[i]==0 and m[i]==0 then return true end end
        for _,k in ipairs(sorted_keys(tr)) do
            local d,u=floor((k-1)/27)+1,(k-1)%27+1
            if ud[u][d]==0 and band(placed[u],BITS[d])==0 then return true end
        end
        touched,tr={},{}
    end
    return false
end
local function dynamic_nishio(g,m)
    local budget={0}
    for i=1,81 do
        if g[i]==0 then
            for _,d in ipairs(digits(m[i])) do
                if propagate(g,m,i,d,true,budget) then return i,d,budget[1] end
            end
        end
    end
    return nil,nil,budget[1]
end
local function initial_masks(g)
    local m={}
    for i,v in ipairs(g) do
        local used=0
        for _,j in ipairs(PEERS[i]) do used=bor(used,BITS[g[j]]) end
        m[i]=v==0 and band(ALL,bnot(used)) or 0
    end
    return m
end
local function benchmark()
    local g={}
    for i=1,#PUZZLE do g[i]=tonumber(PUZZLE:sub(i,i)) end
    local m=initial_masks(g)
    local trace,calls,peak,deletions,fills={},0,0,0,0
    local start=os.clock()
    while true do
        local multi=false
        for _,v in ipairs(m) do if countBits(v)>1 then multi=true;break end end
        if not multi then break end
        local i,d,c=dynamic_nishio(g,m)
        calls=calls+c;peak=math.max(c,peak)
        assert(i,"stalled")
        m[i]=band(m[i],bnot(BITS[d]));deletions=deletions+1
        trace[#trace+1]={deletions,"E",i-1,d,c,copy(g),copy(m)}
    end
    while true do
        local any=false
        for _,v in ipairs(g) do if v==0 then any=true;break end end
        if not any then break end
        local f=assert(naked(g,m),"single stalled")
        local i,d=unpack(f.actions[1])
        g[i]=d;m[i]=0
        for _,j in ipairs(PEERS[i]) do if g[j]==0 then m[j]=band(m[j],bnot(BITS[d])) end end
        fills=fills+1;trace[#trace+1]={deletions+fills,"F",i-1,d,0,copy(g),copy(m)}
    end
    local elapsed=os.clock()-start
    print(string.format('{"cpu_seconds":%.9f,"dynamic":%d,"naked":%d,"calls":%d,"peak":%d,"grid":"%s"}',elapsed,deletions,fills,calls,peak,table.concat(g)))
    return trace
end
local trace=benchmark()
if arg[1] then
    local f=assert(io.open(arg[1],"w"))
    for _,r in ipairs(trace) do
        f:write(table.concat({r[1],r[2],r[3],r[4],r[5],table.concat(r[6]),table.concat(r[7],",")},"\t"),"\n")
    end
    f:close()
end
