//! **The regularity sweep of a spline × implicit pose**: stage 3 of the
//! pair's classification (C5), for `φ = f∘S`. Against a plane `φ` is
//! the height of the wall's point over it, `φ = n·(S − o)`, and
//! `∇φ = n·[S_u S_v]`, so `∇φ` bounded off zero is the wall's normal
//! bounded off `±n`; against a cylinder, sphere or torus `φ` is its
//! canonical form along the wall ([`ImplicitForm`]), and `∇φ = ∇f(S)·[S_u S_v]`.
//!
//! The wall's knot rectangle is swept by the chart lane's one
//! recursion ([`sweep_chart_regular`], shared with seeding and C3's
//! accounting), to the accounting floor. A cell is:
//!
//! - **excluded** where `φ` over it is decided past the band
//!   (`spline_sweep_excluded`): the partner's form `f` over the cell's
//!   box, a floor in metres ([`ImplicitForm::floor_metres`]), the
//!   plane's `f = z` in its frame among them. So is `φ − c` for every `c`
//!   within the band, the band read in metres;
//! - **regular** where the wall's slope off the partner along `u` or
//!   `v`, `∇f·S_d / (sup‖∇f‖·sup‖S_d‖)` on the closed cell's derivative
//!   boxes ([`NurbsBoxes::deriv_box_closed`], [`NurbsBoxes::speed_sup`])
//!   and `∇f` over the cell's box (the plane's unit normal), its
//!   numerator met with `∇φ`'s mean-value form about the cell's middle
//!   ([`second_order`]), levered by the feature extent, is decided off
//!   zero (`spline_sweep_regular`), as the march decides
//!   transversality;
//! - **claimed** where a decided critical point's region holds it;
//! - otherwise read for a critical point at its own width ([`critical`]),
//!   and halved where none claims it, down to the floor.
//!
//! **What the verdict proves.** Let every cell be regular or excluded,
//! and every excluded cell that is not regular be joined to the
//! rectangle's boundary through cells excluded on its own side of the
//! plane (cells joined where their closed rectangles meet). Then for
//! every `c` within the band no component of `φ = c` is closed inside
//! the rectangle. Such a component avoids the excluded cells, so it lies
//! where `∇φ ≠ 0`, a simple closed curve bounding a disc `D` inside the
//! rectangle, and `φ` takes an extremum at a point `p` inside `D` where
//! `∇φ = 0`: `p` lies in a cell that is not regular. Its chain of
//! excluded cells is a connected set from `p` to the rectangle's
//! boundary, outside `D`, on which `φ − c` keeps one sign, yet it must
//! cross `∂D`, where `φ = c`. A critical point the band excludes but a
//! loop of the section encloses (a dome's top above the plane cutting
//! it) is never joined so, and declines.
//!
//! **Outside the decided touches.** A critical point decided of value
//! zero ([`critical`]) is exempt from the join:
//! about a touch, `φ`'s level sets at values within the band are small
//! closed curves, the touch itself at the zero level, so the verdict is
//! that no component closes outside the decided points, which are the
//! section there. An extremum `p` of the argument above lies in a
//! decided point's region, where it is that point, or in a cell the
//! argument reaches.
//!
//! That each component ends where the boundary pass found a crossing or
//! a region, the sides the verdict names, rests on stage 2 having
//! refused every graze of a side ([`crate::ssi::boundary`]'s pass): a
//! component touching a side without crossing it leaves no crossing
//! there. That the verdict covers the zero set at all rests on stage 1:
//! a wall within the band of the partner everywhere has no level set the
//! band parts from its neighbours, and its cells can each read regular.
//!
//! **The crease pass.** The argument needs `∇φ` continuous, which a
//! crease (a knot of multiplicity at least the degree) breaks: each
//! side's one-sided gradient may be off zero while `φ` peaks along the
//! crease. So the rectangle is cut at its creases and each piece swept as
//! above, and each crease line is read along itself, its pieces excluded
//! or regular along the line (`∇f·S_d` off zero, `d` the line's own
//! direction, continuous across the crease), down to the floor; each
//! crossing of two creases is read as a point, which must be excluded.
//! An extremum `p` on a crease line, not at a crossing, is a critical
//! point of `φ` along it, so it lies in a piece not regular along the
//! line; at a crossing it is that point; either way the join reaches it
//! as it reaches a cell, the crease's excluded pieces and points among
//! the cells it joins.
//!
//! **A cell neither regular nor excluded**, at whatever width, is read
//! as a critical point (C5): the cell widened about itself by [`WIDEN`]
//! of its width each way, cut to its piece, is handed to the Krawczyk
//! operator on `φ`'s Hessian ([`critical`]). Where the operator proves
//! `∇φ`'s one zero there:
//!
//! - decided Zero, a touch or a node, the point is listed, with its
//!   region: the widest box centred on it that the operator proves holds
//!   that one zero, up to a share of its piece. Every cell the region
//!   holds is accounted by the point, whatever its width, and is halved no
//!   further;
//! - its value decided past the band, it is no section point, and the
//!   cell is halved on, as where nothing is proved;
//! - otherwise (its value in band but not decided zero, or its Hessian's
//!   determinant straddling zero) the sweep declines at
//!   [`Declined::Floor`], and a plane's pose falls to C3's whole reading.
//!
//! A cell still unread at the floor declines the sweep there too.

use std::cell::{Cell, OnceCell, RefCell};

use geom_core::bisect::{Budget, Exhausted, Step, bisect_within};
use geom_core::interval::certification::Certification;
use geom_core::k_stats::decide;
use geom_core::{Band, Interval, Margin, Sign, Vec3};

use crate::ssi::SsiError;
use crate::ssi::enclose::{JetOrder, NurbsBoxes, UvWindow};
use crate::ssi::exhaust::{SweepFloor, UvRect, sweep_chart_regular};
use crate::ssi::node::{self, Jets};
use crate::ssi::residual::ImplicitForm;

mod critical;

use critical::Point;
pub(in crate::pair_section) use critical::{Critical, Kind, NODE_BOX, NodeFrame};

/// **The partner the sweep reads `φ` of**: its form, a plane's read at
/// its pivot.
pub(super) type Phi<'a> = &'a ImplicitForm;

/// What the sweep answers.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Sweep {
    /// The critical points of `φ` within the band, each decided Zero, and
    /// outside them no component of the section is closed in the wall's
    /// chart.
    LoopFree(Vec<Critical>),
    /// The sweep proves nothing: the pose is read whole.
    Declined(Declined),
    /// Every critical point decided, and the section's components may
    /// close about a point the sweep excludes ([`Declined::Enclosed`]):
    /// the pose is read whole with the decided points handed in, as a
    /// loop through a node is. Where the enclosed point lies is not
    /// kept: the whole reading finds every loop wherever it lies.
    Enclosing {
        /// The critical points of `φ` within the band, each decided Zero.
        decided: Vec<Critical>,
    },
}

/// Why the sweep declined.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Declined {
    /// The wall's gradient jumps inside a rectangle between its creases.
    Crease,
    /// A cell neither regular nor excluded at the floor, at its centre; a
    /// critical point proved alone but not decided, at the point: its
    /// Hessian's determinant straddling zero, or its value in band but
    /// not decided zero; or a piece of a crease line, or a crossing of
    /// two, neither regular along the line nor excluded.
    Floor((f64, f64)),
    /// The shared recursion's cell budget ran out.
    Budget,
    /// A cell that is not regular, excluded on one side, and joined to
    /// the rectangle's boundary through no cell excluded on that side: a
    /// critical point a loop of the section may enclose, as `[u0, u1,
    /// v0, v1]`.
    Enclosed([f64; 4]),
    /// The rectangle has no domain, or an enclosure refused.
    Unread,
    /// Two decided critical points' boxes meet, the second at this
    /// point: a march entering the overlap would enter both, so neither
    /// is a node end the reading can name.
    Overlap((f64, f64)),
}

/// An excluded cell: the side of the plane it lies on (`true` above),
/// and whether it is regular too.
#[derive(Clone, Copy, Debug)]
struct Excluded {
    cell: UvRect,
    above: bool,
    regular: bool,
}

/// **The sweep of a wall against its partner `phi`** to `floor`, at
/// `band` (module docs); `extent` is the feature extent the slopes are
/// levered by, the net ball's diameter
/// ([`crate::ExtentBall::certified_diameter`]).
pub(super) fn sweep(
    boxes: &NurbsBoxes<'_, f64>,
    phi: Phi<'_>,
    floor: SweepFloor<UvRect>,
    band: Band,
    extent: geom_core::Lever<Interval>,
) -> Sweep {
    let net = boxes.surface();
    let (ud, vd) = (net.knot_values_u().domain(), net.knot_values_v().domain());
    let root = UvRect { u: ud, v: vd };
    // Both callers mint the floor over the wall's own knot rectangle
    // (`ImplicitWall::of`, through `ImplicitSection::of`).
    debug_assert_eq!(
        floor.root(),
        root,
        "the floor is minted over the wall's rectangle"
    );
    if root.window().is_none() {
        return Sweep::Declined(Declined::Unread);
    }
    let off_as = |name, margin| {
        matches!(
            decide(name, margin, band),
            Ok(Sign::Positive | Sign::Negative)
        )
    };
    // `∇f` over a window, and an upper bound on its length there.
    let gradient = |w: UvWindow| {
        let q = phi.framed(boxes.rect_box(w));
        (
            phi.gradient(q),
            Interval::from_certified(phi.gradient_sup(q)),
        )
    };
    // The wall's slope off the partner along `u` (`along_u`) or `v` over
    // a window, decided off zero: `∇φ`'s partial there read at first
    // order, met with `second`'s reading of it where that certifies.
    let slope_off = |w: UvWindow, along_u: bool, second: &dyn Fn() -> Interval| {
        let (n, length) = gradient(w);
        let speed = boxes.speed_sup(w, along_u);
        if !(speed.is_finite() && speed > 0.0) {
            return false;
        }
        let d = boxes.deriv_box_closed(w, along_u);
        let speed = Interval::from_certified(speed);
        let first = sine(n, length, Vec3::new(d.x, d.y, d.z), speed);
        let second = second() / (length * speed);
        let slope = if second.is_certified() {
            first.meet(second)
        } else {
            first
        };
        off_as("spline_sweep_regular", Margin::levered(slope, extent))
    };
    let regular = |cell: UvRect| {
        let second = OnceCell::new();
        let partial = |k: usize| second.get_or_init(|| second_order(boxes, phi, cell))[k];
        cell.window().is_some_and(|w| {
            slope_off(w, true, &|| partial(0)) || slope_off(w, false, &|| partial(1))
        })
    };
    // `φ` over a cell, in metres: a floor on its distance, signed.
    let value = |cell: UvRect| {
        let b = cell
            .window()
            .map_or_else(crate::ssi::enclose::refused_box, |w| boxes.rect_box(w));
        let q = phi.framed(b);
        let metres = phi.floor_metres(phi.value(q), q);
        if metres.is_certified() {
            Ok(metres)
        } else {
            Err(SsiError::UnsupportedCertificate {
                what: "a partner's form over a cell of the wall does not certify",
            })
        }
    };
    // The side of the partner a cell is decided on (`true` above), or
    // `None` where it is not excluded.
    let side = |cell: UvRect, metres: Interval| {
        match decide("spline_sweep_excluded", Margin::of(metres), band) {
            Ok(Sign::Positive) => Some(true),
            Ok(Sign::Negative) => Some(false),
            _ => None,
        }
        .filter(|_| cell.window().is_some())
    };
    let excluded = RefCell::new(Vec::new());
    // The points decided so far; why the sweep stopped, once it has.
    let decided: RefCell<Vec<Critical>> = RefCell::new(Vec::new());
    let stopped: Cell<Option<Declined>> = Cell::new(None);
    let claimed = |cell: UvRect| decided.borrow().iter().any(|d| cell.contained_in(d.region));
    // A cell neither excluded nor regular, read for a critical point
    // (module docs): whether a point's region now claims it. Once the
    // sweep has stopped no cell is read, and the walk runs to the floor.
    let point = |cell: UvRect, sub: UvRect| {
        if stopped.get().is_some() {
            return false;
        }
        let (hu, hv) = (WIDEN * (cell.u.1 - cell.u.0), WIDEN * (cell.v.1 - cell.v.0));
        let x = UvRect {
            u: ((cell.u.0 - hu).max(sub.u.0), (cell.u.1 + hu).min(sub.u.1)),
            v: ((cell.v.0 - hv).max(sub.v.0), (cell.v.1 + hv).min(sub.v.1)),
        };
        let read = critical::decide(boxes, phi, (x, sub), band, &decided.borrow());
        match read {
            Point::Open => false,
            Point::Undecided(at) => {
                stopped.set(Some(Declined::Floor(at)));
                false
            }
            Point::Decided(c) => {
                let claims = cell.contained_in(c.region);
                decided.borrow_mut().push(*c);
                claims
            }
        }
    };
    let (cu, cv) = (
        creases(net.knot_values_u(), ud),
        creases(net.knot_values_v(), vd),
    );
    for sub in pieces(root, &cu, &cv) {
        let Some(w) = sub.window() else {
            return Sweep::Declined(Declined::Unread);
        };
        if !boxes.first_order_continuous_in(w) {
            return Sweep::Declined(Declined::Crease);
        }
        let Some(within) = floor.within(sub) else {
            return Sweep::Declined(Declined::Unread);
        };
        let read = sweep_chart_regular(
            value,
            within,
            |cell, metres| {
                let Some(above) = side(cell, metres) else {
                    return false;
                };
                excluded.borrow_mut().push(Excluded {
                    cell,
                    above,
                    regular: regular(cell),
                });
                true
            },
            &|cell| claimed(cell) || regular(cell) || point(cell, sub),
            &|cell| {
                if stopped.get().is_none() {
                    stopped.set(Some(Declined::Floor((
                        geom::mid_param(cell.u.0, cell.u.1),
                        geom::mid_param(cell.v.0, cell.v.1),
                    ))));
                }
            },
        );
        match read {
            Err(SsiError::CellBudget { .. }) => return Sweep::Declined(Declined::Budget),
            Err(_) => return Sweep::Declined(Declined::Unread),
            Ok(()) => {}
        }
        if let Some(declined) = stopped.get() {
            return Sweep::Declined(declined);
        }
    }
    let decided = decided.into_inner();
    // The crease pass: each crease line read along itself, and each
    // crossing of two read as a point.
    let iv = |r: (f64, f64)| Interval::from_bounds(r.0, r.1);
    let lines = cu
        .iter()
        .map(|&k| (UvRect { u: (k, k), v: vd }, false))
        .chain(cv.iter().map(|&k| (UvRect { u: ud, v: (k, k) }, true)));
    // Each axis's interior knots, at which a line is cut before it is
    // read. A piece is read open at a knot it is cut at, one float in, so
    // the jet reads that span's polynomial alone: at a closed knot it would
    // hull the next span's too. A crossing of two creases is then read by
    // the crossing pass below and by no line piece, and an extremum at a
    // knot that is no crease has a derivative along the line that is
    // continuous and zero there, which the pieces beside it read.
    let knots = |k: &geom_core::spline::Knots<f64>, d: (f64, f64)| {
        k.breakpoints()
            .filter(|&t| d.0 < t && t < d.1)
            .collect::<Vec<_>>()
    };
    let (ku, kv) = (
        knots(net.knot_values_u(), ud),
        knots(net.knot_values_v(), vd),
    );
    for (line, along_u) in lines {
        let cuts = if along_u { &ku } else { &kv };
        let roots = pieces(
            line,
            if along_u { cuts } else { &[] },
            if along_u { &[] } else { cuts },
        );
        let walked = bisect_within(
            roots,
            &mut Budget::new(crate::ssi::exhaust::SSI_MAX_CELLS),
            |piece| {
                let open = |(a, b): (f64, f64)| {
                    let a = if cuts.contains(&a) { a.next_up() } else { a };
                    let b = if cuts.contains(&b) { b.next_down() } else { b };
                    Interval::from_bounds(a, b.max(a))
                };
                let at = if along_u {
                    (open(piece.u), iv(piece.v))
                } else {
                    (iv(piece.u), open(piece.v))
                };
                let (metres, slope) = critical::along_line(boxes, phi, at, along_u);
                // A reading that does not certify is halved as an undecided
                // one is, down to the floor.
                let read = metres.is_certified() && slope.is_certified();
                let along = read && off_as("spline_sweep_regular", Margin::levered(slope, extent));
                if let Some(above) = side(piece, metres).filter(|_| read) {
                    excluded.borrow_mut().push(Excluded {
                        cell: piece,
                        above,
                        regular: along,
                    });
                    return Step::Settled;
                }
                if along {
                    return Step::Settled;
                }
                let (a, b) = if along_u { piece.u } else { piece.v };
                if b - a <= floor.width() {
                    return Step::Stop(Sweep::Declined(Declined::Floor((
                        geom::mid_param(piece.u.0, piece.u.1),
                        geom::mid_param(piece.v.0, piece.v.1),
                    ))));
                }
                let m = geom::mid_param(a, b);
                Step::Halve(if along_u {
                    [UvRect { u: (a, m), ..piece }, UvRect { u: (m, b), ..piece }]
                } else {
                    [UvRect { v: (a, m), ..piece }, UvRect { v: (m, b), ..piece }]
                })
            },
        );
        match walked {
            Ok(None) => {}
            Ok(Some(declined)) => return declined,
            Err(Exhausted) => return Sweep::Declined(Declined::Budget),
        }
    }
    for &ku in &cu {
        for &kv in &cv {
            let point = UvRect {
                u: (ku, ku),
                v: (kv, kv),
            };
            let read = critical::at_crossing(boxes, phi, (ku, kv));
            let Some(above) = side(point, read) else {
                return Sweep::Declined(Declined::Floor((ku, kv)));
            };
            excluded.borrow_mut().push(Excluded {
                cell: point,
                above,
                regular: false,
            });
        }
    }
    if let Some(at) = overlapping(&decided) {
        return Sweep::Declined(Declined::Overlap(at));
    }
    match joined(&excluded.into_inner(), root) {
        Sweep::LoopFree(_) => Sweep::LoopFree(decided),
        Sweep::Declined(Declined::Enclosed(_)) if !decided.is_empty() => {
            Sweep::Enclosing { decided }
        }
        declined => declined,
    }
}

/// **`∇φ` over a cell at second order**, by the mean-value form about
/// its middle `m`: `∇φ(m) + H·(X − m)`, `H` `φ`'s Hessian over the
/// closed cell `X` ([`node::read`]). Sound where `∇φ` is continuous over
/// the cell, as it is inside a piece between creases: where a knot
/// inside the cell breaks the second derivatives, `H` hulls each span's.
/// About a critical point whose Hessian is small beside either surface's
/// curvature, this is the reading that shrinks with the cell's distance
/// from the point; the first-order one is as wide as the curvature.
fn second_order(boxes: &NurbsBoxes<'_, f64>, phi: Phi<'_>, cell: UvRect) -> [Interval; 2] {
    let jets: &Jets<'_> = boxes;
    let iv = |r: (f64, f64)| Interval::from_bounds(r.0, r.1);
    let (x, m) = (
        [iv(cell.u), iv(cell.v)],
        [
            geom::mid_param(cell.u.0, cell.u.1),
            geom::mid_param(cell.v.0, cell.v.1),
        ],
    );
    let at = |k: usize| Interval::point(m[k]);
    let g = node::read(jets, phi, (at(0), at(1)), JetOrder::First).gradient;
    let h = node::read(jets, phi, (x[0], x[1]), JetOrder::Second).hessian;
    let d = [x[0] - at(0), x[1] - at(1)];
    [0, 1].map(|k| g[k] + h[k][0] * d[0] + h[k][1] * d[1])
}

/// How far a cell is widened about itself, each way, as a fraction of
/// its width along that axis, before its critical point is read (D9, a
/// fixed rule): a zero on the cell's edge then lies inside the box the
/// Krawczyk test reads.
const WIDEN: f64 = 0.5;

/// **Where two decided points' boxes meet**, the later point's chart
/// point, if anywhere: a march entering the overlap would enter both, so
/// the sweep declines ([`Declined::Overlap`]). No wall the rows sweep
/// reaches it, so the rule is rowed on its own.
pub(super) fn overlapping(decided: &[Critical]) -> Option<(f64, f64)> {
    decided.iter().enumerate().find_map(|(i, a)| {
        decided[i + 1..]
            .iter()
            .find(|b| a.region.meets(b.region))
            .map(|b| b.at)
    })
}

/// **The wall's slope off the partner along a direction `d`**, a sine:
/// `∇f·d` over an upper bound `g_len` on `‖∇f‖` times one, `d_len`, on
/// `‖d‖`. The sweep's cells and the crease pass's line pieces read it
/// alike, the one levered by the feature extent against the band.
pub(super) fn sine(
    g: Vec3<Interval>,
    g_len: Interval,
    d: Vec3<Interval>,
    d_len: Interval,
) -> Interval {
    g.dot(d) / (g_len * d_len)
}

/// The creases of `knots` strictly inside `domain`, ascending.
fn creases(knots: &geom_core::spline::Knots<f64>, domain: (f64, f64)) -> Vec<f64> {
    let mut out: Vec<f64> = knots
        .crease_values()
        .into_iter()
        .filter(|&k| domain.0 < k && k < domain.1)
        .collect();
    out.sort_by(f64::total_cmp);
    out.dedup();
    out
}

/// The rectangles `root` is cut into by the creases `cu` in `u` and `cv`
/// in `v`.
fn pieces(root: UvRect, cu: &[f64], cv: &[f64]) -> Vec<UvRect> {
    let cuts = |d: (f64, f64), k: &[f64]| {
        let mut b = vec![d.0];
        b.extend_from_slice(k);
        b.push(d.1);
        b.windows(2).map(|w| (w[0], w[1])).collect::<Vec<_>>()
    };
    let (us, vs) = (cuts(root.u, cu), cuts(root.v, cv));
    us.iter()
        .flat_map(|&u| vs.iter().map(move |&v| UvRect { u, v }))
        .collect()
}

/// The root of `i`'s class, its path halved on the way.
fn find(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

/// **Whether every excluded cell that is not regular is joined to the
/// rectangle's boundary** through cells excluded on its side, by
/// union-find over the cells that meet (module docs).
fn joined(cells: &[Excluded], root: UvRect) -> Sweep {
    let mut parent: Vec<usize> = (0..cells.len()).collect();
    let meets = UvRect::meets;
    let mut order: Vec<usize> = (0..cells.len()).collect();
    order.sort_by(|&a, &b| cells[a].cell.u.0.total_cmp(&cells[b].cell.u.0));
    for (k, &i) in order.iter().enumerate() {
        for &j in &order[k + 1..] {
            if cells[j].cell.u.0 > cells[i].cell.u.1 {
                break;
            }
            if cells[i].above == cells[j].above && meets(cells[i].cell, cells[j].cell) {
                let (a, b) = (find(&mut parent, i), find(&mut parent, j));
                parent[a] = b;
            }
        }
    }
    let on_boundary = |c: UvRect| {
        c.u.0 <= root.u.0 || c.u.1 >= root.u.1 || c.v.0 <= root.v.0 || c.v.1 >= root.v.1
    };
    let mut free = vec![false; cells.len()];
    for (i, c) in cells.iter().enumerate() {
        if on_boundary(c.cell) {
            let r = find(&mut parent, i);
            free[r] = true;
        }
    }
    for (i, c) in cells.iter().enumerate() {
        if !c.regular && !free[find(&mut parent, i)] {
            return Sweep::Declined(Declined::Enclosed([
                c.cell.u.0, c.cell.u.1, c.cell.v.0, c.cell.v.1,
            ]));
        }
    }
    Sweep::LoopFree(Vec::new())
}

/// The sweep of the pair `p`, `w` at `band`, read as the arm reads it.
#[cfg(test)]
#[allow(clippy::expect_used)]
fn swept(p: &geom::Surface<f64>, w: &geom::Surface<f64>, band: Band) -> Sweep {
    let pose = super::SplineImplicitPose::of(p, w).expect("a plane and a spline");
    let pivot = pose.pivot();
    let (reading, band) = pivot.reading(&pose, band).expect("the pair is read");
    sweep(
        reading.boxes(),
        reading.form(),
        reading.account_floor(),
        band,
        pose.ball().certified_diameter(),
    )
}

#[cfg(test)]
mod rows;
#[cfg(test)]
mod rows_review;
