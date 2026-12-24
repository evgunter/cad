# Review: a nappe's part beside its apex (frozen head `48ab92b7c0`, base `3ce826a0c5`)

## VERDICT: APPROVE-WITH-FIXES

The soundness half holds: I found no reading under the true distance and no edge past ε that clears. On the same poses main clears 496 of 1,937 past ε. The completeness half has one regression. On wide cones an edge that is within ε of its own nappe, and that main certifies, is now refused, which the PR body says does not happen.

## Findings

### MAJOR

**M-1. An edge within ε of its face's nappe is newly refused beside the apex of a wide cone.** DEMONSTRATED. Confidence: sure.
`crates/geom-brep/src/pcurve_cache/projected.rs`, `Meters::nappe_reading`, second bound. Item: `a-nappe-parts-bound-beside-its-apex-is-its-form-over-its-least-lever`.

Take a ruling moved `d` outward, square to itself, from the apex. Its points run behind the apex's plane by up to `d·sin α` while they stay exactly `d` from the nappe. There the lever `b = ρ cos α + σz sin α` is negative until `t = d/(2 cos α)`, so the first bound does not read. `√|f| + 2·depth` goes up to `3d`, and the reach passes ε as soon as the part is ε from the apex. So `d` from `ε/3` up is refused as the cone flattens. Main read `√|f| ≤ d` there.

Limb 2's reading over ε, a ruling over `[0, 1]` at ε 1e-9 (head / base; the true distance over ε is the column):

| half-angle | 0.35 | 0.5 | 0.7 |
|---|---|---|---|
| 1.2 | 0.79 / 0.89 | 0.96 / 0.85 | 1.00 / 1.00 |
| 1.3734 (the item's dimple) | 0.80 / 0.94 | 0.97 / 0.87 | **1.32** / 0.97 |
| 1.5 | 0.95 / 0.78 | **1.25** / 0.90 | **1.74** / 1.00 |
| 1.55 | **1.05** / 0.86 | **1.50** / 0.99 | **2.10** / 0.99 |
| 1.57 | **1.05** / 0.97 | **1.50** / 0.87 | **2.10** / 0.98 |

Bold is refused. The head's verdicts in these columns are the same at 1e-6 and 1e-12, and on the mirror nappe. The base's are too, but for 1.5 at 0.7 ε, which it refuses at ε 1e-6. (Both trees refuse some poses at 0.9 ε, where the rounds stall, so 0.9 is no evidence of a change.)

*It reaches the edge's own door.* I built the unit's notched cone with half-angles π/4, 1.3734, 1.5, 1.55 and 1.57 and the slit's tip moved 0, 0.2, 0.35, 0.4, 0.45, 0.49 and 0.6 ε square to the ruling. `set_edge_curve` refuses 14 of the 35 on the head, with `KernelLimit { operand: Cone, bound: 1.05 to 1.80 ε }`. The base certifies every edge of all 35. The counts are the same at ε 1e-6, 1e-9 and 1e-12.

*It did not reach a finished body here.* In all 14 the base's body then fails tier 3 for another reason (`VolumeUncomputable`, at a nappe that spans or escalates, or the pcurve envelope at 0.6 ε). So I have no body that passes tier 3 on main and is refused on the head. Rank it with that in mind.

Command: `cargo test -p geom-brep --lib review_row_c`, row C below: red on the head, green on the base.

### MINOR

**m-1. The PR body and the item state the opposite of M-1.** Confidence: sure. The body's "What newly refuses: an edge with a part more than ε from its face's nappe" is false as written. The item's "each true of the part" is right, but nothing there says that the second bound can be three times the distance.

**m-2. No row holds the foot check's corner.** `limb_bound_rows.rs`. Confidence: sure. Reading the foot at the box's far radius (`rho.1` for `rho.0`) is unsound, and it leaves geom-brep's lib fast set green (2,466 of 2,466). The random row cannot see it: it takes `|f|`'s sup over the whole box, and with that sup the wrong check happens to be safe. A real part's sup is only its own, and is smaller. Row A is red under it: 0.224 m read for a point 1 m off.

**m-3. No row holds the first bound behind the apex's plane.** `limb_bound_rows.rs`. Confidence: sure. Dropping the `|| positive(…)` clause, so that the lever is read only of a part ahead of the plane, also leaves those 2,466 green. Every new row asks for soundness or for a loose multiple (`4·far`, `1e-5`), so a looser reading behind the plane shows nowhere. M-1 is that same gap. Row B is red under it.

### NOTE

**n-1. Check 4 divides by the same lever with no foot check.** `projected.rs`, `net_incidence_past`, `closed_form_meters`. Confidence: unsure, read only. Where the lever is decided at the band there is no harm: behind the apex `a ≥ b`, so a lever past the band means a distance past it. An image with an apex end decides the lever by its sign alone (`Positivity::Sign`), and there the argument is gone. I built no case. The body says check 4 is unchanged, and not that it has the same shape.

**n-2. The face's nappe is still the window's middle's.** `projected::face_locus`. Confidence: sure, read only. An edge whose middle is past the apex is held to the other nappe and refused for its near half, and one wholly on the other nappe certifies. That predates this PR. The closed item's title ("can clear a carrier lying on the other nappe") is wider than what closed.

## Claims

- **C1 stands (executed).** Derived by hand, all three. Then 300,000 boxes read on both nappes (touching the axis; touching the apex's plane from either side; holding the apex; half-angles to 1e-6 of both ends; a third with sine and cosine widened by up to 1e-3), and 200,000 segments with `|f|`'s sup taken over the segment alone. 0 under. The same probes on the base: 55,374 under in 60,000 boxes.
- **C2 stands (executed for the condition, read for the rounding).** The foot is monotone in ρ and σz, so the near corner is enough. `positive` takes the lower end, so a wide sine or cosine only loses the bound. `z` is outward at the three callers (`spans_of`, `patch_carrier`, `residual`). Depth and reach are interval arithmetic on exact points.
- **C3 stands (executed).** `f_sup`, ρ and z come off one restricted net in the twin's frame. 929 arcs and rational cubics beside the apex: 0 under. None of them cleared, so this tests the bound and not a verdict. 95 of them on the base: 5 under.
- **C4 stands (executed).** 1,937 lines past the apex by 0.5 to 5 ε and by 1e-6 to 1 m, along the ruling and leaning from it, both nappes, half-angles 1e-4 from either end, three ε. 0 clear past ε; the base clears 496.
- **C5 FALSIFIED**, by M-1. In C4's sample 5 poses within ε are refused, and 0 on the base. 1,780 slants into the apex (four sizes, 89 angles, up to two units in the last place either way): 0 refused on either tree. I did not run cuts, chamfers or revolves of my own; that part rests on the lane's runs.
- **C6 stands (executed).** 100,000 `certified` readings over the plane, cylinder, sphere, torus, sheet and double cone, and 200 limb 2 readings at the carrier, hash to `77100b4d73f82f40` on both trees. No use of `apex_root` is left. Check 4's code is not in the diff.
- **C7 stands (executed, on made-up rulings and not on the corpus).** 300 rulings per ε, rounds head / base: 300 / 303, 611 / 622, 2,252 / 2,252; the most for one 19. The 1,780 slants: at most 18 rounds, 40 on the base.
- **C8 stands in part.** Under my mutants I saw four rows of `limb_bound_rows` go red (`limb_twos_bound…`, `…not_undercut…`, `…run_past_its_apex…`, `…over_its_parts_distance`). That the other added rows can go red, and that the three restated ones hold what they held, I only read. The gaps are m-2 and m-3.
- **C9 falsified in small.** Two sentences, under Style (S-1).

## Mutants of my own

Run on the rows of `limb_bound_rows`, `patch_carrier`, `analytic_net_rows`, `one_reader_rows` and the cone form's.

| Planted in `nappe_reading` | Red |
|---|---|
| the foot at the far radius | **none** (lib fast set too) |
| the foot at the far height | 2 |
| no foot clause: the lever only ahead of the plane | **none** (lib fast set too) |
| the foot check skipped for a part that crosses the plane | 1 |
| the depth from the part's far end | 3 |
| the depth 1.5 times, for 2 | 3 |
| the reach at the lesser height | 2 |
| the reach at the near radius | 2 |

The two that survive were not run against geom-brep's integration tests, topo or sweep.

## Rows for the fix pass

They go in `limb_bound_rows.rs`. A and B are green on the head. C is red there.

```rust
fn nappe_read(alpha: f64, f: f64, rho: (f64, f64), z: (f64, f64)) -> f64 {
    let pt = |x: f64| Interval::from_bounds(x, x);
    let (sin, cos) = alpha.sin_cos();
    projected::Meters::Cone {
        sin: pt(sin),
        cos: pt(cos),
        locus: projected::Locus::Nappe(crate::Nappe::Opening),
    }
    .certified(pt(f), (pt(rho.0), pt(rho.1)), z, |l| l.is_certified() && l.lo() > 0.0)
    .unwrap()
    .hi()
}

/// Row A. A bent part: from beside the mirror nappe up at one radius to the
/// nappe, and out along it. Red where the foot is read at the far radius.
#[test]
fn the_foot_is_read_at_the_parts_near_corner() {
    let alpha = 0.05_f64;
    let (sin, cos) = alpha.sin_cos();
    let (rho0, z0) = ((1.5 * alpha).sin(), -(1.5 * alpha).cos());
    let rho1 = 1.02 * z0.abs() * cos / sin;
    let form = |r: f64, z: f64| ((r * cos - z * sin) * (r * cos + z * sin)).abs();
    let f = form(rho0, 0.0).max(form(rho0, z0)) * (1.0 + 1e-12);
    let read = nappe_read(alpha, f, (rho0, rho1), (z0, rho1 * cos / sin));
    assert!(read >= 1.0 - 1e-12, "the corner is 1 m from the nappe: {read:e}");
}

/// Row B. Red where the lever is read only of a part ahead of the plane.
#[test]
fn a_part_behind_the_plane_with_its_foot_ahead_reads_the_lever() {
    let (sin, cos) = 1.0_f64.sin_cos();
    let (rho, z) = (1.0, -1e-3);
    let (a, b) = (rho * cos - z * sin, rho * cos + z * sin);
    let read = nappe_read(1.0, a * b, (rho, rho), (z, z));
    assert!(read <= a * (1.0 + 1e-9), "{read:e} for {a:e}");
}

/// Row C (M-1). Half of ε off its nappe all along, so it certifies.
#[test]
fn an_edge_within_eps_of_a_wide_cone_certifies_beside_its_apex() {
    let zero = 1e-9;
    let band = Band::new(zero, 10.0 * zero).unwrap();
    for alpha in [1.5, 1.55, 1.57_f64] {
        let (s, c) = alpha.sin_cos();
        let cone = Surface::Cone {
            frame: frame(),
            half_angle: geom::HalfAngle::fixture(alpha),
        };
        let by = 0.5 * zero;
        let ruling = line(Point3::new(by * c, 0.0, -by * s), Vec3::new(s, 0.0, c));
        let read =
            limb2_offset_sup(&ruling, (0.0, 1.0), &cone, Limb2Locus::Face, band).unwrap();
        assert!(read.upper() <= zero, "{alpha}: {:e}", read.upper());
    }
}
```

I ran these with my own helpers in place of `line` and `frame`; the poses and the assertions are the same.

## Deviations

- The narrower restatement of three rows, and the seven reds shared with main: reported in the body.
- Both items moved from `work/pcert/` to `work/oneround/`: reported.
- The second bound's factor of three on wide cones: **SILENT** (M-1, m-1).

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7. The ones that matter most are S-1 and S-2.

- **S-1 (Q4). Prose that kept the old fallback.** `crates/geom-brep/src/pcurve_cache.rs:5139`, `limb2_offset_sup`'s doc: "the cone's and the sheet's apex reading where its lever is not positive". A nappe now takes the least of three whether or not the lever is positive. `crates/geom-brep/tests/closed_form_limb2.rs:190`: "the parts near the apex read `√|f|` instead", where a part may now read its reach. sure. These are probably the last of their class: I swept geom-brep, topo, `work/`, `docs/` and `memories/` for `apex_root`, "double cone", "apex reading", "other nappe" and "lever is not positive".
- **S-2 (Q1). One rule, three spellings.** The nappe's sign flip of a height range is written in `axial_floor`, again in `nappe_reading` as `near`, and in `signed_divisor` as `sz`. In `nappe_reading`, `least` and `near` are the same number four lines apart, one an `Interval` and one an `f64`. The foot `ρ sin α + σz cos α` is likewise written in both `nappe_reading` and `signed_divisor`. likely.
- **S-3 (Q1). The reach is `sheet_apex_reach` with the apex at zero.** `nappe_reading`'s third bound and that function are the same formula with nothing shared. likely.
- **S-4 (Q1). A cone distance oracle per test module.** `cone_distance` in `limb_bound_rows.rs`, `true_distance` in `patch_carrier.rs`, and the closed form in `ssi/residual.rs`'s row. They predate this PR, which leans on the first harder. unsure whether it is worth a home.
- **S-5 (Q7). `near` and `far` name signed heights here and magnitudes in `abs_z`, `sheet_at_height` and `over`,** in the same `impl`. I misread `far` once. likely.
- **S-6 (Q2). The doc of `nappe_reading` is longer than its body,** and carries the proof of each bound. The proofs are right, and the one thing a reader needs beside them, how loose each bound is, is missing. likely.
- **S-7 (Q5). `Meters::certified`'s "each a bound" list says which readings always read, and not that the nappe's can exceed the distance by three where the double cone's could not.** likely.
- **S-8 (Q7). The tuple `(f, over): (Interval, Option<Interval>)`,** beside three more tuples in one signature, reads as packing to stay under an argument count. unsure.

## Executed, and only read

Executed, all on this box at the dev profile:
- geom-brep's fast set at the default ε: 3,587 of 3,587.
- The unit's rows of geom-brep, with `analytic_net_rows` and `one_reader_rows`, at 1e-6 and 1e-12: 25 of 25 each.
- `a_slit_tip_at_a_cone_apex_reads_its_full_turn` in topo: 5 of 5 at each of 1e-6, 1e-9 and 1e-12 (built in my probe worktree, with every mutant switched off).
- The probes above on both trees, eight mutants, and `work.py lint` (ok).

Only read: the callers in `residual.rs` and `patch_carrier.rs`, check 4 (n-1), `face_locus` (n-2), and the lane's counts for topo, sweep, the slow rows, clippy and the doc gate.

Not run: topo's and sweep's fast sets, any slow row but the slit tip's, clippy, and the lane's own seven mutants.
