# Review: PR 7931, `oneround/whole-face-verdicts` at `005121523424ff12c7b6527439044665543e1820`

A reviewer lane of the ONEROUND program, a full review: the claims, and the style lane.
Base for every comparison: the merge base `d141a178a7b70a3a01eca4c5f5df76e364556962`
(the branch `oneround/ev-sector-bound`), built in a worktree and target directory of its own.
The probes, the mutant patches and this report are on `oneround/whole-face-verdicts-review`.
No helper agent was used.

## Verdict: NOT-MERGEABLE-AS-IS

One MAJOR is introduced by the diff (M-1: the apex reading's new lever). On a class of valid
bodies it turns the base's correct typed refusal into the kernel-invariant arm. The class is the
one the PR says changes "in principle and by intent", and the acceptance criterion sends it to
the owner. The PR describes the new outcome as "clear, or a sliver refusal on the straddle".
Measured, it is `SectionInvariant`, the join's kernel-bug arm. The new apex row pins a reading
that is wrong for the pose it builds.

The second MAJOR (M-2) answers the brief's main charge. It is pre-existing: the base gives
identical outputs. Both mints in this diff lever their definite verdict (Oblique, Apart) at an
over-long arm, and a whole-face reader acts on that verdict. The result is wrong refusals within
tolerance in both lanes, at both ε.

The type work itself holds. Each type has one mint. I found no other way to build either type,
and the boolean lane's lever is unchanged. Two mutants survive the whole `ci` profile of topo and
sweep's split rows: the two reaches swapped, and a straddle served as its Zero.

## What I executed and what I only read

Executed, on the frozen head, which is `005121523` exactly in a clean worktree, or `005121523`
plus my probe commits in the review worktree. Each item says which.

| What | Where | Result |
|---|---|---|
| `python3 scripts/work.py lint` | review worktree | 0 problems |
| `python3 scripts/dual-review-log.py --selftest` | clean | ok |
| `python3 scripts/ci-filter.py --base d141a178a` | clean | `TIER=all`, reason `analysis/oneround/whole-face-verdicts/meter.patch` (the author's statement holds) |
| `cargo fmt --all --check` | review worktree | the only diffs were in my own probe files; after `cargo fmt` on those, clean. The head's own files are fmt-clean |
| the clippy block exactly as `ci.yml` spells it (tier `all`: `--workspace --exclude viewer`, both invocations, census), under `bash --noprofile --norc -eo pipefail` | clean | clean; `conic_centre_census OK: 200 production reads … (18 crates checked)` |
| `GATE_BASE=d141a178a… scripts/run-gates.sh` | clean | 70 gates OK, exit 0 |
| `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit` | clean | OK |
| `cargo nextest run --profile ci -p topo` at ε 1e-9 | review worktree | see "Runs" below |
| my probes (`review_wfv_probes.rs`, `review_wfv_apex_probe.rs`) at ε 1e-9 and 1e-12 | head and base | tables below |
| the 7 compile-fail snippets compiled as a crate of their own | head | each fails with exactly its stated code (E0451 ×2, E0308 ×5), one error each |
| a compile-fail doc-test declaring `E0308` that fails with `E0425`, on the pinned toolchain 1.97.0 | scratch crate | **passes** |
| 6 mutants (M1–M6 below), each: topo's `ci` profile in full, plus sweep's `ci` rows matching `split|apex|graze|knife|socket|plane_through` (241 rows) | review worktree | table below |

**Not run**: the `ci` profile of sweep, editor-core and step-import, and of the workspace, at any ε.
The other selected jobs' test steps (stl, step-export, topo release, interval backend, k-lint, the
pncad-py python suite, viewer toolkit, mesh budget, the two demos' clippy) were not reached either.
I did not re-take the author's meter at the split door's three call sites; I read its patch and
tallies. The boolean pair door's before and after are compared by reading only (C7).

## MAJOR

### M-1. The apex reading's face lever turns a concave graze's typed `KnifeEdge` into the join's kernel-invariant arm, and the apex row pins a reading wrong for its own pose. DEMONSTRATED, sure.

`crates/topo/src/splitting/rules.rs:393-408` (`apex_reading`) now levers the graze at the face's
reach from the apex (`FaceReach`) instead of the bound's reach. The probe is
`crates/sweep/tests/review_wfv_apex_probe.rs` on this branch, built through the public split door.
It uses a half-angle π/4 cone of revolution whose seam ruling is cut to 1 long and whose opposite
ruling is cut to about 100 (an oblique first split), and a conical pit in a cylinder whose top is
cut the same way. The second split passes through the apex, tangent along the short ruling, turned
c·ε in one of two ways:

- `along`: about the in-plane normal to the ruling, so the ruling's offset grows along it. This is
  the author's argument's pose.
- `about`: about the ruling itself, so the plane holds the ruling. This is the pose the PR's own
  apex row builds.

c ∈ {0, ±0.05, ±0.2, ±0.5}, both normals, at ε 1e-9 and 1e-12. The cone and the pit both build at
1e-9. At 1e-12 the pit fixture's oblique cut itself refuses, so only the cone runs there.

| body, pose, c | base | head |
|---|---|---|
| cone or pit, c = 0 | cone answers whole on its material side; pit `KnifeEdge` | same |
| pit, `about`, c = ±0.2, ±0.5 | `KnifeEdge` (the correct typed refusal) | `Join(SectionInvariant { what: "tangent section chord endpoints coincide along the ruling" })` |
| pit, `along`, c = +0.2, +0.5 | `KnifeEdge` | `Join(SectionInvariant { what: "apex-point plane×cone classification under a minted chord — the plane touches the cone at its apex alone" })` |
| pit, `along`, c = −0.2, −0.5 | `KnifeEdge` | `Join(Escalated)` |
| pit, `along`, c = ±0.05 | `KnifeEdge` | `SliverSector` (in band at the face lever, 4.95ε) |
| cone, `about`, c = ±0.2, ±0.5 (1e-9 and 1e-12) | `Join(UnpairedLooseEnds)` | `Join(SectionInvariant { "… coincide along the ruling" })` |
| cone, `along`, c ≠ 0 | refuses (`SliverSector`, `Join(Escalated)`, `SectionInvariant`) | the same, row for row |

`SectionInvariant`'s doc (`crates/topo/src/chord_join.rs:453-465`) names the "apex-point …
under a minted chord" population as a kernel bug, "reaching one means a lane invariant is broken,
never user geometry". The head reaches it on a valid body that the base refused correctly.

**Is there a valid body the base splits and the head refuses?** Not in what I built. The convex
cone refuses on the base too for every c ≠ 0, so no answered body moved. What moved is the kind of
refusal: typed and correct on the base, the invariant arm on the head.

**The head's reading is wrong for the row's pose, not only downstream.** The PR's row
(`parallel_face_rows.rs:193-247`) turns the plane `0.5ε` about the short ruling, so the plane
holds that ruling over its whole length. The face's distance from such a plane, at slant s and
azimuth φ off the ruling, is s·(δ·k₂·φ − k₁·φ²/2) to first orders. Its largest excursion to the
plane's side is s·δ²k₂²/(2k₁), about 10⁻¹⁷ at s = 100. Everywhere else the face falls away by
the cone's own curvature. So the plane is tangent along the ruling to well inside ε: a graze. The
row asserts "clear … over its face it is 50ε". The 50ε is a sine times a far distance, not any
point's distance from the plane. The join agrees with the base: on the head, the same pose reaches
"tangent section chord endpoints coincide along the ruling".

The author's argument, "a ruling's offset from a plane through the apex grows linearly along it",
holds only for the `along` pose, and even there it holds only along that ruling. That ruling is a
real edge 1 long, and both consumers use the graze along it: `wall_graze` reads it as "the section
does not run along this ruling", and `KnifeEdge` is a refusal. A Zero only ever refuses or keeps
the section off that ruling, so a lever longer than the ruling buys no soundness. It lets the walk
read On and rule (a) read clear at the same apex, which the join then cannot build.

### M-2. Both mints lever their definite verdict at a lever longer than the displacement arm. Whole-face readers act on it with wrong refusals within tolerance, in both lanes. Pre-existing (the base outputs are identical). DEMONSTRATED, sure.

This is the brief's main charge, in the definite direction. The README lever bullet says a
definite sign reads the extent from below. Both mints read a far distance (the split's from a
vertex, the boolean's over a ball enclosing both faces). For a turn whose axis passes through the
datum, that far distance is not a lower bound on how far the turn displaces the face. The arm is
the extent's distance from the axis, and on a face long along the axis the two differ by the
face's aspect ratio. Probe: `crates/topo/tests/review_wfv_probes.rs`, run on base and head at 1e-9
and 1e-12, with identical outcomes.

- **Split** (`probe_hinged_slabs`). A slab top 100 along a side with a mid-side vertex (bent in by
  1/100), only 1 deep. The plane is hinged on the side through that vertex and turned k·ε per unit
  of depth, so every point of the face is within k·ε of the plane.
  - k = 0: `Ok(above Empty, below Body)`.
  - k = ±0.05, every point within 0.05ε: `SliverSector`, in band at margin 5.0e-9, which is
    0.05ε × 100, the cover's far distance from the vertex.
  - k = ±0.5: `ConsecutiveOnSectors`, because rule (a) reads Oblique at 25ε to 50ε while every
    bound reads On.

  A tilt twenty times inside ε flips an answered pose to a refusal. The reader is rule (a)'s
  whole-face mint `face_alignment` (`parallel_face.rs:179-207`), on `FaceReach`'s two reaches.
- **Boolean** (`probe_strip_and_tool`). The same strip, with a tool 80 × 0.6 resting on it, its
  bottom turned k·ε per unit about the strip's side, so the two faces are within 0.5ε of each other
  over both.
  - k = 0: the door reads `One { aligned: false }` and union and subtract answer.
  - k = ±0.5: the door reads `Apart(Positive, margin 2.5e-8)`, which is 25ε, and every op refuses
    `Coincidence(CornerBound)`.

  The verdict is minted in `carrier_pair/verdict.rs:148-182` over the ball, read from above, and
  used to refuse the glue on two faces that are one carrier to 0.5ε over both.
- **The owner's own case through the public door** (`probe_hinged_slabs`, the "deep 2x100" slab):
  - k = 0 answers.
  - k = ±0.5 refuses `ConsecutiveOnSectors`. The body lies wholly below the plane and touches it
    along the side line, so the answer exists ("below, whole"), as at k = 0.
  - k = ±0.05 refuses `SliverVertex`, which is a correct in-band refusal: the far corner is 5ε off.

  The new split row asserts the k = ±0.5 refusal as the contract (MINOR m-6).

None of this comes from the diff's changes: the base reads the same verdicts. But it sits in the
diff's two new mints, and it contradicts the PR's C2 table. That table says each sign gets the
bound the README's lever bullet owes it. For the boolean it says "from above: the verdict is the
Zero", yet the same reading mints `PairVerdict::Apart`, a definite sign, at that from-above lever.

## MINOR

- **m-1. Two mutants in the unsound or unpinned direction survive everything I ran.** DEMONSTRATED,
  sure. Patches: `analysis/oneround/whole-face-verdicts/review-mutants/` (with the runner and the probe outputs), reproduced in the appendix.
  - M1 swaps the reaches at the split mint, so the Zero is read at the reach from below and the
    definite sign from above. It survives topo's `ci` profile in full (4,331 passed). In sweep, 376
    rows ran before I stopped the run and 1 failed (`an_aimed_ray_from_far_reads_a_split_side_right::the_seam_split_census_reads_no_side_inside_out`,
    a pcurve certification escalation, see Runs).
  - M3 serves a straddle as its Zero, returning `Parallel` on the lower reading. It survives topo's
    `ci` profile (4,331 passed) and sweep's 241 split rows.

  - M6 reads the definite sign from above only, the base's lever for `wall_graze`'s clear reading.
    It survives both.

  So `split_sector_coplanar_straddle` has no row that reaches it, no row distinguishes the two
  reaches of `FaceReach` from each other, and the PR's one stated lever move (`wall_graze`'s clear
  reading from above to below) is pinned by nothing. The worked case reads 50ε at both reaches. The
  author's mutant (M4) and the boolean ball shrunk to one face (M5) are killed as claimed.
- **m-2. The compile-fail rows' error codes are not checked on this repository's toolchain.**
  DEMONSTRATED, sure. On the pinned stable 1.97.0, a `compile_fail,E0308` doc-test that fails with
  E0425 passes, because rustdoc checks the code only on nightly. The PR body says "each with its
  error code, so it fails for the stated reason". I compiled each of the 7 snippets as a crate of
  its own: each fails today with exactly its stated code and nothing else, so the rows are right
  today, but nothing keeps them so. A renamed path, a module made private, or a missing import
  would leave all seven green. The struct-literal rows (E0451) also cannot see the guarantee they
  are cited for ("no constructor outside the mint's module"): a new `pub fn` returning the type
  would leave them green.
- **m-3. C11 is false: the sibling unit couples to this diff at more sites than `apex_reading`'s
  `bound.dir`.** BY-INSPECTION of `origin/oneround/sector-departure`'s `star/walk.rs`, sure. That
  branch makes `Bound::real` a method (`real()`), removes `Bound::reach` (`support()`), makes
  `Bound::dir` a `UnitVec3` (`.get()`), and makes `Sector::arm` a `CornerArm`.
  - The new `splitting/parallel_face_rows.rs` reads `b.real` (line 79), `star.bounds[k].real &&
    star.bounds[k].dir.y` (line 208), `star.bounds[short].reach.lever()` (line 228) and `sector.arm`
    as a lever (line 84).
  - The meter patch reads `bound.real` and `bound.reach.lever()`.
  - Both units rewrite `apex_reading`'s lever line, so the merge conflicts there, not only at `dir`.
  - Semantically, the apex row's "Zero at the ruling's reach" names a reach that the sibling no
    longer gives a divider.
- **m-4. The PR body's account of the newly moving class is not what happens** (part of M-1, kept
  apart because it is a statement in the body). DEMONSTRATED, sure. The body says the class
  "before, read grazed … now reads clear, or straddles and refuses as a sliver". Measured on the
  head: `SectionInvariant`, `Join(Escalated)` or `SliverSector`, and no straddle on any of the 56
  apex probes per ε.
- **m-5. `FaceReach::from_vertex` is a second copy of `cover::boundary_reach_below`, drifted.**
  BY-INSPECTION, sure. Compare `parallel_face.rs:64-93` with `cover.rs:441-455`, on main since
  #7837. The existing door refuses on a lone-vertex loop or an uncertified edge
  (`BoundaryReachUnread`). The new copy skips both and panics where nothing is left. The PR's
  "what flows where" names `edge_reach_bounds` and not the door it re-derives.
- **m-6. The split worked-case row pins a refusal for a body that has an answer.** DEMONSTRATED
  (via M-2's probe), likely.
  `a_face_a_hundred_deep_is_not_in_a_plane_its_mid_side_corner_reads_flat` asserts
  `ConsecutiveOnSectors` as the split's reading. Through the public door, the same body at tilt 0
  answers "below, whole", and at ±0.5ε the body is still wholly below, touching along the side
  line. The bend does keep the owner's case: the corner arm is 1, the divider is cut, and the
  side's two edges still lie on the hinge to 0.005ε. But the row cannot fail on a split that gets
  this body wrong in the other direction, only on one that takes the face as a wall.
- **m-7. Test rows lost their discriminating case.** DEMONSTRATED by reading the diff, sure.
  - `rules.rs` `a_grazed_walls_reading_refuses_by_how_it_stands` had two grazed faces read over
    different arms (√2 and 3). It now hands face `fx`'s verdict in as face `hy`'s
    (`wall_graze(&[(hx, gx), (hy, gx)])`, `rules.rs:1159`). The row now cannot exercise two faces
    whose verdicts were read over different reaches.
  - The same line shows that a `ParallelFace` carries no identity of its face: any face's verdict
    can be paired with any half-edge (style S-3).

## NOTE

- **n-1.** `SameCarrier::carried` has exactly one call site, `GluedPair::verdict`
  (`boolean/mod.rs:1687-1688`, two arms). It is `pub(in crate::boolean)`, and nothing else
  constructs the type without a reading: the only other builders are `verdict::read` and the
  `#[cfg(test)]` `fixture`. At the frozen head its doc (`verdict.rs:63-66`) says it restates "a
  verdict an earlier operation's reading minted". It does not say it is no mint from the faces it
  is used over, and it does not name the design row. The commit after the frozen head
  (`55a43f111`) adds exactly that, so it is fixed on the branch but not at the reviewed commit.
  Sure.
- **n-2. The boolean door's lever is unchanged.** BY-INSPECTION, sure. `verdict::read` is the old
  `seated_pair_decided` and `carrier_pair_decided_over` bodies verbatim:
  - the same `seated_carriers`, which replaces `carriers_of` (that was `seated_carriers` with
    `Seat::own`);
  - the same `seated_extent` and `glue_extent`;
  - the same `pair_door_reading` and torus witness.

  The glue closure's dropped `.filter(relation != Distinct)` is equivalent, because `One` never
  holds `Distinct`. `glued_relation` returning the stored verdict equals the old re-derivation from
  `class_of`, since the class is derived from the verdict. Not measured per pair.
- **n-3. Two vertices of one face can disagree only in band at the default K.** BY-INSPECTION,
  likely. Each On vertex re-reads rule (a) at the face's reach from itself. A face's far distance
  differs between two of its vertices by at most a factor of 2 (the diameter against half of it),
  and a definite disagreement needs a factor of K = 10 between one vertex's reach from above and
  the other's from below. So a disagreement is a refusal. At K < 2, which `Tolerance` admits, a
  face could read InPlane at one vertex and Clear at another. I built no row for that.
- **n-4. The split lane's own merge is a whole-face actor on a bare relation that the split table
  omits.** BY-INSPECTION, sure. `splitting/finish.rs:665` calls `merge_coplanar_faces`. It sits in
  the "Elsewhere" row (`merge_faces`), read over the pair ball, so it is not a neighbourhood
  verdict. The C4 reason for leaving the merge is true of the code: it reads over
  `pair_extent(...).consumed()`.
- **n-5. No other constructor of either type.** BY-INSPECTION, sure. I searched for struct
  literals, `Default`, `From` and trait impls of `SameCarrier` and `ParallelFace`. Both derive
  `Clone`/`Copy`, so a verdict travels freely, but nothing converts into either type.
  `LumpPosture` has no conversion to `SameCarrier`. `contact::GlueClass::carrier_relation` is
  `#[cfg(test)]` (`contact.rs:98`). Its one remaining production-shaped use is `GluedPair::verdict`'s
  `#[cfg(test)] Origin::Bare` arm. No other hand-written `CarrierRelation` feeds an actor in
  production code. The remaining `CarrierRelation::Same*` matches are `holdings`, `vtxfac::one_carrier`,
  `merge_faces`, `census` and `editor-core` replay.

## The three sentences, as far as this unit exercises them

1. "A length that places or sizes geometry is a read of that geometry": not exercised in a way I
   could test.
2. The turn between two directions out of one point, the lesser far distance over the part where
   both run, and "used over more or less reads the extent it is used over".
   - **For Zero verdicts these are sound as this unit uses them.** A far distance from the point is
     never shorter than the arm of a turn about any axis through it. M4 and M5 show the unit's
     mints go red where they are levered at the corner.
   - **For definite signs and in-band refusals they are not sound as written** (M-2). "Its lever is
     the extent's far distance from that point", read from below, is not a lower bound on the
     displacement when the turn's axis runs through the point. Wrong refusals follow, demonstrated
     in both lanes.
   - The direction drawn between them ("the face the direction lies in") was applied to a real
     ruling edge at an apex (M-1). The verdict there is used along the ruling, not over the face.
     There the face's lever gives a reading that the geometry and the join both contradict.
3. "A record whose verdicts all read from one point over one extent may hold that extent's lever":
   - `SameCarrier` is a record that holds no extent and no identity. It is `Copy`/`Eq` on one bool.
     `shell_witness::on_verdict` compares verdicts of different pairs by `==` and lets the first
     stand for the shell (`shell_witness.rs:316-319`). That is sound only because every face of the
     shell has its own pair.
   - `carried` restates a verdict over faces it was not read over: owner's question, not reviewed.
   - I could not tell whether any record mixes verdicts read over different extents. Nothing in the
     types would say so.

## Claims

- **C1. Holds.** Each type has one mint and its fields are private (E0451, checked). There is no
  `Default`, `From`, trait-object or public constructor.
  - `OneCarrierVerdict` is a `pub(crate)` marker trait with no methods and no seal: any type in topo
    can implement it. `DecidedBy` is a `Copy` unit witness that ties neither the verdict nor the
    faces to the token it mints. "Two types, not one" is defensible: the split carries a
    `ParallelNormal` with its sense, the boolean an orientation bit.
  - The "aligned ⇒ X" mapping is spelled five times (S-1). Neither type carries the faces it was
    read over (S-3).
- **C2. Partly holds.**
  - The from-below fold is a lower bound for every face kind I considered: lone vertex skipped,
    periodic face, inner loop, interior far point.
  - The cover is from above, and an uncovered face refuses `UncoveredFace`. On the strip, the
    cover's far distance is about 2× the true reach (margin 5.0e-9 against sine 5e-11).
  - The bound each sign gets is the far distance from the vertex, which is not what the definite
    sign is owed (M-2). `wall_graze`'s clear reading from below is at least as sound as from above.
  - The boolean "lever unchanged" holds by inspection (n-2), not measurement.
- **C3.** No unlisted whole-face actor found. My sweep matched the names, plus `covered.push`,
  `surviving_copy(`, `eq15_3_lump(`, `posture_lump(`, `on_kept(`, `is_one_carrier`,
  `CarrierRelation::Same*`, `carrier_eq(`, `oriented_plane_eq(`, `merge_coplanar`, and bools named
  coplanar/flush/in_plane across `crates/topo/src`, `crates/editor-core/src` and `crates/sweep/src`.
  Blind to `Sign::Zero` matched directly across `boolean/`, `Material::On`, `FlankKey::On`, and
  surface-key equality after a one-record act, the same gaps the author names.
  - Readers outside the list: `GluedPairs::cover` and `verified_one_carrier` read only whether a
    key is present (`reduce::sheets_part`, which is local); `slit::coplanar_wall_inside` is a
    rider's wall at its own wedge reach; and the split finish merge (n-4).
- **C4. The reasons are true of the code.** `merge_faces::faces_continue` reads over the pair ball.
  `vtxfac::one_carrier` (`held_reads`) is used at the pierce point, not over a face. The census and
  editor-core only read the door.
- **C5. Holds.** `LumpPosture` has no route to `surviving_copy`/`lump_keeps_one`, and the
  compile-fail rows fail with E0308 today (m-2). `GlueClass::carrier_relation` is test-only.
- **C6. Falsified in substance** (M-1, m-4). No valid body the base splits and the head refuses was
  found: a stated negative, with the cone and pit probes above. The face-wide consumption argument
  fails for both consumers.
- **C7.** The author's "no suite reading moves" is consistent with what I ran: topo's `ci` profile
  is green on the head. I did not re-take the meter.
  - The 3.4% gap cannot hold a moving decision on a straight-edged plane face. There the far vertex
    sets the reach from below, and any tilt in the window puts that vertex in band (`probe_diamond_tilt_window`:
    `SliverVertex` at every c from 3 to 8, on base and head alike).
  - The apex face lever is where outcomes move (M-1).
  - Sites no suite reaches: `split_sector_coplanar_straddle` (m-1).
- **C8.** The two split rows and the boolean row go red on the author's corner-lever mutants
  (M4, M5, killed). My mutants in the unsound direction at the split mint, M1 and M3, survive
  (m-1).
  - The apex row pins a wrong reading (M-1).
  - The boolean row's refusal is defensible: two distinct carriers in contact in band over the
    overlap. The row shows the door's verdict (`Apart`) as well as the refusal.
  - The "mirror": a definite sign used over a region other than the one it was read over is what
    M-2 shows, in the door, over the ball.
- **C9.** The rows fail for the stated reason today; the codes are not checked (m-2). The guarantee
  for the crate-private actors (no constructor outside the mint's module) is true by inspection
  (n-5).
- **C10.** Holds as stated.
  - `PairRecord::all_on`'s reader refuses only where four codes are On, and its doc is true.
  - `glued_relation` re-derived from `GlueClass` before.
  - `WallReading::InPlane` carries no verdict.
  - An apex divider is not where my probes failed. They fail at a real ruling edge.
- **C11. False** (m-3).
- **C12.** Reproduced: fmt, clippy with the census, 70 gates, `work.py lint`, the doc gate.
  - Reds I saw: under M1 only, sweep's `the_seam_split_census_reads_no_side_inside_out`. The topo
    recourse roster: see Runs.
  - Not reached by me: listed in "What I executed".

## Runs

- topo `ci` profile on the review worktree (the frozen head plus my three probe rows, which print
  and do not assert): 4,331 passed at ε 1e-9 (71 s), 1e-12 (298 s, 1 slow) and 1e-6 (72 s). Before
  my probe file was registered, the same profile at 1e-9 ran 4,328 rows. 4,327 passed and 1 failed,
  `every_suite_file_is_aggregated`, because I had added the file mid-run: my artifact, gone once
  registered. Judged against: the author's 4,328.
- topo recourse roster (`recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`):
  **red on the head and red on the merge base**, with the same first finding,
  `edge_join_far_a_turn_on is decided … under no door's prefix` (main's, as the author says). The
  row stops at its first finding, so it cannot show the new name `split_sector_coplanar_straddle`.
  That name stands under the split door's `split_` prefix (`recourse_roster.rs:77`, by inspection).
- sweep `an_aimed_ray_from_far_reads_a_split_side_right::the_seam_split_census_reads_no_side_inside_out`
  (default profile; not in the `ci` profile): **red on the head and red on the merge base**, the
  same pcurve `EnvelopeTerm(FidelityV)` escalation. It showed up under M1 only because that run used
  the default profile.
- The probes on base and head (`review_wfv_probes.rs`, `review_wfv_apex_probe.rs`), at 1e-9 and
  1e-12: every output is identical except the apex rows of M-1 and the door's type name. At 1e-12
  the pit fixture's oblique cut refuses (`ResultNotAtRest`, `VolumeUncomputable`), so only the cone
  runs there.

## Mutants

| # | Planted | topo `ci` (4,331) | sweep split rows (241) | Survives? |
|---|---|---|---|---|
| M1 | `FaceReach`: above and below swapped | all pass | (default profile, stopped at 376 of 597: 1 fail, see Runs) | **yes** |
| M3 | `face_alignment`: a straddle returned as `Parallel` | all pass | all pass | **yes** |
| M4 | the author's: both reaches = the shortest boundary edge's | 5 red, both split rows among them | 3 red | no |
| M5 | `verdict::read`: the ball of face `a` alone | 5 red, the boolean row and `wedge_flush_on_a_block_top` among them | all pass | no |
| M6 | `face_alignment`: the definite sign read from above only (the base's lever for `wall_graze`'s clear reading) | all pass | all pass | **yes** |

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7; Q8 in part. I read `parallel_face.rs`, `verdict.rs`,
`tables.rs`' diff and `rules.rs` lines 1-420 whole. I did not read the largest touched file
(`boolean/mod.rs`, about 9,000 lines) end to end. Q6 was skipped.

- **S-1 (Q1).** The orientation mapping "aligned ⇒ …" is written five times:
  - `SameCarrier::relation` (`verdict.rs:55`);
  - `LumpPosture::of` (`tables.rs:52`);
  - `GluedPair::class` (`mod.rs:1664`);
  - `shell_witness`'s `named` closure (`shell_witness.rs:322`);
  - `check_mutual` (`shell_witness.rs:421`), the same mapping again in the same file.

  Sure.
- **S-2 (Q1).** `FaceReach::from_vertex` re-derives `cover::boundary_reach_below` with different
  refusal semantics (m-5). Sure. Its `# Panics` says "a cover and no boundary edge with one", but
  the code panics where no edge is certified (`edge_reach_bounds` returns `None` only through
  `certified()`). The comment calls that "null scaffolding". Likely.
- **S-3 (Q7).** Neither whole-face type carries the face (or the pair) it was read over. A
  `ParallelFace` is paired with a half-edge by position in a slice (`wall_graze`). A `SameCarrier`
  is one bool, `Copy`/`Eq`, so one pair's verdict is indistinguishable from another's and moves
  across pairs freely. The test at `rules.rs:1159` does that, and `shell_witness.rs:316` compares
  verdicts across pairs. The type fences where the lever came from, not what it was read over.
  Sure.
- **S-4 (Q7).** `OneCarrierVerdict` is a method-less, unsealed `pub(crate)` marker trait, and
  `DecidedBy` is a `Copy` unit, minted from `&impl OneCarrierVerdict` and ignored (`_by`). One
  `DecidedBy` can mint any number of `OneRecord`s for any faces. The PR says as much ("learns that a
  verdict exists, not what it read"). It is an abstraction with two implementors and no behaviour.
  Sure.
- **S-5 (Q5, Q2).** Three docs and claims are not true:
  - `apex_reading`'s doc (`rules.rs:381-388`) argues "a ruling's offset from a plane through the
    apex grows linearly along it". That is not true of the pose its own row builds (M-1).
  - The PR body's "(7, each with its error code, so it fails for the stated reason)" (m-2).
  - "No second coupled site found" (m-3).

  Sure.
- **S-6 (Q3).** `the straddle` has no row (m-1), and `a_grazed_walls…` lost its two-arm case
  (m-7). The worked-case rows read 50ε at both reaches, so they cannot tell the reaches apart. Sure.
- **S-7 (Q4).** `GlueClass::carrier_relation` became `#[cfg(test)]`, but the tests still build
  verdicts from classes through it (`GluedPair::verdict`'s `Origin::Bare` arm and
  `GluedPairs::of_one_carrier`). So the boolean unit rows that use `of_one_carrier` exercise the
  route the unit removed from production, not the door. Likely.
- **S-8 (Q2).** The justification prose is long beside short code: `apex_reading`'s doc, 17 lines
  for a 10-line body, is itself M-1's false premise, and `tables.rs`' four doc blocks around two
  one-line wrappers. Unsure that it matters beyond S-5.

Ratings:

- **Idiom/structure: 3/5.** The module-as-fence is clean and small. But the witness carries
  nothing (S-4), the mapping is repeated (S-1), and a door already on main is re-derived (S-2).
- **Test quality: 2/5.** Two unsound-direction mutants survive the full topo profile and sweep's
  split rows. The apex row pins a geometrically wrong reading. The compile-fail codes are
  unchecked. A two-arm case was removed.
- **Doc/comment honesty: 2/5.** The apex doc's central argument is false for its own row's pose.
  The PR body's statements on the compile-fail codes, the coupling and the moving class are each
  contradicted by a run.

## Appendix: the mutants

### M1

```python
# M1: from-above and from-below reaches swapped at the split mint
p='/home/user/cad/crates/topo/src/splitting/parallel_face.rs'
s=open(p).read(); a="        Ok(Self { below, above })"; assert a in s
open(p,'w').write(s.replace(a,"        Ok(Self { below: above, above: below })"))
```

### M3

```python
# M3: a straddle served as its Zero
p='/home/user/cad/crates/topo/src/splitting/parallel_face.rs'
s=open(p).read(); a="        NormalAlignment::Parallel(lower) => Err(geom_core::k_stats::straddle("; assert a in s
s=s.replace(a,"        NormalAlignment::Parallel(lower) => Ok(FaceAlignment::Parallel(ParallelFace { normal: lower })),\n        #[allow(unreachable_patterns)]\n        NormalAlignment::Parallel(lower) => Err(geom_core::k_stats::straddle(")
open(p,'w').write(s)
```

### M4

```python
# M4: the author's corner-lever mutant: both reaches the shortest boundary edge's
p='/home/user/cad/crates/topo/src/splitting/parallel_face.rs'
s=open(p).read(); a="            .reduce(Lever::max)"; assert a in s
s=s.replace(a,"            .reduce(Lever::min)").replace("        Ok(Self { below, above })","        let _ = above;\n        Ok(Self { below, above: below })")
open(p,'w').write(s)
```

### M5

```python
# M5: the pair's ball shrunk to one face (boolean mint)
p='/home/user/cad/crates/topo/src/boolean/carrier_pair/verdict.rs'
s=open(p).read()
a="        Over::Pair => seated_extent((a, fa), (b, fb), band),"; assert a in s
b="        Over::Moved(side, moved) => glue_extent(a.body(), fa, b.body(), fb, (side, moved), band),"; assert b in s
s=s.replace(a,"        Over::Pair => seated_extent((a, fa), (a, fa), band),").replace(b,"        Over::Moved(..) => seated_extent((a, fa), (a, fa), band),")
open(p,'w').write(s)
```

### M6

```python
# M6: the definite (clear) sign read from above only: the below check dropped
p='/home/user/cad/crates/topo/src/splitting/parallel_face.rs'
s=open(p).read(); a="        NormalAlignment::Oblique(upper) => upper,"; assert a in s
open(p,'w').write(s.replace(a,"        NormalAlignment::Oblique(upper) => return Ok(FaceAlignment::Oblique(upper)),"))
```

