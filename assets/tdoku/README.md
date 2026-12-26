# Tdoku benchmark datasets

The numbers and names follow [Tdoku af42618](https://github.com/t-dillon/tdoku/blob/af426180dc53aef89b82868e7b3fdfcf42165654/benchmarks/README.md#datasets).
See those notes and the original file headers for sources. [LICENSE](LICENSE)
is Tdoku's license. Individual collections retain their own attribution and terms.
Set 2 remains in its [existing location](../sudoku17-49158/LICENSE.md) with its
own CC BY 2.5 notice.

| Set | 中文说明 | Records | Clues | Intended use |
| --- | --- | ---: | ---: | --- |
| [puzzles0_kaggle (Easy)](data/puzzles0_kaggle%20%28Easy%29) | 简单题 | 100,000 | 29–37 | Easy throughput baseline. Singles suffice for every puzzle. |
| [puzzles1_unbiased (Minimal Puzzles)](data/puzzles1_unbiased%20%28Minimal%20Puzzles%29/) | 极小数独（删去任一线索即失去唯一解） | 1,000,000 | 21–31 | Minimal puzzles sampled to reduce bias within each clue count. Useful for distribution studies. |
| [puzzles2_17_clue](../sudoku17-49158/puzzles.txt) | 17 线索题（独立存放） | 49,158 | 17 | Minimum clue count for unique solutions. Difficulty varies. |
| [puzzles3_magictour_top1465 (Classic Hard)](data/puzzles3_magictour_top1465%20%28Classic%20Hard%29) | 经典困难题 | 1,465 | 17–28 | Classic moderately hard regression set. |
| [puzzles4_forum_hardest_1905 (Extreme)](data/puzzles4_forum_hardest_1905%20%28Extreme%29/) | 极端困难题 | 2,135,371 | 20–37 | May 2019 forum collection, generally above 10 on Sudoku Explainer's scale. |
| [puzzles5_forum_hardest_1905_11+ (SE 11+)](data/puzzles5_forum_hardest_1905_11+%20%28SE%2011+%29) | SE 超过 11 分的精选题 | 48,766 | 20–37 | Upstream selection from set 4 rated above 11 by Sudoku Explainer. |
| [puzzles6_forum_hardest_1106 (Hard Backtracking)](data/puzzles6_forum_hardest_1106%20%28Hard%20Backtracking%29) | 回溯难题 | 375 | 20–24 | June 2011 forum collection for difficult backtracking cases. The file contains 375 puzzles despite the upstream count of 376. |
| [puzzles7_serg_benchmark (Multiple Solutions)](data/puzzles7_serg_benchmark%20%28Multiple%20Solutions%29) | 多解题 | 10,000 | 34–35 | Multiple-solution detection. Every row has multiple solutions. |
| [puzzles8_gen_puzzles (Raw Generator Output)](data/puzzles8_gen_puzzles%20%28Raw%20Generator%20Output%29) | 生成器原始输出（未按难度筛选） | 500,000 | 17–69 | Raw generator output for validity and solution counting. |

The difficulty labels for sets 4 and 5 come from upstream. They are independent
of this project's ratings. Counting solutions up to two with the native Tdoku
backend found one solution per row in sets 0–6. Set 8 contains 255,277 rows
with conflicting givens, 231,174 other unsatisfiable rows, 12,786 with multiple
solutions and 763 with one solution (591 distinct). Keep sets 7 and 8 out of
ordinary single-solution play.

## Overlap

Across all nine sets, 3,845,135 rows represent 3,796,001 distinct grids.
Sets 0–6 alone yield 3,286,179 distinct single-solution puzzles. Compare the
81 cells in order, treating zero and dot as blanks. Digit relabeling, reflection,
transposition and other symmetries are not folded together.

| Pair | Shared grids | Share of the smaller set |
| --- | ---: | ---: |
| 4 and 5 | 48,766 | 100% |
| 4 and 6 | 190 | 50.67% |
| 5 and 6 | 131 | 34.93% |

All other pairs are disjoint. The 131 also belong to set 4, so set 6 adds
185 grids beyond set 4. Only sets 7 and 8 contain repeated rows, with 6 and
172 extra occurrences respectively. Preserve the original order and repeats
for benchmark runs. For a combined puzzle pool, keep one grid with multiple
source labels.

## Reading and verification

Sets 1 and 4 are split at line boundaries to fit Git hosting limits. Read
`part-*` in filename order without inserting separators. For example, from
this directory run `cat 'data/puzzles4_forum_hardest_1905 (Extreme)'/part-*` to stream
the original file. Skip blank lines and lines starting with `#` when parsing.

Run `python3 verify.py` to check [SHA-256 digests](SHA256SUMS) of the complete
streams and recompute exact overlaps. This check does not solve puzzles.
Set 2 uses the existing normalized text. The other eight streams preserve
every byte of the [former eight-set archive](https://github.com/Serpens-HBC672/Sudoku-Research/blob/220eb650bc7927c724ab4254e8ebfec39f0e9d17/assets/tdoku/data.zip).
The [original nine-set archive](https://github.com/Serpens-HBC672/Sudoku-Research/blob/d4428a389349f5a149695d65f0c4ff633b613ef5/assets/tdoku/data.zip)
also remains in Git history.
