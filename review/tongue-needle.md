# Review: tongue-needle (PR 9512), first review, letter M

- **Frozen head reviewed:** `592efe089f` (branch `embedcorner/tongue-needle`, merge-base with main `8bb750d9d5`).
- **Verdict:** **NOT-MERGEABLE-AS-IS**
- **Findings:** 1 MAJOR, 5 MINOR, 7 NOTE (style findings are listed separately under `## Style`).

Line numbers are at the frozen head. "Band" is `(ε, Kε)`; "a band of angle" means `Kε` radians at lever 1.

## Summary

The new refusal `OpensWithinBand` rests on a lemma: a pair of cells that both hold the vertex `V`
can never be parted by a first-order separator, at any depth, so refusing at once loses nothing.
The lemma is false. A coarse cell pair that holds the whole shared edge `E` (both of its ends)
is certified by the carrier arm at a rate read at `E`'s *other* end, and the walk then never asks
a cell that holds `V` alone. Because the guard fires at depth 0, on the root's `Split`, it pre-empts
that certificate. I built a valid body (a thin wedge on a hinge one unit long, obtuse at one hinge
end) that main certifies `Embedded` at both scalars and this head refuses `OpensWithinBand`.
That is a wrong-way move on a body outside the witness family: claims 1 and 2 are falsified.

Inside the tongue family itself I found no wrong-way move: where the head refuses, main's reading
runs out of budget, as the PR says.

## Claims

### 1. The refusal is never wrong-way — **FALSIFIED** (DEMONSTRATED, confidence high)

Fixture (test helper `the_hinge` in the probe branches below): faces `A` (in `z = 0`) and `B`
(the same pentagon rotated about the x-axis by `phi`), sharing the hinge `c0–c1` of length 1 on
the x-axis, closed by four small walls. `phi = 5·Kε = 5e-8`; `A = c0(0,0) c1(1,0) c2(5.981,0.436)
c3(5.854,1.890) c4(0,2)` so the corner at `c1` is 175° (convex, obtuse) and the corner at `c0`
is 90°. The far corners stand 2.2, 9.5 and 10 bands apart. The body builds and passes tier 3.

| reading | pair A,B at f64 | pair A,B at Interval | whole body |
|---|---|---|---|
| guard disabled (= main's `departure`) | `Embedded`, 38 splits, 9 cell pairs certified | `Embedded` | `Embedded` (18 candidates, 57 splits, 28 certified) |
| frozen head | `Refused(OpensWithinBand)` at depth 0, 0 splits | same | refused |

The same holds for the mirror image (x → 1 − x). At the head the guard reads chord `4.36e-9`
at lever 1 at `c1` with both corners convex and obtuse. With the guard disabled, all nine
certifying cell pairs certify through `first_order`'s carrier arm and every one of them holds
both `c0` and `c1`; the guard's condition is true at all 38 splitting cells, including the root.

Hosted CI, the row `a_thin_wedge_whose_hinge_ends_at_an_obtuse_corner_is_embedded` (asserts
`Embedded` for pair A,B, both mirror images, both scalars):
- `embedcorner/review-tongue-needle-probe-hinge-main` (`1815b3909b` = merge-base + row): run 50055946767, 2 run, 2 passed (green).
- `embedcorner/review-tongue-needle-probe-hinge-head` (`0f7ce66d6c` = frozen head + row): run 50055933847, 2 run, 2 failed (red): `Refused(OpensWithinBand { .. })` at f64 and at Interval.

### 2. "No cell can do better" holds in every V cell at every depth — **FALSIFIED** (DEMONSTRATED, confidence high)

Same fixture. The docstring's step "A reading of a corner other than `V` stays short of `V` or
holds `V` with no zero" (`crates/topo/src/injective.rs:19385-19386`) fails for `present_plane`'s
three-edge branch (`corner`): a cell that holds all of `E` and both unshared edges is read as
the parallelogram at `E`'s other end, with a zero side on `E` (so it holds `V` on a zero), at
the sine of the edge at that other end. In the fixture that end is a right angle, so the rate is
`sin(phi)` on a run of 2, ten bands, and the pair certifies. The lemma's bound `|ê − â|` is a
bound on readings anchored at `V` only.

Within the tongue family the conclusion (not the lemma) survived my sweep: pair A,F of the tongue
(`y0 = 1e-2, w = 0.2, xt = 1.5`) at 10, 20, 30 and 45 bands is `OpensWithinBand` at the head and
`Budget{pairs 3000}` with the guard disabled; at 5 and 50 bands the head still refuses (50 bands:
B,G `Budget`, A,F `OpensWithinBand`). Local, f64, DEMONSTRATED for those points only.

### 3. The five unpinned guards — **HOLDS as disclosed, with corrections** (mixed, confidence medium)

The PR says no fixture reddens when any of `near`, `line`, `q`, `p`, `off` is removed. I confirm
that for single removals on the suites and on one further fixture, and found:
- **q and p jointly have a red fixture** (DEMONSTRATED, local f64): an acute-ended hinge (8° corner
  at `c1`, `phi = 3e-7`, hinge 1 long, far points within 0.14 of `c1`) is `Embedded` at the head in
  14 splits; with both the Q and P opening tests removed it is `Refused(OpensWithinBand)` at depth
  0 (chord `4.2e-8`). Each removed alone leaves it `Embedded`, because both corners are acute. A
  single-guard red row needs an acute corner against a reflex one; I did not build it.
- **`near` is dead** (BY-INSPECTION): `opens_at_vertex` is only reached with `near_at_v` built from
  the near edges at `v`, and with exactly one shared edge at `v` on both corners, a non-empty
  `near_at_v` already contains it; an empty one fails earlier at the lever's `reduce`
  (`injective.rs:19404-19412`, `19443`).
- **`line` is load-bearing and unpinned** (BY-INSPECTION): it is the only thing that keeps a
  straight-through stored vertex, whose computed turn can read a decided sign a rounding off the
  line, out of the guard.
- **`off`** guards the message's "the faces do not cross there", not the direction of the verdict.
- The band test is pinned by the six rows of the PR's table; I did not re-run that table.

### 4. The refusal is not a conceded width; the right answer now and the owed certificate — **HOLDS in substance, record incomplete** (BY-INSPECTION, confidence medium)

The control tongue is a valid body and is owed `Embedded`; the PR's own row
`work/embedcorner/the-departure-levers-a-corners-edge-sine-at-the-run-across-its-shared-edge.md`
says both tongue pairs are "valid and robustly apart" and that the fix "moves the tongue's pinned
refusals to `Embedded`". So the refusal is a recorded debt, not a width concession, and a typed
refusal in place of a budget exhaustion is a defensible answer for the tongue today. But see
MINOR 2: the code-side record now reads as though the refusal were the final truth.

### 5. No verdict moves outside the witness family — **HOLDS on the existing suites; FALSIFIED as a general statement by claim 1** (DEMONSTRATED, confidence high for the suites)

Probe branches `embedcorner/review-tongue-needle-probe-fire-N` (frozen head + a panic where the
guard fires):

| run | packages, ε | result |
|---|---|---|
| fire-1 (50053519394) | topo, default ε, slow set included | 5704 run, 9 failed: the 4 tongue rows (`the_control_tongue_is_never_told_it_crosses` and `…_in_every_pose`, f64 and Interval) at the probe's panic, and 5 slow-set tests that do not reach the guard (see below) |
| fire-2 (50053523893) | topo, ε = 1e-6 | 5275 run; 2 failed, both `the_control_tongues_needle_is_refused_at_its_tip_in_every_pose` (f64, Interval) |
| fire-3 (50053528743) | topo, ε = 1e-12 | the same 2 failures only |
| fire-4 (50053534489) | sweep, editor-core, default ε | 6416 passed, guard never fires |
| fire-5 (50053539828) | pncad, mesh, step-import, step-export, verbs, default ε | 1124 passed, guard never fires |

The five other failures in fire-1 are `offer_rows::every_withdrawn_tolerance_stays_withdrawn`,
`square_search::the_square_wall_arm_agrees_with_the_traced_section` (a randomly seeded search),
`face_normal::tests::no_source_file_folds_the_bit_by_hand` and two `review_cleave_nurbs_lane` rows.
None panics at the probe. Run alone with the slow set, all five are red at the merge-base
(run 50061890509) and four of the five at the frozen head without the probe (run 50061895395;
the seeded search passed that time). They are red on main, not moved by this PR.

So among existing rows the guard fires only in the tongue rows. Not run: the gate-merged census
(merging `origin/embedgate/gate` into the head conflicts in `cell_region.rs` and
`revolved_notch_bodies/rows.rs`, conflicts between main and the gate, not of this PR).

### 6. The variant is wired everywhere — **HOLDS** (BY-INSPECTION, confidence high)

`payload`, `name`, `Display` (`crates/topo/src/clearance.rs:954, 979, 1152`) and the cavity
sentence and `NOT_YET_ENDING` (`crates/topo/src/shell.rs:905, 942`) are exhaustive matches; I found
no hand-kept list of refusal names in editor-core, pncad, the Python binding census, README or
docs that omits it. See MINOR 4 for the absence of any pin on the words.

### 7. Territory — **HOLDS** (BY-INSPECTION, confidence high)

The cross-territory edits are the variant and its four match arms in `clearance.rs` (+33) and
`shell.rs` (+12), nothing else, and the PR body states them. I did not re-run
`scripts/work.py territory`.

## Findings

### MAJOR 1 — `OpensWithinBand` refuses a valid body that main certifies (DEMONSTRATED)

As under claims 1 and 2. `crates/topo/src/injective.rs:19352-19360` (the firing site, on any
`Split`, depth 0 included) and `19375-19390` (the lemma). The class is not exotic: any two plane
faces a few bands of angle apart across a shared edge of ordinary length, where one end of that
edge has an obtuse-or-reflex corner on both faces with the unshared edges a band apart at the
lever, and whose other end is well opened. Thin wedges, shallow chamfers and draft faces have that
shape. The hinge fixture's wedge opens to ten bands at its far side; it is not a marginal body.

### MINOR 1 — Soundness guards are unpinned and unscheduled; a joint q+p red fixture exists (DEMONSTRATED for q+p)

As under claim 3. The implementer brief asks for each guard "with a mutant and a red row"; the PR
discloses the gap but files no row for it, so nothing schedules closing it. The dead `near` test
should not be counted among the guards.

### MINOR 2 — The record now presents an owed certificate as a settled fact (BY-INSPECTION)

The witness's doc lost its sentence that the refusal "is a known wrong one"
(`crates/topo/src/tongue_rows/rows.rs:186-208`); the variant doc and `Display` say "no first-order
separator parts them at any depth" / "so no separator parts them there"
(`crates/topo/src/clearance.rs:825-831, 1159-1161`), which MAJOR 1 shows false in general and the
PR's own design row treats as a present limitation. The unit's P1 row has no dated section
recording the outcome. A reader of the code alone would not learn the tongue is owed `Embedded`.

### MINOR 3 — The variant's words describe a quantity the code does not read (DEMONSTRATED)

The doc and message say `edge` "leaves the other face at an angle" that reads within the band.
The code reads the chord between the two faces' unshared edge directions at `V`
(`injective.rs:19467-19468`). On the tongue's pair B,G at `Tb` that chord is `0.019997` (about
1.15°, with B reflex there) at a lever of about `6e-8`; the out-of-plane angle is about `6e-7`.
The rows doc says "about `6e-7` rad … reads `1.2e-9`" (`rows.rs:192-195`), the PR body `1.2e-9`,
the design row `3.6e-14`. The product happens to agree with the PR body, but the stated geometry
does not match what is measured.

### MINOR 4 — No row pins the new variant's words, payload or name (BY-INSPECTION)

Other refusals' sentences are pinned in
`crates/editor-core/tests/clearance_refusals_say_what_they_found.rs`; nothing references
`opens_within_band`, its `Display` sentence, its payload, or the cavity sentence. The rows match
the variant structurally only (`rows.rs:177`, `opens_at`).

### MINOR 5 — `…_in_every_pose` can pass having read one pose (DEMONSTRATED via fire-2/fire-3 and local runs)

`crates/topo/src/tongue_rows/rows.rs:288-330` accepts any posed tongue that fails to build with a
plane-residual message and requires only that the as-built pose builds. At Interval default ε two
of five poses are read; at ε = 1e-12 only the as-built one. The row's name and the PR's ε table
claim more than the row holds, and the table itself is pinned by nothing.

### NOTES

1. The guard is a new typed refusal at depth 0, so it ends the walk before a crossing elsewhere in
   the same pair could be reached: a fresh instance of the open row
   `a-depth-0-typed-refusal-ends-the-walk-before-a-crossing-elsewhere-is-reached.md`. BY-INSPECTION.
2. `departure`'s docstring still says "Everywhere else a pair that would split splits"
   (`injective.rs:19298-19299`). BY-INSPECTION.
3. Interval-width effects at the band's edge are on the safe side: the guard needs the levered
   chord's enclosure decided `Zero` or wholly in band. BY-INSPECTION.
4. Routed pairs go through `Shared::as_near()`, which carries no vertices, so the guard cannot
   fire there. BY-INSPECTION.
5. Coarse cells holding `V` on faces whose other edges are curved were not examined.
6. The gate-merged census was not run (see claim 5).
7. Five slow-set tests are red at the merge-base, independent of this PR (see claim 5). DEMONSTRATED.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 partly: `injective.rs` (66k lines) was read
around `departure`, `first_order`, `present_plane`, `sign_on`, `parts` and `extent_of`, not whole;
`tongue_rows/rows.rs` nearly whole.

- **Q1, `crates/topo/src/injective.rs:19404-19412`** (likely). The lever is recomputed here as the
  minimum of both faces' `edge_runs` over the near edges at `v`. `extent_of` already computes the
  lever a cell pair certifies at; the lemma depends on these two agreeing, and nothing ties them.
- **Q1, `crates/topo/src/injective.rs:19491-19527`** (likely). `PlaneCorner::of` derives a corner's
  two directions from vertex chords and the face normal. `present_plane` derives the same corner
  from carriers and `toward_face`. That is a further spelling of a plane face's corner beside the
  two already recorded in `a-plane-faces-pieces-have-two-spellings-and-an-edges-traversal-two-sources.md`.
- **Q1, `crates/topo/src/tongue_rows/rows.rs:247`** (sure). `NEEDLE_POSES` is a third pose list
  beside `POSES` at line 54 and the one in `revolved_notch_bodies/rows.rs`, with its own shape
  (a mirror flag).
- **Q1, `crates/topo/src/tongue_rows/rows.rs:290-300`** (likely). The new row classifies an unbuilt
  pose by `message.contains("newell_plane_residual") || message.contains("NotPlanar")`, beside the
  file's existing machinery for named unbuilt outcomes at line 525.
- **Q2, `crates/topo/src/injective.rs:19375-19390`** (sure). A thirty-line soundness argument in a
  docstring asserts an invariant over `present_plane`'s branch inventory. Nothing enforces it, a
  new branch would silently break it, and it is already untrue of the `corner` branch (MAJOR 1).
- **Q3, `crates/topo/src/tongue_rows/rows.rs:288`** (sure). See MINOR 5: the assertion is weaker
  than the row's name.
- **Q4, `crates/topo/src/injective.rs:19298`** (sure). The function's contract sentence was not
  updated for the new early refusal (NOTE 2).
- **Q5, `crates/topo/src/clearance.rs:825-831` and `1157-1161`** (sure). The doc and message state
  a universal ("at any depth", "no separator parts them") and name an angle that is not the one
  read (MINOR 2, MINOR 3).
- **Q5, `crates/topo/src/shell.rs:906-907`** (unsure). "two walls meet at a corner that opens within
  the ambiguity band at the certificate's lever" gives a user of a cavity nothing to act on; the
  neighbouring sentences name what the wall does.
- **Q6, PR body and `work/embedcorner/`** (sure). Five guards are disclosed as unpinned; none of
  the three filed rows schedules them (MINOR 1).
- **Q7, `crates/topo/src/injective.rs:19432-19445`** (unsure). The `in_both` and `side` closures
  index pairs by 0/1 and return index tuples `(pe, pa)`, `(qe, qo)`; the reader has to carry four
  indices through the next fifteen lines.
- **Q7, `crates/topo/src/injective.rs:19464`** (likely). `enclosure_sign_as(..)?` is called for its
  `None` only, with the sign discarded, and before the `q_open && p_open` test it is unrelated to.
- **Q7, `crates/topo/src/tongue_rows/rows.rs:123`** (unsure). `back.leak()` in a test helper to get
  a `'static` slice.

## Corrections to the dispatcher's claims

- The probe branches named here carry measurement code and the red row only; none is for merging.
  The row and its helper `the_hinge` are in `crates/topo/src/tongue_rows/rows.rs` on
  `embedcorner/review-tongue-needle-probe-hinge-head`.
- Claim 1 and claim 2 as worded are false (MAJOR 1). The narrower statement "inside the control
  tongue family the refusal replaces a budget exhaustion" matched everything I ran.
- Claim 3's "five guards": one (`near`) is dead code, and q and p have a joint red fixture.
- The quantity quoted for B,G ("leaves at about 6e-7 rad") is not what the guard reads (MINOR 3).

## Wall-clock

- Waiting on the build slot: negligible (under a minute in total).
- Building locally: about 20 minutes (483 s + 157 s + three rebuilds of about 100 s, and one
  partial build of about 4 minutes that I restarted).
- Waiting on hosted CI: about 57 minutes (12:32Z to 13:29Z), most of it the slow-set probe (44 minutes).
