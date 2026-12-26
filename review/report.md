# Review of PR 11690: a spheroid face is read by every reader at rest

Head `a492b6c983a4911d1632eca4b3c01f56909f59c7`, base `e5b14b1a2b1f873cc24f38fb195f856fd7d8c38e`.
ε is 1e-9 where none is named. `a` is the equatorial radius, `c` the polar, `m` and `M` the lesser and the greater.

## Verdict

**APPROVE-WITH-FIXES**: 2 MAJOR, 5 MINOR, 6 NOTE.

The geometry is sound where I could test it. The distance bound never exceeded the distance (33,000 points at 50 digits). None of 23,352 bodies with an edge moved off its spheroid passed, and nothing moved on any other kind over 2858 readings compared with the base. What is broken is two places where a reader that cannot answer, or answers "on the boundary", is taken by tier 3 as nothing to report, where the sphere's twin is refused.

## Findings

### MAJOR 1. A cavity that breaks out through its outer shell passes the final check, where the spheres' is refused. DEMONSTRATED

`crates/topo/src/validate.rs:8823` (`EveryInside::Unread => continue`), reached by the spheroid's refusal of a ray's crossing. The code is unchanged by the PR; the PR is what makes such a body get this far.

Input: outer shell `(1, 1.5)`, cavity `(0.31, 0.52)` on the same axis, a sound body from `sweep::revolve`. Its cavity's stored heights are then moved up the axis. `topo::validate_geometric` returns `Ok`:

| Cavity past the outer pole, as a share of its polar radius | spheres | `(1,1.5)`/`(0.31,0.52)` | `(1.5,1)`/`(0.52,0.31)` |
|---|---|---|---|
| 0.001, 0.1, 0.5 | `ShellWinding` | passes | passes |
| 0.9 to 1.999 | refused (`NegativeVolume`) | passes | passes |
| 2.1 (wholly outside) | refused (`NegativeVolume`) | `ShellWinding` | `ShellWinding` |

- The same at `Interval` (half out), at outer `(1, 10)`, and at ε 1e-6 and 1.37e-12. In a second run the spheres' twin is refused from 20ε past the pole, and passes at 2ε.
- With one of the two shells a sphere, half out, it is refused.
- The spheres' `NegativeVolume` at 0.9 and up may be partly my restatement's doing (one number of the table meets another). The rows to 0.5 do not depend on it.
- Cause: every witness of either shell that needs a ray through the other gets a refusal, `witness_insides_everywhere` gives `Unread`, and check 10 is silent.
- `topo::clearance::embedded` does not certify such a body: it refuses, on its budget, at 1ε and 20ε past.

Check 10 is documented as silent where a point-in-solid walk refuses (`validate.rs:7754`, tracker row `check-10-is-silent-where-point-in-solid-refuses`). But neither that list, which names the kinds, nor the row names the spheroid. The PR body says that a ray's crossing "refuses, as unbuilt", and not that tier 3 then passes. On the base no such body passed, since every spheroid face refused.

### MAJOR 2. The point-in-face door calls points up to about 100ε off an edge "on the boundary", and tier 3 then loses a finding it makes on the sphere. DEMONSTRATED

`crates/topo/src/spheroid_region.rs:194` (`contains_beside`). The boundary is read on the body, but the last call hands back the image reader's own `Ok(None)`, "on its boundary", for a point whose *image* is within ε of an image edge. The module's doc (lines 13 to 17) says that there "the reader refuses".

At the door, 1:100, a parallel near the equator:

| Distance off the edge | Answer |
|---|---|
| ±5ε | refused (the body's own band) |
| ±12ε to ±90ε | **on the boundary** |
| ±200ε to ±900ε | refused |
| from ±1100ε | right |

So a point further off gets the more certain, wrong answer. At 100:1 and 1:100, latitude `sin v = 0.6`, ±12ε to ±50ε read as on. At 10:1 I saw refusals only (±12ε to ±90ε), and near round it is right from 12ε. No point read the *wrong side*.

In tier 3 (`one_region.rs:565`, `Ok(None) => Rung::Passes`; one in band beside a decided one is set aside too), a hole whose top edge stands `k` ε past its face's rim:

| Ratio | `CycleOffFaceSide` found |
|---|---|
| 1 and 1.0001 | at every k from 12 |
| 10, 0.1 | lost at 12 to 90, found at 300 |
| 100, 0.01 | lost at 12 to 900, found at 3000 |

**No unsound body passes by this today.** Every holed spheroid face, sound or not, is refused by `VolumeUncomputable` (MINOR 2), which is the only finding left in the "lost" rows. It becomes a wrong pass when that measure is built.

By inspection, check 6 has the same hole: at `validate.rs:10478` a pole's `None` is passed over, on a premise written there (10430 to 10440) that such a distance was first read past the band's far edge "so only the two readings' rounding reaches it". On a spheroid of ratio over 10 the shrink reaches it. My attempt to pass a body that way (a small cap round a pole, 15ε to 2000ε, to 1:0.01) was refused by its pcurves each time.

The author's row `beside_a_section_no_point_reads_the_wrong_side` cannot see this: see MINOR 3.

### MINOR 1. "Exact to first order on both sides" does not hold inside a long or flat spheroid at the scale of the band. DEMONSTRATED

`crates/geom/src/cover/carrier.rs:197`, and the PR body. The bound is a bound. But inside, the rolling ball's quadratic term is over `R = m²/M`, and `w` is the central ray's offset rather than the normal's, so "first order" starts only at `d` well under `R`.

| Body, ε, true distance inside | read |
|---|---|
| 1 m × 1 cm, ε 1e-6, 10ε / 20ε | 0.47ε / 0.64ε |
| 10 cm × 1 mm, ε 1e-6, 10ε | 0.16ε |
| 10 cm × 3.3 mm, ε 1e-6, 10ε | 1.47ε |
| 100 m × 1 m, ε 1e-6, 10ε | 3.85ε |
| 1 m × 1 cm, ε 1e-9, 10ε | 8.75ε |

So a curve 20ε inside reads as on the spheroid at `pcurve_cache.rs:16103`. The body says exactly this fault went with the third bound. Other checks caught it: no body with an edge moved so passed (claim 1). Outside, the dropped `σ` makes the bound saturate far off, about 1e3 times low at 1e5 `R`, which costs clearance and is not wrong.

### MINOR 2. A spheroid face with a hole does not pass, where the sphere's does, and the PR does not say so. DEMONSTRATED

A zone with a wedge notch cut in it passes on a true sphere. The same body on a spheroid, of radii 1 and 1 too, is refused with `VolumeUncomputable`, `KindUnbuilt { Spheroid }` (`geom-brep/src/props/curved/spheroid.rs`, unchanged here). The refusal is a true "not yet". But the body opens "A solid with a face on a spheroid now passes the final check", its table of what still refuses has no row for it, and Known limits does not either.

### MINOR 3. Two rows claim what they cannot hold

`crates/topo/src/spheroid_region.rs:396` and `:447`. The author disclosed that both miss their named mutant, and says later commits add rows. The cause in the first is worth having: its `Ok(None)` arm asserts `(p - edge).norm() <= 20·turned`, and no radius exceeds 10, so `|p − edge|` is at most `10·turned` and the assertion is always true. That is the arm MAJOR 2 comes out of. No fixture there is past 10:1 either.

### MINOR 4. At ε 1.37e-12 long and flat spheroids refuse where both spheres pass. DEMONSTRATED

At `f64`, 96 of 540 sound bodies refuse, all at ratio 30 or 100; the spheres of radius `a` and of radius `c` both pass each of them. 78 are `VolumeUncomputable` (an enclosure of ±5e-11) and 18 `AnalyticRung3` with `KernelLimit`. At `Dual64` 42 of 135, all at ratio 100, and both twins pass. At `Sym` 18 of 27, all at ratio 100. At `Interval` 31 of 90, all at ratio 100, and on 26 of them one of the twins refuses too. These are honest refusals of an undecided margin, and at 30:1 and up only, but no text says where the limit is.

### MINOR 5. Mutants of the new readers that no row catches. DEMONSTRATED

Beyond the author's five, 13 of my 17 were caught by no row I ran. All were run against the 15 `topo` rows and 16 of the 20 `sweep` rows named `spheroid` (the two symbolic, the `Interval` and the enclosed-measure rows left out); 8 to 12, 14 and 16 against the 18 in `geom-brep` too; 5, 6, 7, 13 and 15 against 154 rows of `cover`, `part_distance`, `face_normal` and the census besides.

| Not caught | Where |
|---|---|
| chart channels at the greater radius, not the lesser | `cover.rs:1953` |
| a cap's minor at the greater radius | `cover.rs:644` |
| a crest taken along the ray instead of in closed form | `cover.rs:1007` |
| the frontier's lever at the lesser radius, not the greater | `clearance.rs:5193` |
| the window's outset not stretched by `M/m` | `clearance.rs:6922` |
| the spheroid dropped from `globe` | `clearance.rs:5137` |
| the spheroid dropped from the pole slivers | `injective.rs:7144` |
| the least radius over a run read at one end only | `curvature_arm.rs:155` |
| the turn of the normal without its slack | `edge_wedge.rs:1564` |
| the divisor's metre without the stretch | `pcurve_cache/projected.rs:3629` |
| the normal read off the surface | `face_normal.rs:538` |
| `onto` returning the point where it is | `census/off_surface.rs:194` |
| the contact gradient's height scaled by the ratio, not its square | `contact.rs:2689` |

The first two, the fourth and the fifth turn a bound that errs safely into one that does not. I did not show a wrong answer from any of them, only that no row notices. Caught: the greater principal radius, the least bend at `M`, the Hessian without its normal part (all by `a_spheroids_bends_are_its_charts`), and the wrong factor in the shrink.

### NOTE

1. **The PR body calls `off_spheroid` the reading of "the edge certificate".** `certify.rs` and `ssi/residual.rs` read `implicit_residual`; the bound is read by incidence and clearance. BY-INSPECTION.
2. **`coefficient_span` is listed as moved here.** It is not in base..head: the base already has it. BY-INSPECTION.
3. **The base does not build as given**: `crates/profile/Cargo.toml` holds the key `geom` twice, which this PR repairs without a word. So the four red `probe` rows could not have been run on it as it stands. DEMONSTRATED.
4. **A bowl whose hollow is moved out through its own bottom passes tier 3** (−20ε to 1e6ε past, four pairs of radii; at ε 1e-6, 1 m past is refused on three of the four). That is one shell through itself, the first item of the list of what tier 3 does not check (`validate.rs:7670`), on any kind. `embedded` does not certify it. My control on other kinds could not be made by restating, so that the locality holds there I only read.
5. `cover.rs:497` `aim_narrows` still leaves the spheroid out, though its crests are read now. A lost narrowing and no wrong answer. BY-INSPECTION.
6. A mutant's build with the base's artifacts in one target directory reads the wrong tree: both worktrees share crate hashes. For whoever repeats this.

## The claims

| # | | What I ran, and what I read |
|---|---|---|
| 1 | **broken** | MAJOR 1, and NOTE 4 as declared. **Held**: edges 1.5ε to 20ε off, in and out, at pole, equator and between, 13 radius pairs to 100:1 and near round, full and 1 rad: 6720 bodies at ε 1e-6, 8736 at 1e-9 and 7896 at 1.37e-12, none passed. Rims exchanged: refused as the sphere's. Shells touching on the axis: pass, as the sphere's. **Not run**: a wedge folded through itself. Flipped senses: 1260 bodies, none passed |
| 2 | **held to 10:1; broken past it at the finest ε** (MINOR 4), and for a holed face (MINOR 2) | ε 1e-9: `f64` 540/540, scales 432/432, tilted at 60 m 432/432, 985 m off 216/216; `Interval` 90/90, `Dual64` 135/135, `Sym<f64>` 27/27. ε 1e-6: `Interval`, `Dual64`, `Sym` all pass; `f64` 405/540, the other 135 all at ratio 1.000001, which the profile refuses as undecided between an ellipse and a circle: true, and not this PR's. `Sym<Interval>` only in the cost run |
| 3 | **held** | Read, on paper: factors `m/a`, `m/c` ≤ 1; normals by the inverse; conjugate semi-diameters keep the parameter; sides kept. Room lost is up to `M/m`, so 100 at 100:1. What the door does with that room is MAJOR 2 |
| 4 | **sound: held. "Exact to first order both sides": broken in part** | MINOR 1. 11 radius pairs × 3000 points at 50 digits: 0 over the distance. At the pole inside, 1:100, distance over bound is 1.005 for small `d`, 1.05 at 0.1R, 1.34 at 0.5R, 2.0 at R, 33 at 3R; at middle latitudes 1.41 already at 1e-3 R |
| 5 | **held** | Read: both principal radii, their levers and monotonicity along a run. No reader takes the size of `|∇F|⁻¹F` as an elevation; `face_normal.rs` and `off_surface.rs` decide the residual first |
| 6 | **held as far as run** | Read all three files. Zones, buds, wedges of 1, 4 and 6.283 rad, poles on edges and inside faces pass or refuse as they should. The mutant of the stretch's divisor is in MINOR 5 |
| 7 | **held** | The author's row runs green; `unprojected`'s callers read. No probe of my own near the tilt |
| 8 | **held, by reading** | Swept every `Surface::Sphere` arm with no `Spheroid` near it (`census/point.rs:95`, `link.rs` `Round::of`, `cover.rs:1277` and `:2737`, `part_distance` `is_sphere`, sector faces, ring paths, injective poses): each falls to `None` or a refusal, none to a sphere's formula. Pairs of kinds were not run. Each face clear of itself and of its own body's: 189 of 189 sound bodies `Embedded`, seven radius pairs to 100:1 |
| 9 | **held** | 2858 readings of 83 bodies and poses with no spheroid, base and head: tier 3, embedding, measures, wedges, overlap, point in solid, flipped senses, surfaces moved 2.5ε to 1e5ε, and some at `Interval` and `Dual64`. Identical, margins included |
| 10 | **broken in part** | MINOR 3 and 5. The removed refusal files: read against their successors. What they said of doors that still refuse is held; the rest is about doors that answer now |
| 11 | **answered** | Below |

Cost of tier 3 on one body, opt-level 0, machine shared, one run each; the spheroid's over its sphere's, range over five shapes and four radius pairs:

| Scalar | sphere | spheroid / sphere |
|---|---|---|
| `f64` | 19 to 193 ms | 0.9 to 6 |
| `Dual64` | 85 to 250 ms | 1.0 to 3.5 |
| `Interval` | 127 to 766 ms | 1.2 to 3.3 |
| `Sym<f64>` | 0.08 to 3.4 s | 1.5 to 4.4 |
| `Sym<Interval>` | 0.10 to 4.7 s | 1.3 to 4.2 |

The 6 is the whole ball (19 ms), the noisiest of them.

## Deviations from the row and the design

- Reported by the author: the STEP row owed, the lens left out, main not merged, five mutants uncaught.
- Not reported: MAJOR 1 (`[loud-failure]`: a refusal that reaches no one), MINOR 2, NOTES 1 to 3.

## Rubric

1. **Correct**: 3/5. Nothing wrong in the formulas; two unread answers pass silently.
2. **Idiom and structure**: 4/5. `unbuilt_kind` and all it carried are gone, and `unprojected` is one question.
3. **Tests**: 3/5. A wide, real population from the revolve; but it stops at 10:1, and MINOR 3 and 5.
4. **Honesty of docs and comments**: 3/5. Unusually open on mutants and gates; the first sentence and "exact on both sides" overclaim, and the shrink's doc states a refusal the code does not make.
5. **Scope**: 5/5. No other kind moved.

## Style

I exercised Q1, Q2, Q3, Q4, Q5, Q6 and Q7. Q8 only in passing. The first three matter most.

- **Q5, sure. `spheroid_region.rs:13-17`.** "where the reader refuses" is a promise that `contains_beside` does not keep (MAJOR 2). The class: a door that reads the boundary on the body and then hands on another reader's word for "boundary", which means something else there.
- **Q4, sure. `validate.rs:10430-10440`.** The comment that lets a `None` pass rests on two readings differing only by rounding. A reader whose two readings differ by a factor `M/m` was added under it. The text went stale and the code with it.
- **Q1, likely. Five ways to read a spheroid as a sphere.** `Shrink` scales to `m` (`spheroid_region.rs:37`), `PoledChart` squashes to `a` (`pcurve_cache/projected.rs`), `Stretch` carries back to `a` (`props/curved/spheroid.rs`), `ChartChannels` takes the least (`cover.rs:1953`), and `off_surface::onto` scales along the central ray. Each is right for its use. But "scale the part along the axis and the part across it" is written out in at least three, with a normal's inverse in some, and no page says which map is for what.
- **Q3, sure. `spheroid_region.rs:428`.** `20.0 * turned` is a bound no answer can break. The same class: a tolerance chosen wider than the fixture's own greatest stretch.
- **Q3, likely. The populations stop at 10:1.** `RADII`, the revolve's rows and embedding all do. What I found in the door (MAJOR 2) and in the bound (MINOR 1) shows itself past it, as the module's own reasoning says it must: `K = 10` is the width of the band.
- **Q2, likely. `carrier.rs:197-219`.** Twenty-three lines of proof over seventeen of code, and the headline claim is the one part that is not so. The proof of a bound is worth its place; "exact to first order" is asserted and never given its scale.
- **Q2, likely. Mutants named in doc comments** (`spheroid_region.rs:393`, `:446` and siblings). Two of those named here pass their row, so the comment is a claim that nothing checks and that was false when written.
- **Q1, likely. Sphere's names on what now takes both kinds.** `globe` (`clearance.rs:5137`), `sphere_pole_slivers` (`injective.rs:7138`), `rows::SPHERE_REGION_CONIC` and `SphereRegionRead::OnBoundary` in the spheroid's door. A reader who greps for the spheroid does not find them.
- **Q7, sure. `chart_region.rs:3450-3458`.** An outer match on two kinds, then an inner match on the same two and `_ => unreachable!("the arm's own two kinds")`. Two arms would need no panic. `equatorial_arm` (`curvature_arm.rs:100`) has the same shape across a function boundary.
- **Q7, sure. `chart_region.rs:1667-1674`.** `face_surface` binds `surface` only to return it, which is what is left of the removed check.
- **Q7, likely. `boolean/mod.rs:10863`.** `chart_first_exit` takes the spheroid out by hand before asking `ChartChannels::of`, since a latitude is read as a circle's angle. That is a second property of the channels, and lives in one caller.
- **Q7, unsure. `census/off_surface.rs:189`.** `onto` gives a foot for each kind but the spheroid, whose answer is a point on the central ray. One function name, two meanings, told apart only in the doc.
- **Q2, unsure. `census/off_surface.rs:165-169`.** `stand_off` "past the band is no measure of how far", yet returns a length by type like the others. Nothing keeps a caller from using the size.
- **Q2, sure. Comment blocks edited and not reflowed**, for one `rim_wedge.rs:216`.
- **Q7, unsure. `mesh/src/spheroid_rows.rs`.** The ratio of exactly 1 left the row and 1.001 came in. A spheroid at equal radii is then not meshed by any row I found.
- **Q6, sure. `work/pydoor/log.md`** has a line moved and nothing else changed, which looks like what a merge left behind.

## What I ran, and what I did not

- Ran, all on this branch: `crates/sweep/tests/probe_w5*.rs`, two tests in `spheroid_region.rs`, mutant switches (`geom_core::w5_mut`, environment `W5_MUT`, off by default), and `review/orc.py`, `run1.py`, `run2.py` for the 50-digit distances. The probes and the switches are edits to source on this branch only.
- Through the build slot at opt-level 0. **My first builds ran outside it**, and the memory limit then killed two `rustc` processes, one of mine and one that looks to have been the other reviewer's.
- **Not run**: a folded wedge; an aslant edge of my own; pairs of kinds in the census and clearance; the oracle's last rows at ε 1e-9 for small bodies; the whole suites, gates and clippy.
- Later commits on the PR's branch, which the body describes, are not reviewed.
