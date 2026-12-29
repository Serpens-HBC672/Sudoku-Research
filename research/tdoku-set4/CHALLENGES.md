# Three rescues and 3,987 unopened puzzles

[Study](RESEARCH.md) · [Step log](data/legacy.csv) · [Replay driver](scripts/legacy.mjs) · [The earlier #33 challenge](../puzzle-33/RESEARCH.md)

## Seven reveals, three different openings

Only three puzzles in the entire census needed seven Rust reveals. Studio completed all three. So did the archived **v3.23.3-rc.3 JavaScript application with its embedded WASM engine**.

| Set 4 ID | Rust steps before first reveal | HDK steps | Studio steps | WASM steps | Dynamic Nishio hits | WASM steps before stalling with that entry removed |
|---|---:|---:|---:|---:|---:|---:|
| 863443 | 1 | 0 | 75 | 88 | 3 | 3 |
| 1336083 | 4 | 3 | 62 | 129 | 7 | 5 |
| 1773319 | 2 | 2 | 76 | 95 | 8 | 3 |

On **#863443**, Studio opened with Mutant Senior Exocet. The web engine began with ordinary Nishio and then used Dynamic Nishio to eliminate 1, 2 and 4 from r1c3 in three separate steps. Removing Dynamic Nishio still allowed Dynamic Unary Chain to eliminate 1. The engine could reproduce part of the work and then stalled. This is why we reran the puzzle from the givens instead of simply counting labels.

On **#1336083**, Studio opened with Whip and used Junior Exocet Mirror Sync at step five. This is the only one of the three Studio traces touched by our [five-label screen](CORRECTNESS.md). The web engine spent its fifth step removing 3 from r1c1 with Dynamic Nishio. With that entry disabled it instead removed 6 from r1c5 via Dynamic Unary Chain and stopped.

On **#1773319**, two locked-candidate actions preceded the web engine's first Dynamic Nishio. Its last such action came at step 33. The rest of the 95-step solution illustrates why a long solve can turn on a few expensive deductions. Studio's first label was Claiming.

## What earned the credit?

We tested four configurations in fresh VM contexts per puzzle. All used the same bytes, initial candidates, ordering and disabled detailed chain rendering. The driver checks the embedded module digest, demands the WASM backend for every search, checks the search count and rejects any switch to the JS detail path.

| Run | Selection rule | Result |
|---|---|---|
| Stock | Archived default search with the Exocet solution filter | 3 solved, 0 vetoes |
| Blind | Default search without a solution argument or validator | 3 solved, identical 312 actions |
| Explicit | Same 53 entries supplied in order, without a validator | 3 solved, identical 312 actions |
| Ablated | Explicit order minus only dynamicNishioChain | 0 solved, all three stalled |

The integrated application normally uses a fast dispatcher for its default order. The explicit control checks that switching to the per-technique dispatcher did not itself change the outcome. We compare technique, action kind and ordered candidate changes. The [CSV](data/legacy.csv) stores the blind and ablated paths once. A change such as `r1c3=1` under `eliminate` means remove 1. Every change was checked against an independently derived unique answer after the search. The blind VM received only the puzzle and mode.

**Dynamic Nishio was decisive in this configuration.** Across these three records, the only difference between three completions and three ordinary stops was the availability of that one entry. Other dynamic chains remained enabled, including their internal propagation. This result identifies a dependence of this ordered engine. Another puzzle order, another technique or a different proof can still solve the same grid. Studio already demonstrated that alternatives exist.

### Two pattern overlay checks

Two of the three winning paths also used single-digit pattern overlay (POM). We rebuilt the candidate sets from the givens and logged actions, then independently enumerated every way to place the digit once in each row, column and box. On #1336083, step 44, none of the **13** legal templates for 2 contained r8c4. On #1773319, step 41, none of the **26** templates for 9 contained r6c2. These two deletions have direct local certificates. They establish no general guarantee for the retired implementation or for [multi-digit overlay](../puzzle-33/RESEARCH.md).

### What became of the “rogue technique”?

Our [earlier benchmark](../../DYNAMIC-NISHIO-BENCHMARK-RESEARCH.md) measured the work hidden inside dynamic propagation. The [#33 study](../puzzle-33/RESEARCH.md) showed how a nested contradiction can contain a real deduction. The three rescues strengthen the case for giving this method a precise specification.

The archived implementation tries candidate assumptions, propagates through configured techniques and permits nested contradiction checks. Its search budget is 6,790 propagation calls per dynamic finder invocation. The 18 accepted Dynamic Nishio actions are **18 displayed results**. They do not measure the number of hypothetical states considered. A timed-out or budget-exhausted branch supplies no contradiction.

For production use we would require a named list of allowed subrules, nesting depth, a deterministic budget, distinct exhaustion and contradiction results, and a certificate recording the assumption, each dependent step and the contradiction. A candidate action log can reproduce consequences. A reader also deserves to know how the engine derived them. The three wins justify further work on that contract. This study changes no native technique or propagation permission.

## A public challenge with a small first target

On 3,987 paired records Rust, both HoDoKu versions and Studio all stopped normally without making a single move. This set excludes timeouts, errors and vetoes. The puzzles have 22–26 givens, 190–246 initial candidates and zero to six bivalue cells. The medians are 24, 212 and one. In 844 cases there is no bivalue cell. These exact records may contain symmetric relatives. They do not establish 3,987 structurally independent obstacles.

**Start with #1978586.** It is the only member of this intersection that required six Rust reveals. It starts with 24 givens, 219 candidates and two bivalue cells.

```text
980700600
005090040
000008000
700000050
030002007
008070100
020003004
001080500
000400060
```

One independently checkable placement or deletion from the untouched opening meets the challenge. Give the coordinates, candidate premises and every inference, including subcases and nesting. If software helped, identify the version, search limits and any use of a known answer. A replayable proof is welcome even if a human would rarely find it. A full solution is optional.

To compare difficulty levels, try the first shared opening by ID in each Rust reveal stratum.

| Rust reveals after the opening | 1 | 2 | 3 | 4 | 5 | 6 |
|---|---:|---:|---:|---:|---:|---:|
| Example ID | 190863 | 190278 | 193800 | 189232 | 198466 | 1978586 |
| Number in intersection | 2,894 | 679 | 218 | 184 | 11 | 1 |

The supplementary draw provides a useful contrast. Its 3,129 shared opening stalls had a median of 211 candidates, while the 1,362 Studio successes had 220. Both had a median of one bivalue cell. Counting candidates alone would miss the relevant structure.

## Reproduce the test

Run from this directory with Node.js 24, Python 3.11+ and a C compiler. The [pinned commit](https://github.com/Serpens-HBC672/Sudoku-Research/tree/1338524a448dc6d6a3b6d662061b262bb806572e) immediately precedes removal of the web toolchain. The driver follows its [integration test](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/tests/application-integration.mjs). It loads the actual embedded application, verifies the HTML Git blob and embedded WASM SHA-256, and uses the original candidate tracker. The browser UI and worker are outside the test.

```sh
set -eu
tmp=$(mktemp -d)
base=https://raw.githubusercontent.com/Serpens-HBC672/Sudoku-Research/1338524a448dc6d6a3b6d662061b262bb806572e
curl -fsSL "$base/Sudoku%20v3.23.3-rc.3%20-%20WASM.html" -o "$tmp/app.html"
cc -O2 ../ss4-342/verify.c -o "$tmp/verify"
python3 scripts/cases.py --seven | "$tmp/verify" > "$tmp/solutions"
python3 scripts/cases.py --seven --answers "$tmp/solutions" > "$tmp/inputs"
node scripts/legacy.mjs "$tmp/app.html" < "$tmp/inputs" > "$tmp/legacy.csv"
diff -u data/legacy.csv "$tmp/legacy.csv"
python3 scripts/cases.py --seven | python3 scripts/overlay.py
python3 scripts/cases.py --shared > "$tmp/openings.txt"
python3 scripts/cases.py 1978586
```

The archived solver was run on the three seven-reveal cases only. The 3,987-puzzle challenge describes the three-engine comparison and makes no claim about how the web solver would fare there.
