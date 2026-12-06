# BOXFINISH M31 — the tour's pin at export with the box arm off: the refusing margin, what a moved leaf is, and how much of the tour and the suites it is (2026-12-06)

Probe: `boxfinish/probe-6`, cut from `origin/main` `13a8c849fd`, with `origin/boxfinish/gather-carries` `86b50730ad` merged in
(clean merge). Instruments, all on this branch only and gated:
- the box arm off as the cargo feature `topo/probe-box-arm-off` (forwarded by `pncad`, `sweep`, `demo-tour`), applied by
  hand in probe-4's shape (`Interval` and `Sym<T>` take the `f64` arm's `Leaf = AtRestBody`, `TAKE_FINISHES = false`); the
  two sweep files that name the box lane's `Replay` are gated out of the arm-off build, as in probe-4;
- `P6_MOVELOG=<file>` (`crates/topo/src/p6.rs`): one line per `FinishedBody::moved_by` at `AtRestBody`, per
  `LeafBody::moved_by` at both leaf kinds, and per `topo::take`: scalar, kind, outcome, ns, calling frames by file:line;
- `geom_core::sym::report::p6_dag` (`probe` feature): a blocked or refuted decision's DAG census under the shape report
  (distinct nodes, op histogram, per parameter its `Param` nodes and its occurrences counted as a tree), its plain and early
  forms and explanation, and with `P6_BT=<predicate>` its frames;
- `demo-tour probe6 [links]` (`--features probe6`, `demos/tour/src/probe6.rs`): part A evaluates the chain at
  `Sym<Interval>` over the whole box exactly as `chaintol::certified_pin_boxes` does and reads every pin through
  `export::body_in_space` under the shape report, then the same pin taken first and moved after; part B evaluates the chain
  at the recording scalar `Probe` (`f64` values) at 98 members of the box (nominal, the 16 corners, a 3⁴ grid), each by a
  value edit per joint, and records every `dihedral_sign` margin the same export door samples.
- Build: ci.yml's env (opt 1, line-tables-only, LTO off), `CARGO_INCREMENTAL=0`, target dirs outside the checkout.
"Measured" = run here; "traced" = read off a run's frames; "read" = read in the code, not run.

## 1. Reproduce (measured, `demo-tour certified`, one run each)
| tree | where it stops | wall | exit |
|---|---|---|---|
| main + gather-carries, arm OFF | the chain table certifies every row (1–4 links, `Interval` and `Sym<Interval>`); then `chaintol.rs:453` `body_in_space(..).expect("a pin composes into the world")` panics: `NotFinished` holding 4× `SliverDihedral { check: Sign, predicate: "dihedral_sign" }`, edges `1v1`, `2v1` (enclosure `[-5.2521e-5, 2.3550e-3]`) and `5v1`, `6v1` (`[-5.2530e-5, 2.3550e-3]`), band 1e-9 / 1e-8 | 10 min 0 s | 101 |
| same tree, arm ON (main's behaviour) | no panic; the pin table prints (pin 5: 0.16185 mm × 3.59458 mm), the command's last output | 1 min 11 s | no panic |
| main alone, arm OFF | earlier: `chaintol.rs:297`, the `Interval` lane at 1 link, "an edge's stored curve does not certify against its faces" (M10's and M24's stop) | 2 min 36 s | 101 |
- It is the refusal the row names (low end −5.25e-5). PR 7723's head is what gets the command to the pin, as the row says.
- The plate study's "wall 1 … REFUSED TYPED" line prints in both arms; it is not this.

## 2. The refusing margin, traced
**Which body** (measured, `probe6 4`, part A): the pins are `Extrude` leaves placed by a `Place`; every pin is held as
`Held::Leaf`, its body in the extrude's own frame, every vertex of width 0 (extruded from constants). The refusal is **pin
index 1** (`certified_pin_boxes`' second pin: link 2's base pin, placed by spin `θ₂ = joint_1 + joint_2`), the first pin
that refuses, so the command stops there. Per pin at `Sym<Interval>`, `body_in_space` as the command calls it:
| pin | its spin | map's `u.y` (sin θ) | the move's finish | dihedral_sign decisions |
|---|---|---|---|---|
| 0 | θ₁ | `[-0.0300, 0.0300]` | **ok**, 1.7 s | 28 definite, enclosures within `[7.08e-4, 9.05e-4]` |
| 1 | θ₁+θ₂ | `[-0.0600, 0.0600]` | **refused** `SliverDihedral` Sign, 0.15 s | 4 definite `[1.35e-4, 1.40e-3]`, **4 undecided `[-5.25e-5, 2.355e-3]`** |
| 2 | θ₁+θ₂+θ₃ | `[-0.0899, 0.0899]` | refused earlier: `EdgeCertification … TangentPlanes`, `dihedral_wedge` **Invalid** | none reached |
| 3, 4 | … θ₄ | `[-0.120, 0.120]`, same at 4 | refused as pin 2 (pin 3 also `bool_ring_run_winding` undecided) | none reached |
**Which edge, which faces** (measured): the four refusing edges are the four cap circles' halves: `1v1` (cylinder half
`3v1` / cap plane `2v1`), `2v1` (`4v1` / `2v1`), `5v1` (plane `1v1` / `3v1`), `6v1` (`1v1` / `4v1`); the two seam edges
`3v1`, `4v1` (cylinder half to half) do not refuse. The pin's eight `dihedral_sign` decisions alternate definite,
undecided; I did not map each to its edge and station.
**The call path** (traced, `P6_BT=dihedral_sign`, frames innermost last): `chaintol::certified_pin_boxes` →
`pncad::export::body_in_space` (`export.rs:243`) → `Held::moved` (`framed.rs:228`) → `Held::moved_by`, its `Leaf` arm
(`framed.rs:215`) → `LeafBody::moved_by` for `AtRestBody` (`topo/finish.rs:1297`: `moved_body`, then `T::leaf` of the
image) → `AtRestPolicy::leaf` (`props.rs:8601`) → `Sym`'s `leaf_completed` (arm off) → `finish_completed`
(`props.rs:9517`) → `AtRestBody::validate` (`validate.rs:11171`) → `structural_via` → `tier3_local_checks_marked`
(`validate.rs:8083`, check 4) → `topo::edge_wedge_at` → `geom_brep::edge_wedge_over`'s fold (`edge_wedge.rs:408`) →
`Corner::convexity` (`dihedral.rs:592`) → `decide_nonzero_reported("dihedral_sign")`. So yes: the body that refuses is
**the leaf's image finished again, from its moved values, at the export's move**, as the row reads it.
**Its form** (measured, the shape report at the refusing decision): `((n₊ × n₋)·τ̂)·arm`. DAG: **651 nodes** (Add 249,
Mul 279, Sub 48, Powi 29, Sin 6, Cos 6, Sqrt 4, Inv 4, Neg 4, Max 8, Min 2, Atan 1, Lit 9), **0 opaque**; it reads
**`joint_1` and `joint_2` only, one `Param` node each, 170,260 and 170,100 occurrences counted as a tree**. Plain form:
num 4 terms of degree 5 over den 1 term of degree 3 in `sin`/`cos(joint_1+joint_2)`. **Early form: the constant
`1·min(0.0008, f64::MAX)` = 8.0e-4** (`n₊ × n₋ · τ̂` folds to 1 through `sin²+cos²`; the arm is the pin radius). The tier
is not asked: the margin is not zero (the point reading refutes it), and E12 gives the expression one use, proving zero.
**What carries the box in** (measured): the motion that places it, alone. The held body has no width; the map's rotation
reads `θ₂ = joint_1 + joint_2` (`u.x ∈ [0.99820, 1]`, `u.y ∈ [-0.0600, 0.0600]`, origin `y` ± 3.6e-4); the moved image's
surfaces, curves and stations each carry those enclosures, and the finish re-derives the normals and the walk direction
from them. No parameter of the pin, no opaque (stored, untracked) value in the margin.
**At `f64`** (measured, `Probe`, 98 members: nominal, 16 corners, 3⁴ grid; the same export door, which at `Probe` also
finishes the moved image): every `dihedral_sign` margin of every pin is **8.0e-4** (min 7.999999999999998e-4, max
8.000000000000003e-4), 28 per pin per member, none negative, no move refused. Nominal and all 16 corners read 8.0e-4.

## 3. What a moved leaf is
**Census** (read; pattern `grep -rn '\.moved(&\|\.moved_by(\|::moved(\|\.mirrored(\|graft_leaf('` over `crates/` and
`demos/`, then each receiver's type): the doors that move what a value holds, a leaf included, before anything takes it:
- `pncad::export::body_in_space` (`export.rs:243`) → `Held::moved`; reached from `export::step_for_node`
  (`export.rs:214`), the tour's `world::in_its_space` (`world.rs:287`), `chaintol::certified_pin_boxes`,
  `pncad-py` (`py/value.rs:1325`, `:1401`, `py/checks.rs:1197`) and `pncad/tests/all.rs:9473`;
- the evaluator's twist, `wire::twisted` (`wire.rs:815`, `Held::moved`, where `EvalOptions::computing_twist` asks);
- the mirror, `wire_mirror` (`wire.rs:3438`, `Held::moved_by(Improper)`).
`Held::moved_by`'s `Leaf` arm is the only caller of `LeafBody::moved_by` outside `topo`. What the pattern cannot match,
looked at again: the `⊔` graft moves a leaf too (`Assembled::graft_leaf` → `graft_placed` → `moved_and_asked`: data
mapped and the session box asked, no finish; with the arm off it carries the leaf's verdict, `BOX_SCALAR_LEAVES_ARE_FINISHED`),
and the booleans read placed operands (`Seat::from_motion`, `combine.rs`, `ops.rs:814`) after a take; `Framed::moved` moves
a frame and no body. `lily.rs:1597`'s `moved_by` is a finished body.
**`LeafBody::moved_by`** (read, `topo/finish.rs`): at `AtRestBody` (`f64`, `Probe`, and the box scalars with the arm
off) it maps the data (`moved_body`) and runs `T::leaf` on the image with the source's records: the WHOLE finish, tier 3
from the image's values, every certificate derived again; it keeps only the records and the bar. At `Replay` (the duals, and the box
scalars with the arm ON) it is `Replay::moved_by`: data mapped, the session box asked (`moved_and_asked`), records and the
assembled graft kept; no finish. `FinishedBody::moved_by` (a finished value) carries every verdict and asks the box alone.
**Taken first, then moved** (measured; the public doors spell it: `Held::finished`, then `topo::FinishedBody::moved`):
at every pin 0–4, take ok and move ok, **one decision** (`session_box_reach`, definite), 2–3 ms.
**The arm ON at the same place** (read, and measured by the command's outcome): `body_in_space` moves a `Replay`, which
asks only the session box; `certified_pin_boxes` reads the pin's cylinder origin off that body and takes nothing, so no
tier 3 runs on the moved pin and nothing there asks `dihedral_sign`. A taker of that moved replay would finish its image
from values (`Replay`'s `take` → `finish`), as the arm-off move does now.

## 4. How much of the tour and the box-lane suites this is (measured, arm off, `P6_MOVELOG`)
Scope: `demo-tour certified` whole; and every row of `editor-core::all` and `sweep::all` whose module ends `_interval` or
`_sym` (350 rows, all of them: none is held back by the default filter), nextest `-j 2`. Every move of a held body and every
take is logged; a "leaf move" is `LeafBody::moved_by` (with the arm off at the box scalars, the image finished again).
| where | door (frames) | scalar | leaf moves | decides |
|---|---|---|---|---|
| certified, `certified_pin_boxes` pin 0 | `body_in_space` (`export.rs:243`) ← `chaintol.rs:452` | `Sym<Interval>` | 1 | yes |
| certified, `certified_pin_boxes` pin 1 | same | `Sym<Interval>` | 1 | **no** (`dihedral_sign`, §2); the command panics, pins 2–4 are not reached (they refuse too, §2) |
| certified, everything else (the plate study's drives, the chain table's 8 rows, the 1-link drive) | — | all | 0 | — |
| `m4_pr8_corpus_interval::every_document_evaluates_green_at_interval` | `wire_mirror` (`wire.rs:3438`) | `Interval` | 1 | yes |
| `e6_split_reads_interval::moving_a_variable_moves_no_key_outside_its_readers` | `wire_mirror` | `f64` | 14 | yes |
| `m10_4_r2_probes_interval::the_guided_dual_pass_…` | `wire_mirror` | `f64` 2, `Dual<f64>` 1 (a `Replay`) | 3 | yes |
| the other 347 rows | — | — | 0 | — |
- Not a leaf: the suites' 6,216 finished moves (`FinishedBody::moved_by`, all decided) are the booleans' placed operands
  after a take (`verbs::run_pair` ← `wire_subtract`, `run_members` ← `fold_members`): 6,092 at `f64`, 115 at `Interval`, 9 at
  `Sym<Interval>`. Takes: certified 3,102 `f64`, 20 `Dual`, 6 `Sym`; suites 6,931 `f64`, 182 `Interval`, 25 `Sym`, 112 `Dual`;
  none refused. The twist (`wire.rs:815`) moved nothing in either.
- Read, not run: `demos/tour/tests/chaintol.rs::the_whole_studys_pin_enclosures_are_the_lever_sum` calls the same
  `certified_pin_boxes(LINKS)` and so meets the same pin; `world::in_its_space` is the tour's other caller of
  `body_in_space`, generic over the scalar, and the certified command does not reach it.
- 16 of the 350 rows are red with the arm off (m10_3 ×3, m10_8 plain pin, m10_bulge ×3, m10_9_pins ×2, m10_10_pins ×3,
  decide_3, m10_sym_profile ×2, sym_9_retry). None involves a leaf move (no refused move or take in the log). I did not run
  them arm ON on this tree; probe-4's M24b measured the m10_3 three and the m10_8 row as arm-off reds, and sym_9's is main's
  (`work/green/main-red-sym-9-the-ladders-receipt-reads-symbolic-1492-against-its-pin-1436.md`).

## 5. Is it a wide read
**Yes** (measured). The margin's sign is definite at every member sampled (98 members, `f64`: 8.0e-4 everywhere, the
pin radius) and its expression is the constant 8.0e-4 (early form, §2); its value channel over the box reads
`[-5.2521e-5, 2.3550e-3]`, a width of 2.4e-3 (three times the value) for a number that does not vary. That is the class
`a-margin-definite-at-every-member-of-a-box-reads-no-sign-where-its-value-reads-the-box-twice` holds: the two joints enter
once each as `Param` nodes and some 170,000 times each as a tree, through the moved image's normals and walk direction.
Pin 2–4's earlier refusal is the same class one step sooner: `dihedral_wedge`, whose early form is the same constant, reads
**Invalid** on its value (a domain violation, the box wider: θ over ±0.09 to ±0.12).
**With `origin/boxfinish/read-door` (`33c174a831`) merged in as well** (merge trivial, builds):
- As shipped (the door on everywhere), the chain does not evaluate: `probe6` at 1, 2 and 4 links aborts on memory inside
  the `Sym<Interval>` evaluation over the whole box (`memory allocation … failed`, peak 12.5 GB under a 13 GB cap, 51–64 s),
  before any pin is read. With the door off (`SymRules::read = false`) the same tree evaluates in 43 s at 7.0 GB and reads
  the pins exactly as without the merge. So the door, opened over this chain's evaluation, is what exhausts memory; where
  inside it I did not trace.
- With the door shut for the evaluation and opened for the export moves only (a thread-local switch on the merge tree's
  local copy, not committed: `geom_core::sym::p6_suppress_read`): **pin 1's `dihedral_sign` decides**: all 28 decisions
  Positive, the four that refused now decided on the door (value channel unchanged, `[-5.25e-5, 2.355e-3]`). Pin 1 then
  refuses later in the same finish: `VolumeUncomputable` on face `3v1` (a cylinder half), `props_chart_junction_closed`
  undecided over `[0, 5.08e-5]`; the move takes 38.3 s against 0.15 s (172,480 `curve_face_window` reads Invalid, 1,760
  `curve_face_end_run_at`, 3,520 `period_near_mark` among them). Pins 2–4: `dihedral_wedge` now passes, and they refuse at
  `dihedral_sign` reading **Invalid** on its value (4 per pin), which the door does not settle. Pin 0 as before.

## Addendum — the 16 arm-off reds with the arm ON, same tree (measured, nextest `-j 2`, `--ignore-default-filter`)
15 pass with the arm on (m10_3 ×3, m10_8 plain pin, m10_bulge ×3, m10_9_pins ×2, m10_10_pins ×3, decide_3,
m10_sym_profile ×2): red only with the arm off. `sym_9_retry_interval::sym_9_the_drive_writes_the_ladders_receipt` is red in
both arms (arm on: symbolic 1492 against its pin 1436), held by
`work/green/main-red-sym-9-the-ladders-receipt-reads-symbolic-1492-against-its-pin-1436.md` (open).
