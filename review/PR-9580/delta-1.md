# PR 9580, delta read 1: the fix pass on `738dd97d0c`

Head read: `738dd97d0c4e7fcdc1950ea8da29652b2f33346d`
(`oneround/ev-admission-floor-wip`). Brief: `briefs/admission-floor-delta-1.md`.
First report: `review/PR-9580/report.md` on this branch (`2c580e77c1`).
The other reader's first report was read; their delta report was not.

## VERDICT

**APPROVE-WITH-FIXES.**

The fix pass answers the first review. The family rows call the sites'
formulas, the door asks one predicate after the box at every door that
admits a body, its rows hold the lane's mutants and most of mine, the
refusal reads as a limit of the kernel, and every first finding is
fixed, filed or answered with a reason that holds.

One thing stands between this head and a merge, and it is claim 7:
**a slightly tapered round body cut by a plane through its axis builds
on main and is refused here**, at 1e-9 and at the least ε, through the
ruling the kernel itself mints at the cone's apex (MAJOR 1). `COUNT.md`
and the PR body do not list it, and the body's two sentences on cones
("read exactly as main reads it today", "the slightly tapered tank keeps
building") do not hold for it. I sent this to the dispatching session
twice before this report, as asked. It has two ways out, and only one of
them touches Ev: hold that ruling at a point of the section, as the
importer now does (then nothing is refused that main builds, and the
count stands); or keep the code and add the body to the count and to the
body's cost.

Counts: **1 MAJOR** (DEMONSTRATED), **4 MINOR** (3 DEMONSTRATED,
1 BY-INSPECTION), **4 NOTE**. Style: 7 items.

## Claims

| # | claim | read |
|---|---|---|
| 1 | no reading between two admitted carriers passes the budget; the draws reach what the door admits | **holds**, with MINOR 3: at the default ε the draws' radii stop at 1 km of a 731 km box. Scaled to the box by my probe, every family stays under 32 (worst 21.52 u·D). sure |
| 2 | the family rows call the sites' formulas; a planted fault turns its row red | **half holds.** The rows call the sites (read). A fault in `critical_gaps` and in `generator_stand_off` is red; one in topo's `reach_reading` and one in profile's `circle_foot_miss` leave their rows green (MINOR 2). sure |
| 3 | the door is pinned; the 23 mutants (26 in the script) are red; the first reviews' survivors are among them | **holds for the lane's list** (not re-run whole: I ran nine of my own), and every survivor of my first review is in `mutants4.py` (D2a/b, R2, S1, S3, S4, O1; S2 is now red by the lane's table). **Two new survivors**: the reach read without `z`, and at 1e-9 the gate asking no face at rest (MINOR 1). sure |
| 4 | every door that admits a body asks the extent, after the box, with one predicate | **holds.** BY-INSPECTION: `stored_past_reach` is the one reader of `stored_extent`; its callers are `certify::in_the_box` (after `edge_in_box`), `in_session_box` and `in_session_box_at` (after the cover and `past_its_carriers`), and those two are every caller of the gate, the move and the isometry's image (`finish.rs:2382`, `:2399`, `validate.rs:7601`, `:7768`, `:13062`). sure |
| 5 | the refusal's words say what is so, and its recourse is what `[tolerance.recourse]` allows | **holds** for a carrier the user drew. Not for the ruling of MAJOR 1, where the words send the user to move a piece that is at the origin and shorten radii it does not have (Style 1). likely |
| 6 | the importer holds a ruling at its point's foot, and no line's points move beyond rounding | **holds.** BY-INSPECTION: the cylinder's and the cone's new origin is `p` less its residual along the surface normal, on the same ruling on either nappe (I worked the mirror nappe's signs through). The round-trip row allows one seam origin to move by 1e-15 m. Not mutated (Style 4). likely |
| 7 | `COUNT.md` leaves out no body someone would draw naturally that main builds and this refuses | **does not hold**: MAJOR 1. sure |
| 8 | no row that ran at 1e-12 stands down now | **holds** on what I read: my sweep of the tree for ε compared, matched or spelled as 1e-12 finds only explicit bands, the filed `tier_gate` rows, k-lint's archived eras and prose. The stand-downs keyed to the least ε that I opened (8 of 25 hits) are main's own, re-keyed, or new rows of this unit that say why. likely |

## Each first finding

| first finding | state |
|---|---|
| MAJOR 1, the family rows read hand copies | **fixed.** `geom-brep`, `profile` and `topo` each hold `admission_family_rows.rs` calling the site's generic function at both scalars through `test_utils::admission`; `each_site_reads_its_exact_pose` pins four of the formulas. What is left is MINOR 2 |
| MAJOR 2, the door admits carriers whose readings pass the floor | **fixed**, by the rule Ev approved on 2026-12-22: the scaled box bounds centre plus radii, so two admitted carriers read at most its diagonal, and the draws are taken from the door's own predicate. The lane's X1 (the old door) is red on the family row |
| MAJOR 3, the refusal advised loosening ε | **fixed.** `STORED_REACH_RECOURSE` moves the geometry first and names a looser tolerance "as a last resort; this refusal may indicate a kernel bug worth reporting"; both errors class as `Refusal::Limit`; the lane's K1–K3 pin it (its table; not re-run) |
| MAJOR 4, the count understated the frusta (N1) | **moot, then reopened.** A cone's apex is no longer asked, so the four frusta of my first report build whole (probe below). The same class comes back through a cut: MAJOR 1 |
| MAJOR 5, the door under-pinned | **fixed** for every survivor I named. New: MINOR 1 |
| MINOR 6, edges not asked under a motion or at rest | **fixed.** `faces_past_reach` asks each certified edge, where the motion places it; I4a, I4b, R2 pin it |
| MINOR 7, the door reads the reach of the band it is handed | **filed**: `work/oneround/the-reach-door-reads-the-reach-of-the-band-it-is-handed.md` |
| MINOR 8, non-finite and undecided lengths admit | **fixed / not taken, and the reason holds.** A straddling enclosure is refused (N2); a non-finite extent is left to check 1 and to the cover, which name it (N1 shows the door taking it would rob check 1) |
| MINOR 9, `Approx` and splines list nothing | **filed**: `work/oneround/splines-and-approx-surfaces-list-no-stored-lengths.md` |
| MINOR 10, the kink row's defect arm was a substring | **fixed.** `revolve_axis_gaps.rs:694` excludes `PastRoundingReach` and matches the filed defect's whole sentence |
| MINOR 11, ordinary frusta stop as a kernel defect at the least ε | **not this unit's.** Main refuses them the same way (my probe on `d110898afe`: r = 10 m, 0.1 mm over 10 m, `ChartResidual` 1.16e-10 at 1.37e-12 on both trees). The tank row pins it and says so |
| NOTE 12, "main's reach 6.9× longer" | **fixed** (BODY §1: the reach halved, the floor grew 6.93×) |
| NOTE 13, the mate value's and the spline foot's reach halved, unnamed | **fixed** (BODY, "Docs": four readers named, the half-turn fillet among them) |
| NOTE 14, 22 offer rows stand down at the least ε | **answered.** BODY's table says per site what still holds; `the_offer_stands_down` keeps the other assertions |
| NOTE 15, `tier_gate`'s `Some(1e-12)` rows | **filed**: `work/oneround/step-import-tier-gate-reads-an-interpretation-eps-below-the-floor.md` |
| Style: copies; `StoredLengths::of` truncating; `Radius` naming five lengths | **fixed** (the type is gone; `StoredExtent::of` asserts two) |
| Style: `band_row`, the reach's three spellings, 1e-12 in history prose, `census.rs`'s comment, `d2_past_the_reach` | **not taken**, each with a reason in BODY ("Style (item 12)"). The reasons hold: none moves a verdict |
| Style: 16-digit metres in the refusal | **not done** (Style 5) |
| Style: one recourse constant for nine kinds | **not done**, and it now bites (Style 1) |
| Style: `decide_6_read_cost_interval` left panicking | not re-read: an ignored measurement, outside the delta |

## MAJOR

### MAJOR 1. A slender cone cut through its axis builds on main and is refused here; the count and the body leave it out

DEMONSTRATED. sure.

`crates/geom-brep/src/intersect.rs:2937`:

```rust
let gen_at = |u: T| -> Curve3<T> { Curve3::line(apex, fan.ruling(u)) };
```

A plane through a cone's apex meets it in two rulings (or one, at a
graze), and the kernel mints each as a line whose stored origin is the
apex. `Surface::Cone` lists no stored extent, by the decision of
2026-12-22, but `Curve3::Line` lists its origin, so `certify`'s check 0
asks the apex after all. It is the importer's defect of this pass
(`generators_through`, fixed in `f7afb72d66` and `47205339ff`) at the
kernel's own site, which was not touched.

A plane that holds a round body's axis holds its cone's apex exactly, so
this is the ordinary section cut of a tapered vessel, column or tube.

Probe (`crates/sweep/tests/zz_review_probe.rs`, at the end of this
report): the frustum by `try_revolved_about_y_at`, then `topo::intersect`
and `topo::subtract` with `brick((0, 2r+1), (-1, h+1), (-2r-1, 2r+1))`,
whose face `x = 0` holds the axis. Run on the head, on the head with
`stored_past_reach` returning `None`, and on main's tip as merged
(`d110898afe` = `738dd97d0c^2`, its own worktree and target):

```
cargo nextest run -p sweep -E 'test(/zz_review_probe::review_probe_tank_cuts/)' --no-capture
CAD_TOLERANCE_EPS=1.37e-12 cargo nextest run -p sweep -E 'test(/zz_review_probe::review_probe_least/)' --no-capture
```

| body, halved through its axis | ε | main `d110898afe` | head, door off | head |
|---|---|---|---|---|
| r = 10 m, narrowing 0.1 mm over 10 m (apex 1,000 km) | 1e-9 | builds, gate OK | builds, gate OK | **refused** |
| r = 1 m, narrowing 10 µm over 10 m (apex 1,000 km) | 1e-9 | builds, gate OK | builds, gate OK | **refused** |
| r = 0.5 m, narrowing 2 mm over 5 m (apex 1,250 m) | 1.37e-12 | builds, gate OK | builds, gate OK | **refused** |

The head's words, both operations, at 1e-9 and at the least ε:

```
the operands' sections could not be joined: an Euler operation refused: the minted edge's
description does not certify: the edge cannot be read: its carrier stores a line's origin
reaching 268706.5589191465 m past the 7.3129e5 m the kernel reads at this tolerance, a limit
of the kernel; eps = 1.37e-9 would read it

... its carrier stores a line's origin reaching 248.127985716 m past the 1.0019e3 m the kernel
reads at this tolerance, a limit of the kernel ...
```

The same on all three trees, so not this unit's: the whole frusta build;
the lane's own 100 m tank (0.3 mm over 10 m) halved is refused with the
apex's stand-off undecided; r = 1 m narrowing 1 mm over 2 m halved at the
least ε likewise; steeper cones (apex inside the scaled box) halve; a rod
cut by a plane 1 mrad or 0.1 mrad off its axis builds.

How far it reaches: every cone whose apex stands past the scaled box and
whose body is cut by a plane through the axis. At 1e-9 that is a slope
under `r / 731 km` (14 µm per metre at r = 10 m). At the least ε it is
any apex over 1 km off: a slope under 1 mm per metre at r = 1 m, which is
an ordinary draft on a column or a vessel. The lane's own measure of
"natural" is the pair it fixed in the importer (`COUNT.md`: "a 200 mm
tube narrowing 0.1 µm over 1 m", "a 200 mm tube narrowing 0.05 mm over
1 m"); this is the same pair, built natively and sectioned.

What it contradicts:
- `COUNT.md`, which lists arcs, far-anchored lines "in rows written for
  that", and the STEP cone "now fixed", and no native cone.
- The PR body, Question 3: "Until then a cone with a far apex is read
  exactly as main reads it today", and "the slightly tapered tank keeps
  building". The body does tell Ev the class ("a plane or line whose
  stored origin is far outside the box is still refused"), and the filed
  unit `a-planes-lines-and-cylinder-axes-are-anchored-at-their-point-nearest-the-box-centre`
  would lift it, but nothing says the kernel mints such a line from a
  body the door admits.
- `crates/sweep/tests/session_box_reach.rs`,
  `a_slender_cone_face_reads_no_apex_cut_or_not`: its cut is by a tilted
  slab clear of the apex, so it does not see this.

The site's fix is the importer's: hold the ruling at the foot of a point
of the section (or at the line's point nearest the box's centre, as the
filed unit will). The apex node keeps its own point. With that, nothing
goes to Ev. Without it, the body and the count owe Ev this row.

## MINOR

### MINOR 1. The door's reading with one coordinate dropped passes every door row

DEMONSTRATED. sure.

`crates/geom/src/stored_extent.rs`, `Stored::reach`:

```
-        v.x.abs().max(v.y.abs()).max(v.z.abs()) + self.radii
+        v.x.abs().max(v.y.abs()) + self.radii
```

With this the door admits any carrier however far out along `z`. Run
with the lane's own filter and package set (`mutants4.py`'s `FILTER`,
`-p geom-core -p geom-brep -p topo -p geom -p profile --features
test-support -P ci --ignore-default-filter`), at 1e-9 and at 1.37e-12:

```
m2 reach drops z   default: SURVIVES (445 tests run: 445 passed)   1.37e-12: SURVIVES (445 passed)
```

A second, at the default ε only: with `in_session_box` keeping only its
edges' findings (no face asked at rest), the 445 rows pass at 1e-9 and
three `tier3_tests` rows are red at 1.37e-12. The lane's T1 (the gate
never asks) is red at 1e-9 through an edge. CI's kernel job runs the
least ε, so this one is held there and not in a default-ε run. Neither
was run against sweep's rows.

The kinds row stands every kind at `out(d) = (d, −d/2, d/4)`, so `x` is
always the largest coordinate, and the topo rows carry along one axis. The lane's X2 ("radii one at a time") is the nearest of its 23 and
does not cover it. One more axis in `out` closes it. This is the one
place where "the door is pinned" (claim 3) does not hold.

### MINOR 2. Two of the three crates' family rows cannot see a fault in their site

DEMONSTRATED. sure.

`crates/topo/src/admission_family_rows.rs`,
`crates/profile/src/admission_family_rows.rs`. A family row measures the
distance between the `f64` lane and the `Interval` lane of one function,
so a fault in the function moves both and the row stays green. BODY says
so ("the exact-pose anchors are what pin the formulas") and geom-brep has
the anchor, `each_site_reads_its_exact_pose`, for `critical_gaps`,
`off_the_tube`, `coaxial_tube_cut`, `off_the_core`, `off_the_cone_axis`
and `generator_stand_off`. Topo's and profile's rows have none, and
neither have geom-brep's `circle_torus::axes`, `meridian_deviation` and
`discriminant_reading`.

```
filter: test(/admission_family_rows/), both ε
F1 critical_gaps: h -> h*1.000001                      red: each_site_reads_its_exact_pose
F2 generator_stand_off: + rho*1e-9                     red: each_site_reads_its_exact_pose
F3 solid_contain::reach_reading: clearance*(1+1e-6)    SURVIVES (4 passed)
F4 seg::circle_foot_miss: + tc*1e-9                    SURVIVES (4 passed)
```

Other rows of those sites may well catch F3 and F4 (not run); the brief's
claim 2 is about "its row", and for these it is false. An exact pose per
site, as geom-brep has, is the whole of it.

### MINOR 3. At the default ε the families' radii stop at a kilometre of a 731 km box

DEMONSTRATED (the probe), and it comes out clean. sure.

`crates/test-utils/src/admission.rs` (`ring`, `one`, `up_to_the_box`),
`crates/geom-brep/src/admission_family_rows.rs`. The stored points are
drawn by the door, so they scale with ε. The lengths do not: `ring` and
`tilt` stop at 200 m, `up_to_the_box` multiplies by five. At the least ε
that fills the box. At 1e-9 the door admits a radius of 365 km at the
middle (the row `a_round_piece_near_the_middle…` builds one), and the
families read no radius over 1 km: "large radii included" (claim 1) is
so only at the least ε. The module doc says "radii up to a kilometre"
and not that this is 0.1% of what the door admits there.

Probe (at the end): the same families with every length scaled by
`extent / 1001.9`, printed.

```
CAD_FUZZ_EFFORT=20, `review_scaled_radii`, worst spread in u·D of 32 (corners / in the box)
                         eps 1e-9          eps 1.37e-12 (scale 1)
sphere_torus_gap         21.52 / 19.87     20.06 / 18.88
coaxial_tube             14.90 / 13.25     11.80 / 11.80
cone_apex_torus          21.52 / 19.87     20.06 / 16.52
cone_sphere              18.21 / 16.56     16.52 / 14.16
circle_torus_meridian    21.52 / 17.59     (stopped before it printed)
```

### MINOR 4. The account on the branch describes two doors

BY-INSPECTION. sure.

`analysis/oneround/admission-floor/BODY.md`. §§1–5 and "Mutants" are
rewritten for the stored-extent door. "Fix pass 1" (from line 484) still
describes the door it replaced, in the present tense: "The door's
decision and its recourse text are unchanged"; rows that no longer exist
(`every_carrier_kinds_stored_lengths_are_asked_against_the_reach`,
`the_reach_is_read_at_its_edge_and_in_its_band`,
`a_length_not_shown_within_the_reach_is_refused_as_past_it`,
`the_eps_a_length_names_is_the_one_whose_reach_holds_it`); a mutant table
from `mutants3.py` with "the one survivor the brief leaves, S2, is left"
(S2 is red in the table above it); "the kinds row gains … the spiric's
offset as `Offset`" (there is no `Offset`). §3 ends "D2, D3, E3 are pins
on the scaled box" with no table to read them against. `mutants.py` and
`mutants3.py` sit beside `mutants4.py` and no longer apply. Whoever lifts
the PR body from this file has to know which half is current.

## NOTE

**N1. The cone's hole is as wide as stated, and it is Ev's as decided.**
The families draw a cone's apex inside the box (`cone_sphere`,
`cone_apex_torus`), and the door admits one anywhere, so claim 1 is not
shown for a cone with a far apex. The README says so and Ev decided it;
not reopened.

**N2. A merge decided a lever.** `47205339ff` resolves main's new
`walk::continued_lever` (PR 9771) onto `budget_at_the_box`, 32·u·box
where main reads 16·u·box, and re-poses two of that PR's rows
(`flattening_end_rows.rs`: heights `0.70…0.91` for `0.4584…0.8313`, a
band of 2e-12 for 1e-12). BODY §1 discloses it. The rows are main's and
were moved to pass; I did not run them.

**N3. The slow set.** `COUNT.md` says 582 and 259 of 3,938 slow rows were
run, capped at 45 s, with 78 and 38 cut off. The lane's three-ε run on
this head is the cover for that and is not in what I read.

**N4. What I did not run.** The lane's 23 mutants as a set (I ran nine of
my own; m1 and m1b tighten their D2); `mutants4.py` with
`WITH_SWEEP`; the importer under mutation; the suites and the tour.

## Style

Questions exercised: Q1, Q3, Q4, Q5, Q6, Q7. Q2 and Q8 gave nothing.

1. **One recourse for every kind, and it is wrong for a line** (Q5).
   `STORED_REACH_RECOURSE`: "draw the piece nearer the origin, with
   shorter radii". For a plane's or a line's origin there is no radius,
   and for MAJOR 1's ruling the piece is at the origin already. The
   refusal names the kind (`StoredPoint`), so the recourse could follow
   it. likely.
2. **The names still say "reach"** (Q4, Q5). The criterion is the scaled
   box, and `stored_past_reach`, `PastReach`, `PastRoundingReach`,
   `faces_past_reach`, `SESSION_BOX_STORED_REACH`,
   `STORED_REACH_RECOURSE`, and the rows
   `…_asks_the_reach_after_the_box`, `…_carried_past_the_reach_…` name
   the door it replaced. A reader meets "past the rounding reach" on a
   carrier 800 km out at a reach of 2,533 km. likely.
3. **`admits_stored` calls every point a centre** (Q1).
   `StoredExtent::one(StoredPoint::Centre, point, radii)` for a draw
   that may be a cone's apex or a line's origin. Harmless today since
   the kind does not enter the decision; it is a second spelling of
   "ask one point" beside `stored_past_reach`. unsure.
4. **The importer's row does not hold what the fix is for** (Q3).
   `the_generators_through_a_point_lie_on_their_surface` reads a
   cylinder and a torus, no cone, and no surface whose frame stands far
   from the point. Putting the cone's origin back at the apex would pass
   it. The frustum fixtures may catch it; I did not mutate it. unsure.
5. **Two number formats in one sentence** (Q7). "reaching
   268706.5589191465 m past the 7.3129e5 m": sixteen digits beside five,
   fixed beside scientific. From my first report, not done.
6. **A sentence in the harness does not parse** (Q7).
   `test-utils/src/admission.rs`, `farthest`: "and zero where it admits
   `None` where it refuses the box's centre with these radii". sure.
7. **`mutants4.py` runs only on the lane's box** (Q7). `ROOT`,
   `CARGO_TARGET_DIR` and `OUT` are absolute paths of one machine. It
   holds 26 mutants and BODY's table 26 rows, where the brief counts 23.
   I copied its filter and wrote my own runner. sure.

## What I ran

All on `738dd97d0c`, `CARGO_TARGET_DIR=/home/user/review-target`, one
build at a time, the tree restored after each; main in its own worktree
and target, both removed after.

- The cut-cone probe: head, head with the door off, main (above).
- Mutants and planted faults, each at 1e-9 and 1.37e-12, the lane's
  filter and packages:

```
BASE (clean tree)                          446 passed            446 passed
F1 critical_gaps h*1.000001                red (exact pose)      red (exact pose)
F2 generator_stand_off + rho*1e-9          red (exact pose)      red (exact pose)
F3 reach_reading clearance*(1+1e-6)        SURVIVES              SURVIVES
F4 circle_foot_miss + tc*1e-9              SURVIVES              SURVIVES
m1  bound x1.005                           red (4 rows)          red (2 rows)
m1b bound x0.995                           red (3 rows)          red (5 rows)
m2  Stored::reach without z                SURVIVES              SURVIVES
m2b Stored::reach as the norm plus radii   red (kinds row)       red (4 rows)
m7  the gate asks no face at rest          SURVIVES              red (3 tier3 rows)
                                           (1e-9)                (1.37e-12)
```

- The scaled-radii family probe (MINOR 3).
- Read, not run: the lane's commits since `1050bbf5ad` (first-parent),
  `git show --remerge-diff` of `47205339ff`; `stored_extent.rs`,
  `geom-brep/src/session_box.rs`, `topo/src/session_box.rs`, the three
  `admission_family_rows.rs`, `test-utils/src/admission.rs`,
  `step-import/src/build.rs` (`generators_through`), `BODY.md`,
  `COUNT.md`, the PR's body and comments.

## Probes to lift

`crates/sweep/tests/zz_review_probe.rs`, registered in `all.rs` with
`#[path = "zz_review_probe.rs"] mod zz_review_probe;`. The door-off runs
added `if std::env::var_os("REVIEW_DOOR_OFF").is_some() { return None; }`
at the top of `stored_past_reach`.

```rust
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::{Point2, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{brick, finished};

fn tank(radius: f64, taper: f64, height: f64, rev: Revolution<f64>, tol: Tol) -> Result<topo::Body<f64>, String> {
    sweep::test_support::try_revolved_about_y_at(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(radius, 0.0), 0.0),
            (Point2::new(radius - taper, height), 0.0),
            (Point2::new(0.0, height), 0.0),
        ],
        rev,
        tol,
    )
    .map_err(|e| format!("{e:?}"))
}

fn verdict(body: Result<topo::Body<f64>, String>, tol: Tol) -> String {
    match body {
        Ok(b) => match topo::validate_geometric(&b, tol) {
            Ok(_) => "BUILDS+GATE OK".to_string(),
            Err(e) => format!("GATE: {}", e.iter().map(|x| format!("{x}")).collect::<Vec<_>>().join(" | ")),
        },
        Err(e) => format!("REFUSED: {e}"),
    }
}

fn case(name: &str, f: impl FnOnce() -> Result<topo::Body<f64>, String> + std::panic::UnwindSafe, tol: Tol) {
    let got = std::panic::catch_unwind(f);
    let words = match got {
        Ok(r) => verdict(r, tol),
        Err(p) => format!(
            "PANIC: {}",
            p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_string())).unwrap_or_default()
        ),
    };
    let short: String = words.chars().take(700).collect();
    println!("PROBE eps={:e} {name}: {short}", tol.eps());
}

#[test]
fn review_probe_tank_cuts() {
    let tol = Tol::witness();
    for (r, taper, h) in [(100.0, 3e-4, 10.0), (10.0, 1e-4, 10.0), (1.0, 1e-5, 10.0), (0.05, 1e-7, 0.2), (100.0, 0.5, 10.0)] {
        let tag = format!("r={r} taper={taper} h={h}");
        case(&format!("{tag} full"), move || tank(r, taper, h, Revolution::Full, tol), tol);
        case(&format!("{tag} half-revolve"), move || tank(r, taper, h, Revolution::Partial(core::f64::consts::PI), tol), tol);
        case(&format!("{tag} quarter-revolve"), move || tank(r, taper, h, Revolution::Partial(core::f64::consts::FRAC_PI_2), tol), tol);
        for (what, x, y) in [
            ("halved through axis", (0.0, 2.0 * r + 1.0), (-1.0, h + 1.0)),
            ("halved through axis, wall only", (0.0, 2.0 * r + 1.0), (0.2 * h, 0.8 * h)),
            ("cut off-axis", (0.3 * r, 2.0 * r + 1.0), (-1.0, h + 1.0)),
        ] {
            for op in ["intersect", "subtract"] {
                case(
                    &format!("{tag} {what} {op}"),
                    move || {
                        let t = tank(r, taper, h, Revolution::Full, tol)?;
                        let t = finished("tank", t, tol);
                        let b = finished("brick", brick::<f64>(x, y, (-2.0 * r - 1.0, 2.0 * r + 1.0), tol), tol);
                        let out = if op == "intersect" { topo::intersect(&t, &b, tol) } else { topo::subtract(&t, &b, tol) };
                        let out = out.map_err(|e| format!("{e}"))?;
                        Ok(out.body().ok_or("no body")?.body.clone().into_body())
                    },
                    tol,
                );
            }
        }
        let _ = Vec3::new(0.0, 0.0, 0.0);
    }
}

#[test]
fn review_probe_least() {
    let tol = Tol::witness();
    for (r, taper, h) in [(1.0, 1e-3, 2.0), (0.5, 2e-3, 5.0), (0.05, 1e-5, 0.2), (2.0, 1e-2, 5.0), (1.0, 1e-4, 2.0), (10.0, 1e-4, 10.0), (0.5, 0.1, 2.0)] {
        let tag = format!("cone r={r} taper={taper} h={h}");
        case(&format!("{tag} full"), move || tank(r, taper, h, Revolution::Full, tol), tol);
        for op in ["intersect", "subtract"] {
            case(
                &format!("{tag} halved through axis {op}"),
                move || {
                    let t = finished("tank", tank(r, taper, h, Revolution::Full, tol)?, tol);
                    let b = finished("brick", brick::<f64>((0.0, 2.0 * r + 1.0), (-1.0, h + 1.0), (-2.0 * r - 1.0, 2.0 * r + 1.0), tol), tol);
                    let out = if op == "intersect" { topo::intersect(&t, &b, tol) } else { topo::subtract(&t, &b, tol) };
                    let out = out.map_err(|e| format!("{e}"))?;
                    Ok(out.body().ok_or("no body")?.body.clone().into_body())
                },
                tol,
            );
        }
    }
    for (r, len, theta) in [(0.5, 2.0, 1e-3), (0.5, 2.0, 5e-4), (0.05, 0.2, 1e-4), (0.5, 2.0, 0.3), (0.5, 2.0, 1.3e-6), (5.0, 20.0, 1e-5)] {
        for op in ["intersect", "subtract"] {
            case(
                &format!("rod r={r} len={len} skim cut theta={theta} {op}"),
                move || {
                    let rod = finished("rod", tank(r, 0.0, len, Revolution::Full, tol)?, tol);
                    let b = brick::<f64>((0.0, 2.0 * r + 1.0), (-len, 2.0 * len), (-2.0 * r - 1.0, 2.0 * r + 1.0), tol);
                    let z = geom_core::UnitVec3::new(Vec3::new(0.0, 0.0, 1.0), "z", geom_core::Band::linear(tol).unwrap()).unwrap();
                    let turn = geom_core::RigidMotion::translation(Vec3::new(0.0, 0.5 * len, 0.0)).unwrap()
                        .compose(geom_core::RigidMotion::rotation(z, theta).unwrap()).unwrap()
                        .compose(geom_core::RigidMotion::translation(Vec3::new(0.0, -0.5 * len, 0.0)).unwrap()).unwrap();
                    let b = finished("brick", topo::transform_rigid(&b, &turn).map_err(|e| format!("{e:?}"))?, tol);
                    let out = if op == "intersect" { topo::intersect(&rod, &b, tol) } else { topo::subtract(&rod, &b, tol) };
                    let out = out.map_err(|e| format!("{e}"))?;
                    Ok(out.body().ok_or("no body")?.body.clone().into_body())
                },
                tol,
            );
        }
    }
}
```

The scaled-radii family probe, appended to
`crates/geom-brep/src/admission_family_rows.rs`:

```rust
/// REVIEW PROBE: the families with the draws' lengths scaled to the box
/// the door reads (at the default ε the rows' radii stop at 1 km of 731 km).
#[test]
fn review_scaled_radii() {
    let f = floor();
    let s = f.extent / 1001.9;
    let go = |label: &str,
              lengths: &dyn Fn(&mut test_utils::fuzz::Rng) -> [f64; 3],
              reads: &dyn Fn(&Draw) -> Vec<Reading>| {
        family(
            &f,
            &format!("SCALED {label} corners"),
            Held::Printed,
            |rng| lengths(rng).map(|x| x * s),
            |rng, l| at_corners(&f, &admits, rng, l),
            reads,
        );
        family(
            &f,
            &format!("SCALED {label} in the box"),
            Held::Printed,
            |rng| loop {
                let l = lengths(rng).map(|x| 5.0 * x * s);
                if l.iter().sum::<f64>() < f.extent - s {
                    return l;
                }
            },
            |rng, l| in_the_box(&f, &admits, rng, l),
            reads,
        );
    };
    let tilt = one(1e-3, 2e2);
    go("sphere_torus_gap", &ring, &both(sphere_torus::<f64>, sphere_torus::<Interval>));
    go("coaxial_tube", &ring, &both(coaxial_tube::<f64>, coaxial_tube::<Interval>));
    go("cone_apex_torus", &ring, &both(cone_apex_torus::<f64>, cone_apex_torus::<Interval>));
    go("cone_sphere", &|rng| [tilt(rng), 0.0, 0.0], &both(cone_sphere::<f64>, cone_sphere::<Interval>));
    let meridian = both(
        |d| circle_torus_meridian(&circle_at(d), d),
        |d| {
            let c = circle_at(d);
            let ci = c.fixture_at(|f| f.fixture_at(iv), &geom_core::lift::Stated(iv));
            circle_torus_meridian(&ci, d)
        },
    );
    go(
        "circle_torus_meridian",
        &|rng| {
            let big = tilt(rng);
            [big, big * rng.range(0.05, 0.95), 0.0]
        },
        &|d| meridian(d).into_iter().take(3).collect(),
    );
}
```

