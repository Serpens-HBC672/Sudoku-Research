# MRI Ruby port of archived Dynamic Nishio, strict deferred fills.
# Candidate masks retain the same 9 meaningful bits as the JavaScript oracle.
ALL=511
BUDGET=6790
PUZZLE='000000012000000003002300400001800005060070800000009000008500000900040500470006000'.freeze
ROW=(0...81).map{|i| i/9}.freeze
COL=(0...81).map{|i| i%9}.freeze
BOX=(0...81).map{|i| ROW[i]/3*3+COL[i]/3}.freeze
POS=(0...81).map{|i| ROW[i]%3*3+COL[i]%3}.freeze
UNITS=[ROW,COL,BOX].flat_map{|kind| (0...9).map{|j| (0...81).select{|i|kind[i]==j}}}.freeze
UNIT_IDS=(0...81).map{|i|[ROW[i],9+COL[i],18+BOX[i]]}.freeze
UNIT_BITS=(0...81).map{|i|[1<<COL[i],1<<ROW[i],1<<POS[i]]}.freeze
PEERS=(0...81).map{|i|UNIT_IDS[i].flat_map{|u|UNITS[u]}.uniq.reject{|j|j==i}}.freeze
DIGITS=(1..9).freeze
BITS=[0]+DIGITS.map{|d|1<<(d-1)}

def count_bits(m)
  n=0
  until m.zero?
    n+=m&1
    m>>=1
  end
  n
end

def digits(mask)
  DIGITS.select{|d| mask&BITS[d]!=0}
end

def naked(g,m)
  81.times do |i|
    return [true,[[i,m[i].bit_length]]] if g[i].zero? && m[i]!=0 && (m[i]&(m[i]-1)).zero?
  end
  nil
end

def hidden(g,m)
  UNITS.each do |cells|
    present={}
    cells.each{|i|present[g[i]]=true unless g[i].zero?}
    DIGITS.each do |d|
      next if present[d]
      bit=BITS[d]; spot=-1; n=0
      cells.each do |i|
        if g[i].zero? && m[i]&bit!=0
          n+=1
          break if n>1
          spot=i
        end
      end
      return [true,[[spot,d]]] if n==1
    end
  end
  nil
end

def locked(g,m)
  9.times do |b|
    cells=UNITS[18+b]
    DIGITS.each do |d|
      bit=BITS[d]; spots=cells.select{|i|g[i].zero? && m[i]&bit!=0}
      next if spots.length<2
      rows=spots.map{|i|ROW[i]}.uniq; cols=spots.map{|i|COL[i]}.uniq
      if rows.length==1
        e=UNITS[rows[0]].select{|i|BOX[i]!=b && g[i].zero? && m[i]&bit!=0}.map{|i|[i,d]}
        return [false,e] unless e.empty?
      end
      if cols.length==1
        e=UNITS[9+cols[0]].select{|i|BOX[i]!=b && g[i].zero? && m[i]&bit!=0}.map{|i|[i,d]}
        return [false,e] unless e.empty?
      end
    end
  end
  [[0,ROW],[9,COL]].each do |offset,axis|
    9.times do |j|
      cells=UNITS[offset+j]
      DIGITS.each do |d|
        bit=BITS[d];spots=cells.select{|i|g[i].zero? && m[i]&bit!=0}
        next if spots.length<2
        boxes=spots.map{|i|BOX[i]}.uniq
        if boxes.length==1
          e=UNITS[18+boxes[0]].select{|i|axis[i]!=j && g[i].zero? && m[i]&bit!=0}.map{|i|[i,d]}
          return [false,e] unless e.empty?
        end
      end
    end
  end
  nil
end

def naked_subset(g,m,k)
  UNITS.each do |cells|
    eligible=cells.select{|i|g[i].zero? && count_bits(m[i]).between?(2,k)}
    next if eligible.length<k
    eligible.combination(k).to_a.each do |combo|
      mask=0;combo.each{|i|mask|=m[i]}
      next unless count_bits(mask)==k
      ex={};combo.each{|i|ex[i]=true}
      e=[]
      cells.each do |i|
        next if ex[i] || g[i]!=0
        digits(m[i]&mask).each{|d|e<<[i,d]}
      end
      return [false,e] unless e.empty?
    end
  end
  nil
end

def hidden_subset(g,m,k)
  UNITS.each do |cells|
    present={};cells.each{|i|present[g[i]]=true unless g[i].zero?}
    pos={}
    DIGITS.each{|d|pos[d]=cells.select{|i|g[i].zero? && m[i]&BITS[d]!=0} unless present[d]}
    eligible=pos.keys.select{|d|pos[d].length.between?(2,k)}
    next if eligible.length<k
    eligible.combination(k).to_a.each do |dc|
      cs={};mask=0
      dc.each{|d|mask|=BITS[d];pos[d].each{|i|cs[i]=true}}
      next unless cs.length==k
      e=[]
      cs.each_key{|i|digits(m[i]&~mask).each{|d|e<<[i,d]}}
      return [false,e] unless e.empty?
    end
  end
  nil
end

def fish(g,m,k)
  DIGITS.each do |d|
    bit=BITS[d]
    [[0,9,ROW,COL],[9,0,COL,ROW]].each do |bo,co,ba,ca|
      units=[]
      9.times do |j|
        p=UNITS[bo+j].select{|i|g[i].zero? && m[i]&bit!=0}
        units<<[j,p] if p.length.between?(2,k)
      end
      next if units.length<k
      units.combination(k).to_a.each do |combo|
        covers={};bases={}
        combo.each{|j,ps|bases[j]=true;ps.each{|i|covers[ca[i]]=true}}
        next unless covers.length==k
        e=[]
        covers.each_key{|j|UNITS[co+j].each{|i|e<<[i,d] if !bases[ba[i]] && g[i].zero? && m[i]&bit!=0}}
        return [false,e] unless e.empty?
      end
    end
  end
  nil
end

class State
  attr_reader :g,:m
  def initialize(grid,base,i0,d0)
    @g=grid.dup
    @true={i0*9+d0-1=>true};@false={}
    @g[i0]=d0
    @m=Array.new(81,0);@ud=Array.new(27){Array.new(10,0)};@placed=Array.new(27,0)
    @g.each_with_index{|v,i|UNIT_IDS[i].each{|u|@placed[u]|=BITS[v]} unless v.zero?}
    @g.each_with_index do |v,i|
      next unless v.zero?
      r=ROW[i];c=COL[i];b=BOX[i];used=0
      # Preserve JS raw candidate scan (both line axes, then box).
      9.times{|j|used|=BITS[@g[r*9+j]];used|=BITS[@g[j*9+c]]}
      UNITS[18+b].each{|j|used|=BITS[@g[j]]}
      @m[i]=ALL&~used&base[i]
    end
    @m.each_with_index do |mask,i|
      digits(mask).each do |d|
        3.times{|t|@ud[UNIT_IDS[i][t]][d]|=UNIT_BITS[i][t]}
      end
    end
    @touched={};81.times{|i|@touched[i]=true}
    @tr={};243.times{|k|@tr[k]=true}
  end
  def clear_positions(i,d)
    3.times do |t|
      u=UNIT_IDS[i][t];p=UNIT_BITS[i][t]
      if @ud[u][d]&p!=0
        @ud[u][d]&=~p;@tr[(d-1)*27+u]=true
      end
    end
  end
  def clear_candidate(i,d)
    if @m[i]&BITS[d]!=0
      @m[i]&=~BITS[d];@touched[i]=true;clear_positions(i,d)
    end
  end
  def mark_true(i,d)
    f=i*9+d-1
    return true if @true[f]
    return false if @false[f]
    return @g[i]==d unless @g[i].zero?
    return false if (@m[i]&BITS[d]).zero?
    @true[f]=true
    digits(@m[i]).each{|dd|clear_positions(i,dd)}
    @m[i]=0;@g[i]=d
    UNIT_IDS[i].each{|u|@placed[u]|=BITS[d]}
    PEERS[i].each{|j|clear_candidate(j,d) if @g[j].zero?}
    true
  end
  def mark_false(i,d)
    f=i*9+d-1
    return true if @false[f]
    return false if @true[f]
    return true unless @g[i].zero?
    @false[f]=true;clear_candidate(i,d);true
  end
  def conflict
    @touched.keys.sort.each{|i|return true if @g[i].zero? && @m[i].zero?}
    @tr.keys.sort.each do |k|
      d=k/27+1;u=k%27
      return true if @ud[u][d].zero? && (@placed[u]&BITS[d]).zero?
    end
    @touched.clear;@tr.clear; false
  end
end

def nested(s,budget)
  return nil if budget[0]>BUDGET
  cand=[]
  81.times do |i|
    next unless s.g[i].zero?
    n=count_bits(s.m[i]);digits(s.m[i]).each{|d|cand<<[i,d,n]}
  end
  # Ruby sort stability is not guaranteed. Add explicit original row-major
  # and ascending digit tie-breakers to preserve JavaScript's stable MRV order.
  cand.sort_by!{|i,d,n|[n,i,d]}
  cand.each do |i,d,_|
    return nil if budget[0]>BUDGET
    return [false,[[i,d]]] if propagate(s.g,s.m,i,d,false,budget)
  end
  nil
end

def propagate(grid,base,i0,d0,dynamic,budget)
  budget[0]+=1
  return false if budget[0]>BUDGET
  s=State.new(grid,base,i0,d0)
  g=s.g;m=s.m
  200.times do
    f=naked(g,m)||hidden(g,m)||locked(g,m)
    if !f && dynamic
      f=naked_subset(g,m,2)||hidden_subset(g,m,2)||naked_subset(g,m,3)||hidden_subset(g,m,3)||fish(g,m,2)||fish(g,m,3)||nested(s,budget)
    end
    break unless f
    fill,actions=f
    actions.each{|i,d|return true unless (fill ? s.mark_true(i,d) : s.mark_false(i,d))}
    return true if s.conflict
  end
  false
end

def dynamic_nishio(g,m)
  budget=[0]
  81.times do |i|
    next unless g[i].zero?
    digits(m[i]).each{|d|return [i,d,budget[0]] if propagate(g,m,i,d,true,budget)}
  end
  [-1,-1,budget[0]]
end

def initial_masks(g)
  g.each_with_index.map do |v,i|
    next 0 unless v.zero?
    used=0;PEERS[i].each{|j|used|=BITS[g[j]]}
    ALL&~used
  end
end

def benchmark
  g=PUZZLE.chars.map(&:to_i);m=initial_masks(g)
  steps=[];calls=peak=deletions=fills=0
  t=Process.clock_gettime(Process::CLOCK_MONOTONIC)
  while m.any?{|v|count_bits(v)>1}
    i,d,c=dynamic_nishio(g,m);calls+=c;peak=[peak,c].max
    raise 'stalled' if i<0
    raise 'invalid elimination' if (m[i]&BITS[d]).zero?
    m[i]&=~BITS[d];deletions+=1
    steps<<[deletions,'E',i,d,c,g.dup,m.dup]
  end
  while g.include?(0)
    f=naked(g,m);raise 'naked single stalled' unless f
    i,d=f[1][0];g[i]=d;m[i]=0
    PEERS[i].each{|j|m[j]&=~BITS[d] if g[j].zero?}
    fills+=1;steps<<[deletions+fills,'F',i,d,0,g.dup,m.dup]
  end
  elapsed=Process.clock_gettime(Process::CLOCK_MONOTONIC)-t
  puts format('elapsed_s=%.9f dynamic=%d naked=%d calls=%d peak=%d grid=%s',elapsed,deletions,fills,calls,peak,g.join)
  steps
end

trace=benchmark
if ARGV[0]
  File.open(ARGV[0],'w'){|f|trace.each{|n,k,i,d,c,g,m|f.puts([n,k,i,d,c,g.join,m.join(',')].join("\t"))}}
end
