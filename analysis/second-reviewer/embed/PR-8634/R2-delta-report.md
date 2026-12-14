# Delta review: PR 8634 contact-depth fix pass @ 1a793f283f (from 39f4dd1b99; base 72682e4ba2)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. Every soundness item I raised is fixed, and each fix has a mutant that goes red on it. What is left is doc and claim errors (one of them DEMONSTRATED) and one unpinned survivor. Probe branch: I continued `embed/contact-depth-review-375fb9` with no new commits; this round's probes are the mutant definitions below plus my earlier end-body probe re-run on the head.

## MAJOR
None. I could not make `hair` or the guard-free `opening` certify a crossing (claim 2), and I could not break the held refusal (claim 3b).

## MINOR
- **N-1. The `CONTACT_PIECES` doc and the PR body misstate what a count of 1 moves** (DEMONSTRATED). Class: doc/claim.
  - Under `p1` (`CONTACT_PIECES = 1`), on the head, **3** rows go red, each a `Within` control turned `Split`: `a_posed_torus_on_its_top_circle_is_read_along_the_contact`, `tied_rows::a_plane_leaving_a_seam_ruling_is_parted_by_the_cylinders_carrier` ("the control") and `tied_rows::a_side_along_a_seam_and_a_crease_is_not_read_at_second_order` ("the control, both edges tangent").
  - The constant's doc (injective.rs:1730-1739) says one row moves.
  - The body says "On the frozen head no row moved, which both reviews measured". My first report measured the same 3 rows on 39f4dd1b99 under `mD`.
  - The substance holds: running out only ever reads `Split`, never a verdict.
- **N-2. `say()` and the shell sentence read "finite radius" as "deeper than ε", but the tie also refuses with a finite radius when its bend points against the parting** (BY-INSPECTION, demonstrated through a mutant). Class: doc.
  - `tied_parted` returns `Refuse(radius_of(here))` whenever `read(here)` fails (injective.rs:2251). A bend decided one sign the wrong way has a finite `radius_of`.
  - `crease_rows::a_creases_curve_is_read_by_its_bend_and_its_depth`'s `away` case (bend −1, rate 0, depth 0) asserts exactly that: a refusal naming radius 1. `say()` would then print "could cross beside it deeper than ε", which is false.
  - Under `s1` the brick row's whole body refuses `TangentContact{…radius: 1.000000000000001}`. That is a sign failure that would print as a depth.
  - The infinite-radius sentence also covers an uncertified κ, where `least_curvature` returns None even though no sign was read.
- **N-3. Survivor `kc` (mine): the corner's point read replaced by the cell's.** The code `if !corner_within(psi, p, rate, kappa, band)` then refuses wherever the cell, not the point, fails. Class: test gap.
  - It is green on all 720 topo rows.
  - It is also green on 6 sweep rows: the end-body probe (24 verdicts), the kiss, the brick row, `a_box_over_the_cusp_line_answers_every_op` and the two tangent-hole rows.
  - So no row tells "the point fails" (refuse) apart from "the cell is loose" (split). The over-refusal direction of item 2 is unpinned, though that direction is exactly the "no body main certifies may refuse" risk. The row that should catch it is a corner whose L over a wide cell is loose while its point passes.
- **N-4. The one-sign helper is half-applied** (class: structure).
  - `opening` (:2289) and `lens_parts`' `past·n` test (:14034) still spell `definite_as(.., Margin::sign_of, Band::enclosure_sign()) == Some(Positive)`. Both sit beside the readings `one_sign` was made for.
  - `departing`, `turn_read` and `graph_slope` are the same class across the module.
  - This is the half-fix shape: the brief's list was swept and the two sites beside it were not.
- **N-5. The tie bound in the must-refuse filing reads as more extreme than it is.** Class: doc.
  - The depth bound Kε/4 does not depend on scale. The filing's "angle of about 10⁻⁸ against a radius of about 5·10⁷ m at a 1 m arm" is the same case as an angle of 10⁻⁵ at a 1 mm arm with a *relative* radius of 50 m, e.g. two tangent arcs of 10 mm and 10.002 mm.
  - "No fixture body holds it" is true. The sentence implies the case is unphysical, and it is not.
- **N-6. An open row now cites machinery this pass removed, with no note.** Class: doc. `work/embed/a-spanning-faces-run-is-raised-by-the-question-and-not-kept-by-tier-3.md` (P2, open) is about the question raising a run and names `self_intersection_spans`. Both are gone, and its subject is now moot. Two other rows got dated notes; this one did not.

## NOTE
- contact_depth's doc (:1763) still writes the form as `g′(T)·[−w/2, w/2]`; the code reads an outward-rounded `iv(t) − [m, m]` (`sine_along`'s doc is right).
- `few_ulps`' doc says every grant of it "is an ε concession … the module docs list them". `hair` grants it as a sound widening, not a concession, and is not listed.
- A zero that is a curve across the rectangle always splits. This deviation is pre-existing and now stated. An analytic pair almost always presents the contact as an iso-line on one face, and `second_order_edge` tries both faces, so I found no valid body it walks to a budget.

## Claim 1: first report and fix items
| Finding / item | State |
|---|---|
| M1 CI red (stale slow-set name; lens and brick rows over the bars) | Fixed. check-slow-set-names (topo, sweep, geom-core) shows no "matches no test"; only the 10 inherited near_run "listed twice" remain. Both rows have slow-set entries with costs and reasons. |
| M2 / item 2 corner splits to the floor | Fixed. `k2` goes red on `a_corner_leaving_its_separator_at_a_rate_is_read_by_its_depth`, which now refuses at the first cell and at 45 halvings. The over-refusal side is unpinned (N-3). |
| M3 / item 10 shell + `say()` | In part: two sentences, ε. The finite radius misdescribes a wrong-sign tie bend (N-2). |
| M4 / item 9 live path | Not fixed; filed. The end argument holds. The tie bound is traced (`tied_vertex.rs:106-114`, `:350-355`); its example is misleading (N-5). |
| M5 / item 4 sign-blind | Fixed: three rows say what they pin, each with a −α / −tilt twin; P3 filed. |
| M6 / item 7 slope survivor | Fixed: `q1` goes red on the torus-tilt row and the spline g″≠0 row. |
| M7 / item 5 tie pre-empts arms | Fixed (held refusal); `e1` is an equivalent survivor (3b). |
| M8 / item 6 opening guard | Fixed: guard gone, argument holds (2b), `o1` red on 13 rows including the witness `a_crossing_bridged_by_the_steeper_side_is_not_read_apart`. |
| M9 crescent band; no-depth row | Fixed: P0, and the row is closed (claim 6). |
| M10 brick row doc | Fixed: it now says "as built", and finds its faces by geometry. Under `s1` it is red: `TangentContact` on (2v3, 5v1) at vertex 12v1. I ran this; the row sees the tie reading. |
| N1 radius survivor | Not taken; the reason holds (a point's enclosure is rounding-wide). |
| N2, N4, N5 | Not taken; the reasons hold. |
| Item 1 spline point read | Fixed. I ran `j1` (rectangle jet restored) and `hX` (hair moved 1e-3 of the rectangle off the point); both go red on the three spline rows. |
| Item 8 cusp two points | Not built; the doc and body now say "two points, not one" and that it routes only. The reason holds. |
| Item 11 structure | Mostly fixed. `positive`, `radius_of`, `within_beside` are each one spelling and used at every depth site. The `Cell` channel is gone (`Depth` is returned). Dead fields and test-only levers are removed. `EndExit::Tangent` replaces the unreachable arm. Still three enums (`EndRead`/`EndExit`/`Depth`). `one_sign` is half-applied (N-4). |

## Claims 2–9
- **2a `hair`: holds, by inspection plus `hX`.**
  - (a, a+w), widened inward, holds the point exactly. At 0, w = 8·eps absolute. At the rectangle's hi edge it widens downward. On a flat rectangle it widens both ways; outside the net the jet is `whole_space`, which is safe.
  - A piece with extent is read as itself, so the enclosure narrows with the piece.
  - Only `Surface<Interval>` reaches it, so "both scalars" reduces to one.
- **2b `opening`: holds, line by line.**
  - The z-scaling argument is length-free: |s₀ˣ−s₀ʸ| ≤ (ηₓ/σₓ+η_y/σ_y)|z|; the bridge's s* lies in both ranges; the excess times |z| minus the step-4 depth.
  - A crossing beyond the cell is another cell's to read, not this certificate's.
  - I did not re-run a random sweep.
- **3a corner: holds, with N-3.** G is read over the point's hair box, which holds G at the corner, so it is an upper bound. The End path returns before any other arm, both before and after the fix, so no arm is pre-empted. The end bodies stay Embedded 24/24.
- **3b held refusal: cannot break; the author's argument holds by inspection.**
  - `tied_apart` itself requires `vertex_alone`, i.e. no edge near (:10674).
  - The vertex-alone planes need `!near.edges.is_empty()`; `cusp` needs exactly one near edge; `notch_apart` needs `near.edges.len()==1`; `seam_parted` reads classes from near edges.
  - So in a cell that can hold a tie refusal every later arm is inert, and `e1` is equivalent.
- **3c:** a deep seam's `Deep` is still dropped by `== Parted`, unchanged. For the curve case see the NOTE. I found no valid body walked to a budget.
- **4 `sine_along`: an enclosure.** The anchor is at the point, the offset is outward, the slope is over the piece, the speed over the piece. 4096 only ever ends in `Split`; at the depth floor that is a refusal, so the count costs work and never certifies.
- **5 what went:** On base/main `RimPieces` fed `Facts::edge_runs`/`vertex_runs` → `extent_of` → the second-order readings this unit removed in round 1. On the head no production or row reader remains (`git grep` clean; `edge_runs_beside_their_reference` is tier 3's and stays). The census is green at 368/143 (I ran it).
- **6 crescent tip:** not re-measured (it needs the uncommitted probe). This unit touches no boolean or finish code, so `topo::union` returning `SOUND` is main's behaviour. Reading `work/README.md`, a normal verb returning a self-touching body as SOUND is "a live wrong answer": P0 holds.
- **7 rows and words:** see N-2, N-5, N-6 and the NOTE. The twins are true. The cusp deviation is now honest.
- **8 mutants:** table below. **9 gates:** listed under "Executed".

## Mutants (topo `--lib --profile ci`, `injective::|order_two::|near_run_bodies|clearance::|shell::`, 720 rows, base green; tree clean after each)
| Mutant | Red |
|---|---|
| m1 (`depth_within` always `Some`) | 15: end, crease, lens, tie, corner and `order_two` rows |
| j1 (rectangle jet on spline) | 3: `on_a_spline_chart_the_contacts_point_is_read_at_the_point`, `a_curvature_changing_sign_along_the_contact_is_never_within`, `the_sine_along_a_spline_side_encloses_its_rate_over_each_piece` |
| k2 (corner point read removed) | 1: the corner row |
| q1 (slope box at the middle) | 2: `the_sine_along_a_piece_encloses_the_true_rate_over_it` and the spline slope row |
| m6 (end, tie and corner `Refuse` → `Split`) | 9 (the PR's 8 plus the corner row) |
| o1 (opening's sign dropped) | 13, including `a_crossing_bridged_by_the_steeper_side_is_not_read_apart` |
| p1 (`CONTACT_PIECES = 1`) | 3 (N-1) |
| hX (mine; `hair` off the point by 1e-3·width) | 3, the same as j1 |
| kc (mine; corner point read over the cell) | **0: survives** on topo and on 6 sweep rows (N-3) |
| s1 on the brick row | red (`TangentContact` at 12v1) |

## Style
Questions exercised: Q1, Q3, Q4, Q5, Q7. Q8 covered the functions this pass touched, not the file.
- `injective.rs:2289, 14034`: two contact sites outside `one_sign`, which is a half-fix (N-4). `sure`.
- `injective.rs:1590-1625`: `EndRead` (with `Deep`) still mirrors `Depth` (with `Refuse`), and `EndExit` sits on top: one ladder, three enums. `likely`.
- `injective.rs:2245` and `:14201`: `one_sign(..)==Some(Positive) && within_beside(..)`. `within_beside` reads `curves_off` again, so the sign is decided twice per read. `likely`.
- `injective.rs:1351, 2694`: `hair` widens with `few_ulps`, whose doc ties every grant to an ε concession listed in the module docs. One home for the widening, but its doc does not hold for this use. `likely`.
- `injective.rs:1763`: the contact_depth doc's `[−w/2, w/2]` against the code's outward offset. `sure`.
- `injective.rs:1730-1739` / the body: the count's doc misquotes the measurement (N-1). `sure`.
- `.config/nextest.toml`: the new comment lines run to ~250 columns. Cosmetic. `sure`.
- Rows restated after removals: `an_end_is_read_by_one_carrier_where_the_other_face_is_unpresented` and the long-reach bridge row now assert what their names say. I read no row whose name overstates. `unsure` for the restated crease rows, whose bodies I did not read.
- `Depth` and the held refusal at `first_order` (:17488-17611) are legible without the PR body: the comment at :17487 and the one before the return say what is held and why. `sure`.

## Rubric
- **Idiom and structure: 4.** One depth, the helpers and `Depth` returned; `one_sign` is half-applied and the three enums remain.
- **Test quality: 4.** Every fix is pinned by a red mutant; `kc` and `e1` survive (e1 is equivalent).
- **Doc and comment honesty: 3.** The count's doc and the body misquote; `say()`'s finite/infinite split is wrong for the tie; the tie bound's framing misleads; one open row is stale.

## Executed vs read
- **Executed on 1a793f283f** (gate env, opt 1):
  - the base, 720/720;
  - 9 topo mutants plus `kc` and `s1` against sweep;
  - sweep rows: my end-body probe (24/24 `Embedded` in four poses), brick, both crescent-tip rows, turned sliver, kiss, tie facts, tangent-hole union. All green.
  - `GATE_BASE=72682e4ba2 scripts/run-gates.sh`: rc 0;
  - `payload-rung-sweep --check`: red only on the inherited `StrangerPart` (clearance.rs:1473);
  - fmt check: green;
  - `work.py lint`: ok;
  - clippy `--workspace --exclude viewer --all-targets --all-features -D warnings`: rc 0;
  - doc gate `--workspace-pass --skip-viewer-toolkit`: OK;
  - endpoint census: 5/5;
  - check-slow-set-names (topo, sweep, geom-core): only the 10 inherited near_run "listed twice" entries.
- **Not run:** `check-fast-set-times.py`. Instead, from the parallel pass, the slowest of this file's rows is `posed_rows` at 0.151 s, under 0.25 s; the rows over 0.25 s are the inherited near_run `no_lever` ones; the lens and brick rows are in the slow set.
- **Read only:** claims 2b, 3b, 4, 5, 6 and 7 by inspection; the crescent-tip measurement; the tour; the 1e-6/1e-12 runs.
- **Wall clock:** about 1 h 25 min (22:21–23:46 UTC). The harness reports no token count.
