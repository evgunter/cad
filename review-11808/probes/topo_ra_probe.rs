//! Review probes of PR 11808 in topo (a reviewer's own file).
use geom::{NurbsCurve2, NurbsSurface};
use geom_core::interval::certification::Certification as _;
use geom_core::spline::{KnotVector, Knots};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point2, Point3, Tol};

pub(crate) struct Rng(u64);
impl Rng {
    pub(crate) fn new(salt: u64) -> Self {
        let s = std::env::var("CAD_FUZZ_SEED")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(7u64);
        Self((s ^ salt).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }
    pub(crate) fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub(crate) fn within(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    pub(crate) fn log(&mut self, a: f64, b: f64) -> f64 {
        self.within(a.ln(), b.ln()).exp()
    }
    pub(crate) fn upto(&mut self, n: usize) -> usize {
        ((self.next() * n as f64) as usize).min(n - 1)
    }
}
pub(crate) fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}
pub(crate) fn kv(r: &mut Rng, p: usize, inner: usize) -> KnotVector {
    let mut k: Vec<f64> = (0..inner).map(|_| r.within(0.05, 0.95)).collect();
    k.sort_by(f64::total_cmp);
    KnotVector::clamped([vec![0.0; p + 1], k, vec![1.0; p + 1]].concat(), p).unwrap()
}
pub(crate) fn held(k: &KnotVector) -> Knots<Interval> {
    Knots::from(k.clone()).map(Interval::point).unwrap()
}
pub(crate) fn wb(r: &mut Rng, most: f64) -> (f64, f64) {
    let w = r.log(0.1, 10.0);
    let h = r.log(1e-15, most);
    (w * (1.0 - h), w * (1.0 + h))
}
pub(crate) fn member(r: &mut Rng, b: (f64, f64)) -> f64 {
    match r.upto(3) {
        0 => b.0,
        1 => b.1,
        _ => r.within(b.0, b.1),
    }
}
pub(crate) fn br(b: &(f64, f64)) -> Interval {
    Interval::from_bounds(b.0, b.1)
}

/// The Bezier cells of a wide chart hold its members: floors are lower bounds, boxes hold points,
/// after halvings and restrictions.
#[test]
fn ra_cells_of_a_wide_chart_hold_their_members() {
    let mut r = Rng::new(21);
    let (mut asked, mut none, mut nan) = (0, 0, 0);
    for case in 0..500 {
        let (pu, pv) = (1 + r.upto(3), 1 + r.upto(3));
        let (iu, iv) = (r.upto(3), r.upto(3));
        let (ku, kvv) = (kv(&mut r, pu, iu), kv(&mut r, pv, iv));
        let (nu, nv) = (pu + 1 + iu, pv + 1 + iv);
        let net: Vec<Point3<f64>> = (0..nu * nv)
            .map(|k| {
                Point3::new(
                    (k / nv) as f64 + r.next(),
                    (k % nv) as f64 + r.next(),
                    r.next(),
                )
            })
            .collect();
        let most = [1e-12, 1e-6, 1e-2, 0.5][case % 4];
        let rows: Vec<_> = (0..nu * nv).map(|_| wb(&mut r, most)).collect();
        let wide = NurbsSurface::new(
            held(&ku),
            held(&kvv),
            net.iter().map(|p| p.map(Interval::point)).collect(),
            rows.iter().map(br).collect(),
        )
        .unwrap();
        let Some(cells) = crate::spline_trim::bezier_cells(&wide) else {
            none += 1;
            continue;
        };
        for _ in 0..12 {
            let one = NurbsSurface::<f64>::new(
                ku.clone(),
                kvv.clone(),
                net.clone(),
                rows.iter().map(|b| member(&mut r, *b)).collect(),
            )
            .unwrap();
            let mut cell = cells[r.upto(cells.len())].clone();
            for _ in 0..r.upto(4) {
                let ((a, b), (c, d)) = cell.quartered();
                cell = [a, b, c, d][r.upto(4)].clone();
            }
            if r.next() < 0.5 {
                let (u, v) = (cell.rect.u, cell.rect.v);
                let sub = |r: &mut Rng, (a, b): (f64, f64)| {
                    let (x, y) = (r.within(a, b), r.within(a, b));
                    (x.min(y), x.max(y))
                };
                let rect = crate::spline_trim::Rect {
                    u: sub(&mut r, u),
                    v: sub(&mut r, v),
                };
                cell = cell.restricted(rect);
            }
            let (u, v) = (
                r.within(cell.rect.u.0, cell.rect.u.1),
                r.within(cell.rect.v.0, cell.rect.v.1),
            );
            let p = one.eval(u, v);
            let q = Point3::new(
                r.within(-3.0, 8.0),
                r.within(-3.0, 8.0),
                r.within(-3.0, 4.0),
            );
            let floor = cell.floor(q.map(Interval::point)).value();
            if floor.lo().is_nan() {
                nan += 1;
                continue;
            }
            asked += 1;
            assert!(
                floor.lo() <= p.distance(q) + 1e-10,
                "{case}: floor {floor:?} past {}",
                p.distance(q)
            );
            let there = cell.floor(p.map(Interval::point)).value();
            assert!(
                there.lo() <= 1e-10,
                "{case}: a member's own point is {there:?} off"
            );
            // two points of one cell are no further apart than its extent
            let (u2, v2) = (
                r.within(cell.rect.u.0, cell.rect.u.1),
                r.within(cell.rect.v.0, cell.rect.v.1),
            );
            let e = cell.extent();
            assert!(
                e.is_nan() || one.eval(u2, v2).distance(p) <= e + 1e-10,
                "{case}: extent {e}"
            );
        }
    }
    eprintln!("RA cells: asked {asked}, no cells {none}, poison {nan}");
}

/// A trim image over wide weights: every piece's box holds its members.
#[test]
fn ra_pieces_of_a_wide_image_hold_their_members() {
    let mut r = Rng::new(22);
    let (mut asked, mut none) = (0, 0);
    for case in 0..1500 {
        let p = 1 + r.upto(4);
        let inner = r.upto(4);
        let k = kv(&mut r, p, inner);
        let n = p + 1 + inner;
        let net: Vec<Point2<f64>> = (0..n)
            .map(|_| Point2::new(r.next() * 3.0, r.next()))
            .collect();
        let most = [1e-12, 1e-6, 1e-2, 0.5][case % 4];
        let rows: Vec<_> = (0..n).map(|_| wb(&mut r, most)).collect();
        let wide = NurbsCurve2::new(
            held(&k),
            net.iter().map(|p| p.map(Interval::point)).collect(),
            rows.iter().map(br).collect(),
        )
        .unwrap();
        let (a, b) = {
            let (x, y) = (r.next(), r.next());
            (x.min(y), x.max(y))
        };
        let o = [0.3, -0.7];
        let Some(pieces) = crate::spline_trim::bezier_pieces(&wide, a, b, o.map(Interval::point))
        else {
            none += 1;
            continue;
        };
        // pieces run over the breaks inside [a, b]
        let mut bk: Vec<f64> = k
            .knots()
            .iter()
            .copied()
            .filter(|x| a < *x && *x < b)
            .chain([a, b])
            .collect();
        bk.sort_by(f64::total_cmp);
        bk.dedup();
        assert_eq!(bk.len() - 1, pieces.len());
        for _ in 0..10 {
            let one = NurbsCurve2::<f64>::new(
                k.clone(),
                net.clone(),
                rows.iter().map(|b| member(&mut r, *b)).collect(),
            )
            .unwrap();
            let j = r.upto(pieces.len());
            let q = one.eval(r.within(bk[j], bk[j + 1]));
            for (axis, x) in [q.x - o[0], q.y - o[1]].into_iter().enumerate() {
                let (lo, hi) =
                    pieces[j]
                        .net
                        .iter()
                        .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), n| {
                            let c = n[axis] / n[2];
                            (l.min(c.lo()), h.max(c.hi()))
                        });
                asked += 1;
                assert!(
                    lo - 1e-11 <= x && x <= hi + 1e-11,
                    "{case}: {x} outside {lo} {hi}"
                );
            }
        }
    }
    eprintln!("RA pieces: asked {asked}, none {none}");
}
