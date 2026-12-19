# Delta review of PR 9591 after fix pass 1, frozen head `f226cc42c4b8`

First read: `1700ec43fb`. Unit base now `4e37c73435` (`git merge-base origin/main f226cc42c4`).
Scope: the diff from `1700ec43fb` less the main merge, and what it touches.
I saw no other review of this PR. I read the brief and nothing else on `oneround/briefs`.

## VERDICT: NOT-MERGEABLE-AS-IS

MAJOR 1 of my first report is fixed. MAJOR 2 is fixed at a span's start and
not at its stop: the refusal the three-valued reading raises is dropped for a
root past the stop, so the arc is still answered with no meeting at an end on
the surface. It is a two-line defect with a demonstrated one-line cure.

## Findings

### MAJOR 1. The three-valued end rule's refusal is dropped at the stop end
`crates/geom-brep/src/curve_face/cross.rs`, `place_past` (the hull over a `PlaceWhy::Unjoined` window, ~line 2140) and `place_by_runs` (~line 2288).

`Span::place_root` hands the run to an end as `(root, end)`. For a root past
the stop that pair is descending. `place_by_runs` stores it as given in
`PlaceWhy::Unjoined(diag, run)`, and `place_past` builds the refusal's window
as `(lo.min(r0 + by − reach), hi.max(r1 + by + reach))`, which assumes
`r0 < r1`. With the pair descending the window stays at the root, wholly past
the span, and the refusal is discarded like any window off the arc. The arc
is then answered with no meeting at a stop that stands on the surface. Every
row the pass added reads `SpanEnd::Start` only. **Confidence: sure.**

**DEMONSTRATED.** Probe `review_end_past_crossing` (appendix): four
near-Villarceau fixtures, every crossing, an arc starting or stopping `past`
metres beyond it (36 values, 1e-6 to 0.68 m), ε ∈ {1e-9, 1e-8, 1e-12}, K = 10;
3,456 arcs. "Run within ε" means the exact |δ| is at most ε at 65 points from
the crossing to the end.

```
CARGO_TARGET_DIR=<dir> REVIEW_VERBOSE=1 cargo nextest run -p geom-brep --lib review_end_past_crossing --no-capture
```

Run within ε, by end, base `4e37c734` → head `f226cc42`:

| end | base → head | arcs |
|---|---|---|
| Start | no meeting → refused | 307 |
| Start | refused → meeting | 73 |
| Start | meeting → refused | 42 |
| Start | no meeting → no meeting | 3 |
| Stop | no meeting → **no meeting** | 310 |
| Stop | refused → **no meeting** | **27** |
| Stop | refused → meeting | 72 |
| Stop | meeting → refused | 0 |

The 27 are main's refusals turned into the answer C5 does not owe: 23 at
ε 1e-12 (ellipse on R 100 / r 0.01, 4.6e-6 to 6.8e-5 m past) and 4 at ε 1e-9
(3.16e-4 m past, the stand-off of the first report's MAJOR 2, at the stop).

A trace of one start arc and its mirror at the stop (`REVIEW_DEBUG`, a
temporary `eprintln!` in `place_by_runs` and in `cross`'s `on`):

```
START  run (0.7853981779, 0.7854081636) reads Uncertified(None)
       place_by_runs: first Past, joined_too Joined(start)      -> refused, 0 found
STOP   run (0.7853981877, 0.7853881636) reads Uncertified(None)
       place_by_runs: first Past, joined_too Joined(stop)       -> answered 0 meetings
```

Both reach `Err(PlaceWhy::Unjoined)`; only the start's survives. With the one
line `let (r0, r1) = (r0.min(r1), r0.max(r1));` ahead of the hull, the stop
column becomes the start's: 307 no meeting → refused, 27 refused → refused,
72 refused → meeting (and 42 meeting → refused, MINOR 2). A row at
`SpanEnd::Stop` beside `a_root_beside_the_start_meets_there_or_refuses` would
hold it.

### MINOR 2. 42 of main's end meetings are refused; the body says none
`cross.rs`, `place_by_runs`. Ellipse on R 10 / r 1, ε 1e-9, two crossings, the
arc starting 1e-6 to 2e-3 m past. The start's meeting is held by the near
root, whose run reads `On`. A second root 1.57 rad away has a run to the same
start whose middle reads 9.99996e-9, inside the gap just under Kε = 1e-8:
`Uncertified(Some)`, the two readings differ, and the whole arc refuses. The
refusal follows ruling (ii) to the letter, and whether the far root joins the
start is not decidable at that band. But main answered these correctly, and
the body's "no answer turned to a refusal" does not hold off the lane's
battery. `place_past` already says a located root's refusal at an end a run
holds "is not owed"; the same could apply here. **Confidence: sure** on the
count and cause (executed, traced); **unsure** whether it should refuse.

### MINOR 3. `place_by_runs` reads only "no uncertified run joins" and "every one joins"
`cross.rs`, `place_by_runs`. With two uncertified runs (one to each end) the
two readings compared are neither-joined and both-joined. For a root inside
the span both give `Inside` (joined to both is joined to neither), so the
root is placed with no refusal although one-joined would give
`Joined(end)`. I could not reach it: in `review_two_uncertified_runs` (45
arcs with a bulge in the gap between two crossings) the door refuses by
another path. **BY-INSPECTION. Confidence: likely** on the logic, **unsure**
on reach.

### MINOR 4. Two wrong answers and 32 unplaceable ones on carriers outside the session box
`conic_distance.rs`, `walk`, sphere/wall arm (brief question 3). On my
sphere/wall battery the 34 head answers that fail the standard are all at
ε 1e-12, and all on circles of radius 1,486 m to 1.5e6 m against spheres or
walls of radius 30 to 1,500 m. The body's "7e3–1.5e6 m" is wrong for 25 of
them (1.5e3 to 4.5e3 m), though every one is still outside the 1,000 m box
(`SESSION_BOX_EXTENT`).

- 2 are wrong answers by the standard: roots 1.65e-11 m (a = 7e5) and
  3.0e-10 m (a = 1.5e6) off the surface, past Kε = 1e-11.
- 7 have a root between ε and Kε off (a = 7e3 to 1.5e5).
- 25 have the root within ε by the exact distance (1.2e-13 to 5.4e-13 m) and
  fail only `settled`'s clause that the two floats the root stands between
  are within ε: one ulp of the parameter is over 1e-12 m of arc there.

None lies inside the box: of 25,262 in-box answers on both batteries, all are
right and the worst root stands 0.24 ε off. These doors do not refuse at the
box; they answer 5,753 out-of-box rows correctly. Main refused all 34 (by its
slack meter, not by a box test). So on input the door accepts, the head gives
2 wrong answers where main refused. A typed refusal where the carrier's reach
passes the box, or where a parameter's ulp of arc passes ε, would close it.
I could not see the other review's 4 rows at a = 9,000 m; they fit the same
class. **Confidence: sure** (executed).

### MINOR 5. No row reads a run whose middle is in the gap
Mutant D4 (`run_within_reading`: a piece's middle in the gap reads `Off`
instead of `Uncertified(Some)`) left all 239 rows green. **Confidence: sure.**

### NOTE 6. Other doors still read an uncertified run as "not joined"
`cross.rs` line ~1479 turns `Uncertified` into `Off` for every door but
`ConicTorus` and `ConicQuadric` (reported in the body). `place_past`'s
located arm still reads `on(run) == RunReading::On`; the conic doors no
longer locate a root, so I found no arc that reaches it.
`topo/src/boolean/face_reading.rs:188` and `curve_pair.rs:953` are two-valued
as before. The `meet` merge is safe as left by reading: an uncertified run
keeps both meetings, and the stretch check that follows escalates where the
point between them is not decided off. **Confidence: likely** (read only).

### NOTE 7. Stale references left
`circle_torus.rs` lines 1571 and 1770 cite the module-doc section "The
harmonics' noise, and the jet", which is gone.
`circle_torus/in_band_sweep.rs:134` links `crate::conic_torus_jet`, which is
gone. **Confidence: sure.**

## The brief's questions

1. **My findings.**
   - MAJOR 1 (axis jet): **fixed**. Aimed rows 400/400 right on head; 20,000 random near-axis rows 19,261 right, 739 typed refusals, 0 `ImpossibleCount`, 0 wrong.
   - MAJOR 2 (uncertified run): **fixed in part** — start yes, stop no (MAJOR 1 above).
   - MINOR 3 (`quadric|3182`): not fixed, and sound (question 5).
   - MINOR 4 (dead exports): **fixed**; `ConicTorusForm` has a production caller (`implicit.rs:769`).
   - MINOR 5 (stale docs): **fixed in part** (NOTE 7).
   - MINOR 6 (weakened rows): **fixed**; an `UnchargedJet` row and axis and core rows exist.
   - MINOR 7 (battery unguarded): partly; axis, core and slack rows now pin the cases found.
2. **The product-rule jet is right.** `F = A² − 4R²P` with `A = P + z² + R² − r²`
   equals `G(G + 4Rρ)` since `G = A − 2Rρ`. I derived `P′ = 2X·X′`,
   `P″ = 2(X′·X′ + X·X″)`, `P‴ = 2(3X′·X″ + X·X‴)`, Leibniz to third order,
   and `A₀ = (G + (G + 4Rρ))/2`; the code matches. Against a double-double jet
   of the same polynomial (`Truth::review_step_jet`, appendix), on coaxial and
   near-Villarceau circles over eight tori, at the origin and 400 m off, the
   worst error of F′, F″, F‴ in metres is 1.5e-12 (R 900 / r 0.001) and under
   1e-13 for R ≤ 100. No division remains in `step_jet`, `step_value`,
   `step_amplitudes` or `step_per_metre`; the walk's own divisions (by the
   per-metre ceiling, which is positive, and in its monotone test) are as
   they were. "The torus has
   no spine" is true of what the cell decides on. Mutants D1, D2, D6 on the
   jet all went red.
3. MINOR 4 above.
4. MAJOR 1, MINOR 3, NOTE 6 above. The gap row: on my probe an end in the gap
   reads identically on base and head (286 answered with no meeting on both,
   26 refused on both), so it is main's reading, not a window.
5. **`quadric|3182` and the Kε refusals are sound.** The depth equals Kε
   exactly, the edge where "definitely apart" stops being decided; the head
   refuses typed (`Tangency`). Main's answer came from a different form whose
   rounding fell the other way. Read and executed; not a door refusing what it
   can decide.
6. **Defects the pass introduced:** MAJOR 1 (stop), MINOR 2, MINOR 3. No new
   float-rounding bound is held in production code (grep of the pass's added
   lines; the one constant, 2.79e-2 of the floor, is a measured figure in a
   doc with a row behind it). Nothing main deleted came back (no file deleted
   between the two bases exists at the head). Restated rows: at least as
   strong as before on what I checked; D3 and D5 turn
   `a_root_beside_the_start_meets_there_or_refuses` red.
7. Style, below.

## Style

Questions exercised: Q1, Q2, Q4, Q6. Nothing under Q3, Q5, Q7, Q8.

- **Q4 (idiom).** `place_by_runs::says` encodes a place as `(u8, bool, bool)`
  with the numbers 1 to 4. An enum compared for equality says the same. **sure.**
- **Q2 (one spelling).** A run's direction has two spellings: `place_root`
  hands `(root, end)`, `run_reading` sorts it, `PlaceWhy::Unjoined` keeps it
  as handed and its reader assumes ascending. That is MAJOR 1. **sure.**
- **Q4.** `pose.rs` maps `PlaceWhy` with a `_ =>` arm to a `Fault`; a new
  variant would land there unseen. **likely.**
- **Q1 (prose).** `cross.rs` ~1474 carries the old comment line and the new
  one ("The end rule's run, read on this surface" twice). Ragged re-wraps in
  `conic_distance.rs` lines 39–50 and `run_within_reading`'s doc. **sure.**
- **Q6 (claims with a guard).** The body's "no answer turned to a refusal" and
  the 864-arc counts rest on a battery outside the tree that reads starts
  only. **sure** that mine disagrees; I did not see theirs.

## What was executed, and what was only read

Executed (own target dirs; base worktree moved to `4e37c734` with the head's oracle):

- Probes on head: `review_axis_aimed` 400/400; `review_axis_random` 20,000;
  `review_slack_end_c7` (3 arcs meet at the start, 5 refuse);
  `review_jet_rounding`, `review_jet_rounding_villarceau`;
  `review_two_uncertified_runs`; `review_end_past_crossing` on base, head and
  head with the one-line cure; two traces.
- Batteries on head, 18,000 judgements per kind: identical to the first head
  row for row. Torus 13,793 right / 4,207 refused / 0 wrong. Sphere/wall
  17,222 right / 744 refused / 34 not right (MINOR 4). Against the old base's
  outputs: 2,114 + 1,333 newly right, 1 lost. I did not re-run the batteries
  on the new base; main's change between the bases does not touch these doors.
- Mutants, 239 rows each:

| | Mutant | Rows red |
|---|---|---|
| D1 | Leibniz third-order coefficient 3 → 2 | 8 |
| D2 | `A₀` read as `G` | 17 |
| D3 | `Unjoined` falls back to the first reading | 1 |
| D4 | a run's middle in the gap reads `Off` | **0 — survived** |
| D5 | a spent budget reads `Off` | 1 |
| D6 | `P‴` coefficient 3 dropped | 6 |

- Hosted run 50438223863, read job by job after it finished: `test (kernel)`
  15,291 of 15,292 passed at each of the three ε; the one red is
  `geom-core enclosure_mints::every_variant_of_held_is_a_named_mint`, main's
  standing red, which also turns `gate ok` red. Slow set 162 passed. Lint,
  demos (both), python, tools, step export, closure tests: success.
- `sweep germ_torus_rods::random_rods_through_the_tube_never_answer_a_wrong_body`
  on head: stopped by me
  after 2,150 s in a debug build without a verdict, as in the first read. Its
  24 rods are square bars, so its edges are lines against the torus and it
  barely reaches the conic doors. **Not finished; not counted.**

Read only: `pose.rs`'s conversion, `curve_pair::meet`'s merge, topo's reader,
the lane's instrumented counts (claim 3), the lane's battery counts.

## Addendum: a meeting placed just before the start (the brief's addendum, read after the report was pushed)

The addendum reached this session after the push above, so it is answered
here. Probe `review_start_before_crossing` (below): the four near-Villarceau
fixtures, every crossing, the arc starting 3, 10 and 30 ε before it,
ε ∈ {1e-9, 1e-12}; 96 arcs.

```
head f226cc42: 96 answered, each with ONE meeting where the truth has one root on the arc
   joined(start)                      48
   joined(start), placed before t0    47
   end(start),    placed before t0     1
   worst exact |δ| over the stretch meeting .. t0 .. true root: 9.8e-3 ε
   farthest a meeting's parameter stands before t0: 6.2e6 ε of arc (6.2e-6 m at ε 1e-12)
base 4e37c734: all 96 refused
```

- **The judge's correction is sound in substance.** On every arc the head
  gives the right count, the meeting is held at the start (`OnSpan::Joined`
  or `OnSpan::End`), and the stretch from its parameter through `t0` to the
  true root is within 0.01 ε of the surface. A judge that drops a root for
  being off the arc and then misses the true root is the judge's error.
  **Confidence: sure** (executed on my fixtures, not on the lane's 864).
- **The correction's form is a patch on the judge.** Reading the arc from
  `t0 + 1e-12 rad` makes these 42 pass, but the reason they are right is that
  the meeting is the end's. A judge that reads `on_span` and treats a joined
  or end meeting as standing at the end, checking the run in place of the
  parameter, needs no shifted arc. **Confidence: likely.**
- **A meeting whose parameter is off the arc and which stands for the start
  is a right answer by the standard**, on these conditions, all met here: it
  is held as the start's (not `Inside`), its run to the start is on the
  surface, and the count is the truth's. C5's end rule says so in terms: a
  root joined to an end by a run on the object is that end's meeting
  "whatever its chord to the end and whichever side of the end it lies on".
  The parameter is not near `t0` in arc (up to 6e-6 m at ε 1e-12, since a
  shallow crossing's sign change is placed only to the residual's rounding
  over its slope), so a reader that takes the candidate parameter as a point
  of the arc would be wrong; the run, not the parameter, is what the meeting
  states. **Confidence: likely.**
- I could not confirm "main places 169 of its 266 just before t0": main
  refuses all 96 of my arcs.

## Appendix: probes added for this read

Appended to the first report's `review_probe.rs`. `review_step_jet` goes in
`impl Truth` in `conic_oracle/exact.rs` (head only).

```rust

/// Arcs starting (or stopping) `past` metres beyond each crossing of two
/// near-Villarceau fixtures, by where the exact oracle stands that end.
#[test]
fn review_end_past_crossing() {
    use crate::curve_pair::{Span, SpanEnd};
    let torus = |big: f64, r: f64| geom::Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(big, r, geom_core::Tol::witness()),
    };
    let fixture = |big: f64, r: f64, da: f64, db: f64| {
        let tilt = f64::asin(r / big);
        let n = Vec3::new(tilt.sin(), 0.0, tilt.cos()).normalize();
        let fr = geom::Frame::new(Point3::new(0.0, r, 0.0), n, n.orthonormal_basis().0);
        if da == db {
            geom::Curve3::Circle(geom::Circle::new(fr, geom_core::Size::fixture(big + da)))
        } else {
            geom::Curve3::Ellipse(geom::Ellipse::new(fr, geom_core::Size::fixture(big + da), geom_core::Size::fixture(big + db)))
        }
    };
    let cases = [
        ("circle R1 r0.25", fixture(1.0, 0.25, -1e-7, -1e-7), torus(1.0, 0.25)),
        ("ellipse R100 r0.01", fixture(100.0, 0.01, 1e-7, -1e-7), torus(100.0, 0.01)),
        ("circle R100 r0.01", fixture(100.0, 0.01, -1e-7, -1e-7), torus(100.0, 0.01)),
        ("ellipse R10 r1", fixture(10.0, 1.0, 1e-7, -1e-7), torus(10.0, 1.0)),
    ];
    for eps in [1e-9, 1e-8, 1e-12] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let mut tally = std::collections::BTreeMap::<String, usize>::new();
        for (name, carrier, surface) in &cases {
            let truth = exact::truth(carrier, surface);
            let speed = carrier.conic().unwrap().speed_hi();
            for &root in &truth.roots {
                for end in [SpanEnd::Start, SpanEnd::Stop] {
                    for k in 0..36 {
                        let past = 1e-6 * 10f64.powf(f64::from(k) / 6.0);
                        let arc = match end {
                            SpanEnd::Start => (root + past / speed, root + past / speed + 0.4),
                            SpanEnd::Stop => (root - past / speed - 0.4, root - past / speed),
                        };
                        let at_end = if end == SpanEnd::Start { arc.0 } else { arc.1 };
                        let off = truth.distance_at(at_end).abs();
                        let most = (0..=64).map(|j| truth.distance_at(root + (at_end - root) * f64::from(j) / 64.0).abs()).fold(0.0, f64::max);
                        let class = if most <= eps { "run within eps" } else if off <= eps { "end within eps, run not" } else if off <= 10.0 * eps { "end in the gap" } else { "end past K eps" };
                        let got = crate::curve_face::cross(&Span::new(carrier, arc), surface, band);
                        let out = match &got {
                            Ok(f) if f.meetings.iter().any(|m| m.on_span.end() == Some(end)) => "meeting at the end",
                            Ok(_) => "answered, no meeting at the end",
                            Err(_) => "refused",
                        };
                        *tally.entry(format!("{class} -> {out}")).or_default() += 1;
                        if std::env::var("REVIEW_VERBOSE").is_ok() {
                            eprintln!("ROW|{eps:e}|{name}|{root:.6}|{end:?}|{k}|{class}|{out}");
                        }
                    }
                }
            }
        }
        eprintln!("eps {eps:e}: {tally:#?}");
    }
}

/// Both runs of a root uncertified: the start's by its budget, the stop's by a
/// bulge that reads in the band's gap. Does the arc answer with no end meeting?
#[test]
fn review_two_uncertified_runs() {
    use crate::curve_pair::{Span, SpanEnd};
    let surface = geom::Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(100.0, 0.01, geom_core::Tol::witness()),
    };
    let tilt = f64::asin(0.01 / 100.0);
    let n = Vec3::new(tilt.sin(), 0.0, tilt.cos()).normalize();
    let fr = geom::Frame::new(Point3::new(0.0, 0.01, 0.0), n, n.orthonormal_basis().0);
    for off in [1e-7, 3e-8, 1e-8] {
        let carrier = geom::Curve3::Ellipse(geom::Ellipse::new(fr, geom_core::Size::fixture(100.0 + off), geom_core::Size::fixture(100.0 - off)));
        let truth = exact::truth(&carrier, &surface);
        let speed = carrier.conic().unwrap().speed_hi();
        for pair in truth.roots.windows(2) {
            let (r1, r2) = (pair[0], pair[1]);
            let bulge = (1..200).map(|k| truth.distance_at(r1 + (r2 - r1) * f64::from(k) / 200.0).abs()).fold(0.0, f64::max);
            for (eps, tag) in [(bulge / 3.0, "bulge in the gap"), (bulge * 2.0, "bulge within eps"), (bulge / 30.0, "bulge past K eps")] {
                if eps < 3e-13 { continue; }
                let band = Band::new(eps, 10.0 * eps).unwrap();
                for past in [1e-3, 1e-2, 1e-1] {
                    let (t0, t1) = (r1 - past / speed, r2 + past / speed);
                    let (d0, d1) = (truth.distance_at(t0).abs(), truth.distance_at(t1).abs());
                    let got = crate::curve_face::cross(&Span::new(&carrier, (t0, t1)), &surface, band);
                    let (ms, refused) = match &got {
                        Ok(f) => (f.meetings.clone(), false),
                        Err(r) => (r.found.clone(), true),
                    };
                    let at = |e: SpanEnd| ms.iter().filter(|m| m.on_span.end() == Some(e)).count();
                    eprintln!("off {off:e} roots ({r1:.4},{r2:.4}) bulge {bulge:.2e} eps {eps:.2e} ({tag}) past {past:e}: |d| start {d0:.2e} stop {d1:.2e}; meetings {} (start {}, stop {}) refused {refused}", ms.len(), at(SpanEnd::Start), at(SpanEnd::Stop));
                }
            }
        }
    }
}

/// As `review_jet_rounding`, on near-Villarceau circles (tilted, so `P′` is large).
#[test]
fn review_jet_rounding_villarceau() {
    use crate::conic_distance::{ConicDistance, Surface};
    let z = Vec3::new(0.0, 0.0, 1.0);
    let mut rng = Rng(9);
    for &(big, r) in &[(1.0f64, 0.25f64), (10.0, 0.01), (100.0, 0.01), (100.0, 1.0), (500.0, 0.01), (500.0, 0.5), (900.0, 0.001), (300.0, 299.0)] {
        for &far in &[0.0, 400.0] {
            let mut worst = [0.0f64; 4];
            let mut worst_old = [0.0f64; 4];
            for _ in 0..300 {
                let s = rng.pick(&[0.0, 1e-7, -1e-7, 1e-9]);
                let tilt = f64::asin(r / big);
                let n = Vec3::new(tilt.sin(), 0.0, tilt.cos()).normalize();
                let o = Vec3::new(far, -far * 0.7, far * 0.3);
                let carrier = conic(o + Vec3::new(0.0, r, 0.0), n, n.orthonormal_basis().0, big + s, big + s);
                let surface = torus_at(o, big, r);
                let truth = exact::truth(&carrier, &surface);
                let c = carrier.conic().unwrap();
                let line = geom::Line { origin: Point3::new(o.x, o.y, o.z), dir: geom::stated_direction(z) };
                let d = ConicDistance::new(&c, Surface::Torus(line, big, r));
                for _ in 0..8u32 {
                    let t = rng.r(0.0, 2.0 * PI);
                    let got = d.step_jet(t);
                    let want = truth.review_step_jet(t);
                    let per = 2.0 * r * 4.0 * big * big;
                    // the factored reading: F = G·H from the distance's jet
                    let dj = d.jet(t);
                    let two_r = 2.0 * r;
                    let g = [dj[0] * (dj[0] + two_r), dj[1] * (2.0 * dj[0] + two_r), 2.0 * dj[1] * dj[1] + dj[2] * (2.0 * dj[0] + two_r), 6.0 * dj[1] * dj[2] + dj[3] * (2.0 * dj[0] + two_r)];
                    let _ = g;
                    for k in 0..4 {
                        worst[k] = worst[k].max((got[k] - want[k]).abs() / per);
                    }
                    // the metres reading of the first derivative alone: δ′ against F′/per-metre-at-the-point
                    let per_here = (dj[0] + two_r).abs() * 4.0 * big * big;
                    worst_old[1] = worst_old[1].max((dj[1] - want[1] / per_here).abs());
                }
            }
            eprintln!("R {big} r {r} far {far}: worst jet error in metres [F {:.2e}, F1 {:.2e}, F2 {:.2e}, F3 {:.2e}]; delta' from the distance's own jet differs from F1/per-metre by {:.2e}", worst[0], worst[1], worst[2], worst[3], worst_old[1]);
        }
    }
}
```

```rust
    /// REVIEW PROBE: the torus quartic and its first three derivatives at
    /// `theta`, in double-double.
    #[allow(clippy::panic)]
    pub fn review_step_jet(&self, theta: f64) -> [f64; 4] {
        let Form::Torus { axis, big, small } = self.form else {
            panic!("the quartic is a torus's")
        };
        let (w, big_a, big_b) = self.along;
        let (sin, cos) = sin_cos(theta);
        let p0: V3 = core::array::from_fn(|i| w[i].add(big_a[i].mul(cos)).add(big_b[i].mul(sin)));
        let p1: V3 = core::array::from_fn(|i| big_b[i].mul(cos).sub(big_a[i].mul(sin)));
        let p2: V3 = core::array::from_fn(|i| big_a[i].mul(cos).add(big_b[i].mul(sin)).neg());
        let p3: V3 = core::array::from_fn(|i| p1[i].neg());
        let s = [
            dot(p0, p0),
            dot(p0, p1).scale(2.0),
            dot(p1, p1).add(dot(p0, p2)).scale(2.0),
            dot(p1, p2).scale(3.0).add(dot(p0, p3)).scale(2.0),
        ];
        let h = [dot(p0, axis), dot(p1, axis), dot(p2, axis), dot(p3, axis)];
        let hh = [
            h[0].mul(h[0]),
            h[0].mul(h[1]).scale(2.0),
            h[1].mul(h[1]).add(h[0].mul(h[2])).scale(2.0),
            h[1].mul(h[2]).scale(3.0).add(h[0].mul(h[3])).scale(2.0),
        ];
        let pp: [Dd; 4] = core::array::from_fn(|k| s[k].sub(hh[k]));
        let first = s[0].add(big.mul(big).sub(small.mul(small)));
        let rr = big.mul(big).scale(4.0);
        [
            first.mul(first).sub(rr.mul(pp[0])),
            first.mul(s[1]).scale(2.0).sub(rr.mul(pp[1])),
            s[1].mul(s[1]).add(first.mul(s[2])).scale(2.0).sub(rr.mul(pp[2])),
            s[1].mul(s[2]).scale(3.0).add(first.mul(s[3])).scale(2.0).sub(rr.mul(pp[3])),
        ]
        .map(Dd::to_f64)
    }

```

```rust

/// The addendum: an arc starting 10 eps before a shallow crossing. Where the
/// one meeting stands, what it is held as, and the exact distance from the
/// surface over the stretch from the meeting through the start to the root.
#[test]
fn review_start_before_crossing() {
    use crate::curve_face::{OnSpan, Place};
    use crate::curve_pair::{Span, SpanEnd};
    let torus = |big: f64, r: f64| geom::Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(big, r, geom_core::Tol::witness()),
    };
    let fixture = |big: f64, r: f64, da: f64, db: f64| {
        let tilt = f64::asin(r / big);
        let n = Vec3::new(tilt.sin(), 0.0, tilt.cos()).normalize();
        let fr = geom::Frame::new(Point3::new(0.0, r, 0.0), n, n.orthonormal_basis().0);
        if da == db {
            geom::Curve3::Circle(geom::Circle::new(fr, geom_core::Size::fixture(big + da)))
        } else {
            geom::Curve3::Ellipse(geom::Ellipse::new(fr, geom_core::Size::fixture(big + da), geom_core::Size::fixture(big + db)))
        }
    };
    let cases = [
        ("circle R1 r0.25", fixture(1.0, 0.25, -1e-7, -1e-7), torus(1.0, 0.25)),
        ("ellipse R100 r0.01", fixture(100.0, 0.01, 1e-7, -1e-7), torus(100.0, 0.01)),
        ("circle R100 r0.01", fixture(100.0, 0.01, -1e-7, -1e-7), torus(100.0, 0.01)),
        ("ellipse R10 r1", fixture(10.0, 1.0, 1e-7, -1e-7), torus(10.0, 1.0)),
    ];
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let (mut worst_stretch, mut worst_before) = (0.0f64, 0.0f64);
    for eps in [1e-9, 1e-12] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for (name, carrier, surface) in &cases {
            let truth = exact::truth(carrier, surface);
            let speed = carrier.conic().unwrap().speed_hi();
            for &root in &truth.roots {
                for mult in [3.0, 10.0, 30.0] {
                    let t0 = root - mult * eps / speed;
                    let arc = (t0, t0 + 0.4);
                    let got = crate::curve_face::cross(&Span::new(carrier, arc), surface, band);
                    let Ok(found) = got else {
                        *tally.entry(format!("{mult} eps before: refused")).or_default() += 1;
                        continue;
                    };
                    let true_on_arc = truth.roots.iter().filter(|&&t| conic_oracle::on_arc(arc, t) || t == root).count();
                    let mut desc = Vec::new();
                    for m in &found.meetings {
                        let t = match m.place {
                            Place::Solved { t, .. } => t,
                            Place::Proposed(p) => p.candidate(),
                        };
                        let held = match m.on_span {
                            OnSpan::Inside => "inside",
                            OnSpan::End(SpanEnd::Start) => "end(start)",
                            OnSpan::End(SpanEnd::Stop) => "end(stop)",
                            OnSpan::Joined { end: SpanEnd::Start, .. } => "joined(start)",
                            OnSpan::Joined { end: SpanEnd::Stop, .. } => "joined(stop)",
                        };
                        let near = (t - root).abs() < 0.01;
                        if near {
                            let (a, b) = (t.min(t0).min(root), t.max(t0).max(root));
                            let stretch = (0..=64).map(|j| truth.distance_at(a + (b - a) * f64::from(j) / 64.0).abs()).fold(0.0, f64::max);
                            worst_stretch = worst_stretch.max(stretch / eps);
                            let before = (t0 - t) * speed / eps;
                            worst_before = worst_before.max(before);
                            desc.push(format!("{held}{}", if t < t0 { ", placed before t0" } else { "" }));
                        } else {
                            desc.push(format!("far:{held}"));
                        }
                    }
                    let _ = name;
                    *tally.entry(format!("{mult} eps before: {} meetings (truth {true_on_arc}) [{}]", found.meetings.len(), desc.join("; "))).or_default() += 1;
                }
            }
        }
    }
    eprintln!("{tally:#?}");
    eprintln!("worst exact distance over the stretch meeting..start..root: {worst_stretch:.3e} eps; farthest a meeting is placed before t0: {worst_before:.3e} eps of arc");
}
```
