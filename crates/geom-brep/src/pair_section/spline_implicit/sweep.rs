//! **The regularity sweep of a spline × implicit pose**: stage 3 of the
//! pair's classification (C5), for `φ = f∘S`. Against a plane `φ` is
//! the height of the wall's point over it, `φ = n·(S − o)`, and
//! `∇φ = n·[S_u S_v]`, so `∇φ` bounded off zero is the wall's normal
//! bounded off `±n`; against a cylinder, cone, sphere or torus `φ` is its
//! canonical form along the wall ([`ImplicitForm`]), and `∇φ = ∇f(S)·[S_u S_v]`.
//!
//! The wall's knot rectangle is swept by the chart lane's one
//! recursion ([`sweep_chart_regular`], shared with seeding and C3's
//! accounting), to the accounting floor. A cell is:
//!
//! - **excluded** where `φ` over it is decided past the band
//!   (`CellRead::Excluded`): the partner's form `f` over the cell's
//!   box, a floor in metres ([`ImplicitForm::floor_metres`]), the
//!   plane's `f = z` in its frame among them. So is `φ − c` for every `c`
//!   within the band, the band read in metres;
//! - **regular** where the wall's slope off the partner along `u` or
//!   `v`, `∇f·S_d / (sup‖∇f‖·sup‖S_d‖)` on the closed cell's derivative
//!   boxes ([`NurbsBoxes::deriv_box_closed`], [`NurbsBoxes::speed_sup`])
//!   and `∇f` over the cell's box (the plane's unit normal), its
//!   numerator met with its readings about the cell's middle
//!   ([`crate::ssi::enclose::ClosedWindow::partial`]), levered by the feature extent, is decided off
//!   zero (`CellRead::Regular`), as the march decides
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
//! - its value not shown within the band, at its greatest magnitude past
//!   it, the cell is halved on, as where nothing is proved;
//! - its value in band but not decided zero, the sweep declines at
//!   [`Declined::InBand`], and the pose escalates;
//! - otherwise (its Hessian's determinant straddling zero) the sweep
//!   declines at [`Declined::Floor`], and the pose falls to C3's whole
//!   reading.
//!
//! A cell still unread at the floor declines the sweep there too.
//!
//! **Asked of two faces** ([`sweep_for`], [`super::faces`]), and not of
//! their surfaces, the sweep reads the same cells, and a cell the partner's
//! face does not reach is *set aside*: no point of a loop inside the face
//! lies in it, so it stands among the excluded cells in the join, on
//! neither side. The verdict is then of `φ = 0` alone, whose loops inside
//! the face avoid it, and not of the values about zero.

use std::cell::{Cell, RefCell};

use geom_core::bisect::{Budget, Exhausted, Step, bisect_within};
use geom_core::k_stats::{Wanting, decide_reported, gate_rejection};
use geom_core::{Band, Interval, Margin, Sign, SizedPass, Vec3};

use crate::ssi::SsiError;
use crate::ssi::enclose::{ChartPhi, NurbsBoxes};
use crate::ssi::exhaust::{REGULARITY_CELLS, SweepFloor, UvRect, sweep_chart_regular};
use crate::ssi::residual::ImplicitForm;

mod critical;

use critical::Point;
pub(in crate::pair_section) use critical::{Critical, Kind, NodeFrame};

geom_core::decisions! {
    /// What a cell of the spline sweep is decided on.
    pub enum CellRead {
        /// The section is regular in the cell.
        Regular,
        /// A piece of the wall stands off the partner: a cell, a piece of
        /// a crease line, a crossing of two, or a stretch of a side
        /// (`sides`).
        Excluded,
    }
}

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
    /// Hessian's determinant straddling zero, or its value or determinant
    /// not certified; or a piece of a crease line, or a crossing of two,
    /// neither regular along the line nor excluded. With the band's
    /// escalation where the cell's `φ` in metres reads within the band
    /// there, decided Zero or in band, off the record: the pose is then
    /// read whole, and only a refusal of the empty rests on it
    /// ([`Wanting::rests`]).
    Floor((f64, f64), Option<(geom_core::Indeterminate, Wanting)>),
    /// A critical point proved alone, its value in band but not decided
    /// zero, or a node whose distance from a cone's apex is, at the point:
    /// the band's escalation, which the pose answers
    /// (`crates/geom-brep/README.md`, anything in band escalates).
    InBand((f64, f64), geom_core::Indeterminate),
    /// A node within the band of a cone's apex ([`SingularPointRead::AtApex`]): the wall
    /// crosses itself where the cone has no tangent plane, so the node has
    /// no side to be listed with and the pose refuses.
    ///
    /// [`SingularPointRead::AtApex`]: crate::ssi::residual::SingularPointRead::AtApex
    Apex,
    /// The sweep's cells ran out ([`REGULARITY_CELLS`]), or the work of a
    /// reading for two faces ([`Faces::spent`]). Each is part of the
    /// construction: the pair is read whole.
    Budget,
    /// A cell that is not regular, excluded on one side, and joined to
    /// the rectangle's boundary through no cell excluded on that side: a
    /// critical point a loop of the section may enclose, as `[u0, u1,
    /// v0, v1]`.
    Enclosed([f64; 4]),
    /// The rectangle has no domain, or an enclosure refused.
    Unread,
    /// Read for two faces ([`Faces`]), a critical point decided Zero, at
    /// the point: a touch or a node the faces may share.
    Touch((f64, f64)),
    /// Read for two faces ([`Faces`]), a cell at an end of the partner's
    /// face that is not regular, in a patch that holds a live cell, as
    /// `[u0, u1, v0, v1]`: a loop there may run on inside the face.
    AtEnd([f64; 4]),
    /// Two decided critical points' boxes meet, the second at this
    /// point: a march entering the overlap would enter both, so neither
    /// is a node end the reading can name.
    Overlap((f64, f64)),
}

impl Declined {
    /// Puts back on the record what the sweep declined on in band at a floor
    /// cell, for a pose that refuses beside it.
    pub(super) fn rests(self) {
        if let Self::Floor(_, Some((_, read))) = self {
            let _ = read.rests();
        }
    }
}

/// A cell no point of a loop lies in: excluded, on the side of the plane
/// `above` names, or set aside ([`Faces`]), which has no side (`None`);
/// and whether it is regular too.
#[derive(Clone, Copy, Debug)]
struct Excluded {
    cell: UvRect,
    above: Option<bool>,
    regular: bool,
}

/// **How a cell stands against the partner's face** ([`super::faces`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stands {
    /// Decided past an end of the face: the wall there holds no point of it.
    Past,
    /// Past an end only to within the band's zero, where the face has an
    /// edge: the wall there holds points of the face only within the band
    /// of that edge.
    AtEnd,
    /// Neither: the wall there may run on inside the face.
    On,
}

/// **What the sweep is told where it is asked of two faces** and not of
/// their surfaces ([`super::faces`]).
pub(super) struct Faces<'a> {
    /// How a cell stands against the partner's face.
    pub(super) stands: &'a dyn Fn(UvRect) -> Stands,
    /// The widest a cell is taken at an end, as a fraction of the
    /// rectangle's width in each axis.
    pub(super) at_most: f64,
    /// Whether the readings have spent their budget.
    pub(super) spent: &'a dyn Fn() -> bool,
    /// The cells a loop may lie in, filled by the sweep: the regular ones
    /// neither excluded nor set aside.
    pub(super) live: RefCell<Vec<UvRect>>,
    /// Whether a cell at an end lay in a patch with a live cell, set by the
    /// sweep: a finer one may part the two.
    pub(super) joined: Cell<bool>,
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
    sweep_for(boxes, phi, floor, band, extent, None)
}

/// [`sweep`], of the two surfaces or, with `faces`, of the two faces
/// ([`super::faces`]): the wall past an end of the partner's face is set
/// aside, and a critical point decided Zero declines.
pub(super) fn sweep_for(
    boxes: &NurbsBoxes<'_, f64>,
    phi: Phi<'_>,
    floor: SweepFloor<UvRect>,
    band: Band,
    extent: geom_core::Lever<Interval>,
    faces: Option<&Faces<'_>>,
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
    let off_as = |name, margin| off(name, margin, band);
    let regular = |cell: UvRect| regular(boxes, phi, cell, extent, band);
    // `φ` over a cell, in metres: a floor on its distance, signed.
    let value = |cell: UvRect| value(boxes, phi, cell);
    let side = |cell: UvRect, metres: Interval| side(cell, metres, band);
    let in_band = |metres: Interval| {
        let (why, read) = Wanting::reading(
            "a pose the sweep declines at a floor cell is read whole",
            || in_band(metres, band),
        );
        why.map(|why| (why, read))
    };
    let cell_in_band = |cell: UvRect| value(cell).ok().and_then(in_band);
    let excluded = RefCell::new(Vec::new());
    // The cells taken at an end of the partner's face, and whether each is
    // regular.
    let at_end: RefCell<Vec<(UvRect, bool)>> = RefCell::new(Vec::new());
    let stands = |cell: UvRect| match faces.map(|f| (f, (f.stands)(cell))) {
        Some((f, Stands::AtEnd))
            if cell.u.1 - cell.u.0 > f.at_most * (ud.1 - ud.0)
                || cell.v.1 - cell.v.0 > f.at_most * (vd.1 - vd.0) =>
        {
            Stands::On
        }
        Some((_, stands)) => stands,
        None => Stands::On,
    };
    // Whether `cell`, on `above`'s side of the partner where it is
    // excluded, holds no point of a loop inside the face, or holds one only
    // at an end; it is listed with `regular` where so.
    let settled = |cell: UvRect, above: Option<bool>, regular: &dyn Fn() -> bool| {
        let gone = above.is_some()
            || match stands(cell) {
                Stands::Past => true,
                Stands::AtEnd => {
                    at_end.borrow_mut().push((cell, regular()));
                    return true;
                }
                Stands::On => false,
            };
        if gone {
            let regular = regular();
            excluded.borrow_mut().push(Excluded {
                cell,
                above,
                regular,
            });
        }
        gone
    };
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
        // A critical point past an end of the partner's face, or at one, is
        // the cells' to answer for: the cell that holds it is split until its
        // parts stand past the end or at it too, or are read otherwise.
        let off_face = |(u, v): (f64, f64)| {
            stands(UvRect {
                u: (u, u),
                v: (v, v),
            }) != Stands::On
        };
        match read {
            Point::Open => false,
            Point::Undecided(at) | Point::InBand(at, _) if off_face(at) => false,
            Point::Decided(c) if off_face(c.at) => false,
            Point::Undecided(at) => {
                stopped.set(Some(Declined::Floor(at, cell_in_band(cell))));
                false
            }
            Point::InBand(at, why) => {
                stopped.set(Some(Declined::InBand(at, why)));
                false
            }
            Point::Apex => {
                stopped.set(Some(Declined::Apex));
                false
            }
            Point::Decided(c) if faces.is_some() => {
                stopped.set(Some(Declined::Touch(c.at)));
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
                if let Some(f) = faces {
                    if stopped.get().is_none() && (f.spent)() {
                        stopped.set(Some(Declined::Budget));
                    }
                    // Nothing is read once the sweep has stopped, so the
                    // cells left are settled unread.
                    if stopped.get().is_some() {
                        return true;
                    }
                }
                settled(cell, side(cell, metres), &|| regular(cell))
            },
            &|cell| {
                if claimed(cell) {
                    return true;
                }
                if regular(cell) {
                    if let Some(f) = faces {
                        f.live.borrow_mut().push(cell);
                    }
                    return true;
                }
                point(cell, sub)
            },
            &|cell| {
                if stopped.get().is_none() {
                    stopped.set(Some(Declined::Floor(
                        (
                            geom::mid_param(cell.u.0, cell.u.1),
                            geom::mid_param(cell.v.0, cell.v.1),
                        ),
                        cell_in_band(cell),
                    )));
                }
            },
        );
        // Why the sweep stopped outranks how the walk to the floor ended.
        if let Some(declined) = stopped.get() {
            return Sweep::Declined(declined);
        }
        match read {
            Err(SsiError::CellBudget { .. }) => return Sweep::Declined(Declined::Budget),
            Err(_) => return Sweep::Declined(Declined::Unread),
            Ok(()) => {}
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
        let walked = bisect_within(roots, &mut Budget::new(REGULARITY_CELLS), |piece| {
            if faces.is_some_and(|f| (f.spent)()) {
                return Step::Stop(Sweep::Declined(Declined::Budget));
            }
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
            let along = read && off_as(CellRead::Regular, Margin::levered(slope, extent));
            if settled(piece, side(piece, metres).filter(|_| read), &|| along) {
                return Step::Settled;
            }
            if along {
                return Step::Settled;
            }
            let (a, b) = if along_u { piece.u } else { piece.v };
            if b - a <= floor.width() {
                return Step::Stop(Sweep::Declined(Declined::Floor(
                    (
                        geom::mid_param(piece.u.0, piece.u.1),
                        geom::mid_param(piece.v.0, piece.v.1),
                    ),
                    metres.is_certified().then(|| in_band(metres)).flatten(),
                )));
            }
            let m = geom::mid_param(a, b);
            Step::Halve(if along_u {
                [UvRect { u: (a, m), ..piece }, UvRect { u: (m, b), ..piece }]
            } else {
                [UvRect { v: (a, m), ..piece }, UvRect { v: (m, b), ..piece }]
            })
        });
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
            if !settled(point, side(point, read), &|| false) {
                return Sweep::Declined(Declined::Floor(
                    (ku, kv),
                    read.is_certified().then_some(read).and_then(in_band),
                ));
            }
        }
    }
    if let Some(at) = overlapping(&decided) {
        return Sweep::Declined(Declined::Overlap(at));
    }
    let mut excluded = excluded.into_inner();
    if let Some(f) = faces {
        // A border no point of a loop inside the face lies on.
        let barred = |b: UvRect| barred(boxes, phi, f.stands, b, band);
        let (at_end, mut live) = (at_end.into_inner(), f.live.borrow_mut());
        match patches(&at_end, &mut live, &barred) {
            Ok(apart) => {
                f.joined.set(apart.len() < at_end.len());
                excluded.extend(apart);
            }
            Err(c) => {
                f.joined.set(true);
                return Sweep::Declined(Declined::AtEnd([c.u.0, c.u.1, c.v.0, c.v.1]));
            }
        }
    }
    match joined(&excluded, root) {
        Sweep::LoopFree(_) => Sweep::LoopFree(decided),
        Sweep::Declined(Declined::Enclosed(_)) if !decided.is_empty() => {
            Sweep::Enclosing { decided }
        }
        declined => declined,
    }
}

/// `φ` over a cell, in metres: a floor on its distance, signed.
fn value(boxes: &NurbsBoxes<'_, f64>, phi: Phi<'_>, cell: UvRect) -> Result<Interval, SsiError> {
    certified_metres(ChartPhi(phi).metres(boxes, cell.window()))
}

/// The sign `margin` is shown to have ([`geom_core::k_stats::shown`]). An
/// undecided cell is halved, or read for a critical point, and what the
/// sweep answers rests on the cells it settles.
fn shown(name: CellRead, margin: Margin<Interval>, band: Band) -> Option<Sign> {
    geom_core::k_stats::shown(
        name,
        margin,
        band,
        "a cell not settled is halved, or read for a critical point",
    )
}

/// Whether `margin` is decided off zero.
fn off(name: CellRead, margin: Margin<Interval>, band: Band) -> bool {
    matches!(
        shown(name, margin, band),
        Some(Sign::Positive | Sign::Negative)
    )
}

/// Whether the wall's slope off the partner along `u` or `v` over a
/// cell is decided off zero: `φ`'s partial over the closed cell
/// ([`crate::ssi::enclose::ClosedWindow::partial`]), over the upper bounds
/// of `‖∇f‖` and `‖S_d‖` there.
fn regular(
    boxes: &NurbsBoxes<'_, f64>,
    phi: Phi<'_>,
    cell: UvRect,
    extent: geom_core::Lever<Interval>,
    band: Band,
) -> bool {
    cell.window().is_some_and(|w| {
        let chart = ChartPhi(phi);
        let at = chart.closed(boxes, w);
        let length = Interval::from_certified(at.length);
        [true, false].into_iter().any(|along_u| {
            let speed = boxes.speed_sup(w, along_u);
            if !(speed.is_finite() && speed > 0.0) {
                return false;
            }
            let slope = at.partial(along_u) / (length * Interval::from_certified(speed));
            off(CellRead::Regular, Margin::levered(slope, extent), band)
        })
    })
}

/// **Whether no cell that holds the chart point `at` settles** in a sweep
/// for two faces: the point is not decided off the partner, its slope is
/// not decided off zero, and it is not past an end. Each is read over the
/// point as it is over a cell, and a cell that holds it reads no more, so
/// the sweep can only decline there, and need not be run. That holds of a
/// sweep that sets no cell aside *at* an end ([`Stands::AtEnd`]): a wider
/// cell about the point may be at one where the point is not.
pub(super) fn holds_open(
    boxes: &NurbsBoxes<'_, f64>,
    phi: Phi<'_>,
    (u, v): (f64, f64),
    stands: &dyn Fn(UvRect) -> Stands,
    band: Band,
    extent: geom_core::Lever<Interval>,
) -> bool {
    let cell = UvRect {
        u: (u, u),
        v: (v, v),
    };
    stands(cell) == Stands::On
        && value(boxes, phi, cell).is_ok_and(|metres| side(cell, metres, band).is_none())
        && !regular(boxes, phi, cell, extent, band)
}

/// The side of the partner a cell that reads `metres` ([`value`]) is
/// decided on (`true` above), or `None` where it is not excluded.
fn side(cell: UvRect, metres: Interval, band: Band) -> Option<bool> {
    match shown(CellRead::Excluded, Margin::of(metres), band)? {
        Sign::Positive => Some(true),
        Sign::Negative => Some(false),
        Sign::Zero => None,
    }
    .filter(|_| cell.window().is_some())
}

/// **Whether a border of a cell, or a stretch of a side, holds no point of
/// a loop inside the partner's face** ([`super::faces`]): it is decided past
/// an end of the face, or off the partner.
pub(super) fn barred(
    boxes: &NurbsBoxes<'_, f64>,
    phi: Phi<'_>,
    stands: &dyn Fn(UvRect) -> Stands,
    border: UvRect,
    band: Band,
) -> bool {
    stands(border) == Stands::Past
        || value(boxes, phi, border)
            .ok()
            .and_then(|metres| side(border, metres, band))
            .is_some()
}

/// **`φ` over a piece of the wall, in metres** ([`ChartPhi::metres`],
/// [`ChartPhi::metres_of`]), where it certifies.
///
/// # Errors
///
/// [`SsiError::UnsupportedCertificate`] where it does not.
pub(super) fn certified_metres(metres: Interval) -> Result<Interval, SsiError> {
    if metres.is_certified() {
        Ok(metres)
    } else {
        Err(SsiError::UnsupportedCertificate {
            what: "a partner's form over a cell or a side's stretch of the wall does not certify",
        })
    }
}

/// **Why a piece's `φ` in metres is not excluded** ([`certified_metres`]):
/// the band's escalation, where it reads within the band, decided Zero or
/// in band; `None` where it is decided past it. A piece decided within
/// zero of the partner is nearer than one in band.
pub(super) fn in_band(metres: Interval, band: Band) -> Option<geom_core::Indeterminate> {
    match decide_reported(CellRead::Excluded, Margin::of(metres), band) {
        Ok(d) if d.sign == Sign::Zero => {
            Some(gate_rejection(CellRead::Excluded, d, band, SizedPass::NonZero).erased())
        }
        Ok(_) => None,
        Err(why) => Some(why.erased()),
    }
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

/// **The cells taken at an end of the partner's face, by the patch each
/// lies in** ([`super::faces`]): a patch is a class of these and the `live`
/// cells, joined where two meet along a border `barred` does not hold. The
/// cells of a patch with no live cell are answered, set aside; those of a
/// patch with one join `live`.
///
/// # Errors
///
/// A cell at an end that is not regular, in a patch with a live cell.
fn patches(
    at_end: &[(UvRect, bool)],
    live: &mut Vec<UvRect>,
    barred: &dyn Fn(UvRect) -> bool,
) -> Result<Vec<Excluded>, UvRect> {
    if at_end.is_empty() {
        return Ok(Vec::new());
    }
    let cells: Vec<UvRect> = at_end
        .iter()
        .map(|&(cell, _)| cell)
        .chain(live.iter().copied())
        .collect();
    let mut parent = classes(&cells, |i, j| {
        let (a, b) = (cells[i], cells[j]);
        // Two live cells part no patch from another, so their border is
        // not read.
        i.min(j) >= at_end.len()
            || !barred(UvRect {
                u: (a.u.0.max(b.u.0), a.u.1.min(b.u.1)),
                v: (a.v.0.max(b.v.0), a.v.1.min(b.v.1)),
            })
    });
    let mut lives = vec![false; cells.len()];
    for i in at_end.len()..cells.len() {
        lives[find(&mut parent, i)] = true;
    }
    let mut apart = Vec::new();
    for (i, &(cell, regular)) in at_end.iter().enumerate() {
        if !lives[find(&mut parent, i)] {
            apart.push(Excluded {
                cell,
                above: None,
                regular,
            });
        } else if regular {
            live.push(cell);
        } else {
            return Err(cell);
        }
    }
    Ok(apart)
}

/// The classes of `cells`, two of one class where they meet and `join`
/// holds of them, as a parent list ([`find`]).
fn classes(cells: &[UvRect], join: impl Fn(usize, usize) -> bool) -> Vec<usize> {
    let mut parent: Vec<usize> = (0..cells.len()).collect();
    let mut order = parent.clone();
    order.sort_by(|&a, &b| cells[a].u.0.total_cmp(&cells[b].u.0));
    for (k, &i) in order.iter().enumerate() {
        for &j in &order[k + 1..] {
            if cells[j].u.0 > cells[i].u.1 {
                break;
            }
            if cells[i].meets(cells[j]) && join(i, j) {
                let (a, b) = (find(&mut parent, i), find(&mut parent, j));
                parent[a] = b;
            }
        }
    }
    parent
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
/// rectangle's boundary** through cells excluded on its side or set aside,
/// by union-find over the cells that meet (module docs).
fn joined(cells: &[Excluded], root: UvRect) -> Sweep {
    let rects: Vec<UvRect> = cells.iter().map(|c| c.cell).collect();
    let mut parent = classes(&rects, |i, j| {
        let (a, b) = (cells[i].above, cells[j].above);
        a == b || a.is_none() || b.is_none()
    });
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
