# PR 7272 (`oneround/box-certify-ask`): delta read of the merge reconciliation

Frozen head `9195af0685d2ae08feccdbffd0ad2415e6219444`. `git rev-parse HEAD`
in the review checkout printed that sha before anything was read; nothing
later was looked at. Main's side of the comparison is `2c357c9f08`, the
commit the second merge took (the merge base of the head and `origin/main`).
The unit as reviewed is `e042317ae3...1593d588bc`.

## VERDICT: APPROVE-WITH-FIXES

No MAJOR. The reconciliation does what the PR body says it does: on every
comparison executed, topo's per-wall finding on the head is main's, the
scalar and per-wall readings of one call agree, and a conic's box read is
its own coordinate range. The fixes are one guarantee of main's that lost
its only failing row in the reconciliation (m1) and stale prose the merge
left behind (m2, m3).

Counts: 0 MAJOR, 4 MINOR, 7 NOTE, 9 style findings.

## How the subject was bounded

For each file in either diff, the multiset of `+`/`-` lines of the unit's
patch as reviewed (`e042317ae3..1593d588bc`) was compared with the unit's
patch as it stands (`2c357c9f08..9195af0685`). 57 files carry an identical
patch across the merge. The files that differ, and so the whole subject:

| lines differing | file |
|---|---|
| 105 | `crates/topo/src/session_box.rs` |
| 91 | `crates/geom-brep/src/session_box.rs` |
| 43 | `crates/sweep/tests/a_sweep_keeps_the_frame_it_is_handed.rs` |
| 34 | `crates/geom-brep/src/extent.rs` |
| 28 | `crates/geom-brep/src/certify.rs` |
| 23 | `crates/editor-core/tests/revalue_corpus.rs` |
| 23 | `.config/nextest.toml` |
| 16 | `crates/geom-brep/tests/closed_form_limb2.rs` |
| 8 | `crates/geom-brep/src/lib.rs`, `work/sym/a-sym-posed-reading-…` |
| 7 | `crates/sweep/tests/common/mod.rs` |
| 4 | `crates/editor-core/tests/golden/m10_6_certifying_keys.txt` |
| 1 | `crates/geom-brep/tests/recourse_roster.rs` |
| new in the unit | `crates/mesh/tests/split_rulings.rs`, `crates/sweep/tests/session_box_reach.rs`, one `work/boxfinish` note, two `work/green` rows |
| gone from the unit | `scripts/gates/lever-fixtures.counts` (deleted on main) |

Each was read in full as a delta; `git show --cc 94ef77b7c9 -- crates` (ten
files, 1 634 lines) was read for the hunks that are neither parent's.

## Findings

### MINOR

**m1. The finished-body fold's read of an edge's own points has no failing
row left** — `crates/sweep/tests/session_box_reach.rs`
`an_arc_whose_middle_alone_is_past_the_box_refuses_past_it`;
`crates/topo/src/session_box.rs:462` (`reach_of`). The row's doc still says
"*Breaks if* stage 3 drops the edges' own points", and on main it does. On
the head the arc is refused at its certification before any body exists, so
the row now pins the certifier and cannot see the fold. Mutant, on the head:
`points = points.max(edge_walls(..))` removed from `reach_of`; topo's whole
lib fast set stays green (`cargo nextest run -p topo --lib --no-fail-fast
--profile ci`: "3909 tests run: 3909 passed"), while the same mutant flips
278 of the 3 780 reads of D1's dump (its curved bodies) from `OutsideSessionBox` to
`SessionBoxUnshown` (a definite refusal read as a limit, on bodies that reach
the gate as images of `map_isometry`). The edit is right for what the door
does today; what is missing is a row in topo that builds the arc in the box,
carries it out as `beyond` does, and reads the fold, and a note to the row's
owner (OFFER; "reviewer r1"), which the lane did not leave. The main-side
half of the demonstration (the same mutant turning this row red on
`2c357c9f08`) is under "What was executed". Confidence: **sure** that no topo
lib row catches it; **likely** that no sweep row does (the sweep suite was
not run under the mutant on the head; the one row built for it is
certification-first by its own new assertion).

**m2. `edge_points_reach`'s doc names a caller it no longer has** —
`crates/geom-brep/src/session_box.rs:306-307`: "The one inside read of an
edge: certification's ask and the finished-body fold (`topo::session_box`)
read it here." After the merge topo reads OFFER's `edge_walls`
(`crates/topo/src/session_box.rs:514`), and `edge_points_reach` has exactly
one caller, `edge_in_box`. The module header (lines 10-15) says it right.
The sentence is the kind another reader builds on (it claims a single home
that is now two readers of `edge_coordinate_along_below`). Confidence:
**sure**.

**m3. topo's module header still states main's premise for the exact arm** —
`crates/topo/src/session_box.rs:16-18`: "`geom_brep::edge_coordinate_along_below`,
exact on lines and circle arcs". On the head the arm is exact on every conic
arc (`cover_is_exact(_, CoverRead::Coordinates)`), which is the one place
the head's topo finding is meant to differ from main's (an ellipse arc's
crest between samples: main `SessionBoxUnshown`, head `OutsideSessionBox`).
The sentence is main's, true there, and was carried through the merge
unchanged: the doc rotted, the code is as intended. Confidence: **sure**.

**m4. The re-worded extent row no longer fails for the defect main wrote it
for** — `crates/geom-brep/src/extent.rs`
`an_exact_cover_reads_each_signed_coordinate_at_its_corners`. Main's
"*Breaks if* … the box of a carrier whose cover is not its own" was held by
the ellipse half (a loose box must be ignored). The ellipse now reads the
box, rightly, and the row holds no carrier whose box must be ignored, so
"every cover's box is exact" passes it. The guarantee is held elsewhere, by
one row: mutant `cover_is_exact(_, Coordinates)` always true is red on
`geom_brep::session_box::tests::a_splines_cover_alone_past_the_box_is_the_limit_at_the_three_minting_doors`
(executed). That row is the certifier's; nothing on topo's side of
`edge_coordinate_along_below` (`edge_walls`) holds it. A spline or spiric
half in the extent row would put it back where main had it. Confidence:
**sure** on the row; **likely** on "no topo row".

### NOTE

**n1. The brief's premise about `crates/geom-brep/README.md` is wrong** — it
does not speak of the session box (`grep -c -i 'session.box'`: 0; topo's
README: 0). The contract is `crates/geom-core/README.md`, "Float rounding",
"The session box", which the PR body cites correctly and which the head
meets as read: one predicate, cover from outside and points from inside,
"certification asks it of an edge with its ends". Confidence: **sure**.

**n2. The pinned cone row no longer does what its name says at the default
ε** — `crates/mesh/tests/split_rulings.rs`
`a_split_beside_a_large_cones_rim_end_meshes`. At the default ε it returns
after asserting the revolve's refusal; main's `unread_volumes() == 3` for the
1000 cone survives only in an assertion message. This is the PR body's
headline disclosure, Ev's ruling covers it and the row names the unit that
restores it, so nothing is owed beyond what is filed; noted because the
refusal is matched by parsing `Debug` text for
`"OutsideSessionBox { margin: MarginDiag(Value("`, which a reordering of
`MarginDiag` turns into a red with no bearing on the box. Confidence:
**sure**.

**n3. The boss pin's two counters move by different amounts and the doc does
not say why** — `crates/editor-core/tests/revalue_corpus.rs`
`revalue_boss_union_apart_to_its_parting`: `2557 → 2608` (+51) and
`4030 → 4072` (+42), where the plate row moves +78 / +78 and the stated
mechanism is "one `session_box_reach` per certified edge". Not re-measured
here (editor-core was not built). The pin I did re-take (below) moved by the
ask alone. Confidence: **unsure** whether anything is wrong; the asymmetry
wants one sentence.

**n4. Two of main's rows the unit does not touch leave the per-PR gate** —
`.config/nextest.toml`: `sweep::all …a_revolved_circles_latitude_over_a_centre_box_is_exact`
(0.68 s) and `geom-brep plane_eq::tests::a_sign_factor_in_either_normal_or_both_costs_no_proof`
(0.44 s) go to the slow set because this diff's tokens select them for the
0.25 s bar. That is the repo's rule applied, and the comment says how they
were timed; noted because neither is this unit's row and neither owner was
told. Confidence: **sure** on the fact, **unsure** that it matters.

**n5. `BOXFINISH`'s far-pose bulge row has no witness left for its
subject** — `crates/sweep/tests/a_sweep_keeps_the_frame_it_is_handed.rs`
`a_far_poses_table_bulge_is_refused_typed_at_the_door`. The new expectation
is right (the witness stands 5 000 km out) and the owner is told on its row
(`work/boxfinish/a-recorded-radial-…`, dated note, "whoever takes the row
decides whether it still stands"). The row's name still says "typed at the
door", which it is, by another door's type. Confidence: **sure**.

**n6. A non-finite point is handled at two levels that do not meet** — the
certifier drops each non-finite point before its fold
(`edge_points_reach`), so a NaN end beside an end 5 km out is a point past
the box; topo's fold does not (`vertex_walls`, `edge_walls`, then the core's
`reads_finite` guard), so the same edge in a body leaves the cover's
refusal. Both refuse; the arm differs. This is the unit's reviewed
behaviour and main's, unchanged by the merge; the core itself agrees with
itself on raw non-finite input (D1 below). Confidence: **likely** (read, not
built as a body).

**n7. The hosted run did not run the demos, the interval backend, the Python
suite, the STEP export fixtures or the tour at 1e-12** (all `skipped` on run
48889693612). The PR body's demo evidence (tour 107/107, none refused) is
from head `83aaad76`, about 5 000 commits of main ago. The tour is where
"a body main builds now refuses" would show for a demo step added since, by
the scaffold circle the PR body discloses. I did not run it: the budget went
to confirming the two reds on main. Confidence: **sure** it was not run;
**unsure** whether it would move.

## Claims

**D1. One rule, same answers — stands (executed).**
- *Scalar against `Walls`, one call.* A row over 5 400 regions
  (`region_in_box` handed a box's `box_reach` and the largest
  `|coordinate|` of a point, against `Walls::of_box` and `Walls::of_point`
  of the same): cover present and absent; coordinates `0, 999, 1000 ∓ 1e-3,
  1e-6, 1e-9, 1e-12, 1000, 1001, 1e300, +∞, NaN` on either side; on one
  axis, on the box's corner (all three), and beside an offset point.
  `review: 5400 regions, 0 disagree` on in / point / unshown / uncovered.
- *Head against main, topo's finding.* One row, the same source in both
  trees, dumping `in_session_box` and `in_session_box_at` on 1 890 images
  (a brick, a slab, a sphere cap, a cone cap, a seamless cone band; unturned
  and turned 0.3 about `z` and 0.7 about `x`; carried toward each of the six
  walls and three corners; far coordinate `900 … 1000 ∓ 1e-12 … 1e6`), each
  finding printed with its walls and margins. 684 admitted, 1 200 refused
  past the box, 6 unshown; the two dumps are byte-identical
  (`md5 d8db5512…` both).
- *Read.* `past_the_box_as`'s margin is `Lever::session_box().length() −
  reach`, and `Lever::session_box()` is `T::from_f64(SESSION_BOX_EXTENT)`
  (`geom-core/src/predicate.rs:996`), main's `box_margin` to the bit; the
  decision door is the same `k_stats::decide_reported`; the indeterminate
  arm is `None` in both; `inside` is taken only after the cover fails to
  decide, as on main. The decision names are unchanged.
- *Where head and main are meant to differ, and do:* an ellipse arc's own
  points (m3). Not built as a body; D3 measures the read.

**D2. The shape — stands (read only), with style findings S1–S5.** One
rule, not two behind a name: `region_in_box` is the only place the
cover-then-points order and the non-finite guard are written, and both
implementors decide through `past_the_box_as`. Nothing of topo's copy is
left: `box_margin`, the local `past`, `cover_reach`, `Walls::is_bounded` and
the two name constants are gone (grep over `crates`, `docs`, `scripts`:
`box_margin` and `reach_in_session_box` appear only in `work/oneround/log.md`
history). What is left over is m2 and S1.

**D3. `extent.rs` — stands (executed).** Nine carriers (ellipses flat,
tilted, tilted and 900 m out at 40 × 7 and 49.99 × 49, a 1 µm ellipse at
`x = 999.9999`, the 1000.003 × 1 ellipse; circles tilted, far, tiny) over
five spans each, the cover's world box read through
`edge_coordinate_along_below` against 400 001 dense samples per wall. The
box is never below the dense maximum by more than `7e-18`, and above it by
at most `1.3e-9` on a full turn of a 40 m carrier, which is the dense
sampling's own shortfall (`r·Δt²/8 ≈ 1.2e-9`); on short spans the two agree
to `1e-11` or exactly. An ellipse reads as tight as a circle. The sampled
arm, main's read of an ellipse, falls short of the arc by up to `0.45 m` on
the same carriers, which is the defect the unit's arm closes. The re-worded
row: m4.

**D4. The recourse arms — stands (read only).** `CertifyError::with_own_end`:
past the box → `SESSION_BOX_RECOURSE`, `Err(Aborts)`; unshown → the same
text, `Ok(Refusal::Limit)`; uncovered → `NOT_YET_ENDING` as a limit where its
cause is one, else `End::Defect`. That is the gate's table arm for arm
(`topo/src/validate.rs:6122-6127` and `:6025`), and one recourse for the
box's decision as `[tolerance.recourse]` (i) asks. `decided()` is `None` for
the three, `classify_certify` lists them among the arms `ending` always
ends, `finish.rs` keeps them in family `SessionBox`. No arm lost or doubled
against either parent in the `--cc` of `certify.rs` and `validate.rs`.

**D5. Main's rows that were changed — stands in part (executed for one,
read for the rest).** The five topo `session_box` rows: right, and the fold
is still what refuses them (they ran green; the image is unasked). The arc
row: right expectation, guarantee lost, owner not told (m1). The bulge row:
right, owner told (n5). The cone row: n2. The extent row: m4. The washer
pins and the revalue pins: D6. `closed_form_limb2`'s `kernel_limit` helper:
removed with its last caller, right. No other row of main's turned up in
the delta table above.

**D6. The pins — stands (executed, one pin).** topo
`chart_region::from_computed_rows::the_interior_witness_enters_as_computed`,
with check 0 switched off by an environment variable in one binary: off,
`Revalued { kept: 1181, opaque: 117, laundered: 0 }`, which is main's pin
(`main:crates/topo/src/chart_region.rs:6814`, `kept: 1181`); on, the row
passes at 1217. The whole move is the ask. The editor-core and sweep pins
were read, not re-taken (n3).

**D7. The merge itself — stands (executed for markers and deletions, read
for dropped hunks).** No conflict marker under `crates`, `scripts`, `work`,
`docs`, `.config`, `.github`. No file main deleted between `e042317ae3` and
`2c357c9f08` exists on the head (`lever-fixtures.counts` is gone). Dropped
hunks: by the delta table, 57 files carry the reviewed patch unchanged over
main's new text, so nothing of main's is missing there beyond what the
reviewed unit removes; the rest were read hunk by hunk and what they remove
of main's is listed under D1, D3 and D5.

**D8. The run — stands (executed).** Run 48889693612, by its record: change
filter, lint (fmt, clippy `--all-features`, gates, rustdoc), tools, mesh
budget meter, corrupt input, `test (kernel)` and `test (app)` (default ε,
1e-6 and 1e-12, the time check, doc-tests, the slow-set name check) all
`success`; `slow set` `failure` at its test step, "148 tests run: 146
passed, 2 failed"; `gate ok` `failure`. The two reds, built and run here on
`2c357c9f08` in its own worktree and target dir:
- `cargo nextest run -p geom-brep --test all --ignore-default-filter
  --profile ci recourse_roster::every_decided_name_is_read` → `a site names
  the const WALL_FRAME, not declared a carrier:
  curve_face/carrier_distance.rs: WALL_FRAME`, the hosted message.
- the same for `-p sweep …each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage`
  → the hosted message, the same three rows (`split circle ±1.0000000000000002e-6`,
  `bulge cw ±1.5625e-11`, `fillet ±1.0000000000000002e-6`), 624 s.
Both are main's. What the gate did not run: n7.

**D9. What newly refuses — stands (read, with D1's execution).** The gate
admits on the cover alone (`within`, unchanged, and byte-identical findings
on 3 780 reads), so the reconciliation admits nothing main refuses and
refuses nothing main admits at the gate; it changes which refusal an
ellipse-edged body past the box gets. Everything else that newly refuses is
the certifier's ask, the unit's approved content, with the cone scaffold the
PR body states.

## Style

Questions exercised: Q1 (prose sweep and a data read of the two inside
reads), Q2, Q3 (three mutants), Q4 (the doc sentences the merge moved under),
Q5, Q7, Q8 (`crates/geom-brep/src/session_box.rs` end to end;
`crates/topo/src/session_box.rs` lines 1-760). Not exercised: Q6 beyond the
pins.

- **S1 (Q1).** `crates/geom-brep/src/session_box.rs:310` `edge_points_reach`
  and `crates/topo/src/session_box.rs:514` `edge_walls` are two inside reads
  of one edge over the same six walls: one spells the walls as six closures
  (`p.x, -p.x, …`), the other as `BoxWall::ALL.map(along)`; one folds the
  ends in and filters non-finite points, the other leaves both to its
  caller. The reviewed unit had one. The scalar is the fold of the walls,
  and the code does not say so. **sure** that they are parallel; **likely**
  that they will drift (n6 is the first place they already differ).
- **S2 (Q7).** `BoxRefusal<U, P = MarginDiag>`: the field is `margin: P` and
  documented "metres (negative)", but for topo `P` is `PastWalls`, and topo
  destructures it as `Point { margin: walls }`. The default says "a margin";
  the second use says "not a margin". **sure**.
- **S3 (Q7).** `BoxReach` is a blanket impl over every `Decide` scalar plus
  one struct. It works, and it is one rule. I would have had the scalar
  reading be `Walls` folded, or the core take the per-wall reach and the
  certifier read its farthest wall, so that there is one reach type and no
  trait; the trait exists to keep the certifier's report a single margin.
  Taste. **unsure**.
- **S4 (Q1).** `reads_finite` is `is_bounded` on a scalar;
  `edge_points_reach` filters with `geom_core::is_finite_length`. Two
  spellings of "a finite reading" inside one rule that its own doc says is
  "applied twice". **unsure** whether they differ on any lane.
- **S5 (Q1).** `topo::points_reach_in_session_box`
  (`crates/topo/src/session_box.rs:~609`) decides the box without
  `region_in_box`: its own `NaN → +∞`, then `past_the_box` under
  `SESSION_BOX_REACH` for what is a points read. Main's door (VGEOM), kept
  as main had it; a third reading of the rule beside the core. **likely**.
- **S6 (Q2).** `region_in_box`'s doc spends eight lines on why the rule is
  applied twice (`max` poisons on NaN). The comment reconciles two sites;
  that is the Q2 shape, and S1 is the code it is covering for. **likely**.
- **S7 (Q3).** `crates/sweep/tests/common/mod.rs`
  `refused_by_the_session_box`: at an edge it accepts any margin in
  `[want − 1e-9·reach, 0)`. Argued in the PR body (build order); it is
  monotone the easy way, so a refusal of the wrong edge 1 µm past the box
  passes it. Carried from the reviewed unit, re-read because main's helper
  changed under it. **sure** on the shape.
- **S8 (Q5).** Three rows now carry names their bodies do not do at some
  ε: `a_split_beside_a_large_cones_rim_end_meshes` (n2),
  `an_arc_whose_middle_alone_is_past_the_box_refuses_past_it` with its
  "Breaks if" (m1), `a_far_poses_table_bulge_is_refused_typed_at_the_door`
  (n5). One class: a row re-pinned to the box keeps its old claim. The PR's
  fixture table has some thirty more re-pins from before the merge that I
  did not re-read for it. **likely**.
- **S9 (Q8).** `crates/geom-brep/src/session_box.rs` is 779 lines of which
  about 420 are rows; the module reads in one sitting and its header is
  true. Nothing accumulated. **sure**.

## What was executed, and what was only read

Own target dirs outside the worktrees (`/home/user/review-target` for the
head, `/home/user/review-target-main` for `2c357c9f08` in a second
worktree); a `Compiling geom-brep` / `Compiling topo` line was seen in each
before a result was trusted. All probes and mutants were temporary and are
not on this branch; the head's tree was restored (`git checkout -- crates`)
before this file was written.

Executed:
- the scalar-against-walls row (5 400 regions) on the head;
- the findings dump (1 890 images, two doors) on the head and on main,
  compared byte for byte;
- the conic box probe (45 carrier-span pairs against dense samples) on the
  head;
- three mutants on the head, by environment switch in one binary: check 0
  off (D6); the fold's `edge_walls` dropped (m1; topo lib, ci profile, 3 909
  green); `cover_is_exact(_, Coordinates)` always true (m4; red on the
  spline limit row);
- the two inherited reds on main's tree (D8);
- the hosted run's record, job by job and step by step, and the slow-set
  job's log;
- the fold mutant of m1 on main's tree against the sweep arc row
  (`session_box_reach::an_arc_whose_middle_alone_is_past_the_box_refuses_past_it`):
  mutant off, PASS; mutant on, FAIL at `session_box_reach.rs:492` with
  `SessionBoxUnshown { walls: … X, positive: true …, margin: -5.0 }`. So on
  main the row is the fold's guard, and on the head (where it matches
  `OutsideSessionBox { margin: …` of an edge's certification) it is not.

Read only: `certify.rs`'s and `validate.rs`'s recourse arms (D4); the
editor-core, sweep and mesh pins other than the one re-taken; the `work/`
rows and notes; `nextest.toml`; the sweep suite under any mutant on the
head; the demos, the interval lane and the Python suite (not run, n7).
