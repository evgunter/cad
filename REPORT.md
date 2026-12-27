# Review of PR 11837 (release-rounds), head eb38306e88f, base a15d4b1d5c3

**Verdict: APPROVE-WITH-FIXES.** I found no wrong `Proven` and no wrong `Refuted`. No answer of main's was lost in what I asked. The fixes are two missing rows (each shown by a part that a one-word slip turns into a wrong `Proven`) and four sentences that are not true or leave a case out.

**The gate has not run on this head.** The PR is a draft: "gate ok" is green with every lint and test job skipped. The body's long runs and mutations are from before main was merged in. I ran the PR's own release suite on this head (below). Its lint and the rest of `topo` have no run.

My oracle is outlines turned about an axis, as signed distances. A line is followed by steps no longer than the surface is far. It shares nothing with the kernel. "Demonstrated" means that I ran it, "read" that I did not.

## Claims

1. **A line enters at most once: HELD.** I checked steps 1 to 4 by hand and each follows. They hold for the whole torus, so for any leaning part, either half, partial spans, either sense and either way of the axis. Demonstrated by a count of my own (roots of the quartic, 60,000 lines at each of 7 tilts, holes of 0.001 to 30 tube radii): no line meets a torus more than twice at 0.5 to 0.999 of the limit, nor at 1.2, 1.5 and 2 times it. The first that do are at 3 times it, so the limits are safe by about two.
2. **Distances off the span of the tube: HELD.** Demonstrated on 10,866 readings at f64 and 675 on intervals (241 by 96 points a face, R/r 1.03 to 33, spans of 0.01 to 6.2 and whole tubes, over seams, partial turns, tube cut out of a box, middles off the axis, tilts to 0.99 of the limit). Never on the wrong side by more than 8e-16 of R.
3. **Which half leans: a part decides it.** `which_half_leans`: a disc whose rim (R 1, r 0.5) runs from 0.5 or 1 rad below its widest to its top, under a separate ring whose shadow is from 1.05 to 1.42 or 1.25 from the axis. The code refutes all 8 poses. With the half taken the same for an axis turned over, 4 of 8 are `Proven`. In drawn parts that mutant gave 18 wrong proofs in 644. The unit row `a_torus_leans_only_in_the_spans_said` does kill it (run here), which the body left open. The sweep suite does not.
4. **The charges: HELD, the four by argument only.** No `Proven` had an overhang of ε or more: the most measured was under 0.4ε (my search measures from below), over parts drawn with -1 to 3ε. Two for four gave no wrong answer in 1,050 parts, and I expect no row can: each sliver is a band no wider than its run, so a disc in it is half that at most.
5. **`roots_about`: HELD, but it is no bisection.** 300,000 lines at f64 and 20,000 on intervals, scales 1e-3 to 1e3, near tangent (to 1e-14), near the axis, through the hole, tilts of 0 to the limit: no root lost, none invented. It iterates `z = ±√(r² − w(z)²)` to a fixed point (MINOR 4).
6. **Undecided is honest: HELD where tried.** The PR's table held at ε = 1e-6, 1e-9 and 1.37e-12, f64 and intervals, turned with its pull. Intervals never answered other than f64: 749 parts at a wide ε all alike, and 95 to 96 at each of the three ε, where intervals only left some undecided. One reason is worded too narrowly (NOTE 2).
7. **Nothing lost: HELD. Time: HELD on plates, BROKEN elsewhere.** Main's `release.rs` was built beside this one and asked the same: no answer lost or turned in some 6,000 parts. Plates of round pins, main / here: 64 holes 0.09 / 0.09 s, 196 0.47 / 0.45, 400 1.61 / 1.65; pulled askew 3.3 to 3.7 / 3.7. Parts with tori cut askew are slower (MINOR 6).
8. **The tests can fail: mostly.** 22 mutants, table below. Two that matter survive everything (MINOR 1 and 2), and four more that gave no wrong answer.
9. **Docs: not whole** (MINOR 3 to 5). The P1 row on huge arcs: its account of `arcs_depth` is right, as read. No wrong `Proven` found: 3,000 drawn parts of three kinds, radii 1e3 to 1e14, 2.5 to 100ε over, f64 at 1e-9. All past 1e9 were undecided, `Several`. Two slabs with fillets about an axis 1e3 to 1e11 m off: undecided to 1e5, unbuilt past it.

## Findings

No MAJOR.

**MINOR 1. No row holds that a tube with the material outside leans the other way** (`crates/topo/src/release.rs:507`, `frame.axis() * outward`). Demonstrated: with `outward` dropped, all 28 rows of the sweep suite pass, and the unit rows call `leaning_spans` with an axis already turned, so cannot see it. The mutant gave 7 wrong proofs in 1,050 drawn parts. Input: `SEED=31`, draw 6, kind 0 (one turned part whose neck has a hollow fillet of 0.008 at radius 0.457, under steps to 0.461 and 0.466, ε = 0.0019), proven with 1.3ε of overhang or more. A later edit there would ship a wrong `Proven`.

**MINOR 2. No row holds the cosine in how near a tilted torus comes** (`release.rs:1199`). Demonstrated: with 1 for `axis·pull`, the sweep suite passes, and 1,050 drawn parts did not find it either. Input, `a_ring_askew_is_nearer`: a ring of 3 by 0.1, pulled 0.28 off its axis, and a disc of radius 2.85 square to the pull and 1.5 along it. The code refutes it. The mutant says `Proven`.

**MINOR 3. The *Not yet* line has lost the ring that is pulled askew** (`docs/DRAFT-DESIGN.md:21`, and the module doc's list at `release.rs:105`). The PR's own row "a ring off its axis by 0.31" releases and is `Open`. Main's module doc listed tori that lean by more than ε. That bullet went, and nothing took its place in either list: this is one face and not "beside another". The tracker has it as Owed 3, but by the 17° alone. A nearly closed hole is refused at much less (about 3° at R/r = 1.02), and no list says so.

**MINOR 4. The PR body says that `roots_about` closes "by bisection between the two circles".** It does not (`release.rs:1951-1975`): it is a fixed-point iteration with a contraction test. The body is the documentation of the change, so whoever reads it looks for a bracket that is not there.

**MINOR 5. "A torus whose axis is near the pull is not concerned" is not true** (`work/newverbs/a-line-enters-a-tilted-torus-only-near-its-surface.md:21`). Where `roots_about` gives up, `roots` falls through to `line_torus_roots` (`release.rs:1992`) at any tilt. Demonstrated within the limits, lines near tangent, scales to 1e3: up to 0.28ε off the surface at f64, more than the tenth that the row gives. No answer turned on it.

**MINOR 6. Some parts with tori cut askew are asked up to 2.7 times as slowly.** Demonstrated: `SEED=21`, draw 20, kind 4 (two turned parts, one bored in the other, 14 faces): 39.5 s for both ways, 14.6 s on main, undecided on both. Over 39 parts that took more than a second the sum is 626 s against 519 s, the median 1.06. I did not find which reading it is. That a 14-face part takes 7 s on main is not this PR's.

**NOTE 1. Other survivors**: the `tilt * minor` in what a line misses (`:1948`), the 4 in the closing test (`:1966`), and the sense dropped from a torus's `Crossed::Once` (`:489`). For the last, the row "two sides of one rod" has no torus beside it. None gave a wrong answer in 1,050 parts.

**NOTE 2. `Unproven::Uncounted` says "a torus whose axis is far off the pull"** (`:346`), and it is also the answer for a nearly closed hole at a small tilt. Read.

**NOTE 3. On intervals at 1.37e-12 one drawn part is refuted along a pull and undecided against it** (`SEED=41`, draw 15, kind 1). Main does the same. DR6 says that reversing the pull changes neither answer.

| Mutant | Sweep suite | Unit rows | Wrong in my draws |
|---|---|---|---|
| half the same for an axis turned over | passes | dies | 18 proven of 644 |
| the two ways swapped | dies | - | - |
| near upright counts 2 | **passes** | - | 0 |
| 0.3 as 3.0 | dies | dies | - |
| 7 as 0 | passes | dies | - |
| not widened by τ | passes | dies | - |
| middle off the axis, tilt, or height left out | dies (each) | - | - |
| cosine as 1 | **passes** | - | 0 (own part: wrong) |
| `roots_about` never tells | dies | - | - |
| tilt left out of a miss | **passes** | passes | 0 |
| one turn of the tube only | passes | dies | 8 proven |
| `outward` dropped | **passes** | cannot see it | 7 proven |
| any torus once counts as near upright | dies | - | - |
| closing test as 0 | **passes** | passes | 0 |
| closed to 4ε | passes | dies | 7 refuted |
| ways swapped in `over` | **passes** | - | 0 (dead, see Style) |
| sense dropped | **passes** | - | 0 |
| one sign of the tilt, near; far; span not read | dies (each) | - | - |

## Scores

- **Structure 4**: one new kind of parted surface that fits the scheme, and one door in `cover.rs`. The `Leaning` record collects torus-only fields.
- **Test quality 4**: independent oracle, both senses, turned, three ε, and a unit row per lemma. The two gaps above are on the unsafe side.
- **Honesty of docs 3**: the argument is right and complete, and survivors are disclosed. Four sentences are untrue or leave a case out, and the runs quoted are of an older head.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Not searched beyond the files touched.

- **(matters) Two copies of one formula in the test file** (Q1, sure). `Rounded` / `in_rounded` (`a_body_releases_along_a_pull.rs:313,317`) beside `Bulged` / `in_bulged` (`:198,208`): the same type, the same question, two ways of placing an arc's centre. The new one reads hollow arcs too, so the old one has no work of its own. `QUARTER` (`:309`) is also `(PI / 8.0).tan()` at `:225`. Probably a class: `turned`, `lathe` and `round_part` each revolve a loop.
- **(matters) The two ways in `Search::over` do nothing** (Q2, Q7, sure). `release.rs:1606` works out `ways`, and `overlap` reads them for rings alone, which `Parting::Strips` never asks for. Swapping them changes nothing. They belong to `Parting::Every`.
- **(matters) `Leaning` carries `tube`, two vectors that are empty for three reasons** (Q7, likely): no torus, a torus that is not entered once, or a span that was not read. `radii` treats all as "read the whole face", which is safe, but nothing says so at the field for the third.
- `Option<i32>` for how many times a run counts, with 2 and 4 written at the match (`:480,493`) (Q7, likely). The reason is 300 lines above.
- 0.3 and 7 are in the module doc, in `entered_once` and in its unit test, each by hand (Q2, likely).
- `leaning_spans`'s doc: "along the pull only within the half turn that is, or τ past either end of it" does not parse (`:593`) (Q5, sure).
- The drawn round parts let half of the draws go unbuilt (`:2223`), where the older row lets a tenth (`:2155`) (Q3, likely). The generator could lose most of its hollow arcs and pass.
- In `radii`, `middle` is the point asked about and, inside `read`, the tube's own (Q7, unsure).
- `.config/nextest.toml`: "under 14 s" and "under 10 s", "beside other builds", are bounds among measured times (Q6, likely).

## What I ran

- Head and main's `release.rs` in one build, opt-level 2: 4,726 drawn parts at f64 and 749 on intervals, ε 1e-3 to 0.03, lines followed for every `Proven` and `Refuted`. Of these 282 are cut from or joined to others, since those are slow (their runs were stopped by a time limit).
- The same draws at the run's own ε (1e-6, 1e-9, 1.37e-12), f64 and intervals: compared with main, with each other and with the pull reversed, not with lines.
- The PR's suite `a_body_releases_along_a_pull` on this head: 28 of 28 at each of the three ε, and its new rows at 12 times the effort at 1e-9.
- The three torus unit rows, copied word for word into my file. The `topo` unit binary ran out of memory here, so its other rows did not run.
- **Not run**: lint, clippy, the hosted gate, huge arcs on intervals or at other ε, whole parts at scales of 1e-3 or 1e3.

Probes: `crates/sweep/tests/review_rounds_probes.rs` on `newverbs/review-rounds-probes`; mutants by `RR_MU` in its `release.rs`.
