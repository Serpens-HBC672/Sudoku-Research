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
| [puzzles4_forum_hardest_1905 (Extreme)](data/puzzles4_forum_hardest_1905%20%28Extreme%29/) | 极端困难题 | 2,086,546 | 20–35 | May 2019 forum collection, generally above 10 on Sudoku Explainer's scale. |
| [puzzles5_forum_hardest_1905_11+ (SE 11+)](data/puzzles5_forum_hardest_1905_11+%20%28SE%2011+%29) | SE 超过 11 分的精选题 | 48,635 | 20–37 | Upstream selection from the original set 4 rated above 11 by Sudoku Explainer. |
| [puzzles6_forum_hardest_1106 (Hard Backtracking)](data/puzzles6_forum_hardest_1106%20%28Hard%20Backtracking%29) | 回溯难题 | 375 | 20–24 | June 2011 forum collection for difficult backtracking cases. The file contains 375 puzzles despite the upstream count of 376. |
| [puzzles7_serg_benchmark (Multiple Solutions)](data/puzzles7_serg_benchmark%20%28Multiple%20Solutions%29) | 多解题 | 9,994 | 34–35 | Multiple-solution detection. Every row has multiple solutions. |
| [puzzles8_gen_puzzles (Raw Generator Output)](data/puzzles8_gen_puzzles%20%28Raw%20Generator%20Output%29) | 生成器原始输出（未按难度筛选） | 499,828 | 17–69 | Raw generator output for validity and solution counting. |

The difficulty labels for sets 4 and 5 come from upstream. They are independent
of this project's ratings. Counting solutions up to two with the native Tdoku
backend found one solution per row in sets 0–6. Set 8 contains 255,277 rows
with conflicting givens, 231,174 other unsatisfiable rows, 12,786 with multiple
solutions and 591 with one solution. Keep sets 7 and 8 out of
ordinary single-solution play.

## Deduplication

All nine sets now contain 3,796,001 distinct grids with no repeats within or
between sets. Sets 0–6 contribute 3,286,179 single-solution puzzles. Compare
all 81 cells in order, treating zero and dot as blanks. Symmetries and digit
relabelings are not folded together.

For the [Hardest collections before deduplication](https://github.com/Serpens-HBC672/Sudoku-Research/tree/009e7cdb8d069afd7073e057449ac6af5fc9958a/assets/tdoku/data),
the smallest set takes priority. Keep the first owner in the order 6, 5, 4
and preserve the source order of retained rows.

| Set | Original | Removed | Retained |
| --- | ---: | ---: | ---: |
| 6 | 375 | 0 | 375 |
| 5 | 48,766 | 131 | 48,635 |
| 4 | 2,135,371 | 48,825 | 2,086,546 |

All 48,766 original set 5 grids appeared in set 4. Set 6 shared 190 grids
with set 4, including 131 in all three sets. The other 59 account for the
remaining removals from set 4. Comparing both unions against the linked
revision confirmed the same 2,135,556 distinct grids, with none lost or added.

Sets 7 and 8 retain the first occurrence of each grid in source order.
We removed 6 repeated rows from set 7 and 172 from set 8. To reproduce
benchmarks that count repeated inputs, use the [original 10,000 and 500,000 rows](https://github.com/Serpens-HBC672/Sudoku-Research/tree/86b524c5bcacf8e4a77c52baed7cdaf5772c244d/assets/tdoku/data).

## Reading and verification

Sets 1 and 4 are split at line boundaries to fit Git hosting limits. Read
`part-*` in filename order without inserting separators. For example, from
this directory run `cat 'data/puzzles4_forum_hardest_1905 (Extreme)'/part-*` to stream
the current set. Skip blank lines and lines starting with `#` when parsing.

Run `python3 verify.py` to check [SHA-256 digests](SHA256SUMS) of the complete
streams and recompute exact overlaps. This check does not solve puzzles.
Set 2 uses the existing normalized text. Sets 0, 1, 3 and 6 preserve
their original bytes from the [former eight-set archive](https://github.com/Serpens-HBC672/Sudoku-Research/blob/220eb650bc7927c724ab4254e8ebfec39f0e9d17/assets/tdoku/data.zip).
The [original nine-set archive](https://github.com/Serpens-HBC672/Sudoku-Research/blob/d4428a389349f5a149695d65f0c4ff633b613ef5/assets/tdoku/data.zip)
also remains in Git history.
