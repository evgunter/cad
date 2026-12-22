# Review of PR 9767 — the face-pair door

Head reviewed: `b72f9938aa8ef15869b5b2f5ff46bdc80362b60a` (frozen), into
`oneround/ev-definite-sign`; merge base `a147c6195c515458e3ca8339ba521a4c32ad0025`.
Brief: `briefs/review-face-pair-door.md` @ `ee59fcc160`.

No other review of this PR was fetched, checked out, read or glimpsed.

## VERDICT

**NOT-MERGEABLE-AS-IS.**

The door itself held up under everything I ran at it: in valid bodies I found
no `Two` without a point of the face past the band, no inside point minted
outside its face (127 faces, 0 bad points), and the mutants I planted in the
verdict and the inside-point mint went red (two in the tilt's sphere and cone
arms survive, m7). What stops the merge is around the door, not in it:

- the required hosted run on this head is red on the PR's own files and rows
  (M2, M3); its lint job stopped before gates, rustfmt, clippy and rustdoc
  ran at all, and rustdoc is red on the diff when run locally;
- the owed cylinder outcome in the body, the half of the "may newly refuse"
  report that goes to Ev, was measured on a face whose region is the
  complement of the patch, and is wrong for the patch the row names (M1).

## MAJOR

### M1. The body's cylinder outcome is an artifact; the row's cylinders newly refuse over k = 9…19, and the body says they do not — DEMONSTRATED

`analysis/oneround/face-pair-door/fpd_probe.rs` (the cylinder loop, lines
82–86), PR body "C — the spec's own" table and the paragraph under it.
Confidence: **sure** on the measurement, **likely** on the severity.

The body reports for the row's "two coaxial-but-tilted cylinder faces of
length 1": base `Two ≥ 10`, head `Two ≥ 10`, and explains that "the point
inside a face brings their Two back to base's k=10: the tilt stands farthest
from the shared rim inside the face, and a known point there decides it".
The probe builds its faces with `cyl_wall_sheet` and never gives them a side.
That fixture's own doc (`crates/topo/src/test_support_fixtures.rs`, above
`cyl_wall_sheet`) says its wall is left sense `true` with a loop that bounds
the sense-false side, and that "a row that reads which points the wall holds
gives it a side with `set_sheet_sense`". So the placement door reads face
`a` as the *complement* of the patch, and the inside points it mints for
that face stand outside the patch: at θ = 10ε…19ε the door answers `Two` at
`(1, 0, 1.0)`, a point at z = 1.0 on a patch whose z runs over ±0.5, half a
unit outside the face's own cover. Over the patch itself the true stand-off
is at most 0.5·θ, i.e. 5ε…9.5ε: in band.

With each sheet given the side its loop bounds (probe `rp_cylinders_sided`
below), the row's cylinders read:

| k (θ = k·ε), length 1 | base | head |
|---|---|---|
| 0.5 | One | One |
| 1, 1.5 | Undecided | One |
| 2, 3, 5 | Undecided | Undecided |
| 9, 10, 14, 15, 19 | **Two** | **Undecided** |
| ≥ 20 | Two | Two |

The same at ε = 1e-12 and 1e-6. So the cylinders have the cubes' window and
more: k = 9…19 newly refuses, where the body tells Ev nothing newly refuses
on cylinders past k = 5. The row asks for this outcome "at each ε, base and
head" under "May newly refuse (report to Ev before landing)". The refusal
itself is the honest answer (no point of either patch stands past the band);
it is the report that is wrong.

```
$ CAD_TOLERANCE_EPS=1e-9 cargo nextest run --profile ci -p topo --lib --run-ignored only \
    -E 'test(/rph_cylinders_two_point|rp_cylinders_sided/)' --no-capture -j 1
PROBE cyl2 k=10 Two at (1.000000,0.000000,1.000000) floor=10.000eps margin=…
PROBE cyl2 k=10 face a: inside=["(-0.7071,0.7071,0.0000)", "(-0.2425,0.9701,0.0000)", "(-0.2425,-0.9701,0.0000)", "(1.0000,0.0000,1.0000)", "(1.0000,0.0000,-1.0000)"] …
PROBE cyl2 k=19 Two at (1.000000,0.000000,1.000000) floor=19.000eps …
PROBE cyl2 k=20 Two at (1.000000,0.000000,0.500000) …          # the real rim point
PROBE cylsided len1 eps=1e-9 k=9  door=Undecided:SameOpposite rev=Undecided:SameOpposite   # base: Distinct
PROBE cylsided len1 eps=1e-9 k=19 door=Undecided:SameOpposite rev=Undecided:SameOpposite   # base: Distinct
PROBE cylsided len1 eps=1e-9 k=20 door=Distinct rev=Distinct
```

Every inside point of face `a` above lies in the complement of the patch
(u outside ±π/2, or |z| = 1 > 0.5).

### M2. The PR's own new row is red on the hosted run at ε = 1e-12 — DEMONSTRATED

`crates/geom-brep/src/claim/rows.rs`,
`radii_that_differ_read_as_the_datum_widened_by_the_tilt` (assert at
line 1129). Confidence: **sure**.

Hosted job `test (kernel)` on this head, the ε = 1e-12 pass:

```
FAIL [eps 1e-12] geom-brep claim::rows::radii_that_differ_read_as_the_datum_widened_by_the_tilt
    panicked at crates/geom-brep/src/claim/rows.rs:1129:5:
    18.000045898247663
```

The row asserts `floor <= 18·ε·(1 + 1e-6)`. At ε = 1e-12 the radius
`1 + 20·ε` is representable only to about 1e-5 of the 20ε it adds, so the
floor reads 18.00005·ε and the bar of 1e-6 is too tight by a factor of 50.
The row passes at 1e-9 and 1e-6 (and in my local default-ε run). It is a
row defect, not a door defect, but it is a red of this PR's own making in
the required gate, and the row is the one the body cites for the
ends-swapped mutant.

Reproduced locally:

```
$ CAD_TOLERANCE_EPS=1e-12 cargo nextest run --profile ci -p geom-brep --lib -E 'test(/radii_that_differ/)'
    panicked at crates/geom-brep/src/claim/rows.rs:1129:5:
    18.000045898247663
```

### M3. The hosted lint job fails on the PR's own files, gates, rustfmt, clippy and rustdoc never ran on this head, and rustdoc is red when run — DEMONSTRATED

`analysis/oneround/face-pair-door/door_tally.py` (lines 5, 8, 15),
`analysis/oneround/face-pair-door/mutants.py` (lines 24, 42);
`crates/topo/src/boolean/carrier_pair.rs` line 188.
Confidence: **sure**.

Hosted job `lint (fmt, clippy, gates)` fails at its step "python lint
(ruff)": E401 and two E702 in `door_tally.py`, RUF005 and E741 in
`mutants.py`, "Found 5 errors". The steps after it (actionlint, the gates,
rustfmt, clippy, rustdoc) were skipped, so the body's "clippy … clean" and
the gate claims have no hosted run behind them on this head. Reproduced
locally:

```
$ ruff check analysis/oneround/face-pair-door
…
Found 5 errors.
```

Run locally in the skipped steps' place, on a clean worktree of this head:
the gates, the fence self-test, the payload sweep, rustfmt and clippy are
green; **the rustdoc gate is red**, on a link this diff broke by removing
the import it resolved through:

```
$ scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit
error: unresolved link to `CarrierVerdict`
   --> crates/topo/src/boolean/carrier_pair.rs:188:8
188 | /// ([`CarrierVerdict`]): a coincidence's margin is the one the glue door
error: could not document `topo`
ERROR: doc-gate: rustdoc rejected the workspace pass …
```

(At the base the file imports `CarrierVerdict` from `geom_brep`; the diff
drops it from the `use` and keeps the doc line.) So the hosted red hides a
second red behind it.

## MINOR

### m1. The census receives pairs it never received, its findings move, and the body says neither — DEMONSTRATED (SILENT)

`crates/topo/src/census.rs`: `one_carrier` (2437), `in_band_reading`
(7319), `confirm_face_pair`'s arm at 11900; PR body "Readers the unit's row
lists that the diff does not touch" and "E — renamed". Confidence: **sure**
that the findings move, **unsure** whether any moved finding is wrong.

The body says of these readers "None of these changed meaning" and classes
the ladder's `Escalated` → the claims' `Undecided` as "renamed, not moved …
with the same refusal and lever". It argues only the new `Unread` measure.
But at base `Undecided { relation }` reached these arms only after the
ladder's angle rungs had decided the two carriers parallel; a tilt in band
was `Escalated { rung: Parallel }` and took the other arm
(`OneCarrier::Unread`, `InBand::Unread(MayOverlap)`, `CensusEscalated`). At
head the relation of an in-band pair is read from the sense bits (curved)
or the cosine's side (planes) alone, so every in-band pair, tilted ones
included, now arrives as `Undecided { relation: Same* }` and takes
`OneCarrier::Same`, the `ThinInBand`/chart-overlap arm, and
`confirm_patch`. `census.rs` is not in the diff, and its docs still say the
relation is "the orientation [the ladder] decided first".

The findings on one body differ between base and head (probe `rp_census`: a
bracket with a block turned, offset or tilted by k·ε against it):

```
base  mode=turn   k=3.2 -> CensusEscalated×32, CensusUndecidable+MayOverlap×2, UnrecordedContact×2, UnrecordedContact+Overlap×1
head  mode=turn   k=3.2 -> CensusEscalated×32, CensusUndecidable+MayOverlap×1, CensusUndecidable+ThinInBand×1, UnrecordedContact×2, UnrecordedContact+Overlap×1
base  mode=tilt_z k=9   -> CensusEscalated×59, CensusUndecidable+MayOverlap×1, …
head  mode=tilt_z k=9   -> CensusEscalated×19, CensusUndecidable+MayOverlap×1, CensusUndecidable+ThinInBand×1, …
base  mode=turn   k=12  -> CensusEscalated×4,  CensusUndecidable+MayOverlap×2, …
head  mode=turn   k=12  -> CensusEscalated×10, CensusUndecidable+MayOverlap×1, …
```

In all 51 census probes at each ε, every in-band case is still refused
loudly at head (none reads VALID), so I demonstrated a move and not a wrong
answer. `ThinInBand` for a pair tilted in band may well be the truer word.
The defect is that a reader the brief lists changed what it answers and the
body reports it unchanged.

### m2. The door hulls an inside point into the face's cover without asking whether the two agree

`crates/geom-brep/src/extent.rs` `Reach::with_inside` (2306);
`crates/topo/src/boolean/carrier_pair/verdict.rs` lines 524–549.
BY-INSPECTION, with M1 as the demonstration on a mis-sided fixture.
Confidence: **likely**.

The cover (from the boundary) and the inside point (from the placement
door) are two readings of where a face is. Where they disagree, as on M1's
fixture, `with_inside` widens the cover to hold the point and the Some door
decides `Two` there: a disagreement between two of the kernel's own
readings becomes a confident answer instead of a refusal or a panic. In
every valid body I built the two agreed (C2 below), so this is a
missing cross-check, not a wrong answer I could reach in a finished body.

### m3. The known-point fence is weaker at head than at base in three ways — DEMONSTRATED

`scripts/gates/known_point_fence.py`. Confidence: **sure** on each case,
**likely** that it matters.

Run directly, base script against head script, on synthetic sources:

- (A) `geom_brep::Reach::<f64>::of_span(c)` under an
  `#[expect(clippy::disallowed_methods, reason = "system-libm: …")]`: base
  reports it unreasoned (exit 1), head passes (exit 0).
- (B) the same through an alias (`R::of_span(`) with the wrong reason
  family: base catches, head passes.
- (C) a free `pub fn` that places a `KnownPoint(` after an impl block is
  attributed to the impl's type (`Reach::make_known`); once listed under
  that name, an unreasoned production call `geom_brep::extent::make_known(p)`
  passes at head and is caught at base.

No production call in the tree is missed today (grep), the committed
self-test passes, and the plain gate is green. Separately, the fence does
not hold C2's "minted only at `contain::inside_point`": any call of
`InsidePoint::placed` with a `known-point:` reason passes, and the only pin
on the site is the per-file count in `system-libm-scopes.counts`.

### m4. `InsidePoint` records a margin that is always `None` and a placement kind nothing reads; `Placed::CurvedBoundary` is never minted

`crates/geom-brep/src/extent.rs` `InsidePoint` (2080), `Placed` (2088);
`crates/topo/src/contain.rs` `inside_point` (1121–1133). DEMONSTRATED for
the margin (every point minted across 133 faces printed
`margin=None`, curved ones `CurvedInterior`, planes `PlaneTrim`);
BY-INSPECTION for the rest. Confidence: **sure**.

C2 asks whether the margin recorded is the margin read. The placement door
returns a margin only with `OnEdge`/`OnVertex`; the mint accepts only
`In`; so `margin` is `None` on every mint and `placed(margin.is_some())`
never yields `CurvedBoundary`. `InsidePoint::how()` and `::margin()` have
no reader in the workspace. The doc on `InsidePoint` ("records how it was
placed and the margin that decided it, where the placement read one") and
the body's deviation on it describe a record that is in fact empty.

### m5. A row the diff edits is over its cost bar on the hosted run

topo `wedge_flush_on_a_block_top::a_wedge_tilted_in_band_over_a_block_top_refuses_every_op_on_its_bounds_margin`.
DEMONSTRATED (hosted `test (kernel)` log). Confidence: **sure**.

```
##[error]topo::all wedge_flush_on_a_block_top::a_wedge_tilted_in_band_…_bounds_margin costs 0.258 s
(fastest alone 0.280 s …; bar: added or edited in this diff: 0.25 s): make it faster, or add … to the slow set
```

The body's class E counts 196 door calls on this row; the inside-point
search runs on each in-band pair, which is the likely cost.

### m6. The hosted `demos (tour walk at eps 1e-12)` job is red on this head; I could not attribute it

Hosted log. Confidence: **unsure** whose it is.

`eps_regression::tour_runs_green_at_eps_1e_12` fails: "wall 3 (join the
loop to the bulb (annular mate)) still refuses, but NOT with the refusal it
pins (`SplineCrossingUnsettled { … why: Floor }`) — the wall MOVED". It is
not one of the reds the brief lists as main's. The base commit has no
hosted run and main's latest run skipped the job, so I have no base
reading; I did not run the 5-minute tour at base and head locally. The
body does not mention it. It needs an owner before merge: either it is the
base branch's, or the door moved a refusal in the tour.

### m7. The sphere and cone arms of the tilt door have no row that sees their bound made too tight — DEMONSTRATED (survivors)

`crates/geom-brep/src/claim.rs` `Tilt::between`, the sphere arm
(`width: (f1.origin() - f2.origin()).norm()`) and the cone arm
(`+ (t1.get() - t2.get()).abs()`). Confidence: **sure** they survive,
**likely** it matters.

Mutants R10 (sphere width set to zero) and R6 (cone rate without the
half-angles' difference) both tighten the range the tilt proves, which is
the unsound direction: a range that is too tight can prove `AllZero` for a
pair that is not one carrier. Neither turns a single row red in all of
`geom-brep` and `topo` (8521 tests, default ε). The cylinder and torus arms
are pinned (R4, R5, R7 red). I did not build the pair that reads a wrong
`One` under either mutant, so this is a gap in the rows, not a shown wrong
answer; the bounds as written I checked by hand and believe sound.

## NOTE

- **n1. Two `unreachable!` in the door rest on rounding agreeing with
  itself.** `verdict.rs` line 517 ("a face decided past the band at every
  point has a point known past it") and the `AllRefused::Disjoint` arm.
  BY-INSPECTION; **unsure**. `AllNonzero` over a cover and no known point
  past the band are decided by different arithmetic (a cover range against
  per-point stand-offs); on a body whose faces lie off their records, or at
  a knife edge, they can disagree, and the door then panics on input. I did
  not reach it.
- **n2. A perpendicular in-band plane pair loses its in-band/unread word.**
  `verdict.rs` 558–564: where `orientation()` refuses, its refusal replaces
  the `Undecided`/`Unread` one. Read only; **likely**.
- **n3. `known_inside` is "any face of either seat".** `verdict.rs` 524–533.
  A glued seat with one thick face and one sliver reads `Undecided` (in
  band), though the sliver's inside is unread. Read only; **likely**; the
  refusal is still a refusal.
- **n4. The `Unread` refusal's text asserts a cause it did not establish.**
  `merge_faces.rs` 1402–1406: "each face is too thin, or degenerate, for a
  point to be placed inside it". `Unread` also follows from a chart point
  that did not resolve, a carrier with no closed foot, a reach that is not
  a region, or a placement that refused. Read only; **likely**.
- **n5. The body's five inside-point mutants are not in `mutants.py`**,
  which the body says holds "the plants". My own plants of the same five
  are below and agree with its table.
- **n6. The mutant `tilt_definite_sign_as_two` plants `TwoKinds`, not
  `Two`.** It still goes red; the name overstates what is planted. **sure**.
- **n7. Thin faces are hard to reach at all.** A face with an edge shorter
  than about 5ε is refused at construction by the Euler operators
  (`DescriptionUncertified`, `WedgeEscalation`), so class B ("faces a few
  band-widths across") is narrower in practice than the body's wording.
  DEMONSTRATED (probes `rp_thin_bricks`, `rp_chamfer`, `rp_tiny_beside_large`).
- **n8. A ridge of height d ≤ 3ε on a long face changed class.** Base
  finished the body (two carriers by the angle rung); head reports
  `MergeableFacesAtRest` at d ≤ 0.45ε and `MergeUndecidedAtRest` at
  0.6ε…3ε, for a 100-long face. This is class A/D behaviour and loud; I
  note it because the body's lists do not name a ridge. DEMONSTRATED
  (`rp_ridge`).

## The claims

| | Claim | Result |
|---|---|---|
| C1 | No `Two` without a known point past the band | **stands (executed)** in valid bodies: every `Two` I printed carries a point and floor past the band, mutants `two_at_a_point_of_neither_face` (does not compile) and R2 red. On M1's mis-sided fixture the "known point" is not in the face. |
| C2 | `InsidePoint` minted only on `Trim(Some(In))` at `contain::inside_point`; fence holds; margin recorded is margin read | mint: **stands (executed)**, 127 valid faces, 0 points outside their face; R1, R2 red. Fence pin on the site: weaker than claimed (m3). Margin: **falsified as stated** — it is always `None` (m4). |
| C3 | What newly refuses is what the body says | **falsified** for the cylinders (M1). Cubes **stand (executed)**: base One ≤1, Escalated 1.5–14, Two ≥15; head One ≤1.5, Undecided 2–19, Two ≥20, as the body says, at all three ε. |
| C4 | The readers | `holdings.rs`, `census/in_plane.rs`, `replay.rs`, `reduce.rs`, `merge_faces.rs`, `glue.rs`, `contact_verify.rs`, `boolean/mod.rs`, `one_record.rs`: **stand (read only)**. `census.rs`: **falsified** as "unchanged" (m1, SILENT). |
| C5 | The tilt door | bounds **stand (read only)**: sphere, cylinder and cone checked by hand, torus read. Rows: cylinder and torus arms pinned (R4, R5, R7 red); sphere and cone arms unpinned (R6, R10 survive, m7). |
| C6 | Mutants | the body's seven: **stand (executed)**, all red. Its five inside-point mutants are not committed (n5); my plants of the same kind are red (R1, R2, R3, R3b, R8, R9). Of my 13, 9 red, 4 survive (R6, R10 in the unsound direction; R8b, R11). |
| C7 | Standing rules | **stands (read only)**: no f64 rounding pad in production lines of the diff; the reach is built from the faces' own covers and placed points; no refusal text advises a looser ε. |
| C8 | Gates | plain gates, fence self-test, payload sweep, rustfmt: **stand (executed locally)**. ruff: **falsified** (M3). clippy `--workspace --exclude viewer --all-targets --all-features -- -D warnings`: clean (**executed**). rustdoc gate: **falsified** (M3). |
| C9 | The hosted run | **falsified**: lint, `test (kernel)`, slow set and demos-at-1e-12 are red; of these only `enclosure_mints::every_variant_of_held_is_a_named_mint`, `offer_rows::every_withdrawn_tolerance_stays_withdrawn` and the `square_search` row are main's known reds. |

### Spec deviations

Reported in the body: its numbered list (1–15), read against the code;
I found none of them misdescribed except the record on `InsidePoint` (m4).
SILENT: the census move (m1); the cylinder window (M1).

## Mutants

Runner: the PR's `mutants.py` loop with my plants added, each run against
`geom-brep` `claim::rows` and the topo rows matching
`carrier_pair|glued_pair|contact9|a_definite_sign|a_face_a_hundred|wedge_flush|refusal_routes|merge_faces|offer_rows|splitting::gate_reads|node_probe_rows|lever_rows|face_reach|contain::|tier3_tests|side_reader|tilted_sphere|a_ring_on`
(`--profile ci`, default ε). The four survivors were then run against the
whole of `-p geom-brep -p topo` (8521 tests) and survived that too.

The body's seven (the row's six, with "one face's points only" split in two):

| Mutant | Result |
|---|---|
| `datum_at_the_balls_centre` | RED 1: `a_tilt_is_read_at_the_middle_of_the_window_along_the_axis` |
| `one_faces_claims_only` | RED 6: verdict rows `a_moved_planar_face_off_the_pair…`, `a_verdict_is_a_use_only…`, `glued_pair_rows::a_glued_verdict_is_read_over_every_face…`, tier3 ×2, `wedge_flush…` |
| `one_faces_points_only` | RED 4: `lever_rows::two_carriers_are_a_known_point_of_either_face`, `a_moved_curved_face_off_the_pair…`, `merge_faces::…a_tilt_in_band_at_the_shared_edge…`, +1 |
| `tilt_definite_sign_as_two` | RED 4: `two_lunes_are_two_carriers_by_a_point_inside_a_face`, `contact9_side_codes::a_wedge_sweep_bridges…`, tier3 ×2 |
| `abs_kept_on_the_witness` | RED 4, as the body lists |
| `tilt_ends_swapped` | RED 15 (the body says 10; my filter is wider) |
| `two_at_a_point_of_neither_face` | does not compile (E0423), as the body says |

Mine (13):

| Mutant | Plant | Result |
|---|---|---|
| R1 inside point skips the on-plane decision | `contain.rs` `inside_point`: the plane decision never returns `None` | RED 1: `a_plane_face_with_area_knows_a_point_inside_it_and_only_there` |
| R2 the mint also takes `Out` | `Trim(Some(In \| Out))` | RED 3: the same row, `a_sphere_cap_knows_a_step_in_from_each_rim_edge…`, `contact9…a_wedge_sweep…` |
| R3 `Unread` never said | `known_inside \|= true` | RED 2: tier3 `the_must_carry_rule…`, `the_second_order_band…` |
| R3b `Unread` always said | `known_inside \|= false` | RED 9 |
| R4 tilt range without `width` | `half = rate · far` | RED 6 (torus rows, cylinder lever rows) |
| R5 tilt range with `far = 0` | fold keeps zero | RED 2: `a_tilt_past_the_band_at_the_ends_proves_no_claim…`, `radii_that_differ…` |
| **R6 cone rate without the half-angles' difference** | `rate = line_tilt` only | **SURVIVED** (also the full 8521) |
| R7 cylinder datum's sign turned | `r2 − r1` | RED 3 |
| R8 candidate step 4 chords, not ¼ | `face_reach.rs` | RED 3: the lune and bicylinder rows |
| R8b no chart-window middle candidate | `face_reach.rs` | SURVIVED (also the full 8521); completeness only, cannot make a wrong answer |
| R9 `with_inside` takes no point | `extent.rs` | RED 3: the lune and bicylinder rows |
| **R10 sphere tilt without the centres' separation** | `width = 0` on the sphere arm | **SURVIVED** (also the full 8521) |
| R11 `far` read from the site only | `range_over` takes `from[0]` | SURVIVED (also the full 8521); may be near-equivalent on the fixtures there are |

R6 and R10 are filed as m7.

## What was executed, and what was only read

Executed (own target dirs outside the worktree, `Compiling topo` seen):

- head `cargo nextest run --profile ci -p geom-brep -p topo` at the default
  ε: 8521 run, 8521 passed, 1129 skipped;
- base-against-head probes in two worktrees with two target dirs, at ε =
  1e-9, 1e-12, 1e-6: 186 probe lines per tree per ε (cubes with union and
  subtract, cylinders mis-sided and sided at two lengths, thin bricks,
  chamfers, ridges, tiny-beside-large, 51 census bodies);
- head-only inside-point probes: 133 faces, each minted point checked
  against an analytic oracle for its face;
- 20 mutants (the body's 7 and 13 of mine), each against the claim rows and the door's topo rows; the 4 survivors again against all of `-p geom-brep -p topo`;
- the fence script, base against head, on 3 synthetic cases; the fence
  self-test; the plain gates (`scripts/run-gates.sh`, exit 0 with
  `GATE_BASE` the merge base); `payload-rung-sweep.py --check` (exit 0);
  `cargo fmt --all --check` (exit 0); `ruff check` (5 errors);
- the hosted check runs, read through `gh api` with their logs.
- clippy (the CI's first invocation, exit 0); the rustdoc gate's workspace pass (exit 1, M3);
- the slow rows of `geom-brep` and `topo` that the hosted slow set does not
  select and whose names reach the door (`--ignore-default-filter`,
  `not default() & test(/carrier_pair|merge_faces|glued|wedge|tier3|refusal_routes|offer_rows|census|node_probe|contact|claim|definite_sign|face_a_hundred/)`):
  72 run, 70 passed, 2 failed. Both reds are main's:
  `offer_rows::every_withdrawn_tolerance_stays_withdrawn` (the brief's
  list) and `coincident_line_wedges::asymmetric_keels_subtract_as_a_valid_slit`
  (`Refused(Budget { stop: Pairs … })`, filed as
  `work/green/main-red-the-asymmetric-keels-slit-runs-out-of-cell-pairs.md`);
- the ε = 1e-12 red of M2, reproduced.

Only read: the torus tilt bound; `glue.rs`, `contact_verify.rs`,
`one_record.rs`, `boolean/mod.rs`, `holdings.rs`, `census/in_plane.rs`,
`replay.rs`, `reduce.rs`; the READMEs' diffs; the sweep, editor-core and
step-import rows; the door meter and tally scripts (not re-run). Not done:
the tour at base and head (m6); bicone and torus-lens bodies for class A;
a fillet strip (kinds differ, so the door answers `TwoKinds` before any of
the changed code runs — read only).

## Style

Questions exercised: **Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8** (Q8 on
`carrier_pair/verdict.rs`, read end to end, and `face_reach.rs`, whole).

- **S1 (Q4). The prose still says "the ladder" where the ladder no longer
  decides.** `census.rs` 2416, 2424, 11895; `holdings.rs` 95;
  `carrier_pair.rs` 37, 64, 116, 168–170, 297, 727, 779;
  `merge_faces.rs` 3, 1178. The body's deviation 9 says the ladder keeps no
  topo production caller. `census.rs` 2416 ("by the orientation it decided
  first") is the sub-case where the code drifted from something meant to
  hold (m1), not a rotted sentence. A class: I would sweep every "ladder"
  in `crates/topo/src` (several hundred hits). **sure**.
- **S2 (Q1). `CoincidenceMeasure::Unreadable` and `::Unread`** sit side by
  side in one enum (`carrier_eq.rs` 200, 205) with one letter-group between
  them and different meanings (a blocked row; no inside point). **sure**
  they will be confused; taste.
- **S3 (Q1). `contain::inside_point` is a second spelling of
  `face_placement`'s plane-then-place shape** (`contain.rs` 1102–1137 beside
  `face_placement`), with its own on-plane decision under its own decision
  name. Two readers of "is this point in this face" that can drift.
  **likely**.
- **S4 (Q5). `carrier_pair_arm` and `cylinder_pair_data` promise the
  kernel's reading.** `carrier_pair.rs` 285–320: "so it and the kernel
  decide one cylinder's data alike". The kernel's door no longer decides on
  these data; they are kept for the editor replay alone. **likely**.
- **S5 (Q2). The `cover-reader:` comment in `inside_candidates`**
  (`face_reach.rs`, above `bounded_chart_window`) is a long argument that a
  looser window is harmless because the placement door decides each
  candidate. It is true as far as I can tell, and it is the kind of
  justification the lane says to flag: the soundness of every inside point
  rests on the placement door alone, and M1 is what that looks like when
  the door's reading of the face is not the cover's. **likely**.
- **S6 (Q3). Rows that take a typed refusal as a pass.** The body's class C
  natural row (`two_rods_one_tilted_union::a_rod_turned_1e_8_about_x`, "it
  accepts a typed refusal and passes") moved Two → InBand without going
  red. A row that accepts either an answer or a refusal cannot see a
  decided case become a refused one, which is exactly this PR's risk
  surface. **likely**; a class — I would look at every sweep row matching
  "answers or refuses".
- **S7 (Q3). `radii_that_differ…` asserts a bar in units of ε that is
  tighter than f64 at one of the three ε** (M2). The sibling rows in
  `claim/rows.rs` that compare against `k·ε·(1 + 1e-6)` with a `1 + k·ε`
  radius are the same shape; I did not check each. **likely**.
- **S8 (Q6). Measurements in the body with no guard.** The probe table
  (cubes, cylinders) is a measurement the "report to Ev" rests on;
  `fpd_probe.rs` is under `analysis/`, not a row, and nothing goes red when
  the numbers move — which is how M1 stood. **sure**.
- **S9 (Q7). The Some door is asked twice over the same boundary points**
  (`first_known` before the claims, again after `with_inside` over boundary
  plus inside points). Works; I would have asked the second time over the
  new points only. Taste; **unsure**.
- **S10 (Q7). `inside_candidates` is one 90-line function** doing window
  bookkeeping, a chart read per boundary point, and the edge steps, with
  `Plane` matched three separate times. **likely**.
- **S11 (Q2/Q5). `with_inside`'s doc** says the cover is "hulled with them
  as every constructor's is": the sentence presents as routine the one
  place a cover grows from a reading other than the boundary's (m2).
  **likely**.
- **S12 (Q6). Deviations 2 and 3** (first point not farthest; Some before
  All) are argued as improvements and I agree for 2; 3 is justified by an
  editor-drive side effect (an escalation in the log triggers bisection),
  i.e. the door's order of asking is shaped by a consumer of its log.
  Unscheduled. **unsure**.
- **S13 (Q8). `verdict.rs` read whole:** `read` is now about 250 lines with
  four early returns and two `unreachable!`; the held/sides/inside triple
  is rebuilt three times in slightly different shapes. Nothing wrong found
  beyond n1–n3; it is at the size where the next unit should not add to it.
  **likely**.

## Rubric

- **Idiom and structure: 3.** The claim types and the fenced constructors
  are good; the door's `read` and `inside_candidates` are long, and the
  inside-point record carries dead fields.
- **Test quality: 3.** The mutants are real and red, and the new rows pin
  the inside point well; but one new row is red at 1e-12, the owed probe
  measured the wrong face, and rows that accept a refusal hid a move.
- **Doc and comment honesty: 2.** The body's cylinder paragraph explains an
  artifact as a property of the design, "renamed, not moved" and "none of
  these changed meaning" do not survive a base/head census run, and the
  ladder prose is stale across the readers.

## Liftable rows

The probes below ran as `#[cfg(test)] mod` files of `topo` (`crates/topo/src/`),
`#[ignore]`d, on base and head. They are probes (they print); the two that
would make rows are `rp_cylinders_sided` (the owed outcome, on a face that
holds its patch) and the inside-point oracle `check`.

The whole of both files is beside this report (`probes/review_probe.rs`, common to base and head; `probes/review_probe_head.rs`, head only), with the two scripts that install and run them. Mount each as `#[cfg(test)] mod …;` in `crates/topo/src/lib.rs`. The rows the findings rest on:

```rust
/// The row's cylinders, each sheet given the side its loop bounds
/// (`set_sheet_sense`), so each face holds its patch.
#[test]
#[ignore = "review probe"]
fn rp_cylinders_sided() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let half = core::f64::consts::FRAC_PI_2;
    for (len, name) in [(0.5, "len1"), (5.0, "len10")] {
        for k in [0.5, 1.0, 1.5, 2.0, 3.0, 5.0, 9.0, 10.0, 14.0, 15.0, 19.0, 20.0, 21.0, 30.0, 100.0] {
            let theta = k * band.zero();
            let mut a = Body::<f64>::new();
            let fa = cyl_wall_sheet(&mut a, CylFrame::canonical(1.0), (-half, half), (-len, len), tol);
            crate::test_support_fixtures::set_sheet_sense(&mut a, fa, geom_brep::FaceSense::ALONG, tol);
            let mut b = Body::<f64>::new();
            let fb = cyl_wall_sheet(&mut b, CylFrame::tilted(1.0, theta), (-half, half), (-len, len), tol);
            crate::test_support_fixtures::set_sheet_sense(&mut b, fb, !geom_brep::FaceSense::ALONG, tol);
            let read = carrier_pair_relation(&a, fa, &b, fb, band);
            let rev = carrier_pair_relation(&b, fb, &a, fa, band);
            eprintln!("PROBE cylsided {name} eps={:e} k={k} door={} rev={}", band.zero(), door(&read), door(&rev));
        }
    }
}

/// The row's cylinders: which point decides `Two`, and where it stands.
#[test]
#[ignore = "review probe"]
fn rph_cylinders_two_point() {
    let tol = Tol::witness();
    let band = band();
    let half = core::f64::consts::FRAC_PI_2;
    for k in [5.0, 9.0, 10.0, 14.0, 19.0, 20.0, 30.0] {
        let theta = k * band.zero();
        let mut a = Body::<f64>::new();
        let fa = cyl_wall_sheet(&mut a, CylFrame::canonical(1.0), (-half, half), (-0.5, 0.5), tol);
        let mut b = Body::<f64>::new();
        let fb = cyl_wall_sheet(&mut b, CylFrame::tilted(1.0, theta), (-half, half), (-0.5, 0.5), tol);
        let sense = a.get_face(fa).unwrap().sense;
        b.set_face_sense(fb, !sense).unwrap();
        let read = crate::boolean::carrier_pair_decided(&a, fa, &b, fb, band);
        let what = match &read {
            Ok(Ok(crate::boolean::PairVerdict::Two(two))) => { let q = two.point().point(); format!("Two at ({:.6},{:.6},{:.6}) floor={:.3}eps margin={:?}", q.x, q.y, q.z, two.floor() / band.zero(), two.margin()) }
            other => { let s = format!("{other:?}"); s.chars().take(60).collect() }
        };
        eprintln!("PROBE cyl2 k={k} {what}");
        for (n, body, f) in [("a", &a, fa), ("b", &b, fb)] {
            let ins = crate::face_reach::face_inside(body, f, band);
            let pts: Vec<String> = ins.iter().map(|p| { let q = p.point(); format!("({:.4},{:.4},{:.4})", q.x, q.y, q.z) }).collect();
            let known: Vec<String> = crate::face_reach::face_region(body, f, band).unwrap().known().iter().map(|p| { let q = p.point(); format!("({:.3},{:.3},{:.3})", q.x, q.y, q.z) }).collect();
            eprintln!("PROBE cyl2 k={k} face {n}: inside={pts:?} known={known:?} faces_in_body={}", body.faces().count());
        }
    }
}
```

The inside-point oracle (head only): every point `face_inside` mints is checked against a predicate written apart from the placement door.

```rust
/// Returns the count of minted points the oracle rejects.
fn check(name: &str, body: &Body<f64>, face: FaceKey, oracle: impl Fn(Point3<f64>) -> bool) -> usize {
    let inside = crate::face_reach::face_inside(body, face, band());
    let mut bad = 0;
    let mut pts = String::new();
    for p in &inside {
        let q = p.point();
        let ok = oracle(q);
        if !ok { bad += 1; }
        pts.push_str(&format!(" {}({:.4},{:.4},{:.4}){:?}/{}", if ok { "" } else { "BAD" }, q.x, q.y, q.z, p.how(), if p.margin().is_some() { "m" } else { "-" }));
    }
    eprintln!("PROBE inside {name} face={face:?} minted={} bad={bad}:{pts}", inside.len());
    bad
}
```

