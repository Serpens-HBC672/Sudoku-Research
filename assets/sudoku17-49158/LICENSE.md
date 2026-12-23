# 17-clue Sudoku collection (49,158 puzzles)

## Attribution and licensing

The original collection of 49,151 17-clue Sudoku puzzles was compiled by
**Gordon Royle, The University of Western Australia**. The original collection
is licensed under the [Creative Commons Attribution 2.5 Generic license
(CC BY 2.5)](https://creativecommons.org/licenses/by/2.5/).
[Full legal code](https://creativecommons.org/licenses/by/2.5/legalcode).

The original project was [Minimum Sudoku](http://staffhome.ecm.uwa.edu.au/~00013890/sudokumin.php)
([archived source](https://web.archive.org/web/20131019184812if_/http://school.maths.uwa.edu.au/~gordon/sudokumin.php)).
The original attribution and license statement is also preserved in the
[MetaSudoku source acknowledgments](https://github.com/Quuxplusone/MetaSudoku).

The expanded corpus contains seven additional puzzles identified by the Sudoku
research community. Credit is due to the contributors who completed the
collection, including champagne and blue. No separate license declaration for
those seven additions has been verified; the original CC BY 2.5 attribution
is not a claim that Royle authored or licensed those later additions.

## Source and extraction

This is the 49,158-puzzle collection from
[Tdoku commit af426180](https://github.com/t-dillon/tdoku/tree/af426180dc53aef89b82868e7b3fdfcf42165654),
formerly stored as `data/puzzles2_17_clue` inside
[`assets/tdoku/data.zip`](../tdoku/README.md).
The Tdoku file's provenance header identified:

- Original 49,151 puzzles: Gordon Royle's Minimum Sudoku collection.
- Updated 49,157 puzzles: [dobrichev's Sudoku Puzzle Collections](https://sites.google.com/site/dobrichev/sudoku-puzzle-collections).
- Puzzle 49,158: [Enjoy Sudoku Players Forum, post #282968](https://forum.enjoysudoku.com/scan-solution-grids-for-17-clues-as-of-blue-t34012-90.html#p282968).

Only the four provenance-header lines were moved into this notice and the CRLF
line endings normalized to LF. Puzzle strings, order, and dot notation are
unchanged. `puzzles.txt` contains exactly 49,158 lines, one 81-character puzzle
per line. See the [upstream benchmark notes](https://github.com/t-dillon/tdoku/blob/af426180dc53aef89b82868e7b3fdfcf42165654/benchmarks/README.md)
for the collection's research background.

This third-party dataset retains its upstream rights and attribution; the
repository's PolyForm Noncommercial license does not impose additional
restrictions on material licensed under CC BY 2.5.
