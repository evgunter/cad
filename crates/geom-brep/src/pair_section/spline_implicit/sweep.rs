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
//!   and `∇f` over the cell's box (the plane's unit normal), levered by the feature extent, is decided off
//!   zero (`spline_sweep_regular`), as the march decides
//!   transversality;
//! - neither, and halved down to the floor, where it is a critical
//!   point's to decide ([`critical`]).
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
//! **Outside the decided touches.** A cluster of floor cells decided as a
//! critical point of value zero ([`critical`]) is exempt from the join:
//! about a touch, `φ`'s level sets at values within the band are small
//! closed curves, the touch itself at the zero level, so the verdict is
//! that no component closes outside the decided points, which are the
//! section there. An extremum `p` of the argument above lies in a
//! decided cluster, or in a cell the argument reaches.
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
//! **A cell at the floor** neither regular nor excluded is a critical
//! point of `φ` within the band, or one the boxes cannot tell from it.
//! The cells are clustered and each cluster decided ([`critical`]): a
//! touch or a node of value zero is decided Zero; anything else declines
//! the sweep at [`Declined::Floor`], and a plane's pose falls to C3's
//! whole reading. A decided point's region holds `∇φ`'s one zero, the
//! point, so every cell inside it is accounted by the point, whether it
//! is reached above the floor or at it. Past [`REGULAR_SURVIVORS`]
//! floor cells outside every region, the clusters held so far are
//! decided, and the cells their regions cover leave the count; the
//! clusters are decided again each time the count doubles, and past
//! [`REGULAR_HELD`] the sweep declines.

use std::cell::{Cell, OnceCell, RefCell};

use geom_core::bisect::{Budget, Exhausted, Step, bisect_within};
use geom_core::k_stats::decide;
use geom_core::{Band, Interval, Margin, Sign, Vec3};

use crate::ssi::SsiError;
use crate::ssi::enclose::{NurbsBoxes, UvWindow};
use crate::ssi::exhaust::{SweepFloor, UvRect, sweep_chart_regular};
use crate::ssi::residual::ImplicitForm;

mod critical;

use critical::Jets;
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
    /// A cell neither regular nor excluded at the floor, at its centre,
    /// whose critical point is not decided: not isolated, its Hessian
    /// singular, or its value not decided zero; or a piece of a crease
    /// line, or a crossing of two, neither regular along the line nor
    /// excluded.
    Floor((f64, f64)),
    /// The shared recursion's cell budget ran out, or more cells reached
    /// the floor outside every decided point's region than
    /// [`REGULAR_HELD`].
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
    // a window, decided off zero.
    let slope_off = |w: UvWindow, along_u: bool| {
        let (n, length) = gradient(w);
        let speed = boxes.speed_sup(w, along_u);
        if !(speed.is_finite() && speed > 0.0) {
            return false;
        }
        let d = boxes.deriv_box_closed(w, along_u);
        let slope = sine(
            n,
            length,
            Vec3::new(d.x, d.y, d.z),
            Interval::from_certified(speed),
        );
        off_as("spline_sweep_regular", Margin::levered(slope, extent))
    };
    let regular = |cell: UvRect| {
        cell.window().is_some_and(|w| {
            [true, false]
                .into_iter()
                .any(|along_u| slope_off(w, along_u))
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
    // The floor cells no decided point's region covers, each with its
    // piece; the points decided so far; the wall's jet, read once.
    let pending: RefCell<Vec<(UvRect, UvRect)>> = RefCell::new(Vec::new());
    let decided: RefCell<Vec<Critical>> = RefCell::new(Vec::new());
    let jets: OnceCell<Option<Jets>> = OnceCell::new();
    // How many cells `pending` holds before its clusters are decided.
    let batch_at = Cell::new(REGULAR_SURVIVORS);
    let claimed = |cell: UvRect| decided.borrow().iter().any(|d| cell.contained_in(d.region));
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
            &|cell| claimed(cell) || regular(cell),
            &|cell| {
                let mut pending = pending.borrow_mut();
                pending.push((cell, sub));
                if pending.len() <= batch_at.get() {
                    return true;
                }
                let Some(jets) = jets.get_or_init(|| Jets::of(net)) else {
                    return false;
                };
                let mut decided = decided.borrow_mut();
                settle(jets, phi, band, &pending, floor.width(), &mut decided);
                pending.retain(|&(c, _)| !decided.iter().any(|d| c.contained_in(d.region)));
                let held = pending.len();
                batch_at.set((2 * held).clamp(REGULAR_SURVIVORS, REGULAR_HELD));
                held <= REGULAR_HELD
            },
        );
        match read {
            Err(SsiError::CellBudget { .. }) => return Sweep::Declined(Declined::Budget),
            Err(_) => return Sweep::Declined(Declined::Unread),
            Ok(()) => {}
        }
        if pending.borrow().len() > REGULAR_HELD {
            return Sweep::Declined(Declined::Budget);
        }
    }
    let (mut decided, pending) = (decided.into_inner(), pending.into_inner());
    // The crease pass: each crease line read along itself, and each
    // crossing of two read as a point.
    let jets = (!cu.is_empty() || !cv.is_empty() || !pending.is_empty())
        .then(|| jets.get_or_init(|| Jets::of(net)).as_ref())
        .flatten();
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
                let Some(jets) = jets else {
                    return Step::Stop(Sweep::Declined(Declined::Unread));
                };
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
                let (metres, slope) = critical::along_line(jets, phi, at, along_u);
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
            let read =
                jets.map(|j| critical::along_line(j, phi, (iv(point.u), iv(point.v)), true).0);
            let Some(above) = read.and_then(|m| side(point, m)) else {
                return Sweep::Declined(Declined::Floor((ku, kv)));
            };
            excluded.borrow_mut().push(Excluded {
                cell: point,
                above,
                regular: false,
            });
        }
    }
    // The cells no reading decided, each cluster decided as one critical
    // point.
    if !pending.is_empty() {
        let Some(jets) = jets else {
            return Sweep::Declined(Declined::Unread);
        };
        if let Some(at) = settle(jets, phi, band, &pending, floor.width(), &mut decided) {
            return Sweep::Declined(Declined::Floor(at));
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

/// How many floor cells outside every decided point's region the sweep
/// holds before it decides the clusters they form (D9, a fixed rule).
/// After each such batch, the cells a decided point's region covers leave
/// the count, as every cell it covers is accounted by that point, and
/// the next batch waits until the count has doubled: a cluster whose box
/// did not yet reach its point, its cells so far all to one side of it,
/// is decided again with more of its cells.
pub(super) const REGULAR_SURVIVORS: usize = 256;

/// The most floor cells outside every decided point's region the sweep
/// holds (D9, a fixed rule): past it, after a batch, the sweep declines
/// ([`Declined::Budget`]). Below it no cell is dropped, and each cluster
/// is decided at the latest from every cell of it held when the sweep
/// ends. Past it, which points are decided hangs on the order the cells
/// reach the floor, as the clusters held at that count may not yet reach
/// their points: a weak node (`0.05(x − 0.4)(y − ½)` over the unit
/// square) declines.
pub(super) const REGULAR_HELD: usize = 4096;

/// **The clusters of the floor cells `pending` decided**, each with its
/// piece, into `decided`: a cluster decided as a point whose final box is
/// strictly inside its piece is added, unless a region already in
/// `decided` covers that box, whose one zero of `∇φ` it then is. The
/// middle of the first cluster not decided so, if any.
fn settle(
    jets: &Jets,
    phi: Phi<'_>,
    band: Band,
    pending: &[(UvRect, UvRect)],
    width: f64,
    decided: &mut Vec<Critical>,
) -> Option<(f64, f64)> {
    let centred: Vec<((f64, f64), UvRect)> = pending
        .iter()
        .map(|&(c, sub)| {
            (
                (geom::mid_param(c.u.0, c.u.1), geom::mid_param(c.v.0, c.v.1)),
                sub,
            )
        })
        .collect();
    let mut undecided = None;
    for (cluster, sub) in clusters(&centred, width) {
        match critical::decide(jets, phi, (cluster, sub), band) {
            Some(c)
                if c.cell.u.0 > sub.u.0
                    && c.cell.u.1 < sub.u.1
                    && c.cell.v.0 > sub.v.0
                    && c.cell.v.1 < sub.v.1 =>
            {
                if !decided.iter().any(|d| c.cell.contained_in(d.region)) {
                    decided.push(c);
                }
            }
            _ => {
                undecided = undecided.or(Some((
                    geom::mid_param(cluster.u.0, cluster.u.1),
                    geom::mid_param(cluster.v.0, cluster.v.1),
                )));
            }
        }
    }
    undecided
}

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

/// How far a cluster's box reaches past each of its cells' centres, in
/// floor widths ([`clusters`]): half a width covers the cell, the rest is
/// room for the Krawczyk test.
const CLUSTER_REACH: f64 = 1.5;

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

/// **The floor cells clustered**: cells within two floor widths of each
/// other in both coordinates, in one sub-rectangle, are one cluster, its
/// box their cells' hull widened by a floor width each way and cut to
/// the sub-rectangle.
///
/// The box must cover every cell of its cluster, since what the Krawczyk
/// test proves is about the box (its one zero of `∇φ`, and none beside
/// it), and a cell left partly outside it would leave part of an
/// unread cell undecided. A cell reaches the floor only once its widest
/// side is at most `width` (the shared recursion's floor test,
/// `cell.width() <= width`), so it lies within half a width of its centre
/// on both axes: the reach of [`CLUSTER_REACH`] widths covers it with a
/// width to spare, the room the test needs about a zero on a cell's
/// edge.
fn clusters(cells: &[((f64, f64), UvRect)], width: f64) -> Vec<(UvRect, UvRect)> {
    let mut parent: Vec<usize> = (0..cells.len()).collect();
    for i in 0..cells.len() {
        for j in i + 1..cells.len() {
            let ((a, sa), (b, sb)) = (cells[i], cells[j]);
            if sa == sb && (a.0 - b.0).abs() <= 2.0 * width && (a.1 - b.1).abs() <= 2.0 * width {
                let (ra, rb) = (find(&mut parent, i), find(&mut parent, j));
                parent[ra] = rb;
            }
        }
    }
    let mut out: Vec<(usize, UvRect, UvRect)> = Vec::new();
    for (i, &(c, sub)) in cells.iter().enumerate() {
        let r = find(&mut parent, i);
        let reach = CLUSTER_REACH * width;
        let cell = UvRect {
            u: ((c.0 - reach).max(sub.u.0), (c.0 + reach).min(sub.u.1)),
            v: ((c.1 - reach).max(sub.v.0), (c.1 + reach).min(sub.v.1)),
        };
        match out.iter_mut().find(|(k, _, _)| *k == r) {
            Some((_, hull, _)) => {
                *hull = UvRect {
                    u: (hull.u.0.min(cell.u.0), hull.u.1.max(cell.u.1)),
                    v: (hull.v.0.min(cell.v.0), hull.v.1.max(cell.v.1)),
                };
            }
            None => out.push((r, cell, sub)),
        }
    }
    out.into_iter().map(|(_, hull, sub)| (hull, sub)).collect()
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
