//! **A face of another piece against the material a band adds**, read
//! exactly where both are flat: what [`super::face_beside`] asks before it
//! cuts the face into cells.
//!
//! - [`no_deeper`]: whether a flat face comes no deeper into the reach than
//!   a touch ([`topo::FlatFace::no_deeper`]). Then the reading of the cells
//!   the blend made answers for it.
//! - [`point_within`]: the other way, a point of the other solid that is
//!   certainly in the material. The places it looks at are only a choice;
//!   each is decided where it is read. Of a flat face with straight edges it
//!   misses none but a sliver: the part of such a face in the material is
//!   bounded by a piece of one of its own edges or by one of the plane's
//!   section of the material, a region bounded by the tube alone being
//!   outside it.

use geom::Curve3;
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::k_stats::{TestSite, mark_outcome};
use geom_core::{Band, Bounds, Decide, Point3, Real, Tol, Vec3, bracket_mid};
use topo::{Body, FaceKey, FlatFace, FlatRegion, HalfSpace, Hollow, SolidKey};

use super::{AmongPieces, Bound, Stretch, box_corner, sure_below, surface_of};
use crate::blend::BlendError;
use crate::blend::battery::carrier_of;
use crate::blend::surgery::{unresolved, unwalked};

const NO_DEEPER: TestSite = TestSite::new(
    "blend::reach::no_deeper",
    "whether a flat face of another piece comes no deeper into a band's material than a touch",
);
const PLACE_WITHIN: TestSite = TestSite::new(
    "blend::reach::place_within",
    "whether a place read for another piece is in a band's material",
);

/// The region that the flat and the hollow round ones of `bounds` leave of
/// `reach`'s box: all that the material is in, and more where another bound
/// cuts it.
fn region<'a, T: Real>(
    reach: &Stretch<T>,
    bounds: impl Iterator<Item = &'a Bound<T>>,
) -> FlatRegion<T> {
    let (mut sides, mut hollows) = (Vec::new(), Vec::new());
    for bound in bounds {
        match bound {
            Bound::Affine { n, d } => sides.push(HalfSpace {
                at: Point3::origin() + *n * *d,
                out: *n,
            }),
            Bound::Tube {
                axis,
                r,
                inside: false,
            } => hollows.push(Hollow::Tube { axis: *axis, r: *r }),
            Bound::OutsideBall { o, r } => hollows.push(Hollow::Ball { o: *o, r: *r }),
            // Not cut by: what is left holds the material all the same.
            Bound::Tube { inside: true, .. }
            | Bound::InsideBall { .. }
            | Bound::Sheet { .. }
            | Bound::Side { .. }
            | Bound::SideNear { .. } => {}
        }
    }
    FlatRegion {
        sides,
        hollows,
        lo: reach.lo,
        hi: reach.hi,
    }
}

/// One edge of `face`: the ends of a straight one, or the places read along it.
enum Side<T: Real> {
    Straight([Point3<T>; 2]),
    Bent(Vec<Point3<T>>),
}

/// The edges of `face`.
fn sides<T: Decide>(body: &Body<T>, face: FaceKey) -> Result<Vec<Side<T::Value>>, BlendError> {
    let f = body
        .face(face)
        .ok_or_else(|| unresolved(topo::EntityId::Face(face), "a face the band reach reads"))?;
    let place = |c: &Curve3<T>, t: T| c.eval(t).map(Real::without_tangent);
    let mut sides = Vec::new();
    for (lp, l, _) in f.loops() {
        match l.boundary {
            topo::LoopBoundary::Empty { vertex } => {
                let at = super::point_of(body, vertex)?;
                sides.push(Side::Bent(vec![at.map(Real::without_tangent)]));
            }
            topo::LoopBoundary::Cycle { first } => {
                let walk = body
                    .loop_cycle(first)
                    .ok_or_else(|| unwalked(topo::EntityId::Loop(lp), "a face's cycle"))?;
                for he in walk {
                    let half = body.get_half_edge(he).ok_or_else(|| {
                        unresolved(topo::EntityId::HalfEdge(he), "a face's boundary")
                    })?;
                    let (c, t0, t1) = carrier_of(body, half.edge)?;
                    sides.push(match c {
                        Curve3::Line(_) => Side::Straight([t0, t1].map(|t| place(&c, t))),
                        _ => Side::Bent(
                            (0..super::EDGE_SAMPLES)
                                .map(|i| {
                                    let t =
                                        geom_brep::schedule_param(t0, t1, i, super::EDGE_SAMPLES);
                                    place(&c, t)
                                })
                                .collect(),
                        ),
                    });
                }
            }
        }
    }
    Ok(sides)
}

/// **Whether `face` of `solid`, another piece, comes no deeper into `reach`
/// than the band's zero width** (module docs). `false` says nothing.
///
/// # Errors
///
/// [`BlendError::BodyNotIntact`] for a face that does not resolve.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
pub(super) fn no_deeper<T: Decide + topo::AtRestPolicy>(
    body: &Body<T>,
    (solid, face): (SolidKey, FaceKey),
    reach: &Stretch<T::Value>,
    (band, tol): (Band, Tol),
) -> Result<bool, BlendError>
where
    T::Value: Bounds,
{
    if surface_of(body, face)?.kind() != geom::SurfaceKind::Plane {
        return Ok(false);
    }
    // All that the band may add: its core is only the part that is known to be
    // material whole, and stops short of a corner's patch.
    let region = region(reach, reach.bounds.iter().map(|(_, b)| b));
    let out = |x| {
        let at = box_corner(middle(x));
        topo::point_in_solid_of(body, solid, at, band, tol) == Ok(topo::SolidContainment::Out)
    };
    let misses = FlatFace::of(body, face).is_some_and(|flat| {
        let zero = band.zero_width().at::<T::Value>();
        flat.without_tangent().no_deeper(&region, zero, out)
    });
    Ok(mark_outcome(NO_DEEPER, misses))
}

/// A place at the middle of `x`'s brackets.
// sole-bounds: selection — the middle of a bracket, which picks a place to read
fn middle<T: Bounds>(x: Point3<T>) -> [f64; 3] {
    let mid = |x: T| bracket_mid((certified_lo(x), certified_hi(x)));
    x.to_array().map(mid)
}

/// The parameters of `[0, 1]` along `a → b`, as runs, where every flat or
/// round bound of `core` reads below `−set`, to rounding: a choice of places,
/// and no reading.
// sole-bounds: selection — the middles of brackets, which pick places to read
fn runs<T: Bounds>(core: &[Bound<T>], a: Point3<T>, b: Point3<T>, set: f64) -> Vec<(f64, f64)> {
    let mid = |x: T| bracket_mid((certified_lo(x), certified_hi(x)));
    let mut runs = vec![(0.0_f64, 1.0_f64)];
    // The roots of `|p + t·d| = r`, for the offset `p` of `a` and `d` of
    // `b − a` from an axis or a centre.
    let chord = |p: Vec3<T>, q: Vec3<T>, r: f64| {
        let d = q - p;
        let (dd, pd, pp) = (mid(d.dot(d)), mid(p.dot(d)), mid(p.dot(p)));
        let disc = pd.powi(2) - dd * (pp - r.powi(2));
        (dd > 0.0 && disc > 0.0 && r > 0.0)
            .then(|| ((-pd - disc.sqrt()) / dd, (-pd + disc.sqrt()) / dd))
            .or_else(|| (dd <= 0.0 && pp < r.powi(2)).then_some((f64::NEG_INFINITY, f64::INFINITY)))
    };
    let keep = |runs: Vec<(f64, f64)>, (lo, hi): (f64, f64)| -> Vec<(f64, f64)> {
        runs.into_iter()
            .map(|(s, t)| (s.max(lo), t.min(hi)))
            .filter(|(s, t)| s < t)
            .collect()
    };
    for g in core {
        let from = |at: &dyn Fn(Point3<T>) -> Vec3<T>, r: T, inside: bool| {
            let r = mid(r);
            (
                chord(at(a), at(b), if inside { r - set } else { r + set }),
                inside,
            )
        };
        let (round, inside) = match g {
            Bound::Affine { .. } => {
                let (ga, gb) = (mid(g.at(a)) + set, mid(g.at(b)) + set);
                let t = ga / (ga - gb);
                runs = match (ga < 0.0, gb < 0.0) {
                    (true, true) => runs,
                    (true, false) => keep(runs, (0.0, t)),
                    (false, true) => keep(runs, (t, 1.0)),
                    (false, false) => Vec::new(),
                };
                continue;
            }
            Bound::Tube { axis, r, inside } => from(&|x| x - axis.foot(x), *r, *inside),
            Bound::OutsideBall { o, r } => from(&|x| x - *o, *r, false),
            Bound::InsideBall { o, r } => from(&|x| x - *o, *r, true),
            // None of these cuts the chord. What is left can then run on past
            // the material, and past a corner's wall, whose bound says nothing
            // of what lies farther from the corner than it reaches. So a run
            // certifies nothing: a place on it is asked of every bound
            // ([`within`]).
            Bound::Sheet { .. } | Bound::Side { .. } | Bound::SideNear { .. } => continue,
        };
        runs = match (round, inside) {
            (Some(within), true) => keep(runs, within),
            (None, true) => Vec::new(),
            (None, false) => runs,
            (Some((lo, hi)), false) => {
                let mut parts = keep(runs.clone(), (0.0, lo));
                parts.extend(keep(runs, (hi, 1.0)));
                parts
            }
        };
    }
    runs
}

/// How far along a run each place read of it is. A run of a flat face's edge
/// is in the solid's boundary whole, and one of the plane's section is on one
/// side of the face's boundary whole where no straight edge enters the
/// material, so one place reads either; the others are for a curved edge that
/// crosses it.
const ALONG: [f64; 3] = [0.5, 0.25, 0.75];

/// **Whether a point of `solid`, another piece, is certainly in the material
/// of `reach`**, looked for on `face` (module docs). Each place counts only
/// where the request leaves the solid as it is
/// ([`AmongPieces::leaves`]). `false` says nothing.
///
/// # Errors
///
/// [`BlendError::BodyNotIntact`] for a face whose boundary does not read.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
pub(super) fn point_within<T: Decide + topo::AtRestPolicy>(
    body: &Body<T>,
    (solid, face): (SolidKey, FaceKey),
    reach: &Stretch<T::Value>,
    request: AmongPieces<'_, T::Value>,
    (band, tol): (Band, Tol),
) -> Result<bool, BlendError>
where
    T::Value: Bounds,
{
    if reach.core.is_empty() {
        return Ok(false);
    }
    // What a place is looked for in by, over the `escalate` that it is decided
    // at, and less than the section is cut in by, whose edges are then in.
    let set = 1.5 * band.escalate();
    let mut segments = Vec::new();
    let mut places: Vec<[f64; 3]> = Vec::new();
    for side in sides(body, face)? {
        match side {
            Side::Straight([from, to]) => segments.push((from, to)),
            Side::Bent(read) => places.extend(read.into_iter().map(middle)),
        }
    }
    if let Some(flat) = FlatFace::of(body, face) {
        let inner = band.escalate_width().times(geom_core::lit!(2.0)).at();
        let sheet = flat.without_tangent().sheet;
        let corners = region(reach, reach.core.iter()).section(&sheet, inner);
        let next = corners.iter().cycle().skip(1);
        segments.extend(corners.iter().copied().zip(next.copied()));
    }
    for (a, b) in segments {
        let (from, to) = (middle(a), middle(b));
        for (lo, hi) in runs(&reach.core, a, b, set) {
            places.extend(ALONG.map(|s| {
                let t = lo + (hi - lo) * s;
                core::array::from_fn(|k| from[k] + (to[k] - from[k]) * t)
            }));
        }
    }
    let read = |at| within(body, solid, at, (reach, request), (band, tol));
    Ok(places.into_iter().any(read))
}

/// Whether the place `at` is certainly in the material
/// `reach` adds, and in `solid` as the request leaves it. A place on the
/// solid's boundary has its material beside it, nearer than the place is deep.
fn within<T: Decide + topo::AtRestPolicy>(
    body: &Body<T>,
    solid: SolidKey,
    at: [f64; 3],
    (reach, request): (&Stretch<T::Value>, AmongPieces<'_, T::Value>),
    (band, tol): (Band, Tol),
) -> bool
where
    T::Value: Bounds,
{
    let place: Point3<T::Value> = box_corner(at);
    let deepest = reach.core.iter().map(|g| g.at_strict(place));
    let Some(depth) = deepest.reduce(|m, g| m.max(g)) else {
        return false;
    };
    sure_below(PLACE_WITHIN, depth, band)
        && request.leaves(solid, &(at, at))
        && matches!(
            topo::point_in_solid_of(body, solid, box_corner(at), band, tol),
            Ok(topo::SolidContainment::In | topo::SolidContainment::OnBoundary)
        )
}

#[cfg(test)]
mod rows {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use geom::Surface;
    use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};
    use topo::boolean::BooleanOp;
    use topo::{Body, FaceKey};

    use super::super::{AmongPieces, Bound, Pieces, Role, Stretch};
    use super::{no_deeper, runs, within};
    use crate::test_support::{brick, corners, prism_at, realized};

    fn tol() -> Tol {
        Tol::witness()
    }

    fn band() -> Band {
        Band::linear(tol()).unwrap()
    }

    /// The unit cube at the origin as a band's material, less `tubes` along z,
    /// each about an axis through `(x, y)`.
    fn material(tubes: &[((f64, f64), f64)]) -> Stretch<f64> {
        let mut core = Vec::new();
        for k in 0..3 {
            let mut n = [0.0; 3];
            n[k] = 1.0;
            let n = Vec3::new(n[0], n[1], n[2]);
            core.push(Bound::Affine { n, d: 1.0 });
            core.push(Bound::Affine { n: -n, d: 0.0 });
        }
        for &((x, y), r) in tubes {
            let axis = geom::Line {
                origin: Point3::new(x, y, 0.0),
                dir: UnitVec3::exact_z(),
            };
            let inside = false;
            core.push(Bound::Tube { axis, r, inside });
        }
        let x = Vec3::new(1.0, 0.0, 0.0);
        let frame = geom::Frame::new(Point3::origin(), x, Vec3::new(0.0, 1.0, 0.0));
        Stretch {
            bounds: core.iter().map(|b| (Role::Other, b.clone())).collect(),
            core,
            lo: Point3::origin(),
            hi: Point3::new(1.0, 1.0, 1.0),
            chain: 0,
            sheet: None,
            sides: Vec::new(),
            surface: Surface::Plane { frame },
            replaces: Vec::new(),
            confine: None,
            chains: vec![0],
            skip: Vec::new(),
            width: 1.0,
            spine: None,
            strips: Vec::new(),
        }
    }

    /// Whether the face of `body` on `z = 0.5` that looks up comes no deeper
    /// into `reach` than a touch.
    fn top_is_out(body: &Body<f64>, reach: &Stretch<f64>) -> bool {
        let on_top = |f: &FaceKey| match body.face_surface(*f) {
            Ok(Surface::Plane { frame, .. }) => {
                (frame.origin().z - 0.5).abs() < 1e-12 && frame.axis().z.abs() > 0.5
            }
            _ => false,
        };
        let top = body.faces().map(|(f, _)| f).find(on_top).unwrap();
        let solid = body.solids().next().unwrap().0;
        no_deeper(body, (solid, top), reach, (band(), tol())).unwrap()
    }

    /// **A place counts as in the material only where it is**, by more than the
    /// band's escalation: not one 1e-4 out of it, however far into the other
    /// solid that is. And the places looked at along a segment stop short of
    /// the material's bounds. Red where either is given slack: a piece that
    /// stands off a fill is then said for certain to overlap it.
    #[test]
    fn a_place_a_hair_out_of_the_material_is_not_in_it() {
        let reach = material(&[]);
        let body = brick((-1.0, 2.0), (-1.0, 2.0), (-1.0, 2.0), tol());
        let solid = body.solids().next().unwrap().0;
        let pieces = Pieces::left_by::<f64>(&body, (&[], &[]));
        let request = AmongPieces {
            pieces: &pieces,
            reaches: &[],
        };
        let is_in = |x: f64| {
            let to = (&reach, request);
            within(&body, solid, [x, 0.5, 0.5], to, (band(), tol()))
        };
        assert!(is_in(1.0 - 1e-4) && is_in(1e-4), "inside by a hair");
        assert!(!is_in(1.0 + 1e-4) && !is_in(-1e-4), "outside by a hair");
        assert!(!is_in(1.0) && !is_in(1.0 - 0.5 * band().zero()), "on it");

        let set = 1.5 * band().escalate();
        let ends = [-1.0, 2.0].map(|x| Point3::new(x, 0.5, 0.5));
        let [(from, to)] = runs(&reach.core, ends[0], ends[1], set)[..] else {
            panic!("the segment is in the material once")
        };
        let at = |t: f64| -1.0 + 3.0 * t;
        assert!(at(from) > 0.5 * set && at(to) < 1.0 - 0.5 * set);
    }

    /// **A wall that bounds a reach near a corner alone cuts no chord**: a
    /// segment through the cube, past such a wall at its middle, keeps its whole
    /// run, on the wall's near side and on its far side. Red where the wall ends
    /// the run or takes all of it, and a place in the material beside the corner
    /// is then not looked for.
    #[test]
    fn a_wall_near_a_corner_cuts_no_chord() {
        let mut reach = material(&[]);
        let x = Vec3::new(1.0, 0.0, 0.0);
        let frame = geom::Frame::new(Point3::new(0.5, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), x);
        reach.core.push(Bound::SideNear {
            s: Surface::Plane { frame },
            w: 1.0,
            o: Point3::new(0.5, 0.0, 0.0),
            r: 0.75,
        });
        let ends = [-1.0, 2.0].map(|x| Point3::new(x, 0.5, 0.5));
        let [(from, to)] = runs(&reach.core, ends[0], ends[1], 0.0)[..] else {
            panic!("the segment is in the cube once")
        };
        let at = |t: f64| -1.0 + 3.0 * t;
        assert!(at(from).abs() < 1e-12 && (at(to) - 1.0).abs() < 1e-12);
    }

    /// **A face's windows are read as its outline is**: a wide plate with a
    /// window round the material, and a tooth of the plate that comes in from
    /// the window's side to the material's middle. The outline is out of the
    /// material and so is each corner of the plane's section of it. Red where
    /// the tooth's edges are left out.
    #[test]
    fn a_tooth_into_a_window_is_deeper() {
        let plate = brick((-3.0, 4.0), (-3.0, 4.0), (0.0, 0.5), tol());
        let window = |ring: &[(f64, f64)]| {
            let hole = prism_at(corners(ring), -1.0, 3.0, tol());
            realized(BooleanOp::Subtract, &plate, &hole, tol())
        };
        let round = [(-1.0, -1.0), (2.0, -1.0), (2.0, 2.0), (-1.0, 2.0)];
        assert!(top_is_out(&window(&round), &material(&[])), "the window");
        let toothed = [
            (-1.0, -1.0),
            (2.0, -1.0),
            (2.0, 0.4),
            (0.5, 0.4),
            (0.5, 0.6),
            (2.0, 0.6),
            (2.0, 2.0),
            (-1.0, 2.0),
        ];
        assert!(!top_is_out(&window(&toothed), &material(&[])), "the tooth");
    }

    /// **Between two round bounds a face can hold a part of the material that
    /// has no corner of its section**: two tubes that take the cube's four
    /// corners and leave a waist between them, and a plate over all of it. Red
    /// where the corners are read for such a pair as they are for one tube.
    #[test]
    fn a_plate_over_a_waist_between_two_tubes_is_deeper() {
        let plate = brick((-3.0, 4.0), (-3.0, 4.0), (0.0, 0.5), tol());
        let waisted = material(&[((-0.5, 0.5), 0.9), ((1.5, 0.5), 0.9)]);
        assert!(!top_is_out(&plate, &waisted), "the waist is in the plate");
    }
}
