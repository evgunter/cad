//! **How far a patch's piece over a rectangle reaches along a direction**,
//! cutting only the knot cells that the answer rests on ([`Pieces`]).
//!
//! [`NurbsSurface::rect_net`] cuts every knot cell the rectangle meets, and
//! on a wall of many turns there are thousands. The farthest of its points
//! along a direction is a cell's or two. A cell's piece is a convex
//! combination of the control points of its window, uncut, as it is of its
//! own cut net's, so the window's farthest bounds the cell's before it is
//! cut, and a cell whose window reaches no farther than another's cut net
//! is never cut.

use geom_core::spline::algebra::certainly_positive;
use geom_core::work::OnceShared;
use geom_core::{Bounds, Interval, Point3, Vec3};

use super::{NurbsSurface, RectCell, points, restricted_points};

/// The patch's piece over a rectangle, by knot cells
/// ([`NurbsSurface::rect_pieces`]).
#[derive(Debug)]
pub struct Pieces {
    surface: NurbsSurface<Interval>,
    cells: Vec<Cell>,
}

/// A knot cell and the part of the rectangle within it.
#[derive(Debug)]
struct Cell {
    spans: (usize, usize),
    ends: [(f64, f64); 2],
    /// The cell's own net, cut once a reading asks for it; `None` where a
    /// restriction refuses or a weight is not certified positive.
    cut: OnceShared<Option<Vec<Point3<Interval>>>>,
}

impl NurbsSurface<Interval> {
    /// **The patch restricted to `u × v`, to be read along directions**: the
    /// pieces whose nets, one after another, are [`Self::rect_net`]'s.
    ///
    /// `None` for a rectangle past the knot domain, one that meets no cell,
    /// and a weight over it not certified positive.
    pub fn rect_pieces(self, u: (f64, f64), v: (f64, f64)) -> Option<Pieces> {
        let cells: Vec<_> = (self.rect_cells(u, v)?.into_iter())
            .map(|RectCell { win, u, v }| {
                // The hull of the uncut window rests on this, and
                // `NurbsSurface::new` has shown it of every weight.
                let positive = (0..=win.span_u().degree()).all(|i| {
                    let row = win.row(i);
                    certainly_positive(&self.weights.values()[row..=row + win.span_v().degree()])
                });
                positive.then(|| Cell {
                    spans: (win.span_u().index(), win.span_v().index()),
                    ends: [u, v],
                    cut: OnceShared::new(),
                })
            })
            .collect::<Option<_>>()?;
        (!cells.is_empty()).then_some(Pieces {
            surface: self,
            cells,
        })
    }
}

impl Pieces {
    /// **How far the piece reaches from `from` along `n`**, whatever `n`'s
    /// length, bounded by its cells' windows and to be narrowed
    /// ([`Reach::narrow`]). `None` where a reading has no ends.
    pub fn reach(&self, from: Point3<Interval>, n: Vec3<Interval>) -> Option<Reach<'_>> {
        let along = (self.surface.control.iter())
            .map(|p| farthest(from, n, core::slice::from_ref(p)))
            .collect::<Vec<_>>();
        let mut cells = (self.cells.iter())
            .map(|cell| {
                let win = self.surface.window(cell.spans.0, cell.spans.1)?;
                (0..=win.span_u().degree())
                    .flat_map(|i| &along[win.row(i)..=win.row(i) + win.span_v().degree()])
                    .try_fold(f64::NEG_INFINITY, |far, at| Some(far.max((*at)?)))
                    .map(|far| (far, cell))
            })
            .collect::<Option<Vec<_>>>()?;
        cells.sort_by(|(x, _), (y, _)| x.total_cmp(y));
        Some(Reach {
            surface: &self.surface,
            from,
            n,
            uncut: cells,
            cut: f64::NEG_INFINITY,
        })
    }
}

/// The farthest of `points` from `from` along `n`; `None` where a reading has
/// no ends.
fn farthest(from: Point3<Interval>, n: Vec3<Interval>, points: &[Point3<Interval>]) -> Option<f64> {
    (points.iter()).try_fold(f64::NEG_INFINITY, |far, p| {
        Some(far.max((*p - from).dot(n).ends()?.hi()))
    })
}

/// **How far a patch's piece reaches along a direction**, between two bounds
/// ([`Pieces::reach`]).
#[derive(Debug)]
pub struct Reach<'a> {
    surface: &'a NurbsSurface<Interval>,
    from: Point3<Interval>,
    n: Vec3<Interval>,
    /// The cells not cut along this direction with their windows' reaches,
    /// the farthest last.
    uncut: Vec<(f64, &'a Cell)>,
    /// How far the cut cells' nets reach.
    cut: f64,
}

impl Reach<'_> {
    /// No point of the piece is farther.
    pub fn most(&self) -> f64 {
        (self.uncut.last()).map_or(self.cut, |(far, _)| far.max(self.cut))
    }

    /// What [`Self::most`] comes to once narrowed all the way is no less.
    /// That is no more than the farthest of [`NurbsSurface::rect_net`]'s
    /// points, and where the net has width it may be less: a cell whose
    /// window answers is not cut, and a cut widens a net.
    pub fn least(&self) -> f64 {
        self.cut
    }

    /// Cuts the cell that may reach farthest. Once [`Self::most`] and
    /// [`Self::least`] are one there is nothing to narrow. `None` where the
    /// cell's net is refused or a reading of it has no ends.
    pub fn narrow(&mut self) -> Option<()> {
        if self.most() <= self.cut {
            return Some(());
        }
        let Some(&(_, cell)) = self.uncut.last() else {
            return Some(());
        };
        let cut = cell.cut.get_or_init(|| {
            let win = self.surface.window(cell.spans.0, cell.spans.1)?;
            restricted_points(win, points(cell.ends[0]), points(cell.ends[1]))
        });
        // A cell that is refused stays uncut, and its window's reach stands.
        self.cut = (self.cut).max(farthest(self.from, self.n, cut.as_ref()?)?);
        self.uncut.pop();
        Some(())
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use geom_core::KnotVector;
    use geom_core::scalar_map::Included as _;
    use test_utils::fuzz;

    use super::*;

    fn point(x: f64) -> Interval {
        Interval::from_bounds(x, x)
    }

    fn vector([x, y, z]: [f64; 3]) -> Vec3<Interval> {
        Vec3::new(point(x), point(y), point(z))
    }

    /// Knots over `0..=cells`, each inner one once or, where `twice` says,
    /// twice.
    fn knots(p: usize, cells: usize, mut twice: impl FnMut() -> bool) -> KnotVector {
        let mut held = vec![0.0; p + 1];
        for k in 1..cells {
            #[allow(clippy::cast_precision_loss)]
            let at = k as f64;
            held.push(at);
            if p > 1 && twice() {
                held.push(at);
            }
        }
        #[allow(clippy::cast_precision_loss)]
        held.extend(core::iter::repeat_n(cells as f64, p + 1));
        KnotVector::clamped(held, p).unwrap()
    }

    /// **Narrowed all the way, a reach is the farthest of the restricted
    /// net's points, and is between its bounds all along**: random rational
    /// nets, rectangles of part of a cell to all of them, and directions of
    /// any length. A cell left uncut that reaches farther, or one bounded by
    /// another's window, reads short here.
    #[test]
    fn a_reach_narrows_to_the_farthest_of_the_restricted_net() {
        let mut rng = fuzz::start("pieces::reach");
        for case in 0..fuzz::scaled(40) {
            let (p, q) = (1 + case % 4, 1 + (case / 4) % 4);
            let (cu, cv) = (1 + rng.below(4), 1 + rng.below(9));
            let ku = knots(p, cu, || rng.below(4) == 0);
            let kv = knots(q, cv, || rng.below(4) == 0);
            let count = ku.control_count() * kv.control_count();
            let mut at = || [(); 3].map(|()| rng.range(-1.0, 1.0));
            let control = (0..count).map(|_| {
                let [x, y, z] = at();
                Point3::new(x, y, z)
            });
            let (control, from, n) = (control.collect(), at(), at());
            let weights = (0..count).map(|_| rng.range(0.2, 3.0)).collect();
            let net = NurbsSurface::new(ku, kv, control, weights)
                .unwrap()
                .included::<Interval>();
            #[allow(clippy::cast_precision_loss)]
            let mut window = |cells: usize| {
                let (a, b) = (rng.range(0.0, 1.0), rng.range(0.0, 1.0));
                let whole = rng.below(3) == 0;
                let (a, b) = if whole {
                    (0.0, 1.0)
                } else {
                    (a.min(b), a.max(b))
                };
                (a * cells as f64, b * cells as f64)
            };
            let (u, v) = (window(cu), window(cv));
            let (from, n) = (Point3::origin() + vector(from), vector(n));
            let want = farthest(from, n, &net.rect_net(u, v).unwrap()).unwrap();
            let pieces = net.rect_pieces(u, v).unwrap();
            // Twice: the second reading finds the cells cut.
            for _ in 0..2 {
                let mut reach = pieces.reach(from, n).unwrap();
                let mut steps = 0;
                while reach.most() > reach.least() {
                    let slip = 1e-12;
                    assert!(
                        reach.least() <= want && want <= reach.most() + slip,
                        "case {case}: {want} outside {}..{} - {}",
                        reach.least(),
                        reach.most(),
                        fuzz::replay()
                    );
                    reach.narrow().unwrap();
                    steps += 1;
                }
                assert!(steps <= pieces.cells.len());
                assert!(
                    (reach.most() - want).abs() <= 1e-12,
                    "case {case}: narrowed to {}, the net's farthest is {want} - {}",
                    reach.most(),
                    fuzz::replay()
                );
            }
        }
    }

    /// **A long wall is cut where it reaches farthest, and nowhere else**: a
    /// ribbon wound forty times about an axis, twelve cells a turn. Along
    /// the axis one cell answers. Across it every turn reaches as far, and
    /// no cell is cut but those about each turn's own farthest.
    #[test]
    fn a_long_wall_is_cut_only_where_it_reaches_farthest() {
        let (turns, a_turn) = (40, 12);
        let cells = turns * a_turn;
        let (ku, kv) = (knots(1, 1, || false), knots(3, cells, || false));
        let control = (0..2).flat_map(|i| {
            (0..kv.control_count()).map(move |k| {
                #[allow(clippy::cast_precision_loss)]
                let angle = k as f64 / a_turn as f64 * core::f64::consts::TAU;
                let radius = 1.0 + 0.5 * f64::from(i);
                Point3::new(radius * angle.cos(), radius * angle.sin(), 0.1 * angle)
            })
        });
        let control: Vec<_> = control.collect();
        let weights = vec![1.0; control.len()];
        #[allow(clippy::cast_precision_loss)]
        let v = (0.0, cells as f64);
        let read = |n: [f64; 3]| {
            let net = NurbsSurface::new(ku.clone(), kv.clone(), control.clone(), weights.clone());
            let net = net.unwrap().included::<Interval>();
            let pieces = net.rect_pieces((0.0, 1.0), v).unwrap();
            let mut reach = pieces.reach(Point3::origin(), vector(n)).unwrap();
            while reach.most() > reach.least() {
                reach.narrow().unwrap();
            }
            (pieces.cells.iter())
                .filter(|cell| cell.cut.get().is_some())
                .count()
        };
        assert_eq!(read([0.0, 0.0, 1.0]), 1);
        assert!(read([1.0, 0.0, 0.0]) <= 4 * turns);
    }

    /// A rectangle past the domain has no pieces.
    #[test]
    fn a_rectangle_past_the_domain_has_no_pieces() {
        let line = || knots(1, 1, || false);
        let square = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)];
        let control = square.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec();
        let net = NurbsSurface::new(line(), line(), control, vec![1.0; 4]).unwrap();
        let net = net.included::<Interval>();
        assert!(net.clone().rect_pieces((0.0, 1.0), (0.0, 1.0)).is_some());
        assert!(net.clone().rect_pieces((-0.1, 1.0), (0.0, 1.0)).is_none());
        assert!(net.rect_pieces((0.0, 1.0), (0.5, 1.5)).is_none());
    }
}
