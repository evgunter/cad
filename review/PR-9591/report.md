# Review of PR 9591 (`oneround/conic-distance-walk`), frozen head `1700ec43fb8c`

Merge base `59a501229659`. Full review against the brief's claims C1–C12.
I saw no other review of this PR, on any branch, scratch file or comment.
(`work/splice/an-end-on-a-torus-past-a-shallow-crossing-…md`, a file on main,
cites reviewers of PR 9508; that is another PR.)

## VERDICT: NOT-MERGEABLE-AS-IS

Two demonstrated regressions against main, both on input inside the box:

1. A circle passing within about 1e-11 m of a torus's axis at a first-cut
   middle makes the walk read a wrong jet, classify a cell wrongly, and end in
   `RootFault::ImpossibleCount`. Main answers every such row correctly.
2. An arc whose start stands on a torus 3e-4 to 1e-2 m past a shallow
   crossing is answered with no meeting at the start. Main refuses those arcs.

Neither produced a wrong certified root count in my runs. The first is caught
only by the turn's parity; the second is a quiet "no meeting" in a class main
already has filed as P0.

Everything else I tried held: 36,000 battery judgements with no wrong count,
10 of 12 mutants caught, the bound derivations, the hosted run.

## Findings

### MAJOR 1. The torus arm divides by ρ with no guard near the axis; main's right answers become an invariant fault
`crates/geom-brep/src/conic_distance.rs`, `ConicDistance::step_jet` (line 372) and `walk` (line 517, `per_cell: None`).

The module doc (line 114) says a cell that may reach the spine is decided on
its value alone. That guard exists only on the sphere/wall arm (`PerCell`). On
a torus `step_jet` builds ρ′, ρ″, ρ‴ by dividing by ρ at the cell's middle, and
at ρ ≲ 1e-7 m the third derivative it returns is noise (often exactly `0.0`,
sometimes 1e3–1e14). `Taylor::of_values` takes magnitudes, so an under-read
|F‴| under-bounds both the clear test and the monotone test. The turn's parity
check then catches an odd loss as `ImpossibleCount`; an even loss would not be
caught. **Confidence: sure** on the wrong jet and on the regression; **unsure**
whether a wrong certified count is reachable (none in 20,400 aimed rows).

**DEMONSTRATED.**

Jet level, against a division-free polynomial jet of F
(`review_axis_jet`, appendix):

```
CARGO_TARGET_DIR=<dir> cargo nextest run -p geom-brep --lib review_axis_jet --no-capture
R 1   r 0.25   jit 1e-10: F''' read 0.0      true -3.35e-4
R 1   r 0.25   jit 1e-12: F''' read 1024.0
R 100 r 99.9   jit 1e-10: F''' read 0.0      true 9.45e5
R 100 r 99.9   jit 1e-11: F''' read 4.1e11
R 100 r 99.9   jit 1e-12: F''' read 2.8e14
R 10  r 9.9999 jit 1e-11: F''' read 2048     true 94.8
```
F and F′ are right; F″ is off by up to 1e-4 relative at ρ ≈ 1e-12.

Cell level (`review_axis_false_clear_search`, 3,000 tries, R = 1): 1,448 cells
with a 1 µm dip through the surface and the middle outside; on 754 the walk's
jet gives a larger clear margin than the true jet; on 26 it certifies the cell
clear by 2.7e-4 to 6.7e-3 m while the true jet's margin is negative. One line:

```
HIT 1680: a 1.6508599304658067 cz -0.40878714353072576 phi 0.7888528213269705 jit 1e-11 k 1 r 0.7904879219005372:
  dip -1.0e-6, clear on the walk's jet 3.94e-3 m, on the true jet -7.33e-3 m; F''' read 0e0 true -3.007e1;
  door: refused|E:Invariant("a root finder located a count of roots its residual cannot have")
```

Door level, base against head (`review_axis_aimed`, appendix: 10 of those rows
× 10 tube radii × ε ∈ {1e-6, 1e-8, 1e-9, 1e-12}, K = 10, judged by
`exact::truth`):

```
head  (1700ec43): TALLY {"answered|right": 267, "refused|INVARIANT": 133}
base  (59a50122): TALLY {"answered|right": 400}
```

Random near-axis rows on head (`review_axis_random`, 20,000 rows, six tori):
19,255 right, 739 typed refusals, 6 `ImpossibleCount`, 0 wrong.

This falsifies C1 as stated (a cell is classified on a bound that does not
hold) and C6's "0 of main's answers refused". A fix in the spirit of the
module doc: read the torus cell on its value alone (or on the polynomial form)
where `rho_lo` over the cell is small, as the sphere/wall arm does.

### MAJOR 2. An end on the torus past a shallow crossing: main's refusal becomes "no meeting"
`crates/geom-brep/src/curve_face/cross.rs`, `place_past` (line 1474) reading `carrier_distance::run_on`; rows in `curve_face/slack_end_rows.rs`.

`run_on` answers `false` both for "a point of the run is off the surface" and
for "not certified within `RUN_BUDGET`" (its own doc says so). On main the
walk's slack meter refused these arcs before the end rule was reached. On the
head the walk places the root, the run to the start runs out of budget, and
the arc is answered with zero meetings at a start that stands 4e-13 to 1.4e-11 m
off the surface at ε 1e-9. C5's end rule owes that end a meeting or a refusal.
The PR body reports the row (main refused, head answers) and argues that "C5
owes an end a meeting only by a decided run, so both answers are owed". That
reads an undecided run as a run decided off: at 3.16e-4 m the run is nowhere
more than 4.5e-13 m from the surface, and `run_on` gave up on its budget. The
class is filed on main as P0, and that row says C5 owes "a meeting, or a
refusal
(`work/splice/an-end-on-a-torus-past-a-shallow-crossing-reads-no-meeting-where-the-run-certificate-runs-out.md`);
this PR moves five more arcs of the PR's own fixture into it.
**Confidence: sure.**

**DEMONSTRATED** (`review_slack_end_c7`, appendix: the `near_villarceau`
fixture, R 100 / r 0.01, band (1e-9, 1e-8), arc starting `past` metres beyond
the crossing; "most on the run" is the exact |δ| over the run from the root):

```
base (59a50122)
past 1e-4:    |d| at start 1.414e-13; meetings 1 (at start 1) refused true
past 2.5e-4:  |d| at start 3.536e-13; meetings 0 (at start 0) refused true
past 2.9e-4 … 1e-2 (6 rows):          meetings 0 (at start 0) refused true

head (1700ec43)
past 1e-4, 2.5e-4, 2.9e-4:            meetings 2 (at start 1) refused false
past 3.16e-4: |d| at start 4.469e-13; meetings 1 (at start 0) refused false
past 5e-4:    |d| at start 7.072e-13; meetings 1 (at start 0) refused false
past 1e-3:    |d| at start 1.414e-12; meetings 1 (at start 0) refused false
past 3e-3:    |d| at start 4.243e-12; meetings 1 (at start 0) refused false
past 1e-2:    |d| at start 1.414e-11; meetings 1 (at start 0) refused false
```

Three arcs improve (refusal → the start's meeting). Five move from a refusal
to an answer that omits a meeting C5 owes. Until `run_on` is three-valued, the
walk should keep refusing where the run is not certified.

### MINOR 3. One of main's certified answers is refused on the sphere/wall arm
`conic_distance.rs`, `walk`, per-cell arm. Battery row `quadric|3182` (graze
family): wall r 0.01, circle a 2.1472e-2 standing 1e-7 m outside, origin
(−150, 80, 40), ε 1e-8 so the depth equals Kε. Base certifies `Miss` (truth:
0 roots); head answers `Unsettled::Tangency`. It is a band-edge row, and the
refusal is typed. It is 1 of 15,890, but the PR body's "0 refused" is literal.
**Confidence: sure** (executed, both sides).

### MINOR 4. What the unit row listed under "What goes" is still exported, with no production caller (SILENT)
`crates/geom-brep/src/lib.rs` lines 229–237: `conic_torus_implicit`,
`conic_torus_jet`, `conic_torus_residual`, `ring_floor` (and
`conic_torus_form` / `ConicTorusForm` inside the crate). After this PR only
tests call them, and they keep their `bare-rounding: re-pose` markers. The PR
body does not mention keeping them. **Confidence: likely** (grep over the
workspace and both demos; read, not compiled with them removed).

### MINOR 5. Module docs describe the machinery this PR removed
`curve_face/circle_torus.rs` lines ~23–106 ("The harmonics' noise, and the
jet", "The lever", "The root slack", `circle_torus_sub_root_slack`,
`conic_torus_implicit`); `curve_face/ellipse_torus.rs` lines ~20–45
(`conic_torus_jet`, `ellipse_torus_root_slack`, `RootSlack`, floor/ceiling
metering); `torus_method`'s doc ("the half-angle walk on the residual's
harmonics"); `conic_quadric_method`'s doc (`half_angle_roots_past` for the
ladder lane). And `conic_distance.rs` line 114 states the spine guard without
saying it does not hold on a torus (MAJOR 1). **Confidence: sure** (read).

### MINOR 6. Rows restated so that they can no longer fail on what their names say
- `ellipse_torus.rs:624` `a_root_the_band_cannot_place_is_not_certified` now
  accepts a certified answer; the name is stale.
- Several rows that pinned `Unsettled::Meter` now accept any `Ok(Err(_))`.
- `conic_quadric/in_band_sweep.rs:685`
  `the_near_gap_families_certify_by_their_stored_form` checks
  `|hypot(p.x, p.y) − 1| ≤ eps` with the kernel's own `f64` `eval`, which is
  nearly the walk's admission test; beyond the count it cannot fail.
- No row exercises `RootFault::UnchargedJet` (mutant M9 survived).
- No row passes a circle near a torus's axis (MAJOR 1 went unseen).
**Confidence: sure** on the first, second and fourth; **likely** on the third.

### MINOR 7. The battery claim in the PR body has no mechanical guard
C3/C6 rest on a battery that lives outside the tree. The pin row
`the_sixteen_value_sum_fits_under_the_admission_floor` can fail (M2 turned it
red) but covers four fixed poses. **Confidence: sure.**

### NOTE 8. Roots more than Kε off the surface on circles outside the box
Head, sphere/wall battery, "large" family (circle radius 7,000 to 1.5e6 m):
2 answers with a root 1.65e-11 and 3.03e-10 m off at ε 1e-12, and 7 between ε
and Kε. All are outside the ~1000 m box the admission floor is stated for.
**Confidence: sure** (executed).

### NOTE 9. `conic_oracle::settled` can fail spuriously at ε 1e-12 on large carriers
The oracle's root parameter, rounded to `f64`, reads 1.0–2.3e-12 m off on
carriers of radius 1500. 23 of my rows trip it with a correct answer.
**Confidence: sure.**

### NOTE 10. `degree = 2` drops the harmonics a stored circle's off-orthonormal frame adds
A frame an ulp off orthonormal gives harmonics 3–4 of relative size ~1e-16.
Far under the disclosed 1.8e-7 under-read. **Confidence: likely** (derived).

### NOTE 11. Mutant M5 (bisect on δ instead of `implicit_residual`) is equivalent
No row or battery count moved. The two spell the same sign; see Style Q2.

## Claims

| | Claim | Result |
|---|---|---|
| C1 | the walk is sound | **falsified** on the torus arm near the axis (MAJOR 1, executed); stands on my batteries otherwise (0 wrong of 36,000) |
| C2 | the fourth-derivative bound | stands. Derivation re-derived by hand; the PR's sampling row turned red under M7 and M8. My own dense sampling of |δ⁗| was not run |
| C3 | the 16-value `f64` sum | stands (read + M1, M2, M12 caught). The under-read is disclosed and the approved text allows it |
| C4 | clear / monotone | **falsified** with C1 on the torus arm; M3, M4, M6, M10 all caught |
| C5 | residual against δ, `certify::admit_stored` | stands (read only; the battery's roots sit within the band inside the box) |
| C6 | no decision of main's moves the wrong way | **falsified**: MAJOR 1 (133 of 400 aimed rows), MAJOR 2 (5 arcs), MINOR 3 (1 row). On the 36,000-judgement battery: 0 count changes, 3,481 newly answered |
| C7 | slack-end rows against the end rule | **falsified** (MAJOR 2, executed on base and head) |
| C8 | `LocalJet` / `UnchargedJet` | stands (read only). The guard is reachable only by misuse of the `pub` walk and has no test |
| C9 | what went is fully replaced | **falsified** in part: MINOR 4, MINOR 5 |
| C10 | standing rules | stands (read). No file of `geom` or `geom-core` is touched; the `cover-kind-match` rename is disclosed and filed |
| C11 | mutants | 12 planted, 10 red (below) |
| C12 | hosted run | stands (read step by step) and extended locally (below) |

## Spec deviations

- 16 `f64` values instead of an exact sum — reported in the PR body.
- `steps_the_quartic()` and the name `torus_walk` kept for the grep gate — reported, filed.
- Slack-end row 3: main's refusal becomes "no start meeting" — reported in the PR body, with a reading of C5 I dispute (MAJOR 2).
- `conic_torus_*` and `ring_floor` kept as public exports — **SILENT**.
- The spine guard absent on the torus arm against the module doc — **SILENT**.

## Style

Questions exercised: Q1, Q2, Q3, Q5, Q6, Q8. Q4 and Q7 gave nothing.

- **Q2 (one spelling).** δ's value is spelled three times in
  `conic_distance.rs` (`value` 255, `jets` 273, `step_value` 398), and again in
  `implicit_residual`'s torus arm. A hand `hypot` closure appears twice. The
  16-point transform is written in `ConicDistance::step_fourth` and again in
  `exact::Truth::step_fourth`.
- **Q3 (constants tied to their source).** `let n = 16u32` (line 415) and a
  test's `PI/16` are not tied to `SUBDIVISION_START`.
- **Q5 (no dummy values).** `fourth: distance.slope_hi()` (line 522) fills a
  field the per-cell arm never reads.
- **Q6 (claims with a guard).** MINOR 7.
- **Q8 (whole-file read).** `conic_distance.rs` read end to end; MINOR 5's doc
  line 114 came from it.
- **Q1 (prose).** No "verbatim / re-derived / mirror of" wording in touched
  files. Stale names and docs are MINOR 5 and 6.
- Long tail: a double-double type now exists in at least four places (the PR
  files a note for it).

## Rubric

- **Idiom and structure: 3.** The module is clear and the two arms are cleanly split; the value is spelled several times and dead exports stay.
- **Test quality: 3.** The rows caught 10 of 12 mutants; several were loosened until their names no longer hold, and the axis and misuse paths have none.
- **Doc and comment honesty: 2.** The spine-guard sentence is untrue for a torus, and two module docs describe removed code.

## What was executed, and what was only read

Executed (own target dirs, `Compiling geom-brep` confirmed in each):

- Head build; the 203 rows of the touched modules: 203 passed.
- **Battery**, base against head, judged by `exact::truth` (head's oracle
  copied onto base): 6,000 rows × ε {1e-8, 1e-9, 1e-12}, K = 10, per kind.
  - Torus: base 11,679 answered / 6,321 refused / 0 wrong; head 13,793 / 4,207 / 0. 2,114 newly answered, 0 newly refused, 0 count changes.
  - Sphere/wall: base 15,890 / 2,110 / 0; head 17,256 / 744 / 0. 1,367 newly answered, 1 newly refused, 0 count changes.
- Probes: `review_axis_jet`, `review_axis_false_clear_search` (3,000),
  `review_axis_aimed` (400, base and head), `review_axis_random` (20,000),
  `review_slack_end_c7` (8 arcs, base and head).
- **Mutants** (203 rows + 2,000-row battery × 3 ε each):

| | Mutant | Rows red | Battery wrong counts |
|---|---|---|---|
| M1 | M4 halved | 1 (`circle_torus::in_band_sweep::a_circle_grazing…`) | 0 |
| M2 | top harmonic dropped | 3 | 3 |
| M3 | per-metre ceiling taken from below | 11 | 576 |
| M4 | monotone test on `most_slope` | 53 | 1,381 |
| M5 | bisect on δ | **0 — survived** (equivalent) | 0 |
| M6 | value-only cell without `slope·half` | 12 | 105 |
| M7 | sphere/wall fourth × 0.25 | 1 (`the_fourth_bound_holds_against_the_series…`) | 0 |
| M8 | `rho_lo` read at the middle | 6 | 6 |
| M9 | `UnchargedJet` guard removed | **0 — survived** | 0 |
| M10 | F‴ zeroed in `step_jet` | 7 | 27 |
| M11 | `per_metre: None` | 2 | 0 |
| M12 | M4 zeroed | 3 | 3 |

- geom-brep, default profile, everything but `props::`, `ssi::`,
  `offset_fit::`, `patch_bound::`, `pair_section::` (unrelated slow rows I
  stopped): 2,519 + 390 passed, 0 failed.
- `sweep`: `germ_circle_torus` and `germ_torus_rods`: 11 of 12 passed
  (all of `germ_circle_torus`). The twelfth,
  `germ_torus_rods::random_rods_through_the_tube_never_answer_a_wrong_body`
  (a slow-set row the hosted gate did not run), was still running after
  1,740 s in a debug build when my worker was restarted. It is **not
  finished and not compared with base**; someone should run it.
- `cargo clippy --all-targets -- -D warnings` in `demos/tour` and
  `demos/wild`: clean.

Read only: the hosted run 50391393247 (gate ok; kernel job 3,005 passed at the
default ε and 2,885 at each of 1e-6 and 1e-12; slow set 139 passed; closure
14,017 passed at the default ε), `certify::admit_stored`, `curve_pair/pose.rs`,
C8, C10, the bound derivations.

Not run: `geom-core` (not seeded; one row known red on main), the closure
crates at ε 1e-6 and 1e-12, the interval job.

## Appendix: the probe file

Drop in as `crates/geom-brep/src/curve_face/review_probe.rs` with
`#[cfg(test)] mod review_probe;` in `curve_face.rs`. On the merge base, delete
`review_axis_jet` and `review_axis_false_clear_search` and copy the head's
`conic_oracle.rs` and `conic_oracle/exact.rs` over. Env: `REVIEW_N`,
`REVIEW_OUT`, `REVIEW_SEED`, `REVIEW_ROW`.

```rust
//! Reviewer's battery (PR 9591): doors against the exact oracle, one line per row.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::unwrap_used, clippy::panic, clippy::disallowed_methods, clippy::restriction)]
use core::f64::consts::{PI, TAU};
use std::fmt::Write as _;

use crate::curve_face::conic_oracle::{self, exact};
use crate::roots::Roots;
use geom_core::{Band, Point3, Vec3};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn u(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn pick<T: Copy>(&mut self, v: &[T]) -> T {
        v[(self.next() % v.len() as u64) as usize]
    }
    fn unit(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0));
            if v.norm() > 0.2 && v.norm() < 1.0 {
                return v.normalize();
            }
        }
    }
}

fn frame(c: Vec3<f64>, n: Vec3<f64>, u: Vec3<f64>) -> geom::Frame<f64> {
    let n = n.normalize();
    let u = (u - n * u.dot(n)).normalize();
    geom::Frame::new(Point3::new(c.x, c.y, c.z), n, u)
}

fn conic(c: Vec3<f64>, n: Vec3<f64>, u: Vec3<f64>, a: f64, b: f64) -> geom::Curve3<f64> {
    if a == b {
        geom::Curve3::Circle(geom::Circle::new(frame(c, n, u), geom_core::Size::fixture(a)))
    } else {
        geom::Curve3::Ellipse(geom::Ellipse::new(
            frame(c, n, u),
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b),
        ))
    }
}

fn perp_of(n: Vec3<f64>, rng: &mut Rng) -> Vec3<f64> {
    loop {
        let v = rng.unit();
        let p = v - n * v.dot(n) / n.dot(n);
        if p.norm() > 0.3 {
            return p.normalize();
        }
    }
}

pub(crate) struct Row {
    pub family: &'static str,
    pub carrier: geom::Curve3<f64>,
    pub surface: geom::Surface<f64>,
    pub arc: (f64, f64),
    pub note: String,
}

const RINGS: [(f64, f64); 9] = [
    (1.0, 0.25),
    (100.0, 0.01),
    (1.0, 0.9),
    (100.0, 99.9),
    (300.0, 299.99),
    (10.0, 9.9999),
    (5.0, 0.25),
    (300.0, 1.0),
    (495.0, 494.99),
];
const STAND: [f64; 7] = [1e-8, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2];
const TILT: [f64; 6] = [0.0, 1e-6, 1e-4, 1e-3, 1e-2, 0.1];

fn torus_at(o: Vec3<f64>, big: f64, r: f64) -> geom::Surface<f64> {
    conic_oracle::torus(Point3::new(o.x, o.y, o.z), Vec3::new(0.0, 0.0, 1.0), big, r, geom_core::Tol::witness())
}

fn origin(rng: &mut Rng) -> Vec3<f64> {
    match rng.next() % 3 {
        0 => Vec3::new(0.0, 0.0, 0.0),
        1 => Vec3::new(0.1, -0.2, 0.3),
        _ => Vec3::new(-150.0, 80.0, 40.0),
    }
}

fn eta(rng: &mut Rng) -> f64 {
    rng.pick(&[0.0, 0.0, 1e-6, 1e-3, 0.3])
}

/// The first-cut middle of piece `k` of a whole turn about `mid = 0`.
fn first_middle(k: u32) -> f64 {
    -PI + (PI / 8.0) * (f64::from(k) + 0.472_135_954_999_579_4 + 0.5)
}

pub(crate) fn torus_rows(seed: u64, n: usize) -> Vec<Row> {
    let mut rng = Rng(seed);
    let z = Vec3::new(0.0, 0.0, 1.0);
    let mut out = Vec::new();
    for i in 0..n {
        let (big, r) = rng.pick(&RINGS);
        let o = origin(&mut rng);
        let s = rng.pick(&STAND) * rng.pick(&[1.0, -1.0]);
        let tilt = rng.pick(&TILT);
        let e = eta(&mut rng);
        let surface = torus_at(o, big, r);
        let (family, c, nrm, a): (&'static str, Vec3<f64>, Vec3<f64>, f64) = match i % 7 {
            0 => {
                // winding round the tube
                let d = s.abs() * rng.r(0.0, 3.0);
                let c = Vec3::new(big + d * rng.r(-1.0, 1.0), 0.0, d * rng.r(-1.0, 1.0));
                ("wind", c, Vec3::new(0.0, 1.0, 0.0) + rng.unit() * tilt, r + s)
            }
            1 => {
                // along the tube
                let psi = rng.r(0.0, TAU);
                let c = Vec3::new(rng.r(-1.0, 1.0) * s.abs() * 3.0, rng.r(-1.0, 1.0) * tilt * 0.1, (r + s) * psi.sin());
                ("along", c, z + rng.unit() * tilt, big + (r + s) * psi.cos())
            }
            2 => {
                // Villarceau
                let th = (r / big).asin();
                let c = Vec3::new(0.0, r, 0.0);
                ("villarceau", c, Vec3::new(th.sin(), 0.0, th.cos()) + rng.unit() * tilt * 1e-2, big + s)
            }
            3 => {
                // generic
                let c = rng.unit() * (big * rng.r(0.0, 1.5));
                ("generic", c, rng.unit(), big * rng.r(0.05, 2.0))
            }
            4 => {
                // through the axis: the circle's centre at its radius (+ jitter) from the axis
                let a = big * rng.r(0.05, 1.2);
                let jit = rng.pick(&[0.0, 1e-12, 1e-11, 1e-10, 1e-9, 1e-8, 1e-7, 1e-6, 1e-4]);
                let c = Vec3::new(a + jit, 0.0, rng.r(-1.0, 1.0) * r * 0.5);
                // a plane holding the x direction
                let nrm = Vec3::new(0.0, rng.r(-1.0, 1.0), rng.r(-1.0, 1.0));
                let nrm = if nrm.norm() < 0.1 { Vec3::new(0.0, 1.0, 0.0) } else { nrm };
                ("axis", c, nrm, a)
            }
            5 => {
                // through the core circle
                let a = r * rng.r(0.3, 3.0);
                let jit = rng.pick(&[0.0, 1e-12, 1e-10, 1e-8, 1e-6, 1e-4]);
                let dir = Vec3::new(rng.r(-1.0, 1.0), 0.0, rng.r(-1.0, 1.0)).normalize();
                let c = Vec3::new(big, 0.0, 0.0) + dir * (a + jit);
                let nrm = dir.cross(rng.unit());
                let nrm = if nrm.norm() < 0.1 { dir.cross(Vec3::new(0.0, 1.0, 0.0)) } else { nrm };
                ("core", c, nrm, a)
            }
            _ => {
                // a circle hugging the tube obliquely: tangent-ish to the torus at a random point
                let (phi, psi) = (rng.r(0.0, TAU), rng.r(0.0, TAU));
                let radial = Vec3::new(phi.cos(), phi.sin(), 0.0);
                let nout = radial * psi.cos() + z * psi.sin();
                let p = radial * big + nout * (r + s);
                let t = perp_of(nout, &mut rng);
                let a = big * rng.r(0.05, 1.5);
                // circle through p, tangent t, centre along a direction square to t
                let side = (nout * rng.r(-1.0, 1.0) + nout.cross(t) * rng.r(-1.0, 1.0)).normalize();
                ("hug", p + side * a, t.cross(side), a)
            }
        };
        let u = if family == "axis" || family == "core" {
            // aim the near-spine point at a first-cut middle half the time
            let toward = if family == "axis" { Vec3::new(-1.0, 0.0, 0.0) } else { (Vec3::new(big, 0.0, 0.0) - c).normalize() };
            let nn = nrm.normalize();
            let toward = (toward - nn * toward.dot(nn)).normalize();
            let m = if rng.u() < 0.6 { first_middle((rng.next() % 16) as u32) } else { rng.r(-PI, PI) };
            // u such that u cos m + v sin m = toward, v = n × u
            let w = nn.cross(toward);
            toward * m.cos() - w * m.sin()
        } else {
            perp_of(nrm, &mut rng)
        };
        let a = if a <= 1e-4 { a.abs() + 1e-4 } else { a };
        let b = a * (1.0 - e);
        let carrier = conic(o + c, nrm, u, a, b);
        let arc = if i % 5 == 4 {
            let t0 = rng.r(-PI, PI);
            (t0, t0 + rng.r(0.2, 5.0))
        } else {
            (-PI, PI)
        };
        out.push(Row {
            family,
            carrier,
            surface,
            arc,
            note: format!("R{big} r{r} s{s:e} tilt{tilt:e} eta{e:e} o{} a{a:.4e}", o.x),
        });
    }
    out
}

pub(crate) fn quadric_rows(seed: u64, n: usize) -> Vec<Row> {
    let mut rng = Rng(seed);
    let mut out = Vec::new();
    for i in 0..n {
        let o = origin(&mut rng);
        let r = rng.pick(&[0.5, 1.0, 2.0, 30.0, 700.0, 1500.0, 0.01]);
        let s = rng.pick(&STAND) * rng.pick(&[1.0, -1.0]);
        let tilt = rng.pick(&TILT);
        let e = rng.pick(&[0.0, 1e-6, 1e-3, 0.3, 0.7]);
        let wall = i % 2 == 0;
        let axis = Vec3::new(0.0, 0.0, 1.0);
        let surface = if wall {
            geom::Surface::Cylinder {
                frame: geom::Frame::new(Point3::new(o.x, o.y, o.z), axis, Vec3::new(1.0, 0.0, 0.0)),
                radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
            }
        } else {
            geom::Surface::Sphere {
                frame: geom::Frame::new(Point3::new(o.x, o.y, o.z), axis, Vec3::new(1.0, 0.0, 0.0)),
                radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
            }
        };
        let (family, c, nrm, a): (&'static str, Vec3<f64>, Vec3<f64>, f64) = match (i / 2) % 5 {
            0 => {
                let c = rng.unit() * (r * rng.r(0.0, 1.5));
                ("generic", c, rng.unit(), r * rng.r(0.05, 2.0))
            }
            1 => {
                // grazing from outside/inside: a conic tangent-ish at a point of the surface
                let nout = if wall {
                    let phi = rng.r(0.0, TAU);
                    Vec3::new(phi.cos(), phi.sin(), 0.0)
                } else {
                    rng.unit()
                };
                let h = if wall { axis * rng.r(-1.0, 1.0) } else { Vec3::new(0.0, 0.0, 0.0) };
                let p = nout * (r + s) + h;
                let t = perp_of(nout, &mut rng);
                let a = r * rng.r(0.05, 3.0);
                let side = (nout * rng.r(-1.0, 1.0) + nout.cross(t) * rng.r(-1.0, 1.0) * tilt.max(1e-3)).normalize();
                ("graze", p + side * a, t.cross(side), a)
            }
            2 => {
                // through the spine (the centre or the axis)
                let a = r * rng.r(0.3, 3.0);
                let jit = rng.pick(&[0.0, 1e-12, 1e-10, 1e-8, 1e-6, 1e-4]);
                let c = Vec3::new(a + jit, 0.0, 0.0);
                let nrm = Vec3::new(0.0, rng.r(-1.0, 1.0), rng.r(-1.0, 1.0));
                let nrm = if nrm.norm() < 0.1 { Vec3::new(0.0, 1.0, 0.0) } else { nrm };
                ("spine", c, nrm, a)
            }
            3 => {
                // nearly coaxial / concentric, hugging
                let c = Vec3::new(rng.r(-1.0, 1.0) * s.abs() * 3.0, rng.r(-1.0, 1.0) * s.abs(), rng.r(-1.0, 1.0));
                ("hug", c, axis + rng.unit() * tilt, r + s)
            }
            _ => {
                // large conic far away brushing the surface
                let a = r * rng.pick(&[10.0, 100.0, 1000.0]);
                let nout = if wall { Vec3::new(1.0, 0.0, 0.0) } else { rng.unit() };
                let p = nout * (r + s);
                let t = perp_of(nout, &mut rng);
                ("large", p + nout * a, t.cross(nout), a)
            }
        };
        let u = if family == "spine" {
            let nn = nrm.normalize();
            let toward = Vec3::new(-1.0, 0.0, 0.0);
            let toward = (toward - nn * toward.dot(nn)).normalize();
            let m = if rng.u() < 0.6 { first_middle((rng.next() % 16) as u32) } else { rng.r(-PI, PI) };
            let w = nn.cross(toward);
            toward * m.cos() - w * m.sin()
        } else {
            perp_of(nrm, &mut rng)
        };
        let a = if a <= 1e-4 { a.abs() + 1e-4 } else { a };
        let carrier = conic(o + c, nrm, u, a, a * (1.0 - e));
        let arc = if i % 5 == 4 {
            let t0 = rng.r(-PI, PI);
            (t0, t0 + rng.r(0.2, 5.0))
        } else {
            (-PI, PI)
        };
        out.push(Row {
            family,
            carrier,
            surface,
            arc,
            note: format!("{} r{r} s{s:e} tilt{tilt:e} eta{e:e} o{} a{a:.4e}", if wall { "wall" } else { "sphere" }, o.x),
        });
    }
    out
}

/// The door's answer: `Ok(Some(roots))` certified (empty a miss), `Ok(None)` on, `Err` a refusal.
pub(crate) fn door(row: &Row, band: Band) -> Result<Option<Vec<f64>>, String> {
    let (t0, t1) = row.arc;
    let shape = |r: Result<crate::curve_face::circle_roots::CircleRoots<f64>, crate::roots::Unsettled>| match r {
        Ok(Roots::Certified(found)) => Ok(Some(found.roots().to_vec())),
        Ok(Roots::Miss) => Ok(Some(Vec::new())),
        Ok(Roots::On(_)) => Ok(None),
        Err(why) => Err(format!("U:{why:?}")),
    };
    match (&row.carrier, &row.surface) {
        (geom::Curve3::Circle(..), geom::Surface::Torus { .. }) => {
            match crate::curve_face::circle_torus::circle_torus_roots(&row.carrier, t0, t1, &row.surface, band) {
                Ok(r) => shape(r),
                Err(e) => Err(format!("E:{}", short(&format!("{e:?}")))),
            }
        }
        (geom::Curve3::Ellipse(..), geom::Surface::Torus { .. }) => {
            match crate::curve_face::ellipse_torus::ellipse_torus_roots(&row.carrier, t0, t1, &row.surface, band) {
                Ok(r) => shape(r),
                Err(e) => Err(format!("E:{}", short(&format!("{e:?}")))),
            }
        }
        _ => match crate::curve_face::conic_quadric::conic_quadric_roots(&row.carrier, t0, t1, &row.surface, band) {
            Ok(r) => shape(r),
            Err(e) => Err(format!("E:{}", short(&format!("{e:?}")))),
        },
    }
}

fn short(s: &str) -> String {
    let s: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    if s.contains("Invariant") { s.chars().take(160).collect() } else { s.chars().take(48).collect() }
}

/// One line: verdict class and the judgement against the exact oracle.
pub(crate) fn judge(row: &Row, eps: f64) -> String {
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| door(row, band)));
    let got = match got {
        Ok(g) => g,
        Err(_) => return "PANIC".to_string(),
    };
    match got {
        Err(why) => format!("refused|{why}"),
        Ok(None) => "on".to_string(),
        Ok(Some(found)) => {
            let truth = exact::truth(&row.carrier, &row.surface);
            let whole = row.arc == (-PI, PI);
            let all = found.clone();
            let (found, want): (Vec<f64>, Vec<f64>) = if whole {
                (found, truth.roots.clone())
            } else {
                (
                    found.into_iter().filter(|&t| conic_oracle::on_arc(row.arc, t)).collect(),
                    truth.roots.iter().copied().filter(|&t| conic_oracle::on_arc(row.arc, t)).collect(),
                )
            };
            let off_all = all.iter().map(|&t| truth.distance_at(t).abs()).fold(0.0, f64::max);
            let turn = row.arc;
            let off = found.iter().map(|&t| truth.distance_at(t).abs()).fold(0.0, f64::max);
            let settled = conic_oracle::settled(&found, &truth, turn, eps);
            let off = off.max(off_all);
            let class = if found.len() != want.len() {
                // an arc's end rule may owe an end meeting: only a whole turn's count is judged strictly
                if whole { "WRONGCOUNT" } else { "WRONGCOUNT-arc" }
            } else if off > 10.0 * eps {
                "WRONGOFF"
            } else if settled.is_err() {
                "unsettled-std"
            } else {
                "right"
            };
            let mut s = format!("answered|{class}|got{}|want{}|off{off:.2e}|depth{:.2e}", found.len(), want.len(), truth.residual_depth);
            if class != "right" {
                let _ = write!(s, "|{:?}|{found:?}|{want:?}", settled.err());
            }
            s
        }
    }
}

fn run(name: &str, rows: Vec<Row>) {
    let path = std::env::var("REVIEW_OUT").unwrap_or_else(|_| "/home/user/review-scratch/out".to_string());
    let mut text = String::new();
    for (i, row) in rows.iter().enumerate() {
        for eps in [1e-8, 1e-9, 1e-12] {
            let _ = writeln!(text, "{name}|{i}|{}|{eps:e}|{}|{}", row.family, judge(row, eps), row.note);
        }
    }
    std::fs::write(format!("{path}-{name}.txt"), text).unwrap();
}

fn count() -> usize {
    std::env::var("REVIEW_N").ok().and_then(|s| s.parse().ok()).unwrap_or(700)
}

#[test]
fn review_battery_torus() {
    run("torus", torus_rows(0xC0FFEE, count()));
}

#[test]
fn review_battery_quadric() {
    run("quadric", quadric_rows(0xBEEF, count()));
}

#[test]
fn review_debug_row() {
    let which = std::env::var("REVIEW_ROW").unwrap();
    let mut it = which.split(':');
    let (kind, i) = (it.next().unwrap(), it.next().unwrap().parse::<usize>().unwrap());
    let rows = if kind == "torus" { torus_rows(0xC0FFEE, count()) } else { quadric_rows(0xBEEF, count()) };
    let row = &rows[i];
    let truth = exact::truth(&row.carrier, &row.surface);
    eprintln!("arc {:?} note {} family {}", row.arc, row.note, row.family);
    eprintln!("carrier {:?}", row.carrier);
    eprintln!("truth roots {:?} depth {:e}", truth.roots, truth.residual_depth);
    // a dense sign scan of the true distance
    let n = 400_000;
    let mut changes = Vec::new();
    let mut prev = truth.distance_at(0.0);
    for k in 1..=n {
        let t = TAU * f64::from(k) / f64::from(n);
        let d = truth.distance_at(t);
        if (d < 0.0) != (prev < 0.0) {
            changes.push(t);
        }
        prev = d;
    }
    eprintln!("scan sign changes {changes:?}");
    for eps in [1e-8, 1e-9, 1e-12] {
        eprintln!("{eps:e}: {:?}", door(row, Band::new(eps, 10.0 * eps).unwrap()));
    }
}

/// The torus quartic's jet along the conic from the division-free polynomial form.
fn poly_jet(conic: &dyn geom::Conic<f64>, o: Point3<f64>, big: f64, r: f64, t: f64) -> [f64; 4] {
    let z = Vec3::new(0.0, 0.0, 1.0);
    let q0 = conic.point_at(t) - o;
    let q1 = conic.derivative_at(t);
    let q2 = conic.second_derivative_at(t);
    let q3 = q1 * -1.0;
    let s = [q0.dot(q0), 2.0 * q0.dot(q1), 2.0 * (q1.dot(q1) + q0.dot(q2)), 2.0 * (3.0 * q1.dot(q2) + q0.dot(q3))];
    let h = [q0.dot(z), q1.dot(z), q2.dot(z), q3.dot(z)];
    let hh = [h[0] * h[0], 2.0 * h[0] * h[1], 2.0 * (h[1] * h[1] + h[0] * h[2]), 2.0 * (3.0 * h[1] * h[2] + h[0] * h[3])];
    let w: [f64; 4] = core::array::from_fn(|k| s[k] - hh[k]);
    let k = big * big - r * r;
    let a = s[0] + k;
    let f4 = 4.0 * big * big;
    [
        a * a - f4 * w[0],
        2.0 * a * s[1] - f4 * w[1],
        2.0 * s[1] * s[1] + 2.0 * a * s[2] - f4 * w[2],
        6.0 * s[1] * s[2] + 2.0 * a * s[3] - f4 * w[3],
    ]
}

#[test]
fn review_axis_jet() {
    use crate::conic_distance::{ConicDistance, Surface};
    let z = Vec3::new(0.0, 0.0, 1.0);
    for (big, r) in [(1.0, 0.25), (100.0, 99.9), (10.0, 9.9999)] {
        let o = Point3::new(0.0, 0.0, 0.0);
        let line = geom::Line { origin: o, dir: geom::stated_direction(z) };
        for jit in [1e-2, 1e-4, 1e-6, 1e-7, 1e-8, 1e-9, 1e-10, 1e-11, 1e-12, 0.0] {
            let a = 0.37 * big;
            // a circle in a tilted plane holding x, passing `jit` from the axis at θ = π
            let carrier = conic(Vec3::new(a + jit, 0.0, 0.013 * r), Vec3::new(0.0, 0.6, 0.8), Vec3::new(1.0, 0.0, 0.0), a, a);
            let c = carrier.conic().unwrap();
            let d = ConicDistance::new(&c, Surface::Torus(line, big, r));
            let mut worst = [0.0f64; 4];
            for dt in [0.0, 1e-9, -3e-8, 1e-6] {
                let t = PI + dt;
                let got = d.step_jet(t);
                let want = poly_jet(&c, o, big, r, t);
                for k in 0..4 {
                    let scale = want[k].abs().max(1e-300);
                    let e = ((got[k] - want[k]) / scale).abs();
                    worst[k] = if e.is_nan() { f64::INFINITY } else { worst[k].max(e) };
                }
            }
            eprintln!("R{big} r{r} jit {jit:e}: relative error of F,F',F'',F''' {:.2e} {:.2e} {:.2e} {:.2e}  jet at π {:?} want {:?}", worst[0], worst[1], worst[2], worst[3], d.step_jet(PI), poly_jet(&c, o, big, r, PI));
        }
    }
}

#[test]
fn review_slack_end_c7() {
    use crate::curve_pair::{Span, SpanEnd};
    let surface = geom::Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(100.0, 0.01, geom_core::Tol::witness()),
    };
    let tilt = (0.01f64 / 100.0).asin();
    let n = Vec3::new(tilt.sin(), 0.0, tilt.cos()).normalize();
    let fr = geom::Frame::new(Point3::new(0.0, 0.01, 0.0), n, n.orthonormal_basis().0);
    let carrier = geom::Curve3::Ellipse(geom::Ellipse::new(fr, geom_core::Size::fixture(100.0 + 1e-7), geom_core::Size::fixture(100.0 - 1e-7)));
    let truth = exact::truth(&carrier, &surface);
    eprintln!("roots {:?}", truth.roots);
    let root = truth.roots.iter().copied().min_by(|a, b| (a - core::f64::consts::FRAC_PI_2).abs().total_cmp(&(b - core::f64::consts::FRAC_PI_2).abs())).unwrap();
    let speed = carrier.conic().unwrap().speed_hi();
    let band = Band::new(1e-9, 1e-8).unwrap();
    for past in [1e-4, 2.5e-4, 2.9e-4, 3.16e-4, 5e-4, 1e-3, 3e-3, 1e-2] {
        let t0 = root + past / speed;
        let most = (0..=64).map(|k| truth.distance_at(root + (t0 - root) * f64::from(k) / 64.0).abs()).fold(0.0, f64::max);
        let got = crate::curve_face::cross(&Span::new(&carrier, (t0, t0 + 2.0)), &surface, band);
        let (meet, refused) = match &got {
            Ok(f) => (f.meetings.len(), false),
            Err(r) => (r.found.len(), true),
        };
        let at_start = match &got {
            Ok(f) => f.meetings.iter().filter(|m| m.on_span.end() == Some(SpanEnd::Start)).count(),
            Err(r) => r.found.iter().filter(|m| m.on_span.end() == Some(SpanEnd::Start)).count(),
        };
        let on_arc: Vec<f64> = truth.roots.iter().copied().filter(|&t| conic_oracle::on_arc((t0, t0 + 2.0), t)).collect();
        eprintln!("past {past:e}: |d| at start {:.3e}, most on the run {most:.3e}; meetings {meet} (at start {at_start}) refused {refused}; true roots on arc {}", truth.distance_at(t0).abs(), on_arc.len());
    }
}

/// Directed search: a first-cut cell whose middle stands on the torus's axis, read clear on the
/// walk's own jet while the true distance dips through zero inside it.
#[test]
fn review_axis_false_clear_search() {
    use crate::conic_distance::{ConicDistance, Surface};
    let z = Vec3::new(0.0, 0.0, 1.0);
    let o = Point3::new(0.0, 0.0, 0.0);
    let line = geom::Line { origin: o, dir: geom::stated_direction(z) };
    let w = PI / 16.0;
    let eps = 1e-9;
    let mut rng = Rng(std::env::var("REVIEW_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(7));
    let tries: usize = std::env::var("REVIEW_N").ok().and_then(|s| s.parse().ok()).unwrap_or(20000);
    let (mut hits, mut under, mut seen) = (0, 0, 0);
    let mut best = f64::NEG_INFINITY;
    for i in 0..tries {
        let big = 1.0;
        let a = rng.r(0.4, 3.0);
        let cz = rng.r(-1.5, 1.5);
        let phi = rng.r(0.0, PI);
        let jit = rng.pick(&[1e-9, 3e-10, 1e-10, 3e-11, 1e-11, 1e-12]);
        let k = (rng.next() % 16) as u32;
        let m = first_middle(k);
        let nrm = Vec3::new(0.0, phi.cos(), phi.sin());
        let toward = Vec3::new(-1.0, 0.0, 0.0);
        let u = toward * m.cos() - nrm.cross(toward) * m.sin();
        let carrier = conic(Vec3::new(a + jit, 0.0, cz), nrm, u, a, a);
        let c = carrier.conic().unwrap();
        // the least true distance over the cell, as a function of the tube's radius
        let cell_min = |r: f64| -> (f64, f64) {
            let surface = torus_at(Vec3::new(0.0, 0.0, 0.0), big, r);
            let truth = exact::truth(&carrier, &surface);
            let mut lo = f64::INFINITY;
            for j in 0..=400 {
                let t = m - w + 2.0 * w * f64::from(j) / 400.0;
                lo = lo.min(truth.distance_at(t));
            }
            (lo, truth.distance_at(m))
        };
        // bisect r in (0.05, 0.98) for a dip of a micrometre
        let (mut r0, mut r1) = (0.05, 0.98);
        if cell_min(r0).0 < -1e-6 || cell_min(r1).0 > -1e-6 {
            continue;
        }
        for _ in 0..50 {
            let rm = 0.5 * (r0 + r1);
            if cell_min(rm).0 > -1e-6 { r0 = rm } else { r1 = rm }
        }
        let r = r1;
        let (dip, at_m) = cell_min(r);
        if at_m <= 0.0 {
            continue;
        }
        seen += 1;
        let d = ConicDistance::new(&c, Surface::Torus(line, big, r));
        let got = d.step_jet(m);
        let want = poly_jet(&c, o, big, r, m);
        let m4 = d.step_fourth(2);
        let pm = d.step_per_metre((big, r), m, w);
        let bound = |j: [f64; 4]| (j[0].abs() - j[1].abs() * w - j[2].abs() * w * w / 2.0 - j[3].abs() * w.powi(3) / 6.0 - m4 * w.powi(4) / 24.0) / pm;
        let (cg, ct) = (bound(got), bound(want));
        if cg > ct + 1e-12 { under += 1; }
        best = best.max(cg);
        if cg > 10.0 * eps {
            hits += 1;
            let surface = torus_at(Vec3::new(0.0, 0.0, 0.0), big, r);
            let row = Row { family: "aimed", carrier: carrier.clone(), surface, arc: (-PI, PI), note: String::new() };
            eprintln!("HIT {i}: a {a} cz {cz} phi {phi} jit {jit:e} k {k} r {r}: dip {dip:e}, clear on the walk's jet {cg:e} m, on the true jet {ct:e} m; F''' read {:e} true {:e}; door: {}", got[3], want[3], judge(&row, eps));
        }
    }
    eprintln!("searched {tries}, cells with a micrometre dip and the middle outside: {seen}; the walk's bound above the true jet's: {under}; clear past Kε: {hits}; best clear margin {best:e}");
}

/// The aimed near-axis rows the false-clear search found, through the door.
#[test]
fn review_axis_aimed() {
    const HITS: [(f64, f64, f64, f64, u32, f64); 10] = [
        (1.6508599304658067, -0.40878714353072576, 0.7888528213269705, 1e-11, 1, 0.7904879219005372),
        (1.4388470880592537, 0.6813013139896009, 1.9862271856026752, 1e-11, 2, 0.9342058889908382),
        (0.584488639191596, -0.14488007495309296, 2.597537357800134, 1e-12, 13, 0.9411101125279691),
        (0.9116207541657039, 0.34885530267023745, 1.183988349508811, 1e-12, 8, 0.8806555179393223),
        (0.9086521932651197, -0.25662491756621586, 2.4275633796857736, 1e-11, 6, 0.891086834196746),
        (1.1276481953121351, 0.547999593086498, 2.2609287488478844, 1e-12, 8, 0.9239120017674076),
        (1.2679314602040486, -0.6183092727607601, 0.9540661333906363, 1e-12, 6, 0.9277166977475353),
        (2.6052115588911504, 0.7771526025799855, 2.1342338894963504, 1e-11, 2, 0.7600533157753531),
        (1.3097656501189006, -0.44024256849037813, 1.068542659714053, 1e-11, 14, 0.8370678059565929),
        (1.113643145683689, 0.4020173524853905, 0.7893237067523048, 1e-12, 2, 0.8802457595518354),
    ];
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for (i, &(a, cz, phi, jit, k, r)) in HITS.iter().enumerate() {
        let m = first_middle(k);
        let nrm = Vec3::new(0.0, phi.cos(), phi.sin());
        let toward = Vec3::new(-1.0, 0.0, 0.0);
        let u = toward * m.cos() - nrm.cross(toward) * m.sin();
        let carrier = conic(Vec3::new(a + jit, 0.0, cz), nrm, u, a, a);
        for dr in [-3e-6, -1e-6, -3e-7, 0.0, 3e-7, 1e-6, 3e-6, 1e-5, 1e-4, 1e-3] {
            let surface = torus_at(Vec3::new(0.0, 0.0, 0.0), 1.0, r + dr);
            let row = Row { family: "aimed", carrier: carrier.clone(), surface, arc: (-PI, PI), note: String::new() };
            for eps in [1e-6, 1e-8, 1e-9, 1e-12] {
                let out = judge(&row, eps);
                let key: String = out.split('|').take(2).collect::<Vec<_>>().join("|");
                let key = if key.contains("Invariant") { "refused|INVARIANT".to_string() } else { short(&key) };
                *tally.entry(key.clone()).or_default() += 1;
                if out.contains("WRONG") || out.contains("Invariant") {
                    eprintln!("row {i} dr {dr:e} eps {eps:e}: {}", short(&out));
                }
            }
        }
    }
    eprintln!("TALLY {tally:?}");
}

/// Random circles passing within `jit` of the torus's axis at a first-cut middle.
#[test]
fn review_axis_random() {
    let mut rng = Rng(std::env::var("REVIEW_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(11));
    let tries: usize = std::env::var("REVIEW_N").ok().and_then(|s| s.parse().ok()).unwrap_or(4000);
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for i in 0..tries {
        let (big, r) = rng.pick(&[(1.0, 0.25), (1.0, 0.9), (10.0, 9.0), (100.0, 99.0), (3.0, 0.5), (50.0, 49.9)]);
        let a = big * rng.r(0.3, 3.0);
        let cz = big * rng.r(-1.2, 1.2);
        let phi = rng.r(0.0, PI);
        let jit = rng.pick(&[1e-8, 1e-9, 1e-10, 1e-11, 1e-12, 0.0]);
        let k = (rng.next() % 16) as u32;
        let m = first_middle(k);
        let nrm = Vec3::new(0.0, phi.cos(), phi.sin());
        let toward = Vec3::new(-1.0, 0.0, 0.0);
        let u = toward * m.cos() - nrm.cross(toward) * m.sin();
        let carrier = conic(Vec3::new(a + jit, 0.0, cz), nrm, u, a, a);
        let surface = torus_at(Vec3::new(0.0, 0.0, 0.0), big, r);
        let row = Row { family: "aimed", carrier, surface, arc: (-PI, PI), note: String::new() };
        let eps = rng.pick(&[1e-6, 1e-9, 1e-12]);
        let out = judge(&row, eps);
        let key: String = out.split('|').take(2).collect::<Vec<_>>().join("|");
        let key = if key.contains("Invariant") { "refused|INVARIANT".to_string() } else if key.starts_with("refused") { "refused".to_string() } else { short(&key) };
        if out.contains("WRONG") {
            eprintln!("WRONG {i}: R {big} r {r} a {a} cz {cz} phi {phi} jit {jit:e} k {k} eps {eps:e}: {}", short(&out));
        }
        *tally.entry(key).or_default() += 1;
    }
    eprintln!("TALLY {tally:?}");
}
```
