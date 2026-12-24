# Review H of PR 10374, "A section sweeps along a screw"

Frozen head `58cbc227c867f8d37870fa34e49b9fba4d33c839`, base `51e4a234fb`. Started 2026-12-24 16:00:32 UTC, reported 16:48:57 UTC. No time was lost to a queue. I ran cargo without `with-build-slot.sh`: only my own two lanes were on this machine. I read nothing of the other reviewer's.

## Verdict: APPROVE-WITH-FIXES

The certificate is sound and tight, and I could not break it. One MAJOR must be fixed first: the question that keeps two turns apart measures the gap along the axis and not between the walls. On a steep screw it serves bodies whose walls stand inside ε of each other. The second thing to fix is that the suite stays green when most of the certificate's own guarantees are removed.

## Findings

### MAJOR 1. A steep screw is served with two turns inside ε of each other. DEMONSTRATED
`crates/sweep/src/screw.rs:588` (`turns_apart`), `:623` (`pair_apart`), and `topo::screw_turns::sections_meet`.

The gap between the section and its copy one climb on is decided against the band **in the section's own plane, along the axis**. The walls' real distance is that gap times about `2*pi*r / climb` once the lead is steep. A gap that is past the band in the section can so be any small distance between the walls. The caller gets a finished body, tier 3 (`validate_geometric`) passes it, and it meshes. `validate_pseudomanifold` reports `UnrecordedContact`.

Input: `ScrewSection::Beside`, a wire of width 0.2r at distance r with a corner half way up each upright side, height = climb - gap. ε = 1e-9:

| climb, r, turns | gap along the axis | stored walls' least distance (sampled) | the kernel's census |
|---|---|---|---|
| 1 m, 1 mm, 0.05 | 100 ε | 0.57 ε | 12 `UnrecordedContact` |
| 1 m, 1 mm, 0.05 | 300 and 1000 ε | 1.7 and 5.7 ε | 36 escalations each |
| 1 m, 0.1 mm, 0.05 | 100 to 1000 ε | 0.057 to 0.57 ε | 12 `UnrecordedContact` each |
| 10 m, 0.1 mm, 0.01 | 100 to 3000 ε | 0.0057 to 0.17 ε (5.7e-12 m at the least) | 12 `UnrecordedContact` each |
| 0.1 m, 1 mm, 0.2 | 20 and 100 ε | 1.1 and 5.7 ε | 36 escalations each |

The side counts show no sampled crossing: the walls are too close, not through each other. At the least gap, 5.7e-12 m, the fits' own stated bound was 1.9e-12 m each. Nothing in the question keeps the gap above the strays, because each wall may stray ε/4, so a crossing is not excluded.

Without the corner in the upright side, the same gaps are refused only by accident. An Euler operator finds a short straight chord: "the minted edge's description does not certify: the stored parameter interval is not shown to run forward (length 6.8e-11 m)". That names neither the turns nor the section.

At common leads the factor is near 1 and the effect is small. The inputs above have a climb of 16 to 16,000 times `2*pi*r`, which is a slow twist and not a thread. The contract makes no such exception.

Two texts state the false step:
- `work/newverbs/the-self-crossing-check-reads-a-screw-wall-turn-by-turn.md:34`: "a gap between two sections that is decided past the band leaves the walls apart". The next unit is told to rest the kernel's self-crossing check on this, and that check is the one reader that now catches the defect.
- `crates/sweep/src/screw.rs:43-52`: "asked of the profile … and no two walls are searched for a meeting". This holds for exact contact and not for a distance.

### MAJOR 2. The tests do not go red when the certificate loses its guarantees. DEMONSTRATED
(The PR body says that the commit after this head adds a test with a pole moved by 2 ε and a climb off by a part in a million. I did not review it. It should cover a few of the ones below.)

`crates/geom/src/surfaces/screw_fit.rs` and `screw_fit/{measure,contact,span}.rs`; `crates/sweep/tests/sections_swept_along_a_screw.rs`.

22 mutants of the certificate and of the section's readings ran against `cargo test -p geom --lib screw`. 16 survive. The ones that matter:
- the section's stray is proved over the first span only;
- it is read on one part of eight;
- the net's height is ignored when the stored net is compared with the product;
- the Taylor remainder is dropped, for the turn and for the section separately;
- the window, the even spacing of the `u` knots and the weights are not asked for;
- the reach is read from the first pole only;
- the span is not grown by `net_sup`, and the frame's skew is zero;
- the padding of the flux, the padding of the area, the contact's slack and the strut sine's slack are each zero;
- `one_turn_with` does not ask that the spans agree.

Killed (6): turn term left out of the hull, section term left out, net read over a quarter turn only, area remainder dropped, partials over half the parts, `same_motion` ignoring the climb.

The class: every test compares the bound with an honest wall whose slack is large or whose `net_sup` is rounding. No test plants a wall that is wrong in one way only. The code is right today. Nothing would show a later edit making it wrong.

The same holds one layer up. 16 mutants ran in the PR's own suite: "copies always one" in the whole of it, the others with the long-turn tests left out to save time, so a survivor among those is a survivor of the short tests only.
- **Survive**: copies always one; only a segment against itself asked, never two different ones; an outline not asked against itself; the flat section's `between` dropped; the stretch halved; the mesh's bound from the first span only (equal to the right answer on an honest wall); the chart side's tile element ten times too large; the climb kept under a mirror; the feet in `mint.rs` made eagerly (a matter of speed only); the guard's report from the contact dropped; a wall's certificate read at the finish whatever ε it was decided at.
- **Killed**: no copies asked; axis clearance not asked; the rim's sign flipped; a strut that never touches.
- **Not finished**: the un-normalised aim in `side_reader.rs`. The suite was still running after 390 s, against about 40 s for the others, and I ended it. The fix is held by speed, and no assertion had failed.

These mutants ran against the PR's own suite only, so another suite in `topo`, `mesh` or `geom-brep` may hold some of them.

The first two survivors are the questions that MAJOR 1 is about.

### MINOR 3. Refusals say things that are not true of a screw's wall
- `crates/geom-brep/src/offset.rs` (`ApproxNesting`). DEMONSTRATED: shelling a rod or a spring answers "the surface is already a fitted offset, and offsetting one again is not built". It is no offset.
- `crates/topo/src/validate.rs` (`ApproxLaneUnsupported`: "a fitted offset surface … offset-fit door") and `copy_out`'s `ApproxUnfitted` ("fits no offset"). BY-INSPECTION: both were true while an offset was the only approximated surface.

### MINOR 4. Two limits are not stated where a caller meets them. BY-INSPECTION
- `screw_fit.rs:97` `MOST_SPANS` (2^14 spans, about 680 turns at the least count per turn) is a private constant. Neither `screw_sweep`'s doc nor `ScrewSection`'s names a longest screw.
- `sweep/src/screw.rs:841`: a section over 512 climbs tall is refused as `Turn(TooManySpans)`. That is a limit on copies and not on spans, and the message sends the caller to the tolerance.

The start at the axis' origin is stated in the module docs, but not on `Beside` or `Around`, whose `axis` field has the origin that decides it.

### MINOR 5. The guard has silent gaps besides the side at infinity. BY-INSPECTION
`screw_took_general_route` has eight call sites. These read an approximated spline chart by its cells or its whole net and do not report: `topo/src/solid_contain.rs:1278`, `spline_region.rs:165` and `:237`, `spline_trim.rs:972`, `quad_lane.rs:2339`, and in `geom-brep` `nurbs_iso.rs:360`, `ssi/certify.rs:1515`, `chart_cover.rs:78`, `chart_cover/laps.rs:328`. I did not show that a screw's wall reaches each one. `[sweep.screw]`'s row says "a screw that takes the general route is reported", which reads as all of them. No run of mine showed an unreported route becoming slow apart from the side at infinity: a union with a brick took 0.05 s at one turn and 0.43 s at 20.

### NOTE 6. The certificate's distances are not charged for the frame's skew. BY-INSPECTION
`certify_screw` measures in the frame's coordinates, and `span()`, `measure` and `contact` charge `|R^T R - 1|` times the reach while it does not. The omission is about 1e-16 of the reach. No run came near showing it: the origin was at most 1000 m away, and I did not try a section some 1000 m along the axis from the frame's origin.

### NOTE 7. STEP brings a screw back as something else. DEMONSTRATED
The file states its bound ("screw walls approximated to 1.48e-11 m"), and re-import works. The result has no screw walls. Its volume certificate widens to about ±0.01 to 0.1%, and importing one turn takes 7 to 17 s. The first part is a property of the format. The time matters to anyone who round-trips a 20-turn rod.

### NOTE 8. Gaps just past the band are served, and the census cannot settle them. DEMONSTRATED
Shallow spring, climb = wire height + gap: at 10.5 ε the census gives 16 findings in the band, and at 12 and 50 ε it gives 4 `Unsettled(Exhausted)`. The gap is real, so this is no wrong body. A caller who then runs `validate_pseudomanifold` gets an undecided answer for a sound one.

### NOTE 9. The head does not merge into main
The one check run on the frozen head, `merge ref`, failed. The PR body discloses a conflict in `nextest.toml`.

## The ten claims

1. **The certificate holds: HELD.** My own evaluator in double-double arithmetic walked 2,100 walls (lines and arcs, both hands, climbs of 0.02 to 300 times the size, part of a turn up to 17 turns, leaning axes, origins to 1000 m, ε of 1e-6, 1e-9 and 1.37e-12), about 3.15 million points. The largest sampled error was 0.921 of the stated bound, and none was over. "Every other span is that one moved" is **shown** for the stored numbers, since `net_sup` compares every pole with the product. Notes 6 and MAJOR 2 qualify it.
2. **The readings of the flat section: HELD where I looked.** I re-derived the bounds by hand and measured volumes for rod, spring and bar. The rod's bracket excludes the exact screw's volume by 2 parts in 10^9, as the PR body discloses: it bounds the stored body. I did not run a separate oracle for contact, stretch or the mesh's chord bound.
3. **No self-crossing body comes back: BROKEN** for near contact, by MAJOR 1. No true crossing was found. Touching crests, overlaps by a hair, gaps in the band, turns of 0.001, 1 -/+ 1e-12, 1, 2 and 3 all answered rightly.
4. **A general route is reported: HELD for the stages the PR names, NOT for all readers** (MINOR 5). Timed at three ε for 1 to 40 turns, and to 80 at 1e-9, build, tier 3, mass, mesh and STEP. Mass stays under 0.03 s. Build, tier 3, mesh and STEP grow about with the turns, except that the rod's build and tier 3 at 1e-6 go from 2.0 s and 1.4 s at 20 turns to 24 s and 26 s at 40. That is the side at infinity, which the PR body discloses.
5. **Every certifying scalar: HELD by the suite's own test**, a dual refused by type included. I read the `T` re-entry and ran nothing further. The re-entry has its own row.
6. **Other verbs: HELD.** A plane or a brick that crosses the rod, spring or bar is refused by type in split and booleans, as are fillet, chamfer and shell (shell with a false reason, MINOR 3). Disjoint and enclosing booleans, move and mirror are right, the climb changes sign under a mirror, and the walls re-certify. No panic. Scaling and re-charting were not run.
7. **The two side defects: HELD by inspection.** `mint.rs` keeps the order of the candidates and only defers the feet, so a loft's answer cannot change. `side_reader.rs:485` makes the normal a unit one, as `sector_face.rs:190` and `sphere_region.rs:619` do. I did not re-run the loft suites. No assertion in the PR's own suite holds either fix (MAJOR 2). I did not mutate them against the other suites of `topo`.
8. **The interface: HELD, with MINOR 4.** `Beside`, `Around` and `Across` read clearly. A tap or a die cannot be cut yet, because booleans refuse the wall. That is disclosed and has a row.
9. **The tests can fail: BROKEN**, by MAJOR 2.
10. **The PR body's numbers: HELD.** My release timings of the build, in seconds, beside the body's in brackets, with one other process running: ε 1e-9 rod 20 0.28 (0.32), rod 40 0.52 (0.54), spring 20 0.71 (0.49); ε 1e-6 rod 20 2.0 (1.4), rod 40 24.1 (17.2), spring 20 1.5 (1.7); ε 1.37e-12 rod 20 3.5 (3.5), rod 40 6.0 (7.6), spring 20 2.5 (3.0). The 20-turn rod reads 459.144076 to 459.144084 mm³, which holds the exact 459.144081. What the body does not say is that a spring's mesh and a coarse spring's tier 3 also grow with the turns (spring 40 at 1e-9: mesh 6.3 s at 1e-4 m, 2 million triangles), as any mesh of more surface must.

## Deviations from the design and the row
Disclosed, each with a row where it leaves work: a volume that bounds the stored body, the side at infinity not reported, the bounds re-entering `T`, one commit that does not compile, the conflict with main. **SILENT**: the distance between turns is decided in the section's plane (MAJOR 1); the guard's other readers (MINOR 5).

## Scores
- **Idiom and structure: 4/5.** One description (`SweptByScrew`), carried by the wall, serves every stage, and each stage falls back visibly. Against it: three separate eight-part constants for one span and two `ScrewRead`s.
- **Test quality: 2/5.** The end-to-end tests are broad and use exact volumes. 16 of 22 certificate mutants survive.
- **Honesty of docs and comments: 4/5.** Limits and the PR's own shortcomings are mostly told plainly. Against it: the false step in the self-crossing row, and the offset wording left behind.

## Style
Exercised: Q1 (parallel roles), Q4 (stale text), Q6 (deviations have rows), and the doc and naming questions in passing. I did not work through the others one by one. The first two matter most.

- **`topo/src/geometry.rs:191` and `sweep/src/screw.rs:134`, two types called `ScrewRead`** (sure). The struct says how the finish has a wall's certificate, and the enum names what the sweep decides. Both came in with this unit, and `sweep` depends on `topo`.
- **Messages written when an offset was the only approximated surface** (sure; MINOR 3). The class is every `Approx…` refusal that says "offset". I found three.
- **`screw_fit.rs:485` `PARTS`, `contact.rs:26` `PARTS` and `measure.rs:55` `AREA_PARTS`, each 8** (likely). Each splits a span into as many parts for its own bound. Nothing says whether they must agree.
- **`topo/src/spline_trim/loops.rs:90` reports the general route without asking whether there was another** (likely). The other call sites report in the arm that they fall to. Here it is always the general route, which is true today and will be wrong once the reader learns a screw.
- **`geom/src/surfaces/screw.rs:130`**: no blank line between the closing brace and the doc of `screw_took_general_route` (sure, trivial). Several doc lines are unwrapped (`MOMENTS`, `one_turn_with`).
- **`ScrewSweepError::Turn(ScrewFitError::NotFinite)` at `sweep/src/screw.rs:838`** answers a section whose height could not be read (unsure). The variant is documented as "the count of spans that the turn needs was refused".

## What was run
- `crates/geom/examples/rv_cert.rs`: the oracle above, seven sets.
- `crates/sweep/examples/rv_body.rs`: `census`, `near`, `steep`, `steep2`, `verbs` (with and without shell) and `time`.
- 22 geom mutants and 16 topo/sweep mutants; both baselines green. The whole 15-test suite was green in 436 s in the dev profile.
- **Not run**: the workspace's full suite, the loft suites, Interval or Sym runs beyond the suite's own, scale and re-chart, the far-along-the-axis skew case, the wild and tour demos, and any test of the PR at the current head (`5355a71a`), which has moved past the frozen one.
