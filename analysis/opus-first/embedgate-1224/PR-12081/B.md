
**Verdict: NOT-MERGEABLE-AS-IS.** One MAJOR: the region claim fails on the path this PR opens. I found no wrong certificate end to end, and the defect is already on main in the reading the PR reuses.

All line numbers are in `crates/topo/src/injective.rs` at the frozen head unless a file is named.

## Findings

**MAJOR 1. A second arc that never meets the rectangle is read as leaving onto the wall's side** (`walk_from_vertex` :23438, via `leaves_curve_as` :19495 and `graph_read` :24323; sure on the region, demonstrated; unsure whether a certificate can reach it).
- **Mechanism.** The walk skips every piece that misses `R` and returns `Walked::Holds` if none is read. `on_vertex` lets the arc start up to ε off the vertex, so a start just outside `R` gives `Leaves::Face` with no side decided.
- **Consequence.** At a reflex corner (face all round the two arcs) `tied_rim` returns a region that leaves out face.
- **Directed run.** Rim `v = 186(1 − cos u)` on `u < 0`, second arc beside it and off the wall's side, cell `[0, 1e-2]²`. With the arc's start 1e-16 m (1e-7 ε) off the vertex, the corner is read and face points stand 9.3e6 ε outside the region. With no slip it is refused. Not read at `s = 1e-6`.
- **Random search.** 20,000 corners, 3,383 read: 4 are over ε (worst 1.7e7 ε), all this shape, with slips of 0.3 to 0.95 ε. Every other read corner had no sampled face point outside.
- **Already on main.** The same fixture read as a shared curve's own corner (`As::Curve`, `OnShared::Read`) gives the same wrong region. The class is every caller of `leaves_curve`; the PR adds the tied-vertex arm to them.
- **What limits it.** `R`'s side must pass between the vertex and the arc's start. That happened with the rim tangent to the cell's side at the vertex, or a cell side within the slip. With the rim at slope 0.3, 4,000 slipped reflex pairs never produced it.
- **No wrong certificate found.** In those pairs the reflex wall's own presentation was `Structural` wherever the region could be wrong, and `tied_rims` is asked only of two presented faces. Its doc calls that "a choice of where to ask, and no premise" (:5017), so the claim should not rest on it.

**MINOR 2. No row pins a refusal at `certify_pair` for a corner whose second arc leaves off the wall's side** (`tied_rim_rows.rs:627`; sure, run). With the side test forced to pass, only the `tied_rim(..).is_some()` row goes red; the two `certified` rows stay green. The ruling's row asserts `off.certified == false` (`:444`); the arcs' rows have no such line.

**MINOR 3. The rows cover one turn and one chart** (likely, inspection). The first wall always stands `Above` (`slopes`, `tied_rim_rows.rs:577`). The tied arc may also be a conic on a plane face (`Trig::of` :14226) and the second arc any curve with a form, a spline section included; no row reads either.

**NOTE 4. The new `return None` is redundant** (:24326; sure, run). With it removed, all 11 `tied_rim_rows` rows pass: `present_curved_as` already refuses any run that is not `GraphRun::Alone` under `read_on`.

**NOTE 5. Order two is barred on every return I followed** (inspection plus run).
- **Curved second edge.** `graph` is `None` under `strict` (:19547), so there is no `OverGraph`, no `horn_tied` and no `smaller_cell_reads`.
- **Straight second edge.** `leaving` gets no order two (:24160) and `horn_graph` is gated (:24200).
- **Other arms.** One run and the fold-back fail the `Alone` check or need `th.stops`, which `As::Past` refuses. `far_through` needs `OnShared::Read`, so no far end.
- **Conic.** A corner whose other arc continues the tied arc's conic skips the side test; unchanged from main.

**NOTE 6. The vertex concession stands beside the arm's own** (sure, run). A second arc starting 0.95 ε off the vertex on the wrong side is read, and the region misses the face by 0.95 ε; at 1.5 ε it is refused. Common points stay within ε of the vertex, so I do not count it as a second depth. `tied_rim`'s "a pair is granted one distance" does not mention it.

**NOTE 7. No other caller reaches `strict`** (sure, inspection). `As::Past` is built only in `tied_rim` (:5127) and the result is typed `TiedRim`. Every changed line is gated on `th.strict`. With `alone` put back to main's, my 6,000-pair search certifies 93; the head certifies those 93 and 214 more, with none lost.

**NOTE 8. The other face's side: no crossing pair certified in my search.**
- **What it samples.** PR fixture walls, the second cylinder turned by θ (0 or 1e-10 to 1e-1) about the common ruling so the surfaces cross. Random second arc on the first wall and on the second in 60%; four tie choices; parting right or turned; all four stand combinations; `s` in 1e-2, 1e-4, 1e-6.
- **Depth measure.** A 61² grid of the first wall's part of its cell, kept where the foot on the second cylinder is in the second wall's part of its cell. Depth is the lesser of the greatest signed distance on each side.
- **Result.** 395 pairs cross deeper than 0.55 ε; 0 are certified. The deepest certified is 0.
- **Why the arc's shape cannot matter beyond the region.** The arm parts by the tie's plane, so a wrong certificate needs a region that misses the face. That is MAJOR 1.

**NOTE 9. The bodies.**
- **Validity check.** `walls_either_side_of_bs_cut` is independent of the embedding readings and its argument is right (a wall is ruled along `z`). `FUZZ = 1e-9` is absolute, so at ε = 1.37e-12 it would pass walls overlapping by about 700 ε (`sheets_part_on_slanted_rims.rs:250`).
- **Slipped rod.** Inner rod moved by ±1.5 ε and ±5 ε at the four freed tilts: the union does not build (`Escalated … TangentLocus`), so the question is never asked. At ±100 ε a body of other topology builds (V/E/F 12/18/8 and 10/15/8 against 10/16/8) and is `Embedded`. Unslipped, all four are `Embedded` at ε 1e-9.
- **Tie on the other arc, or both tied.** `tied_rim` reads whichever one edge is the tie's and returns `None` for both or neither (:5113). Inspection only, no body built.

**NOTE 10. Carriers** (inspection). The tied arc must be a harmonic row with a `Trig` image: a circle or ellipse on a plane, or a planar section of a circular cylinder. Cone, torus, sphere and elliptic cylinder are not read by the arm, though `tied_rim` may still replace the face's own presentation there. The second arc is form-agnostic.

**NOTE 11. Mutants** (run, ε 1e-9 only).

| Broken | Red |
|---|---|
| main's `alone` | parted row, what-is-read row |
| order two back in `leaves_curve_as` | what-is-read row, "along the rim's tangent" |
| side not asked | what-is-read row, "off" only |
| side read with `away` negated | parted row, what-is-read row |
| new `return None` dropped | none |

The PR's three are confirmed.

**NOTE 12. Docs and tracker.** `work.py lint` is clean. The `tied_rim`, `Through::strict` and `graph_read` comments match the code. The tracker's "six tilts of nine at 1e-6" is consistent.

## Style

- **`let alone = … != OnShared::Alone || th.strict`** (:24323, sure): the name reads as the opposite of its first term.
- **The `tied_rim(..).is_some()` closure is written a third time** (`tied_rim_rows.rs:432, 531, 639`); `with_arc` and `with_flat` are near-parallel builders, and only one inserts far vertices (sure). Class: per-row helpers in this file.
- **The sweep row cannot tell which pair refuses at (0.45, 0.5) and (0.5, 0.45)** (`sheets_part_on_slanted_rims.rs:373`, likely). The comment says cap against wall; the assertion takes any `Uncertified{Vertex, Departure}`, which is what the walls gave before.
- **Tilts excluded by float-literal pattern**, not a table of expected verdicts (same line, unsure).
- **The sentence "and beside the row's own at (0, 0.004) and (0, 0.05)"** (`:263`, likely) names tilts the row does not run; hard to parse.
- **The 60,000-pair search and the 36-verdict on/off measure are in no file and nothing re-takes them** (Q6, sure).
- **`leaves_curve`'s doc** says pieces meeting `R` are read; it does not say that none meeting is read as Face (Q5, sure). This is MAJOR 1's comment side.
- **:5092 runs past 100 columns** (sure).
- **The tracker row above the new paragraph** still says five of six others stop on budget, same date (unsure).

## Ratings

- **Idiom and structure: 4.** Three gated lines reuse an existing reading; one redundant return, one misleading name.
- **Test quality: 3.** Rows go red for what they say, but one turn, one chart, no certificate-level refusal, no slipped or one-sided cell.
- **Honesty of docs and comments: 3.** Accurate on order two and reach; the central region claim is stated without the vacuous case.

## Exercised and not checked

Style questions exercised: Q1, Q2, Q3, Q4 (prose citing "one run on any chart"), Q5, Q6, Q7.

Not checked:
- the author's search and counts, and the 24-body and 733-test runs;
- `topo` beyond `tied_rim_rows`;
- ε 1e-6 and 1.37e-12 for anything;
- real bodies with a plane or spline corner;
- whether a pair with the reflex wall presented can carry MAJOR 1 to a certificate;
- clippy and the gates.

