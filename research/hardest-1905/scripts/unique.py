"""Independent exact-cover check. No solver libraries or reference digits in search."""
import csv
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
COLUMNS = [0] * 324
ROWS = []
for cell in range(81):
    r, c = divmod(cell, 9)
    box = 3 * (r // 3) + c // 3
    for d in range(9):
        constraints = [cell, 81 + r*9+d, 162 + c*9+d, 243 + box*9+d]
        for col in constraints:
            COLUMNS[col] |= 1 << len(ROWS)
        ROWS.append(constraints)
COVER = [sum(1 << col for col in row) for row in ROWS]
CONFLICT = [COLUMNS[a] | COLUMNS[b] | COLUMNS[c] | COLUMNS[d] for a, b, c, d in ROWS]


def solve(puzzle):
    uncovered, available = (1 << 324)-1, (1 << 729)-1
    grid = list(puzzle)
    for i, d in enumerate(grid):
        if d != '0':
            row = i*9 + int(d)-1
            if not (available >> row) & 1:
                return []
            uncovered &= ~COVER[row]
            available &= ~CONFLICT[row]
    answers = []

    def search(cols, rows):
        if not cols:
            answers.append(''.join(grid))
            return
        scan, best = cols, 10
        while scan:
            bit = scan & -scan
            scan ^= bit
            opts = COLUMNS[bit.bit_length()-1] & rows
            size = opts.bit_count()
            if size < best:
                choices, best = opts, size
                if size <= 1:
                    break
        while choices and len(answers) < 2:
            bit = choices & -choices
            choices ^= bit
            row = bit.bit_length()-1
            grid[row//9] = str(row % 9 + 1)
            search(cols ^ COVER[row], rows & ~CONFLICT[row])
    search(uncovered, available)
    return answers


if __name__ == '__main__':
    puzzles = next((ROOT.parents[1]/'assets/tdoku/data').glob('puzzles5_*')).read_text().replace('.', '0').splitlines()
    with (ROOT/'data/studio.tsv').open() as f:
        cases = list(csv.DictReader(f, delimiter='\t'))
    for t in cases:
        if solve(puzzles[int(t['id'])-1]) != [t['unique_solution']]:
            raise ValueError(t['id'])
    print(f"Exactly one matching solution for each of {len(cases)} puzzles.")
