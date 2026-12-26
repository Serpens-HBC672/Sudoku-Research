// Port of the archived Sudoku-Research Dynamic Nishio propagation path.
// Baseline: 1338524a448dc6d6a3b6d662061b262bb806572e
// Only the propagation techniques present in that path are implemented.
// Candidate and positional masks are uint32, lower 9 bits active.
package main

import (
	"bufio"
	"encoding/json"
	"flag"
	"fmt"
	"math/bits"
	"os"
	"runtime"
	"sort"
	"time"
)

const full uint32 = 511
const budgetLimit = 6790
const puzzle = "000000012000000003002300400001800005060070800000009000008500000900040500470006000"

type Grid [81]int
type Masks [81]uint32
type Fact struct{ cell, digit int }
type Finding struct {
	fill    bool
	actions []Fact
}
type State struct {
	grid                           Grid
	masks                          Masks
	unit                           [3][9][10]uint32
	placed                         [3][9]uint32
	trueSet, falseSet              [729]bool
	touchedCells                   [81]bool
	touchedTriples                 [243]bool
	touchCellList, touchTripleList []int
}
type Budget struct{ calls int }

var units [3][9][9]int
var peers [81][]int

func bit(d int) uint32 { return uint32(1) << (d - 1) }
func countBits(m uint32) int {
	n := 0
	for m != 0 {
		n += int(m & 1)
		m >>= 1
	}
	return n
}
func box(i int) int { return i/27*3 + (i%9)/3 }
func init() {
	for r := 0; r < 9; r++ {
		for c := 0; c < 9; c++ {
			i := r*9 + c
			units[0][r][c] = i
			units[1][c][r] = i
			units[2][box(i)][(r%3)*3+c%3] = i
		}
	}
	for i := 0; i < 81; i++ {
		var seen [81]bool
		seen[i] = true
		for _, u := range [3][9]int{units[0][i/9], units[1][i%9], units[2][box(i)]} {
			for _, j := range u {
				if !seen[j] {
					seen[j] = true
					peers[i] = append(peers[i], j)
				}
			}
		}
	}
}
func rawMask(g *Grid, i int) uint32 {
	if g[i] != 0 {
		return 0
	}
	r, c := i/9, i%9
	var used uint32
	for j := 0; j < 9; j++ {
		if d := g[r*9+j]; d != 0 {
			used |= bit(d)
		}
		if d := g[j*9+c]; d != 0 {
			used |= bit(d)
		}
	}
	for _, j := range units[2][box(i)] {
		if d := g[j]; d != 0 {
			used |= bit(d)
		}
	}
	return full &^ used
}
func singleton(i, d int) *Finding { return &Finding{true, []Fact{{i, d}}} }
func erase(actions []Fact) *Finding {
	if len(actions) == 0 {
		return nil
	}
	return &Finding{false, actions}
}
func appendDigits(actions []Fact, i int, m uint32) []Fact {
	for d := 1; d <= 9; d++ {
		if m&bit(d) != 0 {
			actions = append(actions, Fact{i, d})
		}
	}
	return actions
}
func nakedSingle(g *Grid, m *Masks) *Finding {
	for i := 0; i < 81; i++ {
		if g[i] == 0 && m[i] != 0 && m[i]&(m[i]-1) == 0 {
			return singleton(i, bits.Len32(m[i]))
		}
	}
	return nil
}
func hiddenSingle(g *Grid, m *Masks) *Finding {
	for ut := 0; ut < 3; ut++ {
		for u := 0; u < 9; u++ {
			cells := units[ut][u]
			var present [10]bool
			for _, i := range cells {
				if g[i] != 0 {
					present[g[i]] = true
				}
			}
			for d := 1; d <= 9; d++ {
				if present[d] {
					continue
				}
				n, spot := 0, -1
				for _, i := range cells {
					if g[i] == 0 && m[i]&bit(d) != 0 {
						n++
						if n > 1 {
							break
						}
						spot = i
					}
				}
				if n == 1 {
					return singleton(spot, d)
				}
			}
		}
	}
	return nil
}
func locked(g *Grid, m *Masks) *Finding {
	for b := 0; b < 9; b++ {
		for d := 1; d <= 9; d++ {
			digitBit := bit(d)
			var spots []int
			for _, i := range units[2][b] {
				if g[i] == 0 && m[i]&digitBit != 0 {
					spots = append(spots, i)
				}
			}
			if len(spots) < 2 {
				continue
			}
			row, col := spots[0]/9, spots[0]%9
			sameRow, sameCol := true, true
			for _, i := range spots {
				if i/9 != row {
					sameRow = false
				}
				if i%9 != col {
					sameCol = false
				}
			}
			if sameRow {
				var actions []Fact
				for _, i := range units[0][row] {
					if box(i) != b && g[i] == 0 && m[i]&digitBit != 0 {
						actions = append(actions, Fact{i, d})
					}
				}
				if f := erase(actions); f != nil {
					return f
				}
			}
			if sameCol {
				var actions []Fact
				for _, i := range units[1][col] {
					if box(i) != b && g[i] == 0 && m[i]&digitBit != 0 {
						actions = append(actions, Fact{i, d})
					}
				}
				if f := erase(actions); f != nil {
					return f
				}
			}
		}
	}
	for ut := 0; ut < 2; ut++ {
		for u := 0; u < 9; u++ {
			for d := 1; d <= 9; d++ {
				digitBit := bit(d)
				var spots []int
				for _, i := range units[ut][u] {
					if g[i] == 0 && m[i]&digitBit != 0 {
						spots = append(spots, i)
					}
				}
				if len(spots) < 2 {
					continue
				}
				b := box(spots[0])
				same := true
				for _, i := range spots {
					if box(i) != b {
						same = false
						break
					}
				}
				if !same {
					continue
				}
				var actions []Fact
				for _, i := range units[2][b] {
					inLine := ut == 0 && i/9 == u || ut == 1 && i%9 == u
					if !inLine && g[i] == 0 && m[i]&digitBit != 0 {
						actions = append(actions, Fact{i, d})
					}
				}
				if f := erase(actions); f != nil {
					return f
				}
			}
		}
	}
	return nil
}

// Materialize combinations in the same lexicographic recursion order as JS.
func combinations(a []int, k int) [][]int {
	var out [][]int
	chosen := make([]int, 0, k)
	var rec func(int)
	rec = func(start int) {
		if len(chosen) == k {
			out = append(out, append([]int(nil), chosen...))
			return
		}
		for i := start; i < len(a); i++ {
			chosen = append(chosen, a[i])
			rec(i + 1)
			chosen = chosen[:len(chosen)-1]
		}
	}
	rec(0)
	return out
}
func nakedSubset(g *Grid, m *Masks, k int) *Finding {
	for ut := 0; ut < 3; ut++ {
		for u := 0; u < 9; u++ {
			var eligible []int
			for _, i := range units[ut][u] {
				if g[i] == 0 {
					n := countBits(m[i])
					if n >= 2 && n <= k {
						eligible = append(eligible, i)
					}
				}
			}
			if len(eligible) < k {
				continue
			}
			for _, combo := range combinations(eligible, k) {
				var union uint32
				for _, i := range combo {
					union |= m[i]
				}
				if countBits(union) != k {
					continue
				}
				var members [81]bool
				for _, i := range combo {
					members[i] = true
				}
				var actions []Fact
				for _, i := range units[ut][u] {
					if !members[i] && g[i] == 0 {
						actions = appendDigits(actions, i, m[i]&union)
					}
				}
				if f := erase(actions); f != nil {
					return f
				}
			}
		}
	}
	return nil
}
func hiddenSubset(g *Grid, m *Masks, k int) *Finding {
	for ut := 0; ut < 3; ut++ {
		for u := 0; u < 9; u++ {
			var present [10]bool
			for _, i := range units[ut][u] {
				if g[i] != 0 {
					present[g[i]] = true
				}
			}
			var positions [10][]int
			var eligible []int
			for d := 1; d <= 9; d++ {
				if present[d] {
					continue
				}
				for _, i := range units[ut][u] {
					if g[i] == 0 && m[i]&bit(d) != 0 {
						positions[d] = append(positions[d], i)
					}
				}
				if n := len(positions[d]); n >= 2 && n <= k {
					eligible = append(eligible, d)
				}
			}
			if len(eligible) < k {
				continue
			}
			for _, combo := range combinations(eligible, k) {
				var seen [81]bool
				var cellOrder []int
				var digitMask uint32
				for _, d := range combo {
					digitMask |= bit(d)
					for _, i := range positions[d] {
						if !seen[i] {
							seen[i] = true
							cellOrder = append(cellOrder, i)
						}
					}
				}
				if len(cellOrder) != k {
					continue
				}
				var actions []Fact
				for _, i := range cellOrder {
					actions = appendDigits(actions, i, m[i]&^digitMask)
				}
				if f := erase(actions); f != nil {
					return f
				}
			}
		}
	}
	return nil
}
func fish(g *Grid, m *Masks, k int) *Finding {
	for d := 1; d <= 9; d++ {
		for bt := 0; bt < 2; bt++ {
			var positions [9][]int
			var eligible []int
			for u := 0; u < 9; u++ {
				for _, i := range units[bt][u] {
					if g[i] == 0 && m[i]&bit(d) != 0 {
						positions[u] = append(positions[u], i)
					}
				}
				if n := len(positions[u]); n >= 2 && n <= k {
					eligible = append(eligible, u)
				}
			}
			if len(eligible) < k {
				continue
			}
			for _, combo := range combinations(eligible, k) {
				var seen [9]bool
				var coverOrder []int
				for _, u := range combo {
					for _, i := range positions[u] {
						cover := i % 9
						if bt == 1 {
							cover = i / 9
						}
						if !seen[cover] {
							seen[cover] = true
							coverOrder = append(coverOrder, cover)
						}
					}
				}
				if len(coverOrder) != k {
					continue
				}
				var base [9]bool
				for _, u := range combo {
					base[u] = true
				}
				var actions []Fact
				for _, cover := range coverOrder {
					for _, i := range units[1-bt][cover] {
						u := i / 9
						if bt == 1 {
							u = i % 9
						}
						if !base[u] && g[i] == 0 && m[i]&bit(d) != 0 {
							actions = append(actions, Fact{i, d})
						}
					}
				}
				if f := erase(actions); f != nil {
					return f
				}
			}
		}
	}
	return nil
}
func (s *State) touchCell(i int) {
	if !s.touchedCells[i] {
		s.touchedCells[i] = true
		s.touchCellList = append(s.touchCellList, i)
	}
}
func (s *State) touchTriple(ut, u, d int) {
	key := (d-1)*27 + ut*9 + u
	if !s.touchedTriples[key] {
		s.touchedTriples[key] = true
		s.touchTripleList = append(s.touchTripleList, key)
	}
}
func (s *State) clearUnit(i, d int) {
	r, c := i/9, i%9
	b := box(i)
	pos := (r%3)*3 + c%3
	for ut, u := range [3]int{r, c, b} {
		p := [3]int{c, r, pos}[ut]
		b := uint32(1) << p
		if s.unit[ut][u][d]&b != 0 {
			s.unit[ut][u][d] &^= b
			s.touchTriple(ut, u, d)
		}
	}
}
func (s *State) clearCandidate(i, d int) {
	b := bit(d)
	if s.masks[i]&b == 0 {
		return
	}
	s.masks[i] &^= b
	s.touchCell(i)
	s.clearUnit(i, d)
}
func (s *State) placeDigit(i, d int) {
	old := s.masks[i]
	for dd := 1; dd <= 9; dd++ {
		if old&bit(dd) != 0 {
			s.clearUnit(i, dd)
		}
	}
	s.masks[i] = 0
	s.grid[i] = d
	for ut, u := range [3]int{i / 9, i % 9, box(i)} {
		s.placed[ut][u] |= bit(d)
	}
	for _, j := range peers[i] {
		if s.grid[j] == 0 {
			s.clearCandidate(j, d)
		}
	}
}
func (s *State) initMasks(base *Masks) {
	for i, d := range s.grid {
		if d != 0 {
			for ut, u := range [3]int{i / 9, i % 9, box(i)} {
				s.placed[ut][u] |= bit(d)
			}
		}
	}
	for i, d := range s.grid {
		if d == 0 {
			s.masks[i] = rawMask(&s.grid, i) & base[i]
		}
	}
	for i, m := range s.masks {
		r, c := i/9, i%9
		for d := 1; d <= 9; d++ {
			if m&bit(d) != 0 {
				s.unit[0][r][d] |= uint32(1) << c
				s.unit[1][c][d] |= uint32(1) << r
				s.unit[2][box(i)][d] |= uint32(1) << ((r%3)*3 + c%3)
			}
		}
	}
	for i := 0; i < 81; i++ {
		s.touchCell(i)
	}
	for d := 1; d <= 9; d++ {
		for ut := 0; ut < 3; ut++ {
			for u := 0; u < 9; u++ {
				s.touchTriple(ut, u, d)
			}
		}
	}
}
func (s *State) markTrue(i, d int) bool {
	key := i*9 + d - 1
	if s.trueSet[key] {
		return true
	}
	if s.falseSet[key] {
		return false
	}
	if s.grid[i] != 0 {
		return s.grid[i] == d
	}
	if s.masks[i]&bit(d) == 0 {
		return false
	}
	s.trueSet[key] = true
	s.placeDigit(i, d)
	return true
}
func (s *State) markFalse(i, d int) bool {
	key := i*9 + d - 1
	if s.falseSet[key] {
		return true
	}
	if s.trueSet[key] {
		return false
	}
	if s.grid[i] != 0 {
		return true
	}
	s.falseSet[key] = true
	s.clearCandidate(i, d)
	return true
}
func (s *State) contradiction() bool {
	sort.Ints(s.touchCellList)
	for _, i := range s.touchCellList {
		if s.grid[i] == 0 && s.masks[i] == 0 {
			return true
		}
	}
	sort.Ints(s.touchTripleList)
	for _, key := range s.touchTripleList {
		d := key/27 + 1
		ut := key % 27 / 9
		u := key % 9
		if s.unit[ut][u][d] == 0 && s.placed[ut][u]&bit(d) == 0 {
			return true
		}
	}
	for _, i := range s.touchCellList {
		s.touchedCells[i] = false
	}
	s.touchCellList = s.touchCellList[:0]
	for _, k := range s.touchTripleList {
		s.touchedTriples[k] = false
	}
	s.touchTripleList = s.touchTripleList[:0]
	return false
}

type Candidate struct{ cell, digit, n int }

func nested(g *Grid, m *Masks, b *Budget) *Finding {
	if b.calls > budgetLimit {
		return nil
	}
	var list []Candidate
	for i := 0; i < 81; i++ {
		if g[i] == 0 {
			n := countBits(m[i])
			for d := 1; d <= 9; d++ {
				if m[i]&bit(d) != 0 {
					list = append(list, Candidate{i, d, n})
				}
			}
		}
	}
	sort.SliceStable(list, func(i, j int) bool { return list[i].n < list[j].n })
	for _, c := range list {
		if b.calls > budgetLimit {
			return nil
		}
		if propagate(g, m, c.cell, c.digit, false, b) {
			return erase([]Fact{{c.cell, c.digit}})
		}
	}
	return nil
}
func next(g *Grid, m *Masks, dynamic bool, b *Budget) *Finding {
	if f := nakedSingle(g, m); f != nil {
		return f
	}
	if f := hiddenSingle(g, m); f != nil {
		return f
	}
	if f := locked(g, m); f != nil {
		return f
	}
	if !dynamic {
		return nil
	}
	if f := nakedSubset(g, m, 2); f != nil {
		return f
	}
	if f := hiddenSubset(g, m, 2); f != nil {
		return f
	}
	if f := nakedSubset(g, m, 3); f != nil {
		return f
	}
	if f := hiddenSubset(g, m, 3); f != nil {
		return f
	}
	if f := fish(g, m, 2); f != nil {
		return f
	}
	if f := fish(g, m, 3); f != nil {
		return f
	}
	return nested(g, m, b)
}

// Only true assumptions are needed by Nishio. Return contradiction, not proof UI.
func propagate(g *Grid, m *Masks, i, d int, dynamic bool, b *Budget) bool {
	b.calls++
	if b.calls > budgetLimit {
		return false
	}
	s := State{grid: *g}
	if s.grid[i] != 0 {
		if s.grid[i] != d {
			return true
		}
	} else {
		s.grid[i] = d
		s.trueSet[i*9+d-1] = true
	}
	s.initMasks(m)
	for guard := 0; guard < 200; guard++ {
		f := next(&s.grid, &s.masks, dynamic, b)
		if f == nil {
			break
		}
		for _, a := range f.actions {
			if f.fill {
				if !s.markTrue(a.cell, a.digit) {
					return true
				}
			} else if !s.markFalse(a.cell, a.digit) {
				return true
			}
		}
		if s.contradiction() {
			return true
		}
	}
	return false
}
func dynamicNishio(g *Grid, m *Masks, b *Budget) *Finding {
	for i := 0; i < 81; i++ {
		if g[i] == 0 {
			for d := 1; d <= 9; d++ {
				if m[i]&bit(d) != 0 {
					if propagate(g, m, i, d, true, b) {
						return erase([]Fact{{i, d}})
					}
				}
			}
		}
	}
	return nil
}

type Step struct {
	Step  int
	Kind  string
	Calls int
	Fact  Fact
	Grid  Grid
	Masks Masks
}
type Result struct {
	ElapsedMs                          float64
	Dynamic, Naked, Calls, Peak, Steps int
	Grid                               string
	Status                             string
}

func gridString(g Grid) string {
	var out [81]byte
	for i, d := range g {
		out[i] = byte(d) + '0'
	}
	return string(out[:])
}
func solve() (Result, []Step) {
	var g Grid
	var m Masks
	for i, ch := range puzzle {
		g[i] = int(ch - '0')
	}
	for i := range m {
		m[i] = rawMask(&g, i)
	}
	var trace []Step
	var result Result
	result.Status = "running"
	deferred := true
	start := time.Now()
	for s := 1; s <= 800; s++ {
		solved, allSingle := true, true
		for i, d := range g {
			if d == 0 {
				solved = false
				if countBits(m[i]) != 1 {
					allSingle = false
				}
			}
		}
		if solved {
			result.Status = "solved"
			break
		}
		if allSingle {
			deferred = false
		}
		var f *Finding
		var calls int
		if deferred {
			b := Budget{}
			f = dynamicNishio(&g, &m, &b)
			calls = b.calls
			result.Calls += calls
			if calls > result.Peak {
				result.Peak = calls
			}
			if f == nil {
				deferred = false
				calls = 0
				f = nakedSingle(&g, &m)
			}
		} else {
			f = nakedSingle(&g, &m)
		}
		if f == nil {
			result.Status = "stalled"
			break
		}
		a := f.actions[0]
		kind := "dynamic"
		if f.fill {
			if g[a.cell] != 0 || m[a.cell] != bit(a.digit) {
				panic("bad naked single")
			}
			g[a.cell] = a.digit
			for i := range m {
				m[i] &= rawMask(&g, i)
			}
			result.Naked++
			kind = "naked"
		} else {
			if g[a.cell] != 0 || m[a.cell]&bit(a.digit) == 0 {
				panic("bad elimination")
			}
			m[a.cell] &^= bit(a.digit)
			result.Dynamic++
		}
		trace = append(trace, Step{s, kind, calls, a, g, m})
	}
	result.ElapsedMs = float64(time.Since(start).Nanoseconds()) / 1e6
	result.Steps = len(trace)
	result.Grid = gridString(g)
	if result.Status == "running" {
		result.Status = "limit"
	}
	return result, trace
}
func writeTrace(path string, trace []Step) error {
	f, err := os.Create(path)
	if err != nil {
		return err
	}
	defer f.Close()
	w := bufio.NewWriter(f)
	defer w.Flush()
	for _, s := range trace {
		fmt.Fprintf(w, "%d\t%s\t%d\t%d\t%d\t%s\t", s.Step, s.Kind, s.Fact.cell, s.Fact.digit, s.Calls, gridString(s.Grid))
		for i, m := range s.Masks {
			if i != 0 {
				fmt.Fprint(w, ",")
			}
			fmt.Fprint(w, m)
		}
		fmt.Fprintln(w)
	}
	return nil
}
func main() {
	runtime.GOMAXPROCS(1)
	tracePath := flag.String("trace", "", "optional TSV trace output after timer")
	repeat := flag.Int("repeat", 1, "number of independent full puzzle solves")
	flag.Parse()
	if *repeat < 1 {
		panic("repeat must be positive")
	}
	for i := 0; i < *repeat; i++ {
		result, trace := solve()
		encoded, _ := json.Marshal(result)
		fmt.Println(string(encoded))
		if result.Status != "solved" {
			os.Exit(1)
		}
		if *tracePath != "" && i == 0 {
			if err := writeTrace(*tracePath, trace); err != nil {
				panic(err)
			}
		}
	}
}
