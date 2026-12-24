/// Reviewer's probes (PR 10717, claims 1 and 2). In `locus_certificate.rs`'s tests.
mod rv {
    use super::*;
    use crate::edge_nurbs::plane_nurbs_limbs;
    fn spline_wall(xs: &[f64], ys: &[f64], z: &dyn Fn(f64, f64) -> f64) -> Surface<f64> {
        // Degree 1 both ways: the net's corners are the wall's own points.
        let k = |s: &[f64]| { let mut k = vec![s[0]]; k.extend(s); k.push(s[s.len() - 1]); KnotVector::clamped(k, 1).unwrap() };
        let mut c = vec![];
        for &x in xs { for &y in ys { c.push(Point3::new(x, y, z(x, y))); } }
        let n = c.len();
        Surface::Nurbs(Arc::new(NurbsSurface::new(k(xs), k(ys), c, vec![1.0; n]).unwrap()))
    }
    fn smooth_wall(knots: &[f64], s: &[f64]) -> Surface<f64> {
        // z = s(x)·(y − ½), s a quadratic spline; x by Greville.
        let ku = KnotVector::clamped(knots.to_vec(), 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let mut c = vec![];
        for (i, s) in s.iter().enumerate() {
            let x = 0.5 * (knots[i + 1] + knots[i + 2]);
            for y in [0.0, 1.0] { c.push(Point3::new(x, y, s * (y - 0.5))); }
        }
        let n = c.len();
        Surface::Nurbs(Arc::new(NurbsSurface::new(ku, kv, c, vec![1.0; n]).unwrap()))
    }
    fn axis() -> Curve3<f64> { segment(Point3::new(0.0, 0.5, 0.0), Point3::new(1.0, 0.5, 0.0)) }
    fn both(what: &str, wall: &Surface<f64>, params: (f64, f64)) -> (bool, bool, bool) {
        let floor = plane(0.0);
        let chart = wall.spline_chart().unwrap();
        let extent = crate::edge_extent_inf(&axis(), params.0, params.1);
        let old = plane_nurbs_limbs(&axis(), params, &floor, chart, extent, band());
        let made = at_the_door(&[], &axis(), params, [&floor, wall], band());
        let whole = at_the_door(&[], &axis(), (0.0, 1.0), [&floor, wall], band());
        let read = whole.as_ref().ok().map(|w| at_the_door(&[w], &axis(), params, [&floor, wall], band()));
        let d = |s: String| s.chars().take(150).collect::<String>();
        println!("{what}: by the edge's extent {} | made {} | read {}", d(format!("{:?}", old.as_ref().map(|l| (l.tube_transversality, l.min_sin_theta)))), d(format!("{:?}", made.as_ref().map(|_| "ok"))), d(format!("{:?}", read.as_ref().map(|r| r.as_ref().map(|_| "ok")))));
        (old.is_ok(), made.is_ok(), read.is_some_and(|r| r.is_ok()))
    }
    /// An edge whose angle dips between its stations.
    #[test]
    fn dip() {
        for len in [1e-2, 1e-3, 1e-4] {
            for least in [1e-3, 1e-4, 1e-5, 1e-6, 1e-7] {
                let (a, b) = (0.5 - 0.5 * len, 0.5 + 0.5 * len);
                let m = a + (b - a) * 16.5 / 32.0;
                let w = len / 32.0 * 0.4;
                let knots = [0.0, 0.0, 0.0, m - w, m - 0.5 * w, m + 0.5 * w, m + w, 1.0, 1.0, 1.0];
                let wall = smooth_wall(&knots, &[1.0, 1.0, 1.0, least, 1.0, 1.0, 1.0]);
                both(&format!("dip len {len:e} least {least:e} levered {:e}", len * least), &wall, (a, b));
            }
        }
    }
    /// A second branch `gap` beside the first, along the whole net.
    #[test]
    fn beside() {
        for len in [1.0, 0.1, 1e-2, 1e-3] {
            for gap in [3e-2, 1e-2, 1e-3, 1e-4, 1e-5] {
                let wall = spline_wall(&[0.0, 1.0], &[0.0, 0.5 + 0.5 * gap, 1.0], &|_, y| if y < 0.5 { -0.5 } else if y < 0.9 { 0.5 * gap } else { -(0.5 - gap) + 0.5 * gap });
                both(&format!("beside len {len:e} gap {gap:e}"), &wall, (0.5 - 0.5 * len, 0.5 + 0.5 * len));
            }
        }
    }
    /// An edge past its net's domain, made and read.
    #[test]
    fn past() {
        let wall = smooth_wall(&[0.0, 0.0, 0.0, 1.0, 1.0, 1.0], &[1.0; 3]);
        for p in [(0.5, 1.0), (0.5, 1.0 + 1e-12), (0.5, 1.2), (-0.3, 0.5), (0.75, 0.25)] { both(&format!("past {p:?}"), &wall, p); }
    }
    /// Two charts, asked in either order of a proof held in one.
    #[test]
    fn charts_in_the_other_order() {
        let at = Point3::new;
        let wall = sheet([at(0.0, 0.0, 0.0), at(0.0, 1.0, 1.0), at(1.0, 0.0, 0.0), at(1.0, 1.0, 3.0)]);
        let flat = sheet([at(-1.0, 0.5, 0.0), at(-1.0, 0.5, 2.0), at(2.0, 0.5, 0.0), at(2.0, 0.5, 2.0)]);
        let cut = segment(at(0.0, 0.5, 0.5), at(1.0, 0.5, 1.5));
        let whole = at_the_door(&[], &cut, (0.0, 1.0), [&flat, &wall], band()).unwrap();
        // Its angle at the far end, where a swapped image reads the flat one.
        let long = |s: f64| s * band().escalate();
        for s in [1.05, 1.3, 1.6, 2.0, 3.0] {
            let p = (1.0 - long(s), 1.0);
            let a = at_the_door(&[&whole], &cut, p, [&flat, &wall], band()).is_ok();
            let b = at_the_door(&[&whole], &cut, p, [&wall, &flat], band()).is_ok();
            assert_eq!(a, b, "{s}");
        }
        at_the_door(&[&whole], &cut, (0.5, 1.0), [&wall, &flat], band()).unwrap();
    }
}
