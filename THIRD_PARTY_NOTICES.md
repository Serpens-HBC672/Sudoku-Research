# Third-party notices and research references

This document distinguishes the license of this project's own work from the licenses and attribution of upstream material. See the root [LICENSE](LICENSE) for Sudoku-Research's PolyForm Noncommercial License 1.0.0 and its existing copyright notice. This document does not change it, remove any upstream copyright, or relicense upstream material.

## Sudoku Studio — Kyouyama Kazusa

- Project: [kyoyama-kazusa/Sudoku](https://github.com/kyoyama-kazusa/Sudoku).
- Upstream source reference: [af01a1a7c35649b0e4a439d3be735c113ea20fd4](https://github.com/kyoyama-kazusa/Sudoku/tree/af01a1a7c35649b0e4a439d3be735c113ea20fd4).
- Copyright: Copyright (c) 2019-2026 Kyouyama Kazusa (Kazusa).
- Code license: MIT; [original upstream LICENSE-CODE.txt](https://github.com/kyoyama-kazusa/Sudoku/blob/af01a1a7c35649b0e4a439d3be735c113ea20fd4/LICENSE-CODE.txt), reproduced unmodified in [licenses/Sudoku-Studio-MIT.txt](licenses/Sudoku-Studio-MIT.txt).

Sudoku Studio is a major upstream reference for the advanced and rare technique catalogue, their C# searchers, candidate-state tests, and the Rust adaptations incorporated into the current native registry. Applicable MIT notices must be retained for portions adapted from that code, including when distributed in binary form. An individual technique's source and scope should be documented where its migration is recorded. The upstream MIT permission is not narrowed by the project's own license; this notice concerns MIT-licensed code, not other upstream materials with separate terms.

The comparative study is documented in [SUDOKU-SOLVER-RESEARCH.md](SUDOKU-SOLVER-RESEARCH.md). Reproducible findings have also been reported upstream in [#824](https://github.com/kyoyama-kazusa/Sudoku/issues/824), [#825](https://github.com/kyoyama-kazusa/Sudoku/issues/825), [#826](https://github.com/kyoyama-kazusa/Sudoku/issues/826), and [#827](https://github.com/kyoyama-kazusa/Sudoku/issues/827).

## HoDoKu — Bernhard Hobiger and subsequent maintainers

- Original project and technique reference: [HoDoKu](https://hodoku.sourceforge.net/en/index.php), copyright (c) 2008-2012 Bernhard Hobiger.
- Maintained source reference: [PseudoFish/Hodoku at c37fe90bf1da7a95485d8f32a79060fa27dae47b](https://github.com/PseudoFish/Hodoku/tree/c37fe90bf1da7a95485d8f32a79060fa27dae47b).
- The referenced [Options.java](https://github.com/PseudoFish/Hodoku/blob/c37fe90bf1da7a95485d8f32a79060fa27dae47b/src/sudoku/Options.java) bears copyright (c) 2019-20 PseudoFish and (c) 2008-12 Bernhard Hobiger, and specifies GPL-3.0-or-later.
- The upstream [COPYING](https://github.com/PseudoFish/Hodoku/blob/c37fe90bf1da7a95485d8f32a79060fa27dae47b/COPYING) is reproduced unmodified in [licenses/HoDoKu-GPL-3.0.txt](licenses/HoDoKu-GPL-3.0.txt).
- HoDoKu's technique explanations and default StepConfig scores are research and scoring references; see [NATIVE.md](NATIVE.md#rust-技巧目录). The scores used by Sudoku-Research are its own implementation and are not represented as the output of the HoDoKu application. The original website separately states that its content is under the GNU FDL 1.3.

The included HoDoKu license records the upstream terms; it is not a blanket grant to copy GPL-covered Java code under this project's noncommercial license. Any proposed reuse of GPL-covered expression or other protected material requires a separate compatibility and provenance review. This notice does not claim that reference use and source-code adaptation are legally or technically equivalent.

## Existing third-party materials

- Tdoku: [t-dillon/tdoku at af426180dc53aef89b82868e7b3fdfcf42165654](https://github.com/t-dillon/tdoku/tree/af426180dc53aef89b82868e7b3fdfcf42165654), copyright (c) 2019 Tom Dillon, BSD 2-Clause. The [Rust adaptation](native/core/src/tdoku.rs) retains the source notice; see the original [repository license copy](assets/tdoku/LICENSE) and the [Android license text](app/src/main/res/raw/tdoku_license.txt). This exact-solver backend is separate from the logical technique registry.
- Gordon Royle's 17-clue collection and subsequent additions: [dataset attribution and license notes](assets/sudoku17-49158/LICENSE.md). The [1,000 legacy seed puzzles](native/core/src/seeds17.txt) are used by custom generation; the 49,158-puzzle dataset is retained separately for research.

These existing notices remain in effect. The above list is a focused record of the acknowledged third-party sources and does not replace dependency-specific notices.
