# Review: a rod that grazes a lofted barrel (PR 11605)

Head `d0c42a43ff7f52d9dd02c81e6b302ebe66b11a17`, base
`ae439362674a197466113dc90d7fc18ebfe7a2e4`. Full review, claims and style.

## Verdict: APPROVE-WITH-FIXES

No MAJOR. On 434 operations run on both sides (145 poses, each at one ε), none
that the base builds is refused by the head, none is seen built wrong, and 83
that the base refuses build. The fixes are to what the change says about itself
(finding 1), and to two holes in its rows (findings 2 and 3).

## Findings

### MINOR

**1. A settle that is still converging is ended by the two-idle rule, and the
new doc and the new row say otherwise.** `march.rs`, `SSI_NEWTON_ITERS`'s doc
(`:460`), `settle`'s doc (`:1999`), and
`work/ssi/a-settle-beside-a-touch-of-unlike-curvatures-zigzags-past-any-count.md`.
DEMONSTRATED. Confidence: sure.

The doc says that the count "does not end one that has stopped (`Stall`)", and
the row blames the count. On the row's own quadratic model, with the kernel's
rule (two corrections in a row that do not lower the lowest residual), every
one of 2,000 starts ends on `Stall` at each ratio tried from 60 to 1000 (seven
of them), whatever the count, though plain Newton brings each to the target.
At most one start in 2,000 is then within ε. So the row's lines for 100 and
1000 (267 and 945 corrections) count corrections that the kernel never takes.
The count is what ends a settle only at ratios of about 20 to 50
(starts a metre off, ε 1e-9).

It costs bodies today. Barrel of half-widths 1, 1.3, 1, an upright rod, ε 1e-9,
depth 1000 ε, `y` 0.03, seam to the wall:

| rod radius | idle limit | count | settles | ∪ ∖ |
|---|---|---|---|---|
| 0.01, 0.02 | 2 (head) | 64 | all 264 end on `Stall`, none kept, at most 13 corrections | refused, `Unaccounted` |
| 0.01, 0.02 | 2 | 1024 | not traced | refused, `Unaccounted` |
| 0.01, 0.02 | 8 | 64 | 1968 `Target` kept, 204 `Cap` not kept | build |
| 0.01, 0.02 | 8 | 256 | 2070 `Target` kept, at most 168 corrections | build |

(∩ refuses there with one `VolumeSignUnresolved`.) The rod of radius 0.01
refuses the same way at 1e-9 at every depth run, 30 ε to 10,000 ε. The base
refuses all of these too, so nothing is lost by this change. But the filed row
looks for its cure in the count, and raising the count cures nothing here. "No
shape is known to spend the count of 64" is true of the head (0 of the 96,642
settles traced), and only because the idle rule ends them first: with it out of
the way, 204 spend it. Its "done when" can be met with these bodies still refused.

The same rule leaves a kept state off its place at a crossing, not only at a
touch. On the PR's own test model, two branches at `±h`, `h = 1e-4`, ε 1e-6, a
start at `0.05 h`: `Stall`, residual 0.005 ε, kept, 95 ε from the crossing.
The doc gives this ending to a touch, "where the locus has no such place". The
base keeps the same state.

**2. No row holds that the place is asked in metres.** `march.rs`,
`a_settle_is_placed_at_a_shallow_crossing` and
`a_settle_at_a_touch_ends_where_its_residual_stops_falling`. DEMONSTRATED.
Confidence: sure. Both use a scale of 1. With the place asked in chart units,
every `ssi::` unit row of geom-brep passes (357, three of them my probes), and
the graze answers alike at 1e-6 and 1e-9. `coordinate_scale` in `settle` and in
`pair.rs`'s `settle_crossing` is therefore untested. A row that goes red is below.

**3. The graze's row passes where its body refuses, at an ε where it builds.**
`a_rod_through_a_lofted_wall.rs:811`, `a_rod_grazing_the_bulge_builds`.
DEMONSTRATED. Confidence: sure. (a) The new arm takes one
`VolumeSignUnresolved` for ∩ at any ε, and at 1e-6 ∩ builds: a regression
there passes. (b) With the count back at 8, at 1e-9 all three refuse
`Unaccounted`, an arm that the row already takes. So what the PR body lists as
gained at 1e-9 is held by no row against the count. The doc comment still
says "each builds, or refuses at the section", and then that ∪ and ∖ build at 1e-9:
the row does not ask it. (At 1e-9 it does go red with the place unasked,
`DescriptionUncertified`; at 1e-6 with the count at 8.)

### NOTE

**4. The three changes are three cures, and the graze needs the first two, each
at another ε.** PR body, "The change". Sure. At 1e-6 the count alone builds the
graze (place unasked, seat by the point). At 1e-9 the place is needed as well. The
seat by the foot changes nothing at 30 ε or 60 ε at either ε: with
the settle placed, the vertex stands 5e-10 m from the seat at ε 1e-6. Its only
evidence is its unit row, on a component padded by hand.

**5. "At a true touch the place is never reached" is false.** PR body, and
`settle`'s doc. Sure. At an exact touch each correction halves the distance, so
the next one is under 0.01 ε once the state is within 0.02 ε. On the model all
three ε end on `Target`, 0.010 to 0.019 ε from the touch. The new row's own
case is a near miss, which does end on `Stall`. Harmless.

**6. Beside a touch the next correction can be much shorter than the
distance.** `settle`'s doc. Sure, on paper: on `(k·y² + z²)/2` the distance
is up to `(1 + k)/√k` times the correction, 2 at `k = 1`, 10 at 100. "Its place
is how far it stands from the locus" is a first-order reading, and the doc does not
say so.

**7. A side's root is already placed, and neither the PR nor the doc says it.**
`boundary.rs:502`, `section.rs:932`. Sure (read). The PR body lists the
bracketed settle as targeting its residual alone. Its one reader then runs
`place_implicit_root` on the root, for this very reason ("places the root to it
over the sine the side crosses the partner at"). So C8's first exclusion is
right, for a better reason than the one given.

**8. The doc's 75 is a sample's worst and not the worst.** `march.rs`,
`SSI_NEWTON_ITERS`. Sure. A dense sweep of starts gives 54 at a ratio of 10, as
the doc says, and 77 at 20 (the row's table: 265 at 100, 966 at 1000). The
script is not in the tree.

## Claims

- **C1, the place is read right**: stands (executed), with findings 5 and 6. Every
  settle that ended on `Target` in the grazes (92,256 of 96,642 traced, on the
  chart lane) stood within 0.02 ε of where 400 more corrections end. The other
  4,386 ended on `Stall`. A rank
  loss gives a NaN or infinite correction, which ends the settle on `NotFinite`
  with the state still kept (read). Poles, apexes and the ℝ³ and ℝ⁴ systems: read
  only. A skewed chart can shorten the length by at most √2 (read).
- **C2, nothing that settled is lost**: stands (executed on the grazes, read for
  the rest). The head's run is the base's run carried on, and the lowest
  residual is what is handed back, so each kept state is still kept with a
  residual no higher. No reader branches on `SettleStop`: it is only carried and
  printed. More seeds are kept than before, and a seed that settles onto a touch
  now refuses by its transversality where it was skipped (read; not
  seen in a pose).
- **C3, 64 is a bound**: the numbers stand, but for finding 8. Counts of 64
  and 256 answer alike, to seven digits of the loop's length, on 36 operations at 1e-6 and
  1e-9, and 32 does on 18 at 1e-6. In the unit rows 1024 reds only the cap's own. The code marks the count as part of the construction, so
  DESIGN's sentence on caps does not bind it. What the count is said to
  cover is finding 1.
- **C4, the seat by the foot**: stands (executed). 180 sites round a seat, −20 ε
  to 20 ε along and 0 to 20 ε off: 4 chords that the base joins now escalate.
  All four stand 20 ε off the carrier, so the certificate refuses them either way (read). At the
  node: a site is read at a node before its foot, as `carried_seats` reads it, and a
  loop has no node end (read). `carried_seats` has already read
  every site of A by the same reading, so `place` at a seat asks nothing new there (read).
- **C5, a site off its foot is refused**: stands (executed in the Boolean).
  With the count at 8 and the seat by the foot, the graze's vertex stands 59 ε off
  the seat that is its foot, and the edge door refuses: `DescriptionUncertified`,
  `ResidualExceeded`, `EndpointEnd`, 5.909e-5 m. The endpoint check
  runs whatever certificate the chord carries (`certify.rs`, `run_checks`, check 3).
- **C6, the graze's answers are right**: stands (executed). The body's table is
  reproduced, on my own build of its pose. The volumes add up within their
  brackets, but at 30 ε the ∪ and ∖ brackets (4e-6 and 1.3e-5 m³) are far wider
  than the lens (8e-10 m³), so they are no evidence for it. ∩ alone is:
  8.16200e-10 ± 4.3e-11 for 8.16210e-10. The section is the better evidence.
  Against a shape worked out by hand, every loop built at 30 ε is within 0.014 ε
  of the wall and 0.012 ε of the rod, and its length and extent are the
  paraboloids' ellipse's. Deeper, the worst is 0.27 ε off the wall (radius 5,
  10,000 ε) and 0.34 ε off the rod (radius 0.002, 1000 ε); the base's radius-5
  loop reads the same. Two poses are left out of these readings: `r = 20` at
  1e-6 and 10,000 ε, where my probe also catches edges of the operands (its ∩
  reads 0.061 ε), and `r = 0.002` there, where the rod is thinner than it is deep.
- **C7, the widened arm is no wider than the kernel**: FALSIFIED at 1e-6 (finding 3).
- **C8, the two left out**: the first stands (read, finding 7). The second is rightly
  left out, and its row is wrong about the cause (finding 1).

## Base against head

Three operations a pose. The barrel's half-widths are 1, 1.3, 1. "Depths" is
the row's rod (radius 0.2, `y` 0.03) at 3 to 10,000 ε. "Turned" is that rod with its
seam turned, off centre at `y` 0.3, scaled by 0.1 and by 10, at radii 0.05, 0.02 and 1,
leant, tilted, and all of these at once, each at 30, 300 and 3000 ε. "Radii" is
0.01, 0.005, 0.002, 5 and 20 at 30, 100, 1000 and 10,000 ε.

| set | ε | operations | both build | both refuse | only the head builds | only the base builds |
|---|---|---|---|---|---|---|
| depths | 1e-6 | 32 | 17 | 12 | 3 | 0 |
| turned | 1e-6 | 108 | 63 | 37 | 8 | 0 |
| radii | 1e-6 | 60 | 39 | 19 | 2 | 0 |
| depths | 1e-9 | 33 | 3 | 16 | 14 | 0 |
| turned | 1e-9 | 108 | 3 | 65 | 40 | 0 |
| radii | 1e-9 | 60 | 3 | 41 | 16 | 0 |
| depths | 1.37e-12 | 33 | 0 | 33 | 0 | 0 |

(The base's ∖ at 10,000 ε and 1e-6 was not run.) Where both build, the
topology is the same and the loop's length agrees to 1e-3. At 1.37e-12 no pose
reaches the change: all stop at the seam's crossing of the wall, on both sides.
So nothing here says anything of it at that ε. At 1e-9 the body's 30, 300 and 10,000 ε
hold in between too: the row's rod builds ∪ and ∖ from 30 ε on, and ∩ from
1000 ε.

`FallbackExtentUnsupported` answers every pose whose rod turns its seam from
the wall, on both sides, so those poses test nothing of this change.

## Plants

| plant | what goes red |
|---|---|
| the place in chart units | nothing: 357 `ssi::` rows, and the graze at 1e-6 and 1e-9 (finding 2) |
| the place not asked | both new march rows; the graze at 1e-9 |
| the seat by the point | `a_site_off_the_carrier_is_at_the_seat_its_foot_is` alone; the graze at neither ε |
| the count at 8 | both new march rows and the cap's row; the graze at 1e-6; not at 1e-9, where it refuses in an arm that the row takes |
| the last state handed back | the stall row and the touch row, and three that a last state misreads; the graze at neither ε |

## Rows worth keeping

In `march.rs`'s tests, run in the head: green, and red with the place
in chart units (3.6 ε off, at `m = 1e3`) and with the place not asked:

```rust
/// **The place is asked in metres**, whatever a chart's unit: the
/// crossing at a slope of 1e-4, in a chart of `m` metres a unit.
#[test]
fn a_settles_place_is_in_metres() {
    let band = Band::new(1.0e-9, 1.0e-8).unwrap();
    let h = 1.0e-4;
    for m in [1.0, 1.0e3, 1.0e-3] {
        let kept = settle_with(
            |x: &[f64; 1]| [0.5 * (m * x[0] - h) * (m * x[0] + h)],
            |x, f: &[f64; 1]| [-f[0] / (m * m * x[0])],
            |_| [m],
            [0.3 / m],
            MarchTol::of(band),
        );
        let off = (m * kept.state[0] - h).abs();
        assert!(off <= 0.011 * band.zero(), "{m} m a unit: {off:e} m off");
    }
}
```

The start matters: from 1 m at a slope of 3e-4 the settle steps over the gap, and
the row passes in chart units as well.

For finding 1, in `a_rod_through_a_lofted_wall.rs`: `grazing` with `r = 0.02` and
a depth of `1000.0 * t.eps()` at 1e-9 refuses ∪ today, and builds it with an idle
limit of 8.

## Deviations from the row

- The row asks that the test pass at 1e-6 with its cause named. Met by my build of
  its pose, and in the row's text. I did not run the row itself.
- The row's test is widened: reported.
- A new row is filed for what the count does not cover: reported, its cause
  misread (finding 1).
- Of the three cures, the one that the row's own ε needs is not named: SILENT
  (finding 4).

## Style

Questions exercised: Q1 to Q8. The first three matter most.

1. **Q1, one need met in three places.** `march.rs:1995` (`settle`'s place),
   `section.rs:932` (`place_implicit_root`), `boundary.rs:502`. A root "placed"
   past its residual exists already, with its own stop rule (while each step
   leaves a smaller residual) and its own copy of the "residual over the sine"
   argument. The new one stops at 0.01 ε. Neither names the other. `likely`
2. **Q6, measured numbers with no register.** `march.rs:460-471` and the new
   row's table: 31, 54, 75, "about ten", 267, 945. Nothing takes them again, no
   script is named, one cell says "not kept", and one of them is already off
   (finding 8). `sure`
3. **Q2, a justification longer than its code.** The same paragraph is twelve
   lines on a count, written with it, and it argues from a model that leaves out
   the settle's own second stop. `sure`
4. **Q7, the loop's control flow.** `march.rs:2045-2068`. `near`, `spent` and
   `since_best` gate two `Target` and two `Cap` exits either side of the
   correction, and a comment has to say that the lowest state is `x`. Asking
   "is it placed" of one state in one spot would read better. `likely`
5. **Q5, a name that does not say what it is.** `settle_at_a_touch` drives the
   shallow *crossing* row, with `h` its slope. `sure`
6. **Q5, `CarriedAtSeat`'s doc.** `chord_join.rs:184`: "A chord's site has its
   component's seat for its place on it" is hard to parse. `sure`
7. **Q2, an invariant in prose at the seat.** `chord_join.rs:3543-3547` and the
   doc of `a_site_off_the_carrier_is_at_the_seat_its_foot_is` both leave the point's
   distance to "the certificate's reading". It holds (C5), and no row says so. `likely`
8. **Q7, the reflow of `settle`'s doc.** `march.rs:1985-1990` breaks short after
   "when two", and "It decides nothing" now opens on the heels of the paragraph on
   touches, where "it" reads as the touch. `sure`
9. **Q3, the row's list of accepted refusals grows by an arm each time.**
   `a_rod_through_a_lofted_wall.rs:811-829` now takes three kinds of refusal at any ε,
   one of them by the text of a `Debug` string. A list of what each ε answers would go red when an
   answer is lost. Other rows with a `refused` match are where I would look
   next. `likely`
10. **Q7, work for each settle.** `coordinate_scale` on the chart system computes
   three orders of derivatives to read two norms, and `jacobian` has just computed the
   same jet. Every settle now pays both at least once more. The PR
   measured no difference, so this is only a wart. `unsure`
11. **Q4, `Stall`'s doc.** `march.rs:267`: "It stopped lowering its residual"
   was near enough at a count of 8. At 64 the difference between "two idle corrections" and
   "has stopped" is what decides (finding 1). `sure`
12. **Q8, `MUTANT_SITES` is a hand-kept list**, its length typed twice in effect
   (`[&str; 7]`), and no workflow or script names
   `SSI_MARCH_MUTANT`, so "red under" in a row's doc is taken on trust. Older
   than this change. `unsure`

## What I executed, and what I read

Executed, in builds of my own (head and base, dev profile). The head's build carried runtime
switches for the count, the place, the seat, the last state and the idle
limit, each defaulting to the head's code.

- 869 Boolean operations of the sets above (434 on the base, 435 on the head), with 96,642 settles traced on the head.
- About 260 more operations under plants, counts of 8, 16, 32, 256 and 1024, and idle
  limits of 6, 8 and 1000.
- geom-brep's `ssi::` unit rows at 1e-9: the head 357 of 357, and once each under the place in
  chart units and counts of 8, 16 and 1024. `ssi::march` alone under two plants more.
- topo's `wall_ring_rows::a_`: 20 of 20, and 19 of 20 with the seat by the point.
- 180 seat readings each way, the touch and near-branch probes, a model of the
  zigzag, and `work.py lint` (clean).

Read only: the ℝ³ and ℝ⁴ systems' settles, `settle_crossing`, the slab
bisection, the node exits, `carried_seats`, `run_checks`, the PR's cost figures and its
slow-set counts. Not run by me: `sweep`'s slow set at 1.37e-12, geom-brep's
integration tests, topo's fast set beyond `wall_ring_rows`.
