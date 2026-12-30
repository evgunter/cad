//! An edge at a cylinder's wall over a box of the heights of its two ends off
//! it, against its members: does the box answer, or stop as a sliver, where a
//! member goes another way? After `rv13_box.rs`
//! (`analysis/splice/joined-run-battery/review2/`), of the curved face's run.
use super::*;
use crate::test_support_fixtures as fx;
use crate::{EdgeKey, VertexKey};
use geom_core::{Interval, Tol, Vec3, k_stats};
use std::collections::BTreeMap;
type Said = (&'static str, Vec<(String, bool, bool)>);
type At = (f64, f64);
fn ask<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    (a, b): (At, At),
    h: [T; 2],
    band: Band,
) -> Said {
    let c = geom_core::test_support::fixture::<T>;
    // Azimuth and height of each end; the radius is 1 and its own height off.
    let at = |(u, v): At, h: T| {
        let r = T::one() + h;
        Point3::new(r * c(u.cos()), r * c(u.sin()), c(v))
    };
    let (p0, p1) = (at(a, h[0]), at(b, h[1]));
    let e = EdgeGeo {
        key: EdgeKey::default(),
        v0: VertexKey::default(),
        v1: VertexKey::default(),
        p0,
        p1,
        points: [None; 2],
        dir: geom_core::UnitVec3::along(p1 - p0),
        len: (p1 - p0).norm(),
        f_plus: FaceKey::default(),
        f_minus: FaceKey::default(),
    };
    let errors = PairFindings::of(EntityId::Edge(e.key), EntityId::Face(face));
    let frame = k_stats::Bracket::open();
    let out = match run_on_curved::run_in_curved_face(body, &e, face, band, &errors) {
        Ok(runs) if runs.is_empty() => "none",
        Ok(_) => "held",
        Err(_) => "refused",
    };
    let left = frame.finish().escalations;
    let left = left
        .iter()
        .map(|e| {
            (
                format!("{:?}", e.source.predicate),
                e.source.terminal_sliver,
                e.source.in_band(),
            )
        })
        .collect();
    (out, left)
}
fn wall<T: crate::props::AtRestPolicy>(tol: Tol) -> (Body<T>, FaceKey) {
    let mut body = Body::<T>::new();
    let face = fx::cyl_wall_sheet(
        &mut body,
        fx::CylFrame::canonical(1.0),
        (-0.5, 0.5),
        (0.0, 1.0),
        tol,
    );
    fx::set_sheet_sense(&mut body, face, geom_brep::FaceSense::ALONG, tol);
    (body, face)
}
#[test]
fn wall_box() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let z = band.zero();
    let limits = [-20.0, -5.0, -0.5, 0.0, 0.5, 5.0, 20.0].map(|k| k * z);
    let n = limits.len();
    let boxes: Vec<At> = (0..n)
        .flat_map(|i| (i..n).map(move |j| (limits[i], limits[j])))
        .collect();
    let within =
        |(lo, hi): At| -> Vec<f64> { limits.into_iter().filter(|&x| lo <= x && x <= hi).collect() };
    let iv = |(lo, hi): At| Interval::from_bounds(lo, hi);
    let ((bf, tf), (bi, ti)) = (wall::<f64>(tol), wall::<Interval>(tol));
    let mut out = BTreeMap::<String, (usize, String)>::new();
    for (what, from, to) in [
        ("in-in", (0.0, 0.3), (0.0, 0.7)),
        ("rim-in", (0.1, 0.0), (0.1, 0.4)),
        ("out-in", (0.1, -5.0 * z), (0.1, 0.4)),
        ("in-out", (0.0, 0.7), (0.0, 1.1)),
        ("chord", (0.0, 0.5), (z.sqrt(), 0.5 + z.sqrt())),
        ("short", (0.0, 0.5), (0.0, 0.5 + 30.0 * z)),
    ] {
        let len = f64::hypot(to.0 - from.0, to.1 - from.1);
        let far: Vec<At> = boxes
            .iter()
            .copied()
            .chain(
                [(0.12, 0.3), (0.05, 0.06), (0.01, 0.2), (-0.3, -0.12)]
                    .map(|(l, h)| (l * len, h * len)),
            )
            .collect();
        for &a in &boxes {
            for &b in &far {
                let ends = |c: At| {
                    let mut v = within(c);
                    if v.is_empty() || c.0.abs() > 21.0 * z || c.1.abs() > 21.0 * z {
                        v = (0..=4)
                            .map(|k| c.0 + (c.1 - c.0) * f64::from(k) / 4.0)
                            .collect();
                    }
                    v
                };
                let (mut kinds, mut clean) = (vec![], false);
                for x in ends(a) {
                    for y in ends(b) {
                        let m = ask(&bf, tf, (from, to), [x, y], band);
                        if m.0 != "refused" && !m.1.iter().any(|l| l.1) {
                            clean = true;
                        }
                        kinds.push(m.0);
                    }
                }
                kinds.sort_unstable();
                kinds.dedup();
                let said = ask(&bi, ti, (from, to), [iv(a), iv(b)], band);
                let kind = if said.0 != "refused"
                    && said.1.is_empty()
                    && kinds.iter().any(|&m| m != said.0)
                {
                    "PARTS-SILENT"
                } else if said.1.first().is_some_and(|l| l.1) && clean {
                    "SLIVER-BUT-A-MEMBER-ANSWERS"
                } else {
                    "fine"
                };
                let first = said.1.first().map_or("none".to_owned(), |(p, t, b)| {
                    format!("{p} terminal={t} in_band={b}")
                });
                let e = out
                    .entry(format!(
                        "{what} {kind} box={} first={first} members={kinds:?}",
                        said.0
                    ))
                    .or_insert((
                        0,
                        format!("{:?}z {:?}", (a.0 / z, a.1 / z), (b.0 / z, b.1 / z)),
                    ));
                e.0 += 1;
            }
        }
    }
    for (k, (n, at)) in out {
        println!("BOX {n:5} {k} e.g. {at}");
    }
}
