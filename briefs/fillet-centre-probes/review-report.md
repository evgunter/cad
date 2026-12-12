# Review of PR 9017 (`oneround/fillet-centre`), frozen head `6492acfea621c1d8b715ddcb479ff823337cbd9e`

Unit: `a-tangent-joint-is-a-point-of-both-curves-and-a-fillets-doors-read-its-centre`.
Merge base `4e91ffa08a10`. `git rev-parse HEAD` in my checkout was the
frozen sha. No other review of this PR was read or glimpsed.

## VERDICT: NOT-MERGEABLE-AS-IS

As code for the recommended state. The centre's placement, the deletion
of the lever law, the Zero-ρ refusal and the geometry of the anchor
landing all held under measurement. Two of the unit's headline promises
did not: a class of fillets newly refuses that is outside the class
stated to Ev (MAJOR 1), and verdicts differ between frames outside any
band on bodies the deleted gate used to refuse (MAJOR 2). A third
frame-dependence (MAJOR 3) is on the head but identical on the merge
base.

Terms below: ε the run's tolerance, K = 10, R a circular leg's radius,
ρ its offset radius, r the fillet radius, `W = K·ε·R/ρ` a nested leg's
fit window in metres of run, u = 2⁻⁵³, s the scene's magnitude.
"Exact" means the 60-digit geometry of a body's own `f64` inputs
(the oracle in `review/PR-9017/battery/gen.py`, `allc.py`).

## Findings

### MAJOR 1. A fillet whose own runs are decided is refused because a candidate that rounds nothing has its fit in band (DEMONSTRATED, sure)

`crates/profile/src/sugar.rs`, `arc_fillet_trims` (the reach/fit pass)
with `Leg::fit`.

The pass classifies reach and fit for every centre the offset carriers
admit, with no short-circuit, and any escalation aborts the resolve.
That is unchanged. What changed is the fit's currency on a nested leg:
`ρ·Δθ` in place of `R·Δθ`. For the offset pair's other centre, which
stands on the wrong side of the corner (reach Negative) and can never
be emitted, the band now covers `R/ρ` times as many anchor positions.
A fillet with both runs decided Positive is then refused
`Escalated(fillet_leg_fit)` on a margin that is not its own. Main built
these bodies.

Body B1, ε = 1e-6 (`CAD_TOLERANCE_EPS=1e-6`), arc × arc, r = 0.001:

```rust
// crates/profile/tests: lifts as an ordinary row (use crate::common::tol).
let built = Open.arc_fillet_arc(
    Center { c: Point2::new(1.754697229249029, 0.7254182426348718),
             winding: ArcSweep::Cw,
             p: Point2::new(1.7539796718192038, 0.7264520111041111) },
    0.001,
    Center { c: Point2::new(1.7546213527906935, 0.7256409457375187),
             winding: ArcSweep::Cw,
             p: Point2::new(1.7556777937596943, 0.7254255657440445) },
    tol(),
);
// main: Ok (4 vertices, validates). head: Escalated, predicate fillet_leg_fit,
// "margin -6.623156915545606e-6 lies inside the ambiguity band (1e-6, 9.99e-6)".
```

Exact table of that pair's candidates (units of ε; `python3 allc.py R 1e-6 167`):

| corner | centre | ρ in, out | reach in, out | fit on head | fit on main |
|---|---|---|---|---|---|
| 1 | 0 (rounds nothing) | 258, 78 | +209, **−64** | **−6.62**, 276 | −32.3, 3802 |
| 1 | 1 (the fillet) | 258, 78 | +84, +48 | 150.5, 52.7 | 733, 727 |

The designed fillet's runs are 733ε and 727ε; its windows are 49ε and
138ε. It is not "a nested fillet whose run past the joint is shorter
than K·ε·R/ρ".

Body B2, ε = 1e-9: `c1 = (-0.5217524746829308, -1.5961503425510928)`,
head `(-0.5213754267800488, -1.5952240186932736)`, r = 0.001,
`c2 = (-0.5217580462285307, -1.5961515554697876)`, next
`(-0.520771522392176, -1.5959557338211403)`, both `Cw`. Main builds;
head escalates on +6.833ε, the fit of the centre whose incoming reach
is −108ε. The designed fillet's margins are 0.023ε (a landing) and 206ε.

Size: see "THE CLASS".

### MAJOR 2. Two offset circles crossing near tangency: verdicts differ between frames outside any band, on bodies main refused at every frame (DEMONSTRATED, sure)

`crates/profile/src/sugar.rs`, `ArcCarrier::offset_circles`;
`work/profile/two-offset-circles-crossing-near-tangency-place-a-fillet-centre-unread-by-any-gate.md`.

The filed row says no body was met. The body is the largest circle
inscribed in a lens, less a little: both legs nested, ρ₁ = ρ₂ = ρ,
the offset circles' external clearance g decided positive (3Kε to
300Kε), both ρ decided by twelve orders. Six frames (origin; moved 0.39 m;
moved 500 m; rotated 0.7; rotated 2.3 and moved to (900, −900); rotated
−1.1 and moved 3 m), ε = 1e-12, r = ρ = 30, incoming run 3 m, outgoing
run as listed (`python3 batT.py 1e-12 T_1e-12`):

| g | outgoing run | head, frames A…F | built centre off the exact centre | main |
|---|---|---|---|---|
| 3Kε | 1e3·ε (50 W) | OK OK **refused** OK OK **refused** | 590 to 32,000 ε | lever refusal ×6 |
| 3Kε | 1e4·ε | OK OK **refused** OK **refused** OK | 350 to 3,500 ε | lever refusal ×6 |
| 3Kε | 1e5·ε (5000 W) | OK OK OK OK **refused** OK | 1,450 to 17,000 ε | lever refusal ×6 |
| 30Kε | 300·ε | OK OK **refused** **refused** OK OK | 1,700 to 28,000 ε | lever refusal ×6 |
| 300Kε | 1e3·ε | OK OK **refused** ×4 | 13 to 75 ε | lever refusal ×6 |

("refused" is `AnchorOutsideTrimmedExtent`.) The built circle stays on
both offset circles to rounding, so the loop's shape is right; the
centre slides along the lens by `u·s·√(ρ/g)`, the joints with it, and
the fit reads the centre. On main `FilletOffsetLeverTooShort` refused
all six frames of every one of these rows, so the deleted gate was what
kept them uniform. At r = ρ = 1 the same disagreement exists on main
and head alike (g = 30Kε, run 1e3·ε: frames C and E refuse on both), so
the lever itself predates the unit; the r = ρ = 30 class is newly
built. At ε = 1e-9 no verdict differed on the r = ρ = 30 rows (centre within 2.2ε of exact).

A tracker row is the right home for the lever on bodies main already
built. It is not a sufficient disposition for the bodies this unit
newly admits, and the row's text is wrong on two points: a body exists,
and the removed gate did cover it.

### MAJOR 3. A short straight leg's fit differs between frames at twice the band (DEMONSTRATED, sure; identical on the merge base)

`crates/profile/src/sugar.rs`, `Leg::at_corner` (the `Line` arm) with
`Leg::offset_line_circle`.

Line × nested arc, ε = 1e-12, r = 0.1, ρ = 3e-10, the line's run past
its joint 20ε (2·Kε, exact in every frame), outgoing run 0.03 m
(battery F at 1e-12, group 24138): frames A, B, D, F build; the frame
moved 500 m refuses `AnchorOutsideTrimmedExtent` (told margin −200ε
against an exact +20ε); the frame at (990, −985) escalates
`fillet_leg_fit`. The leg's direction is re-derived from the corner and
the anchor, 8.2 µm apart at 500 m, so it carries `u·s/len` = 7e-9 rad
and the centre moves `r` times that along the line. The authored
direction is known exactly and is not used. Main gives the same six
verdicts, so this is not introduced here; it is listed because the
brief's rule makes any such difference on the head a MAJOR, and because
the PR body's "0 verdicts differ between frames (in band or out)" does
not hold on line × arc with a short straight leg.

Frame A: `Open.at((0.12210609939250015, 0.018941834249286273)).toward(0.3894183423086505, -0.9210609940028851)`
`.fillet_arc(0.1, Center { c: (0.02999999991975035, -0.019999999710932546), winding: Cw, p: (0.027080047680861634, -0.11995736031495514) })`;
frame C is the same moved by (500, −300).

### MINOR 4. "Every such run lies within ε of the fillet's own circle" is false near ρ's band (measured, sure)

`crates/profile/README.md`, "Enclosing tangency" ("every run the window
drops lies within ε of the fillet's own circle"); the statement of the
class on PR 9013 as the brief quotes it.

A run of length x past the joint stands `x²·ρ/(2rR)` off the fillet's
circle. At the top of the window that is `K²ε²R/(2rρ)`, which is under
ε only for ρ above about 50ε. Measured at ε = 1e-9, r = 1: ρ = 1.2Kε,
run 0.98 W (0.82 rad of the leg): 3.78ε; ρ = 1.5Kε: 2.91ε; ρ = 3Kε:
1.34ε; ρ = 5Kε: 0.81ε. In the batteries 117 to 206 of 717 to 937
newly refused in-window legs stood past ε. The runs that are actually
dropped (a Zero fit landing on the anchor) are fine: worst 0.041ε over
9,769 landings. The sentence is true of the Zero window and false of
the K window.

### MINOR 5. The property the unit is named for has no landed row; two mutants survive and a third is caught only by a bit census (DEMONSTRATED, sure)

`crates/profile/tests/fillet_centre.rs`.

- Fit's angle read off the stored joint instead of the centre
  (`Leg::fit`: `turned(arc, self.side, tangent)`): no row of
  `fillet_centre.rs` goes red. One bit census does
  (`fillet_overrun_nearest_fit::grid_a_census_of_the_reports_that_changed`).
  The PR body names `a_nested_run_shorter_than_its_window_…` as this
  mutant's row; that holds only for a mutant that also restores the old
  currency.
- The Zero landing applied on the outgoing side only (`t1` left at the
  computed joint): 0 red of 794 tests at each of three ε.
- `Leg::turned` on the unsigned sweep (`swept` for `signed_swept`): 0
  red at each of three ε.
- The two-frame and one-ulp instruments are "not landed", so nothing
  goes red if a verdict starts reading the joint again.
- `a_zero_offset_radius_refuses_…` reads ρ ≈ 3e-17 only: no row puts ρ
  in the band (escalation) or just past Kε.

### MINOR 6. `CoincidesWithLegCarrier`'s recourse as documented does not work when followed (executed, sure)

`crates/profile/src/path.rs`, `CornerReason::CoincidesWithLegCarrier`
("the recourse is a radius moved off the carrier radius, where ρ is
decided nonzero"); `crates/profile/README.md` likewise.

On the unit's own fixtures (`arc_arc([0, 0.2, ∓1, 0.3, 0.4, 0.2, ±1, 0.3], 0.2)`)
the rendered sentence is "Recourse: reduce the radius". Radii 0.1999999,
0.19999, 0.199, 0.19, 0.15, 0.1 and 0.05 all refuse "no circle of that
radius touches both carriers here — the radius is too large", with the
same recourse; 0.02 refuses on the anchors and names 0.0116. So a
radius moved off the carrier's does not build; reducing it far enough
does, and the new refusal offers nothing its neighbour did not. The
sentence also tells the residue as a datum: "offset radius 2.776e-17 m"
on one fixture, "-2.776e-17 m" on its mirror. The anchor recourse
(`anchor_at_least`) does work: 18 nested overruns (ρ from 0.1·r to
3Kε, three ε), re-authored at the told bound, its midpoint and its
edge, all 54 build as landings.

### MINOR 7. Prose that still describes the deleted gate or the old absorption (read, sure)

- `crates/profile/tests/fillet_refusal_envelope.rs:21`: "the M8 conditioning gate — outranks the envelope".
- `crates/profile/tests/fillet_stored_tangency.rs:296`: "the offset-lever gate that places the fillet's tangent points refuses on conditioning grounds".
- `crates/profile/tests/generic_replay.rs:366`: "the fillet places its tangent point by dividing by an offset lever … scale 100 refuses with the lever's own typed message".
- `crates/profile/src/path/program.rs:1924`: "the authored anchor is ABSORBED into the tangent point the fit gate just classified as coincident with it" (likely: on an arc-carrier fillet it is now the reverse).
- `crates/profile/src/sugar.rs`, `signed_swept`'s doc: lists `fillet_leg_reach` as a reader of its sign (reach now reads a cross product) and derives the exact-fit zero from `extent − setback` being the same difference twice (the fit is now `extent − θ` with θ read off the centre).

The PR body's second sweep (`M8|lever gate|conditioning gate` over
`crates/profile`) reports three comments fixed; it missed the first
three above, which match its own pattern or its stated blind spot.

### MINOR 8. The second-lever row is filed with a false premise and at P3 (read, sure)

`work/profile/two-offset-circles-crossing-near-tangency-place-a-fillet-centre-unread-by-any-gate.md`:
"No body was met" and "it is not the lever the unit removed". See MAJOR 2.

### NOTE 9. The box-edge row is closed by deleting its sentence; its question has a measured answer (executed, likely)

`work/oneround/offset-circles-representation-floor-claim-is-false-at-the-box-edge.md`
asks whether an accepted corner at large scale and small ε can carry a
defect above ε that no gate sees. On the head at ε = 1e-12, r = 1000:
a stored fillet end stands up to 0.8ε (structured battery) and 2.2ε
(random battery) off its own circle, and a centre up to 34 u·s off an
offset circle. Main refused most of these bodies by the lever (one
message: "offset lever rho 1124 m is shorter than the 7938 m this
corner needs"). The row's closure should say this rather than only
that the sentence is gone.

### NOTE 10. A Zero fit can drop a long run where ρ is a few Kε (executed, sure)

ε = 1e-9, ρ = 12ε, r = 1, scene at (−892, −293): the offset circles are
decided tangent (clearance 0.36ε), the single centre stands 2.9ε from
either exact crossing, the fit reads Zero, and the fillet ends at an
anchor 0.202 m past the exact joint. The anchor is 0.24ε off the
fillet's circle, so the stored loop is right; the two circles lie
within 24ε of each other all the way round. This is the stretch
argument doing what it says, recorded because the dropped run is long.

### NOTE 11. Validation verdicts on short leg pieces move both ways (executed, sure)

Loops built on both sides whose validation verdict changed: at 1e-9,
16 ok → escalated and 16 escalated → ok (`line_span`,
`carrier_line_circle`, `segment_straightness`); at 1e-12, 22 and 18.
All sit on leg pieces of 1.5Kε to 6Kε. Band noise on my closing
chords, not a class.

### NOTE 12. What the hosted run did not run (read, sure)

`gate ok` success; `test (kernel)`, `slow set`, `python suite`, `lint`,
`closure tests` success, doc-tests included in both test jobs. Skipped:
`demos (tour + wild)`, `demos (tour walk at eps 1e-12)`, `interval`,
`tools`, `sym instrument`, `corrupt input`, the viewer and the STEP
fixtures. `raw_door_census::no_production_source_writes_a_vertex_table`
is red locally at all three ε and red on the merge base, naming sixteen
lines of `crates/sweep/src/test_support*`; I did not trace why the
hosted test job is green with it (unsure).

## Per claim

- **P1, the centre.** Stands (executed) for decided crossings: worst miss of an offset circle 7.6 u·s on 4,833 structured arc × arc fillets and 41 u·s on 8,012 random ones (one at 229), against 4.6e5 to 7.5e5 u·s on main. Falsified as to the second lever: it is real, has a body, and nothing gates it (MAJOR 2).
- **P2, no verdict reads the joint.** Stands (read for the path doors, which branch only on the fit's sign; executed for fit against the exact oracle on the structured and six-frame batteries: 0 mismatches outside a band at 1e-6, 8 at 1e-9, all zero runs on a straight leg that main refuses the same way; the random battery's mismatches are MAJOR 1 and NOTE 10). The fit's currency is right on both nestings (`min` is R exactly on an outside tangency, ρ on a nested one; the leg-inside-the-fillet nesting is ρ < 0 and refused). Its rounding is not "at most u·s whatever R/ρ" where the centre itself is coarse: decided tangency (NOTE 10) and near tangency (MAJOR 2). `turned`'s branch is right by reading; no row pins it (MINOR 5). The pick (`fillet_select::nearest_joint`) still ranks on `R·θ`: see Style.
- **P3, frames.** Falsified: MAJOR 2 (head only at r = ρ = 30), MAJOR 3 (head and main). Otherwise 0 door verdicts differ across six frames (rotated and at the box edge included) on 6,090 and 6,576 designs at 1e-6 and 1e-9 outside the ρ band; main differs on 144 designs outside a band at 1e-9. One ulp of r: 0 flips on 5,440 positions on head; I did not reproduce main's 43 (my scan is coarser).
- **P4, the class.** Falsified: MAJOR 1. Section below.
- **P5, Zero ρ.** The refusal, its tag and its side stand (executed; the side-swap mutant goes red). The documented recourse does not (MINOR 6). `anchor_at_least` stands (executed). Stubs, tag table and roster agree with the enum (read).
- **P6, deleted.** Stands (executed): no charge, pad, ulp count or `EPSILON` in the diff's production lines; nothing added to `geom_core::running`; `bare-rounding-allowlist.sh` and `atan2-sites.sh` pass on the head.
- **P7, rows.** Partly falsified: MINOR 5. The flip oracle of `fillet_radius_at_anchor` is still able to disagree with `Leg::fit`: replacing `min(R, ρ)` by R or by ρ turns it red. The leg-tie row pinned a test helper's tie only (read).
- **P8, goldens.** Stands (executed indirectly): the centres behind the moved bits agree with exact geometry to rounding; the censuses and the three hashes are green at three ε locally. A hash cannot be judged right by reading it. Build-then-escalate-at-validation is a loud, typed refusal at a later door and I take it as acceptable.
- **P9, mutants.** Thirteen planted, three ε each: the body's four and nine of my own. Eleven red, one of them only on a bit census; two survive (MINOR 5). The body's four are red, the third on a different row from the one it names.
- **P10, interval lane.** Read only, not run. By reading, the joint's enclosure is R/ρ wide by necessity, and `path_fillet_joint_turn`'s is wide by the formula's shape (both tangents are read at the joint; the tangency is a fact about the centre's direction). Unsure whether the 23 are a regression.
- **P11, docs.** The README's paragraphs on the joint's promise, the fit window and the anchor landing state the choice that is with Ev; the Zero-ρ refusal is a new refusal the sentence at Ev does not literally cover; the gate counts and envelope paragraphs follow the code. `docs/PATHS-DESIGN.md`'s swapped line is descriptive (read). Provenance: the checkout is shallow, so `git log -S` reads every sentence as added at a graft; the companion table credits Ev with the enclosing class (#1210) only. I could not establish who wrote the retired "Zero … is a collapsed lever" paragraph (unsure).
- **P12, public surface.** Stands (executed): `demos/tour` and `demos/wild` clippy clean with `-D warnings`; no string match of either variant outside `pncad-py`.
- **P13, the run.** Read step by step (NOTE 12). Local: `crates/profile` whole, slow set included, at 1e-12, 1e-6 and 1e-9: 793 of 794 pass, the one red is the census, red on the merge base (confirmed by running it there). Sweep's fillet, skin and loft rows: not completed ("What I executed").
- **P14, rows.** The differences-of-squares row is closed by the unit. The box-edge row: NOTE 9. The filed row: MINOR 8. `work.py lint` passes.

## THE CLASS (P4)

What newly refuses on the head and built on main, on my bodies:

1. **A nested fillet whose run past its joint is inside its window.**
   A fillet that sits inside one of its legs' circles, with the leg
   continuing past the tangent point by less than `K·ε·R/ρ` and more
   than `ε·R/ρ` (and more than Kε, below which main refused too). Every door refusal of this kind is
   `Escalated(fillet_leg_fit)`. At ρ = 1.5Kε the window is two thirds
   of a radian, so a leg of 0.3·R refuses too. One body: the unit's own
   `nested(0.5, 1e-4, 0.6, 2e4·ε)` (`fillet_centre.rs`); battery A at
   1e-9, body 31. This is the class Ev was told, with the correction of
   MINOR 4.
2. **A fillet refused for a rival candidate** (MAJOR 1). Its own runs
   are decided, or it would land on its anchor; the refusal's margin
   belongs to the other centre of the same offset pair. Not the class
   Ev was told. Bodies B1 and B2.
3. **A Zero ρ.** None on my bodies: wherever I put ρ within ε of zero
   with a real fillet behind it, the carriers are tangent and both
   sides refuse `NoCornerForFillet`. On the unit's fixtures main
   refused in other words.

Counts, random battery (12,000 bodies per ε; all families, either turn,
r from 1e-3 to 1e3, rotated and moved frames):

| ε | built → refused | in class 1 | class 2 (exact attribution) | near a boundary |
|---|---|---|---|---|
| 1e-6 | 1,171 | 1,162 | 9 | 0 |
| 1e-9 | 1,127 | 1,122 | 3 | 2 |
| 1e-12 | 685 | 684 | 0 | 1 |

Structured battery (8,308 / 8,794 / 8,872 bodies): 840 / 843 / 647
built → refused, all in class 1. Nothing newly refuses on line × arc
with no nested leg, on outside fillets, or for a run on a leg that is
not nested. Class 2 has the same measure in anchor positions as class
1: `2(K−1)·ε/ρ` radians of the leg per rival centre.

## Spec deviations

- `end_side_at`, `run_in_end`, `resolve_arc_arrival`, `resolve_arc_close` change in comments only (the landing is done in `arc_fillet_trims`): reported in the PR body.
- The two-frame, one-ulp and base-against-head instruments are not landed: reported.
- The newly refusing class 2: SILENT ("No other class of valid profiles refuses on head and built on main").
- The second lever's newly built bodies: SILENT (the row filed says no body was met).
- "Every run the window drops lies within ε": SILENT as to the K window.

## Style

Questions exercised: Q1 (prose and constants greps over `sugar.rs` and
`path/arc_fillet.rs`), Q2, Q3 (by mutants), Q4 (prose sweep for the
deleted gate and the old absorption), Q5, Q6, Q7. Q8 in part:
`sugar.rs` read end to end except its test module; `path.rs` (8,823
lines) read only at the diff and the fillet doors.

1. `crates/profile/src/sugar.rs` `arc_fillet_trims`: the fit of a candidate already known not to be corner-side can abort the resolve. The comment defends it at length ("so the recorded sample sequence depends only on the corner CLASS"). A justification that long, for a rule whose cost this unit multiplied by R/ρ, is worth re-reading on its merits. (sure)
2. `crates/profile/src/fillet_select.rs` `nearest_candidate` / `nearest_joint`: the pick compares sums of `setbacks`, which are `R·θ`, the joint's place along the leg, carrying the slide. Which fillet is built is a decision that still reads the joint. No pick differed across six frames in 9,112 all-built groups, so this is by inspection only. The file was outside the lane's fence. (unsure)
3. `crates/profile/src/sugar.rs` `Leg::reach` and `Leg::fit`: each takes both `center` and `tangent` and each arm ignores one. Two functions that are really four. (likely)
4. `crates/profile/src/path/arc_fillet.rs` `map_refusal`: `match (leg.carrier_radius, leg.angle)` with `_ => FilletLegCarrier::Line` turns a `(Some, None)` or `(None, Some)` into a line silently; the two options agree only by convention. (likely)
5. `crates/profile/src/path.rs` `LegFit::new(..).deciding(margin)`: the constructor computes `available − setback` and its one arc caller always overwrites it. (likely)
6. `crates/profile/src/sugar.rs` `coincident_refusal` beside `enclosing_refusal`: with both legs caught, one reports the incoming leg's numbers and the other the tightest. Parallel builders, two conventions. (likely)
7. `crates/profile/src/sugar.rs` `Leg::fit` doc: "its rounding is at most u·s whatever R/ρ" and the README's "to a few roundings of the scene's magnitude" are measured claims with one guarding fixture (ρ = 1e-3, unit scene, floor 8u) and no reason at the claim site why a wider guard is not owed. (sure)
8. `crates/profile/src/sugar.rs` `Leg::tangent_point`: the ρ < 0 branch is kept "as the closed form's sign rule; no door reaches it", with a unit test pinning it. Dead by the unit's own classification. (likely)
9. `crates/profile/tests/fillet_centre.rs` `nested`: the fixture finds its corner by `a = (d² + r1² − r2²)/(2d)`, the form the unit removes, at ρ = 1e-4. It only picks a branch, but it is a fresh copy of the retired formula in the file that pins its retirement. (unsure)
10. `crates/profile/src/sugar.rs` `signed_swept`: about a hundred lines of doc for a one-line function, part of it now false (MINOR 7). (sure)
11. `crates/profile/src/path.rs` `CornerReason::CoincidesWithLegCarrier`'s sentence prints a signed rounding residue as the offset radius. I would print the carrier radius and say the radii are equal. (likely)
12. `crates/profile/README.md` "Enclosing tangency": "The pins are `tests/fillet_centre.rs`" promises more than three rows pin (MINOR 5). (sure)
13. Class, not instance: MAJOR 1's mechanism is any gate decided on a candidate before it is known to be emittable. The line × circle branch has it too (two centres within 2ρ of each other along the line; on main and head a zero run on the line escalates on the mirror centre: battery A at 1e-9, body 7276). I would look at every `?` in the per-candidate pass and at the per-corner loop in `path::arc_fillet::resolve`. (likely)

## Rubric

- **Idiom and structure: 4.** One classification of ρ, one `turned`, the centre through `Circles`; the diff removes more than it adds. The reach/fit signatures and the two-option payload are the rough spots.
- **Test quality: 2.** Three rows in `fillet_centre.rs`; the frame and one-ulp properties are measured in the PR body and not landed; two of thirteen mutants survive and a third is caught only by a bit census.
- **Doc and comment honesty: 3.** The fit's derivation is correct and in the right place. The "within ε" sentence, the u·s rounding claim, the recourse sentence and the filed row each say more than was measured, and five stale passages remain.

## What I executed, and what I only read

Executed (base and head through the public door, release builds of
`review/PR-9017/battery/battery.rs`, my own target dirs; oracle
`gen.py`, 60 digits):

- Structured base-against-head battery: 8,308 / 8,794 / 8,872 bodies at ε 1e-6 / 1e-9 / 1e-12 (`batA.py`, `anaA.py`, `anaO.py`).
- Six-frame battery: 36,540 / 39,456 / 39,924 bodies (`batA.py … frames`, `anaF.py`).
- Random battery: 12,000 bodies at each ε (`batR.py`, `cls2.py`, `allc.py`).
- Near-tangent offset circles: 324 bodies at 1e-12 and at 1e-9 (`batT.py`).
- One ulp of r: 2,240 and 3,200 positions × 3 radii (`ulp.py`).
- Anchor recourse followed: 18 overruns × 3 positions (`follow.py`).
- Centre against both offset circles, 12,845 built arc × arc fillets (`p1.py`).
- Thirteen mutants × three ε × the whole `profile` suite (`mutants.py`; log `mutants.log`).
- `cargo nextest run --profile ci --ignore-default-filter -p profile` at 1e-12, 1e-6, 1e-9 on the head; the census row on the merge base.
- `demos/tour` and `demos/wild` clippy; the two gate scripts; `work.py lint`; the hosted run's jobs and steps.
- Sweep's rows, NOT completed. A filter of `test(fillet) | test(round) | test(skin) | test(loft)` over `sweep` matched 516 tests; I stopped it at 113 (112 passed; one red, `a_lofted_cylinder_less_a_ball_on_its_axis_holds_its_closed_form`, which authors no fillet and is named by two `work/green/main-red-a-lofted-cylinder-less-a-ball-…` rows; not run on the merge base). A narrower run over the seven sweep test files that author a fillet through the path door did not finish in 560 s and reported nothing. So the sweep and skin rows the brief asks for are unverified by me.

Only read: the `Interval` lane (P10); the loft instrument (I did not
re-measure it and cannot say whether it measured what it says); the
golden hashes; `path.rs` outside the diff; the README's provenance.
