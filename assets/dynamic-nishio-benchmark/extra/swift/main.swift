// Fixed-workload Dynamic Nishio port of Sudoku-Research legacy JS oracle.
// Nine effective bits in UInt32 masks; ordinary Swift arrays for board and finite sets.
// No answer access in search; row-major first-match and stable MRV nested order.
import Glibc
import Dispatch

typealias Mask = UInt32
typealias Grid = [Int]
typealias Masks = [Mask]
typealias Fact = (Int, Int)
let full: Mask = 0x1ff
let limit = 6790
let puzzle = "000000012000000003002300400001800005060070800000009000008500000900040500470006000"

func bit(_ d: Int) -> Mask { 1 << (d - 1) }
func count(_ mask: Mask) -> Int {
    var m = mask, n = 0
    while m != 0 { n += Int(m & 1); m >>= 1 }
    return n
}
func box(_ i: Int) -> Int { i / 27 * 3 + i % 9 / 3 }
func unitIdx(_ t: Int, _ i: Int) -> Int { t == 0 ? i / 9 : t == 1 ? i % 9 : box(i) }
func position(_ t: Int, _ i: Int) -> Int { t == 0 ? i % 9 : t == 1 ? i / 9 : i / 9 % 3 * 3 + i % 3 }
func makeCells() -> [[[Int]]] {
    var a = [[[Int]]]()
    for t in 0..<3 {
        var units = [[Int]]()
        for u in 0..<9 {
            var cells = [Int]()
            for p in 0..<9 {
                let i: Int
                if t == 0 { i = u * 9 + p }
                else if t == 1 { i = p * 9 + u }
                else { i = u / 3 * 27 + u % 3 * 3 + p / 3 * 9 + p % 3 }
                cells.append(i)
            }
            units.append(cells)
        }
        a.append(units)
    }
    return a
}
let cells = makeCells()
func makePeers() -> [[Int]] {
    var a = [[Int]]()
    for i in 0..<81 {
        var seen = [Bool](repeating: false, count: 81), pp = [Int]()
        seen[i] = true
        for t in 0..<3 { for j in cells[t][unitIdx(t,i)] {
            if !seen[j] { seen[j] = true; pp.append(j) }
        }}
        precondition(pp.count == 20); a.append(pp)
    }
    return a
}
let peers = makePeers()

struct Board {
    var g: Grid
    var m: Masks
}
func rawMask(_ g: Grid, _ i: Int) -> Mask {
    if g[i] != 0 { return 0 }
    var used: Mask = 0
    let r = i / 9, c = i % 9
    for j in 0..<9 {
        let a = g[r * 9 + j], b = g[j * 9 + c]
        if a != 0 { used |= bit(a) }
        if b != 0 { used |= bit(b) }
    }
    for j in cells[2][box(i)] { if g[j] != 0 { used |= bit(g[j]) } }
    return full & ~used
}
enum Action {
    case fill(Fact)
    case eliminate([Fact])
}
func elim(_ a: [Fact]) -> Action? { a.isEmpty ? nil : .eliminate(a) }
func addMask(_ a: inout [Fact], _ i: Int, _ m: Mask) {
    for d in 1...9 { if m & bit(d) != 0 { a.append((i,d)) } }
}
func naked(_ b: Board) -> Action? {
    for i in 0..<81 where b.g[i] == 0 {
        let m = b.m[i]
        if m != 0 && m & (m - 1) == 0 { return .fill((i,32 - m.leadingZeroBitCount)) }
    }
    return nil
}
func present(_ b: Board, _ t: Int, _ u: Int) -> [Bool] {
    var p = [Bool](repeating: false, count: 10)
    for i in cells[t][u] { if b.g[i] != 0 { p[b.g[i]] = true } }
    return p
}
func hidden(_ b: Board) -> Action? {
    for t in 0..<3 { for u in 0..<9 {
        let p = present(b,t,u)
        for d in 1...9 where !p[d] {
            var n = 0, spot = -1
            let m = bit(d)
            for i in cells[t][u] where b.g[i] == 0 && b.m[i] & m != 0 {
                n += 1
                if n > 1 { break }
                spot = i
            }
            if n == 1 { return .fill((spot,d)) }
        }
    }}
    return nil
}
func locked(_ b: Board) -> Action? {
    for u in 0..<9 { for d in 1...9 {
        let m = bit(d)
        var n = 0, row = -1, col = -1
        var sameRow = true, sameCol = true
        for i in cells[2][u] where b.g[i] == 0 && b.m[i] & m != 0 {
            if n == 0 { row = i / 9; col = i % 9 }
            else { if row != i / 9 { sameRow = false }; if col != i % 9 { sameCol = false } }
            n += 1
        }
        if n < 2 { continue }
        if sameRow {
            var a = [Fact]()
            for i in cells[0][row] where box(i) != u && b.g[i] == 0 && b.m[i] & m != 0 { a.append((i,d)) }
            if !a.isEmpty { return .eliminate(a) }
        }
        if sameCol {
            var a = [Fact]()
            for i in cells[1][col] where box(i) != u && b.g[i] == 0 && b.m[i] & m != 0 { a.append((i,d)) }
            if !a.isEmpty { return .eliminate(a) }
        }
    }}
    for t in 0..<2 { for u in 0..<9 { for d in 1...9 {
        let m = bit(d); var n = 0, bc = -1; var same = true
        for i in cells[t][u] where b.g[i] == 0 && b.m[i] & m != 0 {
            if n == 0 { bc = box(i) }
            else if bc != box(i) { same = false }
            n += 1
        }
        if n >= 2 && same {
            var a = [Fact]()
            for i in cells[2][bc] where unitIdx(t,i) != u && b.g[i] == 0 && b.m[i] & m != 0 { a.append((i,d)) }
            if !a.isEmpty { return .eliminate(a) }
        }
    }}}
    return nil
}
func combinations(_ n: Int, _ k: Int) -> [[Int]] {
    var result = [[Int]](), chosen = [Int]()
    func rec(_ start: Int) {
        if chosen.count == k { result.append(chosen); return }
        for i in start..<n {
            chosen.append(i); rec(i + 1); chosen.removeLast()
        }
    }
    rec(0); return result
}
func nakedSubset(_ b: Board, _ k: Int) -> Action? {
    for t in 0..<3 { for u in 0..<9 {
        var eligible = [Int]()
        for i in cells[t][u] where b.g[i] == 0 {
            let z = count(b.m[i]); if z >= 2 && z <= k { eligible.append(i) }
        }
        if eligible.count < k { continue }
        for combo in combinations(eligible.count,k) {
            var union: Mask = 0; var selected = [Int]()
            for j in combo { let i = eligible[j]; selected.append(i); union |= b.m[i] }
            if count(union) != k { continue }
            var a = [Fact]()
            for i in cells[t][u] where b.g[i] == 0 && !selected.contains(i) { addMask(&a,i,b.m[i] & union) }
            if !a.isEmpty { return .eliminate(a) }
        }
    }}
    return nil
}
func hiddenSubset(_ b: Board, _ k: Int) -> Action? {
    for t in 0..<3 { for u in 0..<9 {
        let p = present(b,t,u)
        var eligible = [Int](), pos = [[Int]](repeating: [], count: 10)
        for d in 1...9 where !p[d] {
            for i in cells[t][u] where b.g[i] == 0 && b.m[i] & bit(d) != 0 { pos[d].append(i) }
            if pos[d].count >= 2 && pos[d].count <= k { eligible.append(d) }
        }
        if eligible.count < k { continue }
        for combo in combinations(eligible.count,k) {
            var seen = [Bool](repeating:false,count:81), ordered = [Int](); var dm: Mask = 0
            for j in combo {
                let d = eligible[j]; dm |= bit(d)
                for i in pos[d] where !seen[i] { seen[i] = true; ordered.append(i) }
            }
            if ordered.count != k { continue }
            var a = [Fact]()
            for i in ordered { addMask(&a,i,b.m[i] & ~dm) }
            if !a.isEmpty { return .eliminate(a) }
        }
    }}
    return nil
}
func fish(_ b: Board, _ k: Int) -> Action? {
    for d in 1...9 { for t in 0..<2 {
        let m = bit(d)
        var eligible = [Int](), pos = [[Int]](repeating: [], count: 9)
        for u in 0..<9 {
            for i in cells[t][u] where b.g[i] == 0 && b.m[i] & m != 0 { pos[u].append(i) }
            if pos[u].count >= 2 && pos[u].count <= k { eligible.append(u) }
        }
        if eligible.count < k { continue }
        for combo in combinations(eligible.count,k) {
            var base = [Bool](repeating:false,count:9), cover = [Bool](repeating:false,count:9), order = [Int]()
            for j in combo {
                let u = eligible[j]; base[u] = true
                for i in pos[u] {
                    let v = unitIdx(1-t,i)
                    if !cover[v] { cover[v] = true; order.append(v) }
                }
            }
            if order.count != k { continue }
            var a = [Fact]()
            for v in order { for i in cells[1-t][v] where !base[unitIdx(t,i)] && b.g[i] == 0 && b.m[i] & m != 0 { a.append((i,d)) } }
            if !a.isEmpty { return .eliminate(a) }
        }
    }}
    return nil
}
struct Prop {
    var b: Board
    var unit = [Mask](repeating:0,count:270)
    var placed = [Mask](repeating:0,count:27)
    var trueFact = [Bool](repeating:false,count:729)
    var falseFact = [Bool](repeating:false,count:729)
    var touchedCell = [Bool](repeating:true,count:81)
    var touchedTriple = [Bool](repeating:true,count:243)
    init(_ base: Board, _ i: Int, _ d: Int) {
        b = Board(g:base.g,m:[Mask](repeating:0,count:81))
        b.g[i] = d; trueFact[i*9+d-1] = true
        for i in 0..<81 where b.g[i] != 0 {
            for t in 0..<3 { placed[t*9+unitIdx(t,i)] |= bit(b.g[i]) }
        }
        for i in 0..<81 where b.g[i] == 0 {
            b.m[i] = rawMask(b.g,i) & base.m[i]
        }
        for i in 0..<81 { for d in 1...9 where b.m[i] & bit(d) != 0 {
            for t in 0..<3 { unit[t*90+unitIdx(t,i)*10+d] |= 1 << position(t,i) }
        }}
    }
    mutating func clearUnit(_ i: Int, _ d: Int) {
        for t in 0..<3 {
            let u = unitIdx(t,i), p: Mask = 1 << position(t,i), j = t*90+u*10+d
            if unit[j] & p != 0 {
                unit[j] &= ~p; touchedTriple[(d-1)*27+t*9+u] = true
            }
        }
    }
    mutating func clearCandidate(_ i: Int, _ d: Int) {
        if b.m[i] & bit(d) == 0 { return }
        b.m[i] &= ~bit(d); touchedCell[i] = true; clearUnit(i,d)
    }
    mutating func markTrue(_ i: Int, _ d: Int) -> Bool {
        let f = i*9+d-1
        if trueFact[f] { return true }
        if falseFact[f] { return false }
        if b.g[i] != 0 { return b.g[i] == d }
        if b.m[i] & bit(d) == 0 { return false }
        trueFact[f] = true
        let old = b.m[i]
        for j in 1...9 where old & bit(j) != 0 { clearUnit(i,j) }
        b.m[i] = 0; b.g[i] = d
        for t in 0..<3 { placed[t*9+unitIdx(t,i)] |= bit(d) }
        for p in peers[i] where b.g[p] == 0 { clearCandidate(p,d) }
        return true
    }
    mutating func markFalse(_ i: Int, _ d: Int) -> Bool {
        let f = i*9+d-1
        if falseFact[f] { return true }
        if trueFact[f] { return false }
        if b.g[i] != 0 { return true }
        falseFact[f] = true; clearCandidate(i,d)
        return true
    }
    mutating func contradiction() -> Bool {
        for i in 0..<81 where touchedCell[i] && b.g[i] == 0 && b.m[i] == 0 { return true }
        for z in 0..<243 where touchedTriple[z] {
            let d = z/27+1, t = z%27/9, u = z%9
            if unit[t*90+u*10+d] == 0 && placed[t*9+u] & bit(d) == 0 { return true }
        }
        for i in touchedCell.indices { touchedCell[i] = false }
        for i in touchedTriple.indices { touchedTriple[i] = false }
        return false
    }
}
func propagate(_ base: Board, _ i: Int, _ d: Int, _ dynamic: Bool, _ calls: inout Int) -> Bool {
    calls += 1; if calls > limit { return false }
    if base.g[i] != 0 { return base.g[i] != d }
    var s = Prop(base,i,d)
    for _ in 0..<200 {
        var a = naked(s.b) ?? hidden(s.b) ?? locked(s.b)
        if dynamic && a == nil {
            a = nakedSubset(s.b,2) ?? hiddenSubset(s.b,2) ?? nakedSubset(s.b,3) ?? hiddenSubset(s.b,3) ?? fish(s.b,2) ?? fish(s.b,3) ?? nested(s.b,&calls)
        }
        guard let action = a else { break }
        switch action {
        case .fill(let (i,d)):
            if !s.markTrue(i,d) { return true }
        case .eliminate(let ed):
            for (i,d) in ed { if !s.markFalse(i,d) { return true } }
        }
        if s.contradiction() { return true }
    }
    return false
}
func nested(_ b: Board, _ calls: inout Int) -> Action? {
    if calls > limit { return nil }
    var cand = [(Int,Int,Int)]()
    for i in 0..<81 where b.g[i] == 0 {
        let n = count(b.m[i]); for d in 1...9 where b.m[i] & bit(d) != 0 { cand.append((i,d,n)) }
    }
    cand.sort { a,b in a.2 != b.2 ? a.2 < b.2 : a.0 != b.0 ? a.0 < b.0 : a.1 < b.1 }
    for (i,d,_) in cand {
        if calls > limit { return nil }
        if propagate(b,i,d,false,&calls) { return .eliminate([(i,d)]) }
    }
    return nil
}
func dynamicNishio(_ b: Board) -> (Fact?,Int) {
    var calls = 0
    for i in 0..<81 where b.g[i] == 0 { for d in 1...9 where b.m[i] & bit(d) != 0 {
        if propagate(b,i,d,true,&calls) { return ((i,d),calls) }
    }}
    return (nil,calls)
}
struct Step {
    let kind: String
    let i: Int
    let d: Int
    let calls: Int
    let b: Board
}
func main() {
    var board = Board(g:puzzle.utf8.map{Int($0)-48},m:[Mask](repeating:0,count:81))
    for i in 0..<81 { board.m[i] = rawMask(board.g,i) }
    var steps = [Step](); var nc=0, peak=0, ne=0
    let start = DispatchTime.now().uptimeNanoseconds
    while !(0..<81).allSatisfy({board.g[$0] != 0 || count(board.m[$0]) == 1}) {
        let (f,calls) = dynamicNishio(board); nc += calls; peak = max(peak,calls)
        guard let (i,d) = f else { fatalError("stalled during elimination") }
        precondition(board.m[i] & bit(d) != 0)
        board.m[i] &= ~bit(d); ne += 1
        steps.append(Step(kind:"E",i:i,d:d,calls:calls,b:board))
    }
    while case .fill(let (i,d))? = naked(board) {
        board.g[i] = d
        for j in 0..<81 { board.m[j] &= rawMask(board.g,j) }
        steps.append(Step(kind:"F",i:i,d:d,calls:0,b:board))
    }
    let elapsed = Double(DispatchTime.now().uptimeNanoseconds - start) / 1e9
    let result = board.g.map(String.init).joined()
    let summary = "seconds=\(elapsed) eliminations=\(ne) fills=\(steps.count-ne) calls=\(nc) peak=\(peak) final=\(result)\n"
    fputs(summary,stderr)
    for (j,s) in steps.enumerated() {
        let g=s.b.g.map(String.init).joined(), m=s.b.m.map(String.init).joined(separator:",")
        print("\(j+1)\t\(s.kind)\t\(s.i)\t\(s.d)\t\(s.calls)\t\(g)\t\(m)")
    }
}
main()
