//! Second review: a line's crossings of a patch over a box, posed where the
//! walk's cuts turn: at a halving's cut, near a tangency, near an end.
use super::*;
use geom_core::Interval;
use geom_core::test_support::members::{Draw, trial};

type Tally = geom_core::test_support::members::Tally;

fn unit(d: &mut Draw) -> f64 {
    f64::from(u32::try_from(d.word() % 1_000_000).unwrap()) / 1_000_000.0
}

#[test]
fn a_boxs_crossings_at_the_cuts_are_every_members() {
    let tol = geom_core::Tol::witness();
    let bands = [band(), geom_core::test_support::members::band(tol)];
    let overlaps = std::cell::Cell::new((0usize, 0usize, 0usize));
    for (name, chart) in [
        ("quarter", quarter()),
        ("twisted", twisted()),
        ("four", four_spans()),
    ] {
        let boxed: NurbsSurface<Interval> = chart.fixture_at(Interval::from_f64);
        for pose in 0..3 {
            let from = std::time::Instant::now();
            let mut d = Draw(0x11_234 + pose);
            let mut tally = Tally::default();
            while from.elapsed().as_secs() < 45 {
                let b = d.pick(&bands);
                let eps = b.zero();
                let cut = |d: &mut Draw| {
                    let at = d.pick(&[0.5, 0.25, 0.75, 0.5, 0.375]);
                    at + d.pick(&[0.0, 1.0, -1.0]) * d.pick(&[1e-9, 1e-7, 1e-5, 1e-3])
                };
                let (u, v) = if pose == 1 {
                    (0.2 + 0.6 * unit(&mut d), 0.2 + 0.6 * unit(&mut d))
                } else {
                    (cut(&mut d), cut(&mut d))
                };
                let jet = chart.ders(u, v);
                let n = jet.du.cross(jet.dv).normalize();
                let along = (jet.du.normalize() * (unit(&mut d) - 0.5)
                    + jet.dv.normalize() * (unit(&mut d) - 0.5))
                    .normalize();
                // Steep, or shallow to the patch: a line below the tangent
                // plane by `deep` meets it twice where it bends the right way.
                let (dir, by) = if pose == 1 {
                    let deep = d.pick(&[1e-3, 1e-4, 1e-5]) * (1.0 + unit(&mut d));
                    (along, n * (deep * d.pick(&[1.0, -1.0])))
                } else {
                    ((n * d.pick(&[1.0, 0.3, 0.05]) + along).normalize(), n * 0.0)
                };
                let aim = jet.point + by;
                let half = if pose == 1 {
                    by.norm() * d.pick(&[1e-3, 0.03, 0.3])
                } else {
                    d.pick(&[0.3 * eps, 1e-8, 1e-6, 1e-4, 1e-3])
                };
                let way = d.pick(&[jet.du.normalize(), jet.dv.normalize(), n]);
                let span = if pose == 2 {
                    (
                        1.0 + d.pick(&[-1.0, 1.0]) * d.pick(&[3.0, 10.5, 40.0]) * b.escalate()
                            / 10.0,
                        3.0,
                    )
                } else {
                    (0.0, 2.0)
                };
                let base = |x: f64, d: f64| x - d;
                let o = [base(aim.x, dir.x), base(aim.y, dir.y), base(aim.z, dir.z)];
                let w = [way.x, way.y, way.z];
                let ln = |p: f64| {
                    line(
                        [o[0] + w[0] * p, o[1] + w[1] * p, o[2] + w[2] * p],
                        [dir.x, dir.y, dir.z],
                    )
                };
                let sorted = |mut f: Vec<bool>| {
                    f.sort_unstable();
                    f
                };
                trial(
                    &mut tally,
                    (half, tol),
                    |p| {
                        let f = Interval::from_f64;
                        let at = |i: usize| f(o[i]) + f(w[i]) * p;
                        let l = geom::Line {
                            origin: Point3::new(at(0), at(1), at(2)),
                            dir: UnitVec3::squared(Vec3::new(f(dir.x), f(dir.y), f(dir.z))),
                        };
                        let got = read(&l, (f(span.0), f(span.1)), &boxed, b).ok()?;
                        Some(sorted(
                            got.iter().map(|c| c.incidence == Sign::Positive).collect(),
                        ))
                    },
                    |p| {
                        let mut m = Measure::default();
                        let got = read_measured(&ln(p), span, &chart, b, &mut m);
                        let (a, g, t) = overlaps.get();
                        overlaps.set((
                            a + usize::from(m.overlaps > 0),
                            g + usize::from(m.grown > 0),
                            t + 1,
                        ));
                        Some(sorted(
                            got.ok()?
                                .iter()
                                .map(|c| c.incidence == Sign::Positive)
                                .collect(),
                        ))
                    },
                    || {
                        format!(
                            "{name} pose {pose} band {b:?} ({u},{v}) dir {dir:?} by {by:?} way {way:?} span {span:?} ±{half:e}"
                        )
                    },
                );
            }
            println!(
                "{name} pose {pose}: {tally:#?}\n members (overlapped, grown, all) {:?}",
                overlaps.take()
            );
        }
    }
}
