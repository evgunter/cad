**Yes to both.** With the axes meeting 4r outside both bodies, main (`6bb968ad790`) still records `AxesMeet` at `CrossingCylinders`. The row reaches the author as an `unproven-coincidence` finding that refuses at `Error`. No case was refused.

| Case (lengths in r) | Union | All rows recorded | `AxesMeet` finding, nothing asserted | `Distance = 0` between the row's own two axes |
|---|---|---|---|---|
| 1: 20°, cut 4 and 4, long 20 | 1 solid | 2 `SameRadius`, 2 `AxesMeet`, 2 `Meet` at `VertexFusion` | both loud, refuse at `Error` | holds, quiets its row |
| 1b: cut 4 and 4.4 | 1 solid | 1 `SameRadius`, 1 `AxesMeet` | loud, refuses | holds, quiets |
| 1c: cut 4 and 5 | 1 solid | same as 1b | loud, refuses | holds, quiets |
| 1d: cut 4 and 4.4, long 20 and 23 | 1 solid | same as 1b | loud, refuses | holds, quiets |
| 2: 60°, cut 4 and 4, long 20 | 2 solids; the walls do not touch (they part at r/tan 30° = 1.73r) | none | none | nothing to quiet; the distance between the axes measures 0 and the assertion holds |
| 3: control, 20°, each from −8 to +24 | 1 solid | 4 `SameRadius`, 4 `AxesMeet` | all 4 loud, refuse | holds, quiets its row |

- **Rows are per pair of half-walls.** `rod` splits each wall in two, so there is one `AxesMeet` row per half-wall pair that meets. An assertion quiets only the row whose two faces it names, although every pair shares the same two axes. Case 1 needs two assertions and the control four; with all of them written, no `AxesMeet` finding is loud. An assertion over the wrong half-wall holds and quiets nothing (seen in 1b, 1c and 1d in a first run).
- **Other findings:** `SameRadius` and `Meet` are loud but never refuse. `AxesMeet` margins are 0 to 2.2e-16. Its recourse reads "assert Distance(the axis of …, the axis of …) = 0; what decided it, read as a function of the variables, outgrew the door's budget".
- **1b to 1d were not needed as rescues.** I ran them because equal cuts put both caps and both walls through common points on the bisector plane, which gives case 1 its two `VertexFusion` rows. Unequal cuts remove those rows and leave `AxesMeet`.
- **Likely cause, from reading the code (not tested):** `cylinder_cylinder` in `crates/geom-brep/src/pair_section/cylinders.rs` pushes both coincidences at the `Bisector` node pose, without asking whether the region reaches the axes' meeting point.

**Geometry:** r = 0.5, ε = `Tol::witness()`, axes meeting at the origin. Rod A is along z, spun π/4. Rod B is spun 0.9 rad, then tilted about y by the angle. Walls cross up to r/tan 10° = 5.67r along each axis, so in case 1 from 4r to 5.67r.

**State:** the worktree is restored and clean, detached at `6bb968ad790`.
- **Disk:** 4.8 GB is free, against about 14 GB at the start. It fell below your 4 GB floor twice: to 3.5 GiB during the first build, which I stopped, and to 3.2 GiB for a moment while the final build linked.
- **Target directory:** I deleted 18 incremental-cache directories and one test binary there, all created by my own builds. Nothing older was touched. Later builds ran with `CARGO_INCREMENTAL=0`.

**Test source** (the version that produced the table; it takes this report past 40 lines):
```rust
/// Probe: rods of one radius whose axes meet, each cut back along its
/// axis from the meeting point (`from` negative: running through it).
#[test]
fn probe_axes_meeting_outside_both_bodies() {
    const R: f64 = 0.5;
    let turn = |axis: [f64; 3], angle: f64| {
        editor_core::Frame::rotate_then_translate(axis, angle, [0.0; 3], crate::fixture::band())
            .expect("a literal axis")
    };
    // (what, degrees, each rod's start from the meeting point, its length), in radii
    for (what, degrees, [from_a, from_b], [long_a, long_b]) in [
        ("1", 20.0, [4.0, 4.0], [20.0, 20.0]),
        ("1b", 20.0, [4.0, 4.4], [20.0, 20.0]),
        ("1c", 20.0, [4.0, 5.0], [20.0, 20.0]),
        ("1d", 20.0, [4.0, 4.4], [20.0, 23.0]),
        ("2", 60.0, [4.0, 4.0], [20.0, 20.0]),
        ("3", 20.0, [-8.0, -8.0], [32.0, 32.0]),
    ] {
        let doc = ProfileDoc::empty_derived("probe-axes-outside", Tol::witness());
        let (doc, a) = rod(doc, (0.0, 0.0), R, 0.0, long_a * R);
        let (doc, b) = rod(doc, (0.0, 0.0), R, 0.0, long_b * R);
        let along = |t: f64| editor_core::Frame::translation([0.0, 0.0, t * R]);
        let z = [0.0, 0.0, 1.0];
        let spun = turn(z, std::f64::consts::FRAC_PI_4).compose(&along(from_a));
        let (doc, a_copy) = against(doc, a, a, &spun);
        let tilted = turn([0.0, 1.0, 0.0], f64::to_radians(degrees))
            .compose(&turn(z, 0.9))
            .compose(&along(from_b));
        let (doc, b_copy) = against(doc, a, b, &tilted);
        let (doc, union) = union_over(doc, &[a_copy, b_copy]);
        let ev = run(&doc);
        if let Some(e) = failure(&ev, union) {
            println!("== {what}: REFUSED {e:#?}");
            continue;
        }
        let body = format!("{:?}", ev.value(union).map(|v| &v.payload));
        println!("== {what}: built, {} solid(s)", body.matches("Solid { shells").count());
        let got = rows(&ev, union);
        let loud = checks(&doc, None);
        for row in &got {
            println!("  {row:?}");
            let f = finding_of(&loud, union, row);
            println!("    loud: quiet={:?} refuses={} {f}", f.quiet, refuses_at_error(&loud, &f));
        }
        let mut all = doc.clone();
        for row in got.iter().filter(|r| r.relation == Relation::AxesMeet) {
            let axes = sites(&doc, row).map(crate::fixture::axis);
            let distance = MeasurePrimitive::Distance { a: 0, b: 1 };
            let (one, assertion) =
                measured_by(&doc, distance, axes.clone(), AssertionRelation::Equal, 0.0);
            // `checks` panics unless the assertion holds.
            let report = checks(&one, Some(assertion));
            let f = finding_of(&report, union, row);
            println!("    own: {assertion:?} holds, quiet={:?} refuses={}", f.quiet, refuses_at_error(&report, &f));
            all = measured_by(&all, distance, axes, AssertionRelation::Equal, 0.0).0;
        }
        let report = checks(&all, None);
        let left = report.findings.iter().filter(|f| {
            matches!(&f.evidence, CheckEvidence::UnprovenCoincidence { row, .. }
                if row.relation == Relation::AxesMeet)
                && f.quiet.is_none()
        });
        println!("  AxesMeet findings loud with every such row asserted: {}", left.count());
    }
}
```
Case 2's distance reading comes from the first run, which asserted over one half-wall of each rod; this version writes no assertion where there is no `AxesMeet` row. Raw output is in `/tmp/claude-0/s/270476446790/scratchpad/struts/out.txt` (first run) and `/tmp/claude-0/s/270476446790/scratchpad/struts/out3.txt` (this version).
