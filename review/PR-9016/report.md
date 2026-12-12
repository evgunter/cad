# Review of PR 9016 — a volume's sign is read off its interval re-derivation at every door

Frozen head `0d8515a5f5f00e1b24c62ab21db7bae80ede7338` (my checkout was that
sha: `git rev-parse HEAD` confirmed it before anything was run). Merge base
`4e91ffa08a`, in a second worktree with its own target dir. Unit
`a-volumes-sign-is-read-off-its-interval-re-derivation-at-every-door`.

No other review of this PR was fetched, read or glimpsed. Nothing was pushed
to `oneround/certified-role` and nothing was commented on the PR. No branch
under `analysis/` was read.

## VERDICT: APPROVE-WITH-FIXES

The behaviour change is what the unit asks for and I could not break it: over
about 1,900 shell and door reads of my own, on base and head at four ε, every
move is a structural-door `Scalar` refusal becoming the certified door's
answer, no decided role is wrong against an oracle that is not the code (the
orientation each body was built with), nothing that decided on base refuses on
head, and the certified column never moves. What needs fixing is on the test
side: the dual's arm, which the PR keeps live "charged as it is", lost every
row that pinned it through a real door (four mutants of it survive topo's whole
gated suite), one claim in the PR body about the two `pieces` rows is false,
and the new battery cannot go red for the defect the unit fixes.

## Findings

### MAJOR

**MAJOR-1. The dual's lane-free arm is live and now pinned by no row in `topo`.**
`crates/topo/src/props.rs`, `certify_role` (`lane_free`, 1804–1824),
`rounding_bound` (1856), `SignLimit::Scalar`. DEMONSTRATED. sure.
On base the arm was reached by the `f64` structural doors, and
`shell_role_reader::a_needles_orientation_through_the_structural_doors`
asserted `VolumeSignUnresolved { limit: Scalar, .. }` with a finite ordered
bracket through a real door (the deleted `bracket_read` helper). On head the
arm is reached only at a dual, every dual build still runs it (a dual's finish
makes check 7 through it), and the rows were re-stated on the certified read
without a dual row replacing them. Four mutants of the arm, each run against
`cargo nextest run --profile ci -p topo --no-fail-fast` (5009 tests) plus the
two slow rows, all green:

| mutant | what it plants | topo fast set + slow rows |
|---|---|---|
| M6 | `let bound = bound * T::zero();` in `lane_free`: a dual reads the bare sum's sign | 5009/5009 + 2/2 pass |
| M7 | `Certified::Unresolved(unread, SignLimit::Scalar)` → `Certified::Open(unread)` | 5009/5009 + 2/2 pass |
| M8 | the `unread.poisoned() => Certified::Poisoned` arm of `lane_free` deleted | 5009/5009 + 2/2 pass |
| M9 | `rounding_bound` reads `face.expect_described()` instead of `face_anchored(..)` | 5009/5009 + 2/2 pass |

M6 and M7 would have been red on base's needle row (it asserted the `Scalar`
limit at ε 1e-9; read from the base file, not run). M9 is
`[geom-brep.face-anchored.bound]`, a clause the PR keeps: the base row
`a_lane_free_read_never_takes_the_rounded_sums_sign` pinned the lane-free read
of the far-anchored slab as `Outer`/`Void`, which only holds if the bound is
levered from the face; its replacement reads the slab at `f64`, where the bound
is never computed. The `#[ignore]`d measurement prints the dual's rows and
asserts only a length. `editor-core`'s row still pins that a `Dual64` Boolean
refuses `VolumeUncertified` on the needle cavity, which should kill M6 through
`at_infinity_side` (read only: I did not build `editor-core`), and pins nothing
of M7, M8 or M9. Liftable rows 1 and 2 below go red on M6, M7 (row 1) and M9
(row 2) and are green on the head.

### MINOR

**m1. "The two `pieces` rows moved to `Dual64` still pin the lane-free poisoned
arm" is false.** `crates/topo/src/pieces.rs`,
`a_poisoned_role_beside_two_pieces_offers_no_tolerance`,
`an_unread_shell_beside_one_piece_stays_under_its_solid`. DEMONSTRATED (M8
above: both rows pass with the arm deleted, a poisoned end then reading
`Open`). sure. They pin that the NaN cube's role is not decided at a dual (my
first bare-sum mutant, applied at every scalar, turned exactly these two red),
not which of `Poisoned` and `Open` it reads. The same mutant on the merge base
leaves base's `f64` versions green too (10/10 `pieces::tests`), so this is a
gap the move inherited, stated in the PR body as a guarantee.

**m2. The new battery cannot go red for the defect the unit fixes, nor for a
wrong role.** `crates/topo/src/role_battery_tests.rs`,
`the_structural_and_certified_role_reads_agree_on_the_battery`. DEMONSTRATED.
sure. It asserts only that two columns are equal, and on closed-form bodies
both columns are now the same function called with a measuring lane that
changes nothing. With the certifying read forced to `None` (the PR's own first
mutant) the battery passes while 13 fast rows and the needle row fail; with
every certified role swapped (`Outer`↔`Void`) the battery passes while 1,462
other rows fail. It knows each body's orientation (it builds every body upright
and inside out) and never asserts it. The claim of record "At head, structural
== certified on every row" is therefore held by a row that would also hold it
on a tree where both doors are wrong alike.

**m3. BOXFINISH's in-flight witness probe is now wrong at every ε.**
`origin/boxfinish/piece-sort:crates/topo/src/pieces_dual_rows.rs`,
`needs_the_lane`. BY-INSPECTION against that branch's head. likely. It decides
whether its rows are witnesses by `shell_role::<f64>(.., None).is_err()` ("the
lane-free reading refuses it, which is what a dual's own reading lacks"). On
this head an `f64` `None` read certifies, so the probe reports
`SKIPPED (every needle's rays read its role at this ε)` on rows that still are
witnesses at ε 1e-9 (the dual does refuse there: 18 of 68 shells in the
measurement). `stood_down` is a print, so nothing goes red and the rows still
assert; what is wrong is the stand-down line and the sentence above it. The
probe wants the dual's own read (`shell_role::<Dual64>`). The PR body names the
probe; it does not say the probe becomes a false stand-down. SCALAR's pcurve
unit only names `validate_geometric_structural` as a dual caller, which is
unchanged (read only).

**m4. Stale text the docs sweep left.** sure for each (read at the frozen head).
- `crates/topo/src/validate.rs:1857`, `ValidationError::VolumeSignUnresolved`:
  "or a scalar with no interval lane read its sums within their rounding". It
  is a dual now, as `SignLimit::Scalar` beside it says.
- `crates/topo/src/props.rs:1598`, `RoleUnread::reads_zero`: "(a walk holding
  no lane, [`certify_role`])".
- `crates/topo/src/props.rs:828`, `deciding_walk`: "wherever the walk holds a
  lane to re-derive through". The function lost that lane in this diff.
- `crates/topo/src/props.rs:1834` and `1853`, `rounding_bound`: "a lane-free
  walk's rounding", "a scalar with no interval lane has none to give". This is
  the phrase the three designers corrected ("a scalar with no interval lane is
  not a kind of scalar") and the unit row quotes.
- `crates/topo/src/tier3_tests.rs:4064`,
  `the_census_gate_finds_a_far_slab_nested_in_another_solid`: "Read with no
  lane both its shells read `Void`". A `None` read certifies `Outer` (asserted
  in `the_census_gate_reads_a_shell_role_as_the_classification_does`, same
  file).
- `crates/topo/src/props.rs:8425`, `AtRestPolicy::quad_lane`: its doc still
  describes a lane handed to doors ("`None` reads closed forms only"). It is
  now also the certifying read of every role at the scalar, and the method's
  own doc is where an implementer of a new scalar would look for "a certifying
  scalar answers `Some`". It does not say so.

**m5. A second behaviour moved that the PR body does not count.**
`crates/topo/src/props.rs`, `deciding_walk` (841–861) and
`SignCertificate::interval_volume` (2533). BY-INSPECTION. likely. On base a
certificate derived with no lane (`validate_geometric_certificate_structural`
at `f64`) answered `Settle::AtMost` / `AtLeast` / `Contains` on the walk's own
enclosure (`None => step(round.props().enclosure())`); on head it confirms on
the interval re-derivation, and its refusal bracket (`outward_volume`) is the
re-derivation's. That is the same direction as the role read and probably
right, but "What moved, counted" speaks only of roles and check 7, and no row
in the diff exercises a predicate on a structural certificate. I did not run
one either.

**m6. `measure_to`'s lane is one value at every call site.**
`crates/topo/src/props.rs`, `measure_to` (798). DEMONSTRATED (my mutant M4:
`measure_to` ignores what it is handed and measures through `T::quad_lane()`;
5009/5009 + 2/2 pass). sure. All ten callers pass
`Some(QuadLane::certified())`. The pair became one argument in this diff and
the one argument is still never varied.

### NOTE

**n1. The body the lane could not find exists, in the other direction.** sure
(executed). At ε 1e-12 a needle cylinder `r = 10.5ε` or `30ε`, `h = 1`, turned
off the axes (`seamless_drum` moved by a rigid motion about `(1,2,3)` by 0.9
rad), at the origin and at `(1e3, 2e3, −1e3)`: the `f64` closed-form sum reads
`3.463605900582747e-22`, which is `π r² h` to the last digit, and the interval
re-derivation is `[−2.627e-18, +2.628e-18]`. The certificate refuses
(`Escalated`; through the door, `OrientationUndecided`) a body the bare sum
decides, at the certified door on base and head, and now at the structural
doors too (8 shells, 2 doors of my battery moved from `SignUnresolved(Scalar)`
to that refusal). Upright the same drum decides. At `r = 1000ε` the enclosure
is `[5.1e-19, 5.8e-18]` around `3.14e-18`: it decides with one digit. At ε 1e-9
the same shapes decide. The bare-sum mutant restricted to certifying scalars
(M2c) survives all 5011 rows, as the PR says, and reads this body `Outer`
(liftable row 3 goes red on it). So across about 750 shell reads per side in
the box, the certificate at `f64` never read a sign the sum did not, and the
one place they differ is the certificate refusing a valid body. Filed row
`a-roles-certificate-has-no-body-that-tells-it-from-the-bare-sum` asks for
"a valid body whose closed-form sum … decides where the certificate is open":
this is one, and the row should carry it. "Kept, unpinned, P3" is then not the
whole disposition: the open question is no longer whether a body tells them
apart but which reader is right on it, and under the principle the unit is
built under (a well conditioned computation is exact at `f64`) that reads as a
question for the row's owner, not for this PR.

**n2. The session box caps the far-from-origin hunt.** sure (executed).
`SESSION_BOX_EXTENT` is 1e3 m, and both doors answer `OutsideSessionBox` alone
for every body I placed at |x| ≥ 1e3 (536 of 702 door reads of my planar
battery). The lane's battery rows "at x 1e3" are therefore role reads of bodies
no door admits, and its door column there compares two `OutsideSessionBox`.
Inside the box a coordinate's ulp is at most 1.1e-13, which is why no bare sum
loses its sign: at x 1e6 (outside the box) the needle's sum is still right to
1%.

**n3. The invalid cube.** sure (executed on base and head). The PR body is
right about base: sorted at `f64` with the scalar's lane (what production
passes), the NaN-origin cube refuses `Probe(Escalated)` on base and on head;
only the `None`-lane sort moved (`Ok` beside one cube and `RoleUnread` beside
two, to `Probe(Escalated)` in both). `shell_volume_role` returns `Outer` for
that shell on head at either lane, because the polygon route
(`shell_polygons`, `rederive_polygons`) reads vertex points and the stored
normal and never the plane's origin. That a face's corners lie on its surface
is tier 3's (the same body draws six `PoisonedSurfaceDatum` and the edge
certifications through `validate_geometric`), and the role readers that run
outside the validator (`sort_into_pieces`, `at_infinity_side`) take it on
trust, on base too. I found no poisoned body that gains a decided role at a
door that production reaches and is then not refused; the only readers that
moved are the `None`-measure ones, which at `f64` are tests.

**n4. What the structural doors cost now.** sure (measured, debug profile,
best of 3 or 5, base → head, ms).

| body | `validate_geometric_structural` | `validate_pseudomanifold_structural` | certified door, head |
|---|---|---|---|
| box, 6 faces | 3.60 → 4.23 | 3.90 → 4.63 | 4.27 |
| prism, 34 faces | 33.3 → 35.8 | 35.1 → 37.8 | 35.1 |
| prism, 130 faces | 246 → 256 | 255 → 267 | 248 |
| drum, 3 faces | 2.04 → 3.75 | 2.11 → 4.01 | 3.68 |
| torus, 2 faces | 2.89 → 6.28 | 3.96 → 6.99 | 6.25 |
| cylinder (revolved), 3 faces | 2.72 → 3.79 | 3.39 → 4.28 | 3.78 |
| lantern, 4 faces | 6.92 → 8.57 | 8.39 → 10.7 | 9.19 |
| swept elbow (refuses `VolumeUncomputable`) | 28.6 → 28.2 | 29.6 → 29.4 | 394 |

On a closed-form body the structural door now costs what the certified door
costs, to the measurement's noise: +4 to +17% on planar bodies, up to about 2×
on a two-face torus. `classify_shells_structural` did not move on single-shell
bodies (a lone shell is `Outer` by arity). No production caller at a
certifying scalar chose the structural door for its cost, because there is no
production caller at a certifying scalar: outside `topo`'s tests the named
doors are called by `topo/examples/lane2_e2e.rs` and by `sweep`'s and
`editor-core`'s tests. A dual's cost is unchanged (its lane has no values).
The filed BOXFINISH row is right about what is left: at a certifying scalar the
twins differ from the certified doors only in refusing a face that needs the
quadrature (4 of the 31 curved bodies I built inside the box: the two lofts, the swept elbow, the rod
sliver), and the call at a dual. One correction to it: its list of
`_structural` doors includes `contact_marks_structural` and
`mass_properties_structural`, which this unit did not touch and which read no
role.

**n5. "A face needing quadrature refuses typed" is pinned by no row in
`topo`.** sure (executed: my mutant M3, `StructuralPhase::NoLane =>
PlusVCheck::Through(T::quad_lane())`, 5009/5009 + 2/2 pass). The sentence is
repeated in four doc comments this PR rewrote. `sweep`'s rows hold bodies that
would see it (closure, outside the gate); I did not run them against the
mutant. Not this PR's gap; it is the other half of "what `_structural` means".

**n6. The hosted run.** sure (read from the run record and the job logs).
Run 48893850431 on the frozen head, `gate ok` success, no red anywhere.
- `test (kernel)`: built and ran `-p topo -p test-utils -p gate-features`
  under `--profile ci` (the fast set): 5012 passed at default ε (23 s), 4895
  at each of ε 1e-6 and 1e-12, scoped to `package(topo)` and
  `editor-core::all refusal_concision_chains::`; doc-tests of the same three
  packages (19 + 34 passed, 4 ignored). The step "the slow set did not run" was
  skipped, which is its passing state.
- `slow set`: 9 tests at default ε only, the battery, the needle row and the
  `editor-core` row among them.
- `test (app)`: `editor-core` fast set, 3148 passed, and 13 at each extra ε.
- `closure` (run 48893850435, outside the gate): `mesh pncad pncad-py
  step-export step-import stl sweep verbs viewer`, 5574 passed, green.
- Skipped by the change filter: `interval`, the Python suite, both `demos`
  jobs, STEP fixtures, the viewer app feature, the sym instrument.
- Not run anywhere hosted: the battery and the needle row at ε 1e-6 and 1e-12
  (the slow set runs at default ε); every `#[cfg(feature = "probe")]` line
  (the battery's `Probe` table and the `Probe` assertion of the new wiring row:
  no test job enables `probe`, only clippy compiles it); the `#[ignore]`d
  measurement. I ran all three locally: the battery, needle row, the tier-3
  row, the wiring row and `pieces::tests` with `--features probe` at ε 1e-9,
  1e-12 and 1e-6 are 14/14 green each, 68 / 60 / 60 `Probe` rows with no
  disagreement. The needle row stands down at ε 1e-12 (it returns in 8 ms), so
  it asserts nothing there, as on base. No public signature changed, so I did
  not build `demos/`.

## Per claim

- **P1** stands (executed and read). No path at `f64`, `Interval`, `Sym<f64>`
  or `Probe` reaches `lane_free`: `interval(false)` is `Some` at each, and the
  `WorldOrigin` re-read's `unwrap_or_else(lane_free)` is then dead.
  `certify_role` has one production caller (`Round::certify`); `read_sign` one
  (`certify_role`). Forcing the read to `None` reds 14 rows. No door outside
  `crates/topo` reads a volume's sign (my sweep of `crates/*/src` and
  `demos/*/src` for comparisons, `signum`, `is_sign_*` and `sign_of` on a
  volume found only `props.rs`, a test, and demo assertions on measured
  values).
- **P2** stands (read only), with a caveat. `QuadLane::<T>::certified()` is
  bounded `Certifies + CertifiedBounds` and `QuadLaneOf<T> for QuadLane<T>` on
  `Certifies` alone, so a type-level "always `Some`" needs the compound bound
  as the body says; I found no hold the gate allows. I did not try to compile
  one. The test goes red for a listed arm answering `None` and cannot for a
  fifth certifying scalar nobody adds to it. It reads no source text, so it is
  not a census in `scripts/gates/README.md`'s sense, but it is the roster shape
  that section retires, and an instantiated generic row already exists beside
  it (Style S1).
- **P3** stands (executed). Nothing newly refuses; figures below.
- **P4** answered (executed): n4.
- **P5** stands (executed): n3.
- **P6** partly falsified. The dual is unchanged by type (`Option<NoLane>` was
  always `None`, so the deleted argument could carry nothing at a dual) and the
  measurement's figures are right (ε 1e-9: 50 same, 18 differ; ε 1e-12: 48
  same, of which 8 are fixture refusals, 12 differ; ε 1e-6: 60 same; every
  difference `Dual64` refusing `SignUnresolved(Scalar)`). The `#[ignore]` with
  its run command is what §8 asks for. "Still pin the lane-free poisoned arm"
  is false (m1).
- **P7** partly falsified. The needle row can go red (it holds an oracle, and
  did under two mutants). The tier-3 replacement dropped the only pin of the
  lane-free read of the far-anchored slab, and the needle row dropped the only
  pin of `Scalar` through a real door (MAJOR-1). The `editor-core` row does render
  a state no public door reaches at `f64`; the words themselves are reachable
  at a dual through `validate_geometric_structural` on a single needle
  (liftable row 1), so they should exist, and that door is the better place to
  pin them than a hand-built error value.
- **P8** answered (executed). Both of the lane's mutants reproduce: "certifying
  read is `None`" reds the needle row and 13 others; "bare sum's sign" survives
  everything. The body exists (n1). My two: M3 survives (n5), M4 survives and
  is equivalent (m6).
- **P9** falsified in six places (m4). The façade paragraph and `SignLimit`'s
  words are true at a dual and say so; there is no separate Python sentence
  (the binding carries the tag and the Rust words).
- **P10** stands (executed): my own sweep, shaped on the value rather than the
  lane, found nothing the body's missed.
- **P11** stands (executed): no file under `crates/geom-core` or
  `scripts/gates` is in the diff; `bare-rounding-allowlist.sh` is OK on the
  head (779 sites, 272 production; `props.rs` 2 production, 2 test).
- **P12** stands (executed and read): `work.py lint` ok, four rows on the
  slates `work.py territory` gives, the blocker file exists and is dispatched.
  m3 for the shared ground.
- **P13** answered: n6.

### P3 in figures

My planar and drum battery, in-crate (`shell_volume_role` at `None` and at the
lane, the bare sum, the interval, both doors), base and head:

| ε | shells read | moves, structural column | doors moved | certified column | wrong roles | sum's sign ≠ role |
|---|---|---|---|---|---|---|
| 1e-9 | 248 | 60 `Scalar` → role; 6 `Scalar` → `ZeroVolume` | 5 → verdict | 0 | 0 | 0 |
| 1e-12 | 168 | 52 → role; 16 → `ZeroVolume`; 8 → `Escalated` | 1 → `Ok`, 2 → `OrientationUndecided` | 0 | 0 | 0 |
| 1e-6 | 334 | 28 → role | 2 → verdict | 0 | 0 | 0 |

The `ZeroVolume` rows are sheared slabs at x ≥ 1e8 whose thickness the
coordinates cannot hold: every vertex polyhedron is exactly flat, and both
doors agree. The 8 `Escalated` are n1. Bodies: needles, turned needles, turned
and z-turned slabs, sheared slabs, 1 km turned needles at x 0 to 1e12 and
10.5ε, 30ε, 1000ε; drums thin, needle and 1 km wide, upright and tilted, at
three places; a brick and a drum each with a void leaving a wall of 20ε to
1 mm.

Curved bodies through the public doors (`sweep`'s fixtures: balls at four
poles and sizes, cones, frusta, tori, a 20ε torus, discs, a 20ε wire, a 20ε
pipe wall, dome, waisted, domed cavity, spool whole and partial, sphere zone,
lantern, lentil, wedges to 1e-6 rad, a swept elbow, two lofts, and four
Booleans leaving a ball, a nearly filling ball, a nearly filling cylinder and
a torus as voids), each inside out too, at ε 1e-9, 1e-12, 1e-6 and 2e-13: 76
to 78 body-orientations built per ε. Moves: the 20ε torus and the 20ε wire,
`VolumeSignUnresolved(Scalar)` → `Ok` / `NegativeVolume` at both structural
doors, at three of the four ε; nothing at 1e-6. One refusal changed its name:
the wire through `validate_pseudomanifold_structural` now passes check 7 and is
refused `CensusUnsupported` by the census behind it. `classify_shells` and its
twin agree on every body both read, the four two-shell Booleans
`[Outer, Void]` at each.

## Spec deviations

- The dual half left, parked on BOXFINISH's body map: reported in the PR body.
- The brief's second mutant does not go red on the far-anchored slab: reported.
- The brief asks for "base against dual, the far-anchored slab among them" as
  something shown. It is shown by a printed measurement that asserts nothing;
  the PR body says so ("measured for the parked row"). Reported, and it is what
  leaves MAJOR-1 open.
- The brief asks that `rederive` be checked at `Sym` and `Probe` on "every
  closed form the structural walk accepts"; the body narrows that to "on the
  battery: planes … and cylinders". Reported as a narrowing; cones, spheres
  and tori at `Sym` and `Probe` were not run by the lane or by me (mine are
  `f64`). No followup is filed for it: SILENT as to schedule.
- `deciding_walk`'s behaviour change (m5): SILENT.

## Style

Questions exercised: Q1 (prose sweep and constants grep over the touched
files), Q2 (the comments the diff rewrote, and those it left), Q3 (each new or
re-stated row against a mutant), Q4 (who cited the old premise: the docs sweep
and the two in-flight branches), Q5 (`quad_lane`'s doc, the battery's module
doc), Q6 (deviations above), Q7. Q8 only in part: I read
`role_battery_tests.rs` whole and `props.rs` 820–960, 1280–2410, 6960–7400,
7500–7810, 8000–8060 and the five `quad_lane` arms; I did not read `props.rs`
(11,261 lines) end to end.

**S1. A fourth hand-kept list beside a generic row that already walks the
certifying scalars.** `crates/topo/src/props.rs:8033`,
`every_certifying_scalar_holds_its_quadrature_lane`;
`certifying_arms_are_the_doors::<T>` (≈9940, instantiated at `f64`,
`Sym<f64>`, `Probe`, `Interval`). The generic row already asserts
`T::shell_door().expect(..)` and `T::fitted_lane().is_some()` per certifying
scalar; the new row spells the four scalars out again, and its sibling
`every_certifying_scalar_is_wired_to_the_certified_region_lane` spells three
(no `Probe`). The unit closes "one `None` meaning two things" and holds the
result with the shape the style lane warns a structural fix mints. likely.

**S2. Nothing checks that an arm's `Some` is `QuadLane::certified()`.** Same
row: "Which lane each `Some` holds is the pointer rows below". Those rows pin
what `certified()` holds, not what `quad_lane()` hands out, and the arms live
in the module that owns `QuadLane`'s private fields. The shell door has exactly
this check (`fn_addr_eq(door.open, ShellDoor::certified().open)`), with a
comment saying why. unsure whether it matters: there is one constructor today.

**S3. Three hand copies of one rotation.**
`crates/topo/src/role_battery_tests.rs:48` (`turned`),
`crates/topo/tests/shell_role_reader.rs:305` (`turned_needle`),
`crates/editor-core/tests/refusal_concision_chains.rs:6813`. Each spells the
Rodrigues matrix about `(37, −21, 13)` by 0.7 rad; two other topo test files
reach the same pose through a `rot([37.0, -21.0, 13.0], 0.7)` helper. The
battery's is a new copy. sure.

**S4. `far_anchored` is `tier3_tests::far_anchored_slab` again, generic.**
`crates/topo/src/role_battery_tests.rs:29`, `crates/topo/src/tier3_tests.rs:3450`.
Same crate, same body, the constant `0.37` in both; the `f64` one could be the
generic one at `f64`. `nested` is likewise `pieces::tests::one_solid` with a
flag. sure.

**S5. The battery reads refusals by string-matching `Debug`.**
`role_battery_tests.rs`, `word` and `door_reads::names`: the variant's name is
the leading alphanumerics of `{e:?}`, the limit is found by searching for
`"limit: Some(Scalar)"`. A renamed field reads as no limit and the two columns
still agree. likely.

**S6. The battery is a measurement and a gate in one test.** Its module doc
and its last doc comment say every line is printed "so one run is the whole
table". The table is what the PR body's counts were read from; the assertion
is the agreement m2 describes. Two obligations on one row, and the gate half
is the weak one. This is how I would not have done it: an oracle column costs
one `match` on `how`. sure.

**S7. A row about a value built by hand.**
`refusal_concision_chains.rs:6889`: the `SignUnresolved { limit: Scalar }` it
renders is constructed, with a comment saying no public door reaches it. The
PR body discloses it. A real door does reach the sibling
(`VolumeSignUnresolved { Scalar }`, liftable row 1), so the hand-built value is
a choice, not a necessity. likely.

**S8. `certify_role` still takes a closure for a case its one caller decides by
type.** `props.rs:1786`: `interval: impl Fn(bool) -> Option<IntervalRead>`,
`rounding: impl FnOnce() -> ..`, and a `match` whose `None` arm and
`unwrap_or_else(lane_free)` exist for the dual alone. With one production
caller and the `None` now meaning exactly "a dual", the function is two
functions sharing `read_sign`. It goes with the parked row; flagged because the
doc that explains the two arms is now longer than either arm. unsure.

**S9. Slow-set entries that are not slow.** `.config/nextest.toml`: the
`editor-core` row ran in 0.077 s and the needle row in 0.080 s on the hosted
runner; the PR body says "each over 0.25 s". On the gate's scaled clock that
may be true; on the record it is not, and a slow-set row runs at default ε
only, which is why the needle row was never run hosted at ε 1e-6, where it is
live. likely.

**S10. `SignLimit::Scalar`'s words name "this scalar".** `props.rs:1730`:
"this scalar carries no interval to certify its sums". After the unit there is
one such scalar family, and a reader of the refusal at a dual build is not
told it is the dual. Where else: `ValidationError::VolumeSignUnresolved`'s doc
(m4). unsure.

**S11. The class behind m4.** The diff swept the docs it listed; the six
leftovers are all sentences that cite the old premise without the words the
sweep searched for ("holds a lane", "holding no lane", "no interval lane").
The same vocabulary appears in files the unit did not touch
(`face_normal.rs:754`, "A scalar that holds a lane certifies") and I did not
judge those. A fix pass that corrects only the six is a half-fix of the class;
the question to sweep on is "does this sentence say which scalars certify by
whether a walk holds a lane". likely.

## Rows the fix pass can lift

All three were run on the frozen head (green) and under the mutants named
(red), as in-crate tests of `crates/topo/src` over
`crate::test_support_fixtures::{brick, seamless_drum}`. What ran printed its
stand-downs with `println!` and built the third row's drum through a helper
that also applies a zero translation; the bodies and assertions are these.

```rust
/// **A dual's structural door refuses a needle below its sums' stated
/// rounding as `VolumeSignUnresolved { Scalar }`, with a finite ordered
/// bracket**, and the base scalar decides the same body.
/// Red on: the bound zeroed (M6), `Scalar` reported `Open` (M7).
#[test]
fn a_duals_structural_door_names_the_scalar_limit() {
    let tol = Tol::witness();
    if (tol.eps() - 1e-9).abs() > 1e-15 {
        test_utils::vacuity::stood_down("eps is not 1e-9", "the dual's needle refusal");
        return;
    }
    let w = 10.5 * tol.eps();
    let needle = brick::<geom_core::Dual64>((0.0, 1.0), (0.0, w), (0.0, w), tol);
    let solid = needle.solids().next().unwrap().0;
    let read = crate::validate::validate_geometric_structural(&needle, tol);
    let Err(errors) = read else { panic!("the dual reads the needle: {read:?}") };
    let [crate::ValidationError::VolumeSignUnresolved { solid: s, limit, volume: Some((lo, hi)) }] =
        errors[..]
    else {
        panic!("one unresolved sign with its bracket: {errors:?}")
    };
    assert_eq!(s, solid);
    assert_eq!(limit, crate::props::SignLimit::Scalar, "a dual's limit is the scalar's");
    assert!(lo.is_finite() && hi.is_finite() && lo <= hi, "[{lo:e}, {hi:e}]");
    let plain = brick::<f64>((0.0, 1.0), (0.0, w), (0.0, w), tol);
    assert_eq!(crate::validate::validate_geometric_structural(&plain, tol), Ok(()));
}

/// **The far-anchored slab's role at a dual is its base's**: the stated
/// bound is levered from the face, not from the record's far origin
/// (`[geom-brep.face-anchored.bound]`).
/// Red on: `rounding_bound` reading the stored record (M9).
#[test]
fn a_dual_reads_the_far_anchored_slab() {
    use geom_core::Real as _;
    let tol = Tol::witness();
    if tol.eps() > 1e-9 {
        test_utils::vacuity::stood_down("eps above 1e-9", "the far-anchored slab at a dual");
        return;
    }
    let band = Band::linear(tol).unwrap();
    let d = geom_core::Dual64::from_f64;
    let mut body = brick::<geom_core::Dual64>((0.0, 1e-3), (0.0, 1e-3), (0.0, 1e-7), tol);
    let surfaces: Vec<_> = body.faces().map(|(_, f)| f.surface).collect();
    for key in surfaces {
        let surface = body.surface_mut(key).unwrap();
        let geom::Surface::Plane { frame } = surface.clone() else { panic!("planes") };
        let (origin, normal, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
        let along = (u_ref + normal.cross(u_ref) * d(0.37)) * d(5e3);
        *surface = geom::Surface::Plane { frame: geom::Frame::new(origin + along, normal, u_ref) };
    }
    for (what, body, want) in [
        ("upright", body.clone(), crate::props::ShellRole::Outer),
        ("inside out", body.revert().unwrap(), crate::props::ShellRole::Void),
    ] {
        let shell = body.shells().next().unwrap().0;
        assert_eq!(shell_volume_role(&body, shell, band, tol, None), Ok(want), "{what}");
    }
}

/// A record for `a-roles-certificate-has-no-body-that-tells-it-from-the-bare-sum`,
/// not a guarantee: at ε 1e-12 a needle cylinder `r = 10.5ε`, `h = 1`, turned
/// off the axes, whose `f64` closed-form sum is `π r² h` to 15 digits and
/// whose interval re-derivation holds zero at ±2.6e-18.
/// Red on: the role taken from the bare sum at a certifying scalar (M2c).
#[test]
fn the_certificate_is_open_where_the_sum_decides() {
    let tol = Tol::witness();
    if (tol.eps() - 1e-12).abs() > 1e-18 {
        test_utils::vacuity::stood_down("eps is not 1e-12", "the tilted needle drum");
        return;
    }
    let band = Band::linear(tol).unwrap();
    let r = 10.5 * tol.eps();
    let turn = geom_core::test_support::rigid(
        &geom_core::Affine3::rotation_about_axis(
            Point3::new(0.0, 0.0, 0.0),
            geom_core::Vec3::new(1.0, 2.0, 3.0),
            0.9,
        ),
        tol,
    );
    let body = crate::transform_rigid(&seamless_drum::<f64>(r, 1.0, tol), &turn).unwrap();
    let shell = body.shells().next().unwrap().0;
    let faces = body.get_shell(shell).map_or(&[][..], |s| &s.faces[..]);
    let sum = SignCertificate::at_round_zero(
        &body, faces, band, tol, None, FaceWalk::Mapped, Budget::KERNEL,
    )
    .unwrap()
    .props()
    .volume;
    let exact = std::f64::consts::PI * r * r;
    assert!(((sum - exact) / exact).abs() < 1e-12, "{sum:e} vs {exact:e}");
    assert!(
        shell_volume_role(&body, shell, band, tol, None).is_err(),
        "the certificate decides it now: re-state this row"
    );
}
```

For m2, the battery's own rows carry the oracle already: `how` is `""` or
`"inside-out "` and a shell is a void of its body where `nested` filed it with
`true`, so each decided role can be held against `Outer` or `Void` in the loop
that prints it.

## Rubric

- **Idiom and structure: 4.** The change itself is a deletion done cleanly: one
  argument gone from eight functions, the read moved to the scalar, 300 lines
  out. What is left (`certify_role`'s closure pair, `measure_to`'s unvaried
  lane, a fourth scalar list) is the old shape's residue.
- **Test quality: 2.** The needle row and the tier-3 row hold real oracles and
  go red. The battery does not (survives the unit's own defect and a swapped
  role), the dual arm lost its door rows (four surviving mutants), one stated
  pin is not one, and the mutant the PR reports as surviving has a body 60
  lines of fixture away.
- **Doc and comment honesty: 3.** The rewritten paragraphs say what the code
  does and the PR body is exact about its counts (every figure I re-ran
  matched, with one count that folds 8 fixture refusals into "same"). Six
  sentences still state the old premise, one PR-body claim is false, and the
  trait method that now carries the invariant does not state it.

## What I executed, and what I only read

Executed:
- In-crate probe on base and head at ε 1e-9, 1e-12, 1e-6: 750 shell reads and
  702 door reads per side (166 inside the session box), each with the bare
  sum, the interval, the structural and the certified role; the NaN cube
  sorted four ways; a cost table; the door's words on the needle drum.
- Curved-body probe through the public doors on base and head at ε 1e-9,
  1e-12, 1e-6, 2e-13: 42 fixtures, 76–78 body-orientations per ε, three doors
  and both classifications each, timed.
- The lane's rows the gate skipped: 14 tests with `--features probe` at three
  ε; the `#[ignore]`d measurement at three ε.
- Eleven mutant runs on the head, each over topo's 5009-test fast set plus the
  two slow rows: an unmutated baseline (clean), M1 certifying read `None` (14
  red, battery green), M2 bare sum at every scalar (2 red, both `Dual64`
  rows), M2c bare sum at certifying scalars (0 red), M3, M4, M6, M7, M8, M9
  (0 red each), M5 roles swapped (1,462 red, battery green). M8 also on the
  merge base's `pieces::tests` (0 red).
- Three liftable rows, green on the head and red under M6, M7, M9, M2c.
- `work.py lint`, `work.py territory`, `bare-rounding-allowlist.sh`.
- The hosted run's record and four job logs.

Only read:
- `editor-core`'s row (not built locally; the gate ran it at three ε).
- The two in-flight branches (`boxfinish/piece-sort` at its head,
  SCALAR's row).
- P2's type argument; m5; the claim that M6 would be caught by the
  `editor-core` row; that M6 and M7 were red on base's needle row.
- `Sym<f64>`, `Interval` and `Probe` on curved closed forms: the lane's battery
  covers planes and cylinders there (run, green); cones, spheres and tori at
  those scalars were run by nobody.
