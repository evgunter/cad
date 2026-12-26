# Review of PR 10461, "shell: a split cuts a cone along its parabola or hyperbola"

Head `1aa829e5640700ac023a064faf1bd1bcc12e86eb`, merge base `968a62e49e`.

## Verdict: APPROVE-WITH-FIXES

No wrong body was found. Every split that returned held its volume, its sum
and its three validity tiers. The fixes are to one refusal's sentence, to
rows that a mutant does not turn red, and to three limits the PR and its
tracker rows leave out or understate.

## MAJOR

None.

## MINOR

**M1. The new lone-site arm turns a true refusal into a false "kernel defect" one.**
`topo/src/chord_join.rs`, `chord_spec` (`SectionCase::Open(_) if u1 == u2 => return Ok(None)`),
and `JoinError::DegenerateSection`'s doc, `refusal()` and `Display`.
- Input: the changed row `a_plane_grazing_a_convex_cones_short_ruling_reads_the_ruling`
  at ε 1.37e-12, plane turned `+0.2·ε` along the ruling.
- DEMONSTRATED. Head refuses `Join(DegenerateSection)`: "its loops bound nothing,
  which no section the reduction admits does", with the kernel-defect ending
  and `Err(Aborts)`. The reduction has just admitted one. The variant's doc says a
  plane tangent to a curved wall "does not reach it either", which this row
  now disproves.
- Without the arm (mutant `lone`) the same pose refuses
  `OpenConicChord { Hyperbola, NotFinite }`, a limit with a lever.
- The same mutant changed no outcome in the 21 sweep rows at 1e-9 and 1e-6, nor
  in 173 contact poses and 330 near-apex, near-axis and near-tilt poses at 1e-9.
  This one pose is all I found that uses the arm.
- The body has an answer (the row's own module doc says so), so nothing wrong is
  built. The user is told to report a bug and given no way round. Confidence: sure.

**M2. The two halves of an open-conic cut do not unite again.** `topo::union` of `above` and `below`.
- DEMONSTRATED at 1e-9 with probe `rejoin`: a frustum and a whole cone, cut at
  `x = 0.2` and at a tilt of 0.1. All four refuse
  `SeamUnspanned { margin: Invalid }`: "There is no way through yet; an unreadable
  margin may indicate a kernel bug". Probe `reuse` gives the same for a parabola
  and for a cut in `z`.
- Control, same bodies: ellipse, circle and ruling cuts unite to the whole's
  volume, except the whole cone's ruling cut, which refuses at the tip.
- The refusal is in Boolean code the PR does not touch. It is not in "What still
  refuses", and I found no tracker row for it. Confidence: sure of the behaviour,
  likely that it is unfiled.

**M3. A boss whose side lies in the cut plane refuses, with a sentence that is false of it.**
`topo/src/splitting/finish.rs`, `describe_section_boundary` → `WedgeEscalated { rung: Span }`.
- Input: frustum r 0.5→1 over y 0→1, united with a brick `x 0.55..0.75, y 0.4..0.6,
  z 0.1..1.2`, split at `x = 0.55`.
- DEMONSTRATED at all three ε, with the boss on either side, both normals, moved
  or not, and at a tilt of 0.3. The sentence asks "whether a spline face along the
  cut meets its neighbour the same way" and ends in "may indicate a kernel bug".
  The body has no spline face, only a spline edge.
- The same boss under an ellipse cut builds. The matching pocket builds under both.
- Not in "What still refuses", and no row found. M2 and M3 stop at the same unread
  `WedgeChartRead::Span`, so they are probably one limit. I did not find the cause.
  Confidence: sure of the behaviour.

**M4. No row pins the refusal's cause.** `open_conic_refusal`, `chord_join.rs:2411`.
- DEMONSTRATED. Mutant `cause` replaces every mint refusal, the in-band
  `Escalated` included, with `OpenConicChord { EmptyWindow }`. All 21 sweep rows and
  the STEP row stay green at all three ε. So do `topo`'s 31 unit rows under
  `chord_join::tests` and `splitting::join`.
- `editor-core`'s refusal chain builds the variant by hand, so it does not read this
  mapping either. The PR presents the typed cause as one of its three changes.
  Confidence: sure.

**M5. `OpenConicChord` gives one lever and one standing for causes that differ.**
`JoinError::refusal()` (`chord_join.rs:781`) and `Display` (`:1093`).
- BY-INSPECTION. `ConicArcError::recourse()` (`conic_arc.rs:338`) tells a kernel
  limit, a not-yet and a kernel defect (`Carrier`) apart. The join drops that: it
  always says `Refusal::Limit`, and always "move the plane, or tilt it so it cuts
  the cone all the way round". So a `Carrier` defect reads as a limit.
- Its comment there still says "a lane or row not built", the old meaning.
- I reached only `WindowOffSection` and `NotFinite` through the door, for which the
  lever is fair. Confidence: likely.

**M6. The importgate row understates what STEP loses.**
`work/importgate/the-singularity-pass-refuses-boundary-carriers-its-meeting-reader-reads.md`
says the *upper* half of a frustum split along a hyperbola refuses.
- DEMONSTRATED at 1e-9, on plain frusta, whole cones, double cones and wedges. For a
  frustum **both** halves refuse at that gate, in every hyperbola cut tried
  (`wide`, `narrow`, `needle-frustum`, `flat-frustum`).
- For a whole cone one half refuses at the gate. The other refuses with the
  "winding … cannot state through the chart inverse" sentence, which the row does
  name, for Booleans.
- The row is the right home, and the test's own header ("*Not yet* a hyperbola's")
  is right. Only the dated note is wrong. Confidence: sure.

## NOTE

- **N1. The body where the order at one point matters exists.** Same frustum, less a
  brick turned 45° with its vertical edge on `(0.55, 0.5)`, reaching to `x > 0.55`, `z` from
  0.1 up, split at `x = 0.55` with normal `+x`. DEMONSTRATED: head builds both halves
  at their volumes. With crossings kept in insertion order (mutant `runorder`) it
  refuses `SectionCrossings { NotAlternating }`, moved or not. So do two poses with that
  corner 0.4ε off the arc. The PR says its bodies stay green under that mutant, which
  is true of its bodies. This one would pin the rule through the door. Sure.
- **N2. The alternation check is pinned by no body.** With it skipped (mutant `noalt`)
  all 21 rows and all 173 contact poses are unchanged. So are those 31 unit rows. Sure.
- **N3. A cut near the apex or a needle's axis often refuses, and the PR does not say so.** At
  1e-9, 30 of 330 such poses refuse `DescriptionUncertified`, among them parabolas 1e-6 to
  1e-2 m off a flat cone's apex. It is typed and filed (`work/pcert/a-section-turning-micrometres-…`),
  but "What still refuses" omits it. At 1.37e-12, 26 of 420 refuse `OpenConicChord`. The 15 I read
  are `WindowOffSection`, with the end 2e-11 to 2e-6 m off the branch, and read true. Sure.
- **N4. Copies of one site.** `chord_spec`'s doc says a chord between two copies of one site
  (`same_site`) runs as a self-loop. The `Open` arm tests only `u1 == u2`, so two copies
  would reach the mint and refuse `EmptyWindow`. BY-INSPECTION; I built no body that gets
  there. Unsure.
- **N5. Some parabola halves of drilled frusta do not read back, and the arc is not shown to be why.**
  Four cuts of `wide-ybore` stop at a bore rim's circle written between two copies of one point,
  where the plane touches the rim (I read the file). Four of `wide-zhole` and `wide-2zholes` stop
  at "an edge whose printed curve runs against its own ends" or at the winding; I did not trace
  those. Main's closed cuts of the same bodies all read back. The other 16 parabola cuts of these
  bodies read back. Unsure.

## The claims

1. **Halves are right: held.** 30 bodies by about 22 open planes at 1e-9 (needle 2° to flat,
   frusta, both nappes, wedges, drilled, slotted, bossed, united). Volumes against a slice
   quadrature of the CSG formula that reads no kernel conic, sum to the whole, three tiers,
   and membership of points near the arc. The same bodies moved about 4 m and turned at 1e-9, and 11 of
   them at 1.37e-12 and at 1e-6, gave no wrong body. The mismatches left are my quadrature's
   on wedges and on `z` cuts. I re-derived one in closed form and the kernel agrees to 1e-12.
   Refusals: only planes that may meet a sphere face, as on main.
2. **Pairing: held.** Two, three and four passes, holes beside the arc, a boundary along the
   arc, corners on the arc and at the rim, two crossings within the band. Corners 0.9 to 9 ε
   off refuse `SliverSection` or `SliverVertex` truthfully. The exception is M3.
3. **Order at one point: held, and the body exists (N1).** I found no body in which the pair at
   one point comes first in the walk. By argument, the walk starts outside, so the entering
   crossing is taken first. The pair would then be a chord of no length, which refuses
   `EmptyWindow` and builds nothing.
4. **Touch from outside at one point: held.** The body the PR says it lacks: a tooth of wall
   left between two pockets, its sharp tip on the arc from either side. It builds right at all
   three ε, moved or not. Smooth touches (a round tooth, a tangent hole or peg) refuse in the
   reduction as in-band touches, upstream of this change.
5. **One arc between two points: held.** Double cones cut across both nappes (`hourglass`,
   `waist`, `spindle`) build, one arc a nappe. A cone face lies on one nappe, and an end off the
   first end's branch refuses `WindowOffSection`.
6. **`OpenConicChord`'s new meaning: fell in part**: M1, M5, and stale prose in Style S3. The
   Python binding, the viewer and GUIDE do not describe the split's refusal, so nothing there
   is stale.
7. **Halves can be used: held but for uniting.** Splitting again (across, beside, by the arc's
   plane, a hair off), cutting, uniting with a box, moving 10 m and turning are right at three ε.
   Offsetting a flat end builds. Offsetting the cone or the cut face, and shelling, refuse typed
   as an open conic, or at the apex, as those doors did. Uniting the two halves refuses (M2).
   I did not run tessellation on them.
8. **STEP: fell in part** (M6, N5). Slotted and boxed cones are not read back even before the
   split, at the same gate.
9. **Near the limits: held.** 330 poses at 1e-9, 240 at 1e-6 and 420 at 1.37e-12: no wrong body.
   Each refusal's margin is in band, or it is one of N3's.
10. **Nothing lost against main: held.** 480 random planes (two seeds) on both builds. All 376
    that main splits, head splits, and the 6 sphere refusals are shared. On seed 2 the 187 both make have
    the same volumes to the last bit and the same cell counts. 98 poses go from refusal to body.
    One volume mismatch, the same on both builds, went when I refined my quadrature.
11. **Mutants**: table below. Two of the five asked for are weak: the cause (M4), and the order
    at one point, which only the unit row sees.
12. **The grazing row: fell in part.** The refusal is typed and hides no wrong body, but its
    sentence is false (M1). On main the pose refused `OpenConicChord`.

| Mutant (`RV_MUT`) | Red of the 21 sweep rows + STEP row, alike at three ε unless said |
|---|---|
| height without its sign (`abs`) | 8, and STEP |
| height negated (`neg`) | 5: near-axis, axis-parallel, both pocket rows, moved; STEP green |
| heading ignored (`forward`) | 5: near-axis, axis-parallel, near-tilt, both nappes, moved |
| parity shifted by one (`parity`) | 8, and STEP |
| arc's ends swapped (`direction`) | 8, and STEP |
| branch seeded elsewhere (`branch`) | 7, and STEP |
| insertion order at one point (`runorder`) | none here; `topo`'s `crossings_pair_along_the_branch_in_every_order` goes red |
| alternation check off (`noalt`) | none |
| lone site off (`lone`) | none; the grazing row at 1.37e-12 only |
| cause replaced (`cause`) | none |

## Deviations

- Reported: the grazing row's new refusal, the hyperbola's STEP loss, the skipped ellipse pose
  at 1.37e-12, no body for the outside touch, the order mutant's green bodies.
- Silent: M2, M3, N3, M6's second half.

## Rubric

- **Idiom and structure: 4.** The pairing reuses `walks_forward`, `sort_along_runs` and the mint;
  the tail and the run rule are second copies (S1).
- **Test quality: 4.** Volumes come from an independent integral, moved and turned, at three ε, and
  geometric mutants go red; the cause and the alternation check are pinned by no body.
- **Doc and comment honesty: 3.** The PR body names its own doubt and its green mutant, but
  `DegenerateSection`'s doc and sentence are now false, and the importgate note is wrong.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for `chord_join.rs` and `splitting/join.rs`.
**S1, S2 and S3 matter most.**

- **S1 (Q1). Two copies of the pairing's tail and two rules for a run at one point.**
  `splitting/join.rs:991` (`open_conic_pairs`) repeats `conic_pairs`' (`:836`) parameter walk, sign
  flip, gap by the mid-parameter tangent, alternation check and `chunks_exact(2)`. It orders a run
  by "the one before it", where the closed walk uses `touch_order` (`:1094`). The two rules answer
  one question for an open and a closed walk, and nothing says why they differ. `line_pairs` and
  `ruling_pairs` are where I would look for more of the tail. Likely.
- **S2 (Q4). A premise that other text cites went away.** `DegenerateSection`'s doc
  (`chord_join.rs:314`), the comment in `refusal()` ("every pose the reduction admits reaches a slit
  trace or a refusal first") and its `Display` all argue it is unreachable. The changed row now pins
  it as reached. The class is a refusal documented as unreachable that a test's table holds; the same
  table also holds `SectionInvariant` and `UnpairedCrossings`. Sure.
- **S3 (Q4, Q5). Headers that stop at the closed conic.** `chord_spec`'s doc (`chord_join.rs:2816`)
  lists planar, ruling and "the C5 conic arc", and says to orient by picking one of "the conic's two
  arcs"; an open conic has one, and ignores `leave`. The module header (`:119`) lists the lone sites
  as plane, planar and ruling, and now the open conic is one too. `walks_forward`'s invariant message
  (`splitting/join.rs:965`) still says "a section conic the face meets transversally all round", which
  an open conic has no round of. Sure.
- **S4 (Q1). `SectionCase::Open(_) => "open conic"` is written at eight test sites**
  (`chord_join.rs:7738, 7801, 7868, 7917, 7983, 8047, 8215, 8282`), each in a copy of the same match from
  case to name. The copies predate this PR; it added the arm. The next case is added eight times
  again. Sure.
- **S5 (Q3). `a_half_splits_again_beside_its_arc` compares the kernel with itself.**
  `reach_cone_split.rs:558` holds the pieces' volumes to the kernel's own volume of the half, summed. A
  wrong share between the two pieces would pass. The rows for the first split do use the slice
  integral. My probes found the shares right. Sure.
- **S6 (Q7). `unreachable!` on the minted carrier's kind.** `open_conic_arc` (`chord_join.rs:2402`)
  matches a `Curve3` it has just asked for back to `Nurbs`, to read its domain. The mint knows both, and
  its return type drops that. Likely.
- **S7 (Q2). The near-parabola row's skip reads a literal, `1e-16`,** against `off · ε`, with the reason in
  a tracker row. A reader cannot tell which pose it means without working it out. The skip is disclosed
  and filed. Unsure that it matters.
- **S8 (Q6). Tracker prose still names `OpenConicChord` as what the split says of any open conic**, e.g.
  `work/shell/the-plane-cone-arc-is-minted-exactly-and-the-axial-door-reads-the-moved-section.md:64`. It is
  dated or closed text, so perhaps right to leave. Unsure.

## What ran

- Probes: `crates/step-import/tests/rv.rs` (oracle and judge) and `rv_cases.rs` (`zoo_open`, `contacts`,
  `near`, `flush`, `reuse`, `rejoin`, `survey`). Mutants: `review-10461-mutants.patch`, switched by
  `RV_MUT`; `crates/sweep/tests/rm.rs` holds the unit's rows. All on `shell/review-10461`. Built at
  opt-level 1, here and in a worktree of main.
- Results are quoted above by probe. All read-back figures are at 1e-9.
- Not run: the batteries the PR lists, clippy and the gates; `Interval`; mesh; the Python binding; CI.
- **Glimpse to disclose.** A repository-wide grep early on printed truncated lines from
  `docs/dual-review-log/rows/*`, `docs/DUAL-REVIEW-LOG.md` and four from
  `docs/opus-first-log/rows/PR-10418.md`, about the earlier PR 10418: its title, a test-quality row, a line
  on silent deviations (a snap to a parabola near a generator, STEP files not read back), and a hyperbola
  near a parabola "argued down". I opened none of them, and left `docs/` out of later greps.
- Start 2026-12-26T14:37:03Z, end 2026-12-26T16:00:35Z.
- Tokens: input 198, output 96,990, cache write 727,702, cache read 21,415,301 (99 message ids), summed when this file was written.
