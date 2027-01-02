use geom_brep::props::quad::{
    self, Accept, FaceCutBounds, HarmChan, LaneRun, LaneStop, PatchNet, RoundWindow, TrimChord,
    TrimEdgeQ, TrimPiece,
};
use geom_brep::props::{
    BoundarySums, FaceContribution, LoopEdge, PlaneRecord, PropsError, exact_point,
    loop_vector_area, planar_face_about,
};
use geom_brep::props::{rational_rim, spiric};
use geom_brep::{Pcurve, SpiricImage, WallTorus};
use geom_core::Tol;
use geom_core::interval::certification::Certification;
use geom_core::interval::{Interval, certified_hi, certified_lo};
// The compound `Decide + Bounds` bound below is a RATIFIED seam
// (M5 PR 11, Ev's lane-split ruling; discipline allowlist row):
// this module is the certified lanes' plumbing and never
// instantiates for duals. Every signature below is
// `Decide + Bounds + CertifiedEnclosure`, which no `Dual`
// implements — a dual carries a bracket since D1 (2026-08-19) and
// still may not certify — and [`super::QuadLane::certified`], the
// one door from the face walks into `cut_face_rounds`, carries the
// same bound. So the module stays uninstantiable at a dual.
use geom::Curve3;
use geom::Surface;
use geom::surfaces::screw::screw_took_general_route;
use geom_core::{Band, Bounds, CertifiedEnclosure, Decide, Ends, Point2, Point3};

use crate::body::Body;
use crate::entity::HalfEdgeKey;

/// Enclosure midpoint and half-width (the [`super::MassProperties`]
/// pad decomposition), the half-width rounded up from both ends, so
/// `mid ± pad` holds `[lo, hi]`: a half-width rounded to nearest can
/// leave an end an ulp outside, and a sum read off `mid ± pad` is a
/// certified enclosure at a scalar whose sums are enclosures.
///
/// A refused enclosure has no midpoint and no width, and answers
/// `NaN` for both — which is what every consumer of this pair
/// already carries through `T::from_f64`. The refusal is asked by
/// name: interval arithmetic keeps it in the decoration, so a refused
/// enclosure's two endpoints are ordinary numbers and their
/// average would be a plausible mass property with nothing behind
/// it.
pub(super) fn mid_pad(x: Interval) -> (f64, f64) {
    let Some((lo, hi)) = x.ends().map(Ends::pair) else {
        return (f64::NAN, f64::NAN);
    };
    let mid = geom::mid_param(lo, hi);
    let pad = geom_core::interval::add_up(hi, -mid).max(geom_core::interval::add_up(mid, -lo));
    (mid, pad)
}

/// **The carrier of a harmonic image, as the cylinder lane reads it**: a
/// line, a circle or an ellipse, whose harmonic pcurve the lane
/// integrates; each end's `(cos, sin)` is formed at the limit the lane
/// integrates from ([`quad::trig_at_limit`]), so no vertex is read. The
/// other kinds refuse by name.
fn harmonic_carrier<T: Decide>(carrier: &Curve3<T>) -> Result<(), PropsError> {
    match carrier {
        Curve3::Line(_) | Curve3::Circle(..) | Curve3::Ellipse(..) => Ok(()),
        // The spiric's chart images are not harmonic (its `m`
        // channel is `√((R + r cos v)² − d²)`), so the trig
        // brackets this lane reads do not exist for it. Unreachable
        // by construction: a spiric lies on no cylinder, and a plane or
        // torus chart takes `rim_face` before this lane — the arm
        // names the kind so a gate's removal would meet a typed
        // refusal here rather than a wildcard.
        Curve3::Spiric { .. } => Err(PropsError::QuadratureUnsupported {
            what: "spiric trim carrier on the CYLINDER chart's quadrature lane — a \
                   spiric lies on its plane and its torus only, whose faces take the \
                   spiric lane",
        }),
        Curve3::Nurbs(_) | Curve3::Periodic(_) => Err(PropsError::QuadratureUnsupported {
            what: "B-spline trim carrier with a harmonic image on the cylinder chart — a \
                   spline carrier's image there is projected, which the lane reads \
                   through the carrier itself; a harmonic one is never minted for it",
        }),
    }
}

/// One channel of a stored harmonic pcurve, bracketed.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
fn chan<T: Decide + Bounds + CertifiedEnclosure>(
    c0: T,
    ca: T,
    cb: T,
    cl: T,
) -> Result<HarmChan, PropsError> {
    Ok(HarmChan {
        c0: Interval::from_certified(c0),
        ca: Interval::from_certified(ca),
        cb: Interval::from_certified(cb),
        cl: Interval::from_certified(cl),
    })
}

/// One face's flux about `centre` and its area, at the interval scalar.
///
/// A closed-form face (`quadrature` is `None`): its surface and loops
/// lifted point for point (a walk, which does no arithmetic),
/// carried by `−centre` ([`translated_surface`], [`LoopEdge::carried`]),
/// and handed to the same closed form the face walk runs
/// (`super::carried_closed_form`), whose flux about the moved origin is the
/// face's flux about `centre`. A plane is taken about `centre` directly
/// ([`planar_face_about`]), and so is a cylinder, a torus or a spindle sheet
/// ([`geom_brep::props::curved_face_about`]).
///
/// A face already measured (`quadrature` is its flux and area
/// enclosures and the point `from` they are about) is carried to
/// `centre`: the flux less `(centre − from) · A⃗`, with `A⃗` the face's
/// vector area from its own loops — the same value, at the width it was
/// measured with plus `A⃗`'s times the lever. `rederive` hands a
/// closed-form face here, read about the world origin where it refused
/// about `centre`.
///
/// The second half says whether the face was RECENTRED, its width the
/// body's own: `false` for such a face, and for a closed-form face
/// whose geometry has no translated twin here, whose flux is then the
/// closed form about the world origin less `centre · A⃗`.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
pub(super) fn closed_form<T: Decide + geom_core::CertifiedBounds>(
    surface: &Surface<T>,
    loops: &[Vec<LoopEdge<T>>],
    held: &[Point3<T>],
    sense: geom_brep::FaceSense,
    band: Band,
    centre: Point3<Interval>,
    quadrature: Option<((Interval, Interval), Point3<Interval>)>,
) -> Result<(FaceContribution<Interval>, bool), PropsError> {
    let loops: Vec<Vec<LoopEdge<Interval>>> = loops
        .iter()
        .map(|edges| edges.iter().map(certified_edge).collect())
        .collect();
    let held: Vec<Point3<Interval>> = held
        .iter()
        .map(|p| {
            Point3::new(
                Interval::from_certified(p.x),
                Interval::from_certified(p.y),
                Interval::from_certified(p.z),
            )
        })
        .collect();
    // A flux about `from` carried to `centre`: less `(centre − from)·A⃗`,
    // which keeps the width of `A⃗` times that lever.
    let about_centre = |flux: Interval, area, from: Point3<Interval>| -> Result<_, PropsError> {
        let va = loops_vector_area(&loops)?;
        Ok((
            FaceContribution {
                flux: flux - (centre - from).dot(va),
                area,
            },
            false,
        ))
    };
    if let Some(((flux, area), from)) = quadrature {
        return about_centre(flux, area, from);
    }
    let surface = geom_core::scalar_map::Reads::read_brackets(surface);
    if let Surface::Plane { frame, .. } = surface {
        return Ok((
            planar_face_about(frame.origin(), frame.axis(), &loops, centre)?,
            true,
        ));
    }
    let slices: Vec<&[LoopEdge<Interval>]> = loops.iter().map(Vec::as_slice).collect();
    if let Some(read) =
        geom_brep::props::curved_face_about(&surface, &slices, &held, sense, band, centre)
    {
        return Ok((read?, true));
    }
    match super::carried_closed_form(&surface, &loops, &held, sense, band, centre) {
        Some(read) => Ok((read?, true)),
        None => {
            let about_origin = super::closed_form_of(&surface, &loops, &held, sense, band)?;
            about_centre(about_origin.flux, about_origin.area, Point3::origin())
        }
    }
}

/// A face's loops, each its edges in traversal order.
pub(super) type Loops<U> = Vec<Vec<LoopEdge<U>>>;

/// **A face's geometry carried by `−by`**: its surface and every loop
/// edge's carrier moved, so a closed form read on it is the face's flux
/// about `by`. The one home of reading a closed-form face about a point,
/// at the walk's scalar (`closed_form_about`) and at the interval scalar
/// ([`closed_form`]) alike. `None` for a kind with no analytic datum to
/// move ([`translated_surface`]).
pub(super) fn moved_by<U: Decide>(
    surface: &Surface<U>,
    loops: &[Vec<LoopEdge<U>>],
    by: Point3<U>,
) -> Option<(Surface<U>, Loops<U>)> {
    let loops = loops
        .iter()
        .map(|edges| edges.iter().map(|e| e.carried(by)).collect())
        .collect();
    Some((translated_surface(surface, by)?, loops))
}

/// A face's vector area `A⃗ = ∫ n dA`, from its loops, summed about the
/// face's lever point ([`loops_anchor`]; a closed loop's does not depend
/// on it). A
/// spiric-bounded face has no closed form here and refuses; such a face
/// is measured by its own lane, about the centre, and is never carried.
fn loops_vector_area(
    loops: &[Vec<LoopEdge<Interval>>],
) -> Result<geom_core::Vec3<Interval>, PropsError> {
    let anchor = loops_anchor(loops)?;
    let mut va = geom_core::Vec3::zero();
    for edges in loops {
        va = va + loop_vector_area(edges, anchor.lever)?;
    }
    Ok(va)
}

/// A loop edge read at `Interval` by its brackets, one read of the whole
/// record ([`geom_core::scalar_map::Reads::read_brackets`]): its carrier,
/// its interval and its vertex points.
pub(super) fn certified_edge<T: geom_core::CertifiedBounds>(e: &LoopEdge<T>) -> LoopEdge<Interval> {
    geom_core::scalar_map::Reads::read_brackets(e)
}

/// A surface read at `Interval` by its brackets, one read of the whole
/// record ([`geom_core::scalar_map::Reads::read_brackets`]).
pub(super) fn certified_surface<T: geom_core::CertifiedBounds>(
    surface: &Surface<T>,
) -> Surface<Interval> {
    geom_core::scalar_map::Reads::read_brackets(surface)
}

/// A traversed carrier and its span read at `Interval` by their brackets,
/// one read of the pair ([`geom_core::scalar_map::Reads::read_brackets`]).
pub(super) fn certified_traversed<T: geom_core::CertifiedBounds>(
    carrier: &Curve3<T>,
    span: (T, T),
) -> (Curve3<Interval>, (Interval, Interval)) {
    geom_core::scalar_map::Reads::read_brackets(&(carrier.clone(), span))
}

/// A point carried by `−by`, as [`moved_by`] carries a face's geometry.
pub(super) fn moved_point<U: Decide>(p: Point3<U>, by: Point3<U>) -> Point3<U> {
    Point3::origin() + (p - by)
}

/// `surface` carried by `−by`: every point-valued datum moved, every
/// direction and length kept. `None` for a kind with no analytic datum
/// to move (a spline or fitted surface).
pub(super) fn translated_surface<T: Decide>(
    surface: &Surface<T>,
    by: Point3<T>,
) -> Option<Surface<T>> {
    let shift = |p: Point3<T>| moved_point(p, by);
    Some(match surface.clone() {
        Surface::Plane {
            frame: carrier_frame,
        } => Surface::Plane {
            frame: carrier_frame.with_origin(shift(carrier_frame.origin())),
        },
        Surface::Cylinder {
            frame: carrier_frame,
            radius,
        } => Surface::Cylinder {
            frame: carrier_frame.with_origin(shift(carrier_frame.origin())),
            radius,
        },
        Surface::Cone(cone) => {
            Surface::Cone(cone.placed(cone.held_frame().with_origin(shift(cone.held_point()))))
        }
        Surface::Sphere {
            frame: carrier_frame,
            radius,
        } => Surface::Sphere {
            frame: carrier_frame.with_origin(shift(carrier_frame.origin())),
            radius,
        },
        Surface::EllipticCylinder { frame, section } => Surface::EllipticCylinder {
            frame: frame.with_origin(shift(frame.origin())),
            section,
        },
        Surface::Spheroid {
            frame: carrier_frame,
            radii,
        } => Surface::Spheroid {
            frame: carrier_frame.with_origin(shift(carrier_frame.origin())),
            radii,
        },
        Surface::Torus {
            frame: carrier_frame,
            ring,
        } => Surface::Torus {
            frame: carrier_frame.with_origin(shift(carrier_frame.origin())),
            ring,
        },
        Surface::Spindle {
            frame: carrier_frame,
            sheet,
        } => Surface::Spindle {
            frame: carrier_frame.with_origin(shift(carrier_frame.origin())),
            sheet,
        },
        _ => return None,
    })
}

/// A planar face bounded by lines, as the polygons of its loops' closure
/// (`rings`, in traversal order: each edge's vertex point and its
/// carrier's ends) on the record through `origin` normal to `normal`:
/// its flux about `centre` and its area, at the interval scalar, as
/// [`planar_face_about`] reads a face, from the least corner of the box of
/// `anchor`, its loops' anchor points ([`geom_brep::props::anchor_points`]).
///
/// Over a shell every face of which is read this way, neighbouring
/// faces' rings meet at the same points. A stored point is a point
/// interval, so each difference below is one rounding wide, at the
/// difference's own magnitude.
pub(super) fn polygon_face_about(
    rings: &[Vec<Point3<Interval>>],
    anchor: &[Point3<Interval>],
    origin: Point3<Interval>,
    normal: geom_core::Vec3<Interval>,
    centre: Point3<Interval>,
) -> Result<FaceContribution<Interval>, PropsError> {
    let anchor =
        geom_brep::props::face_anchor(anchor.iter().copied()).ok_or(PropsError::DegenerateFace)?;
    let record = PlaneRecord::read_from(origin, normal, anchor.lever);
    let sums = rings.iter().fold(BoundarySums::zero(), |sums, ring| {
        sums.plus(record.polygon(ring))
    });
    Ok(record.face(sums, centre))
}

/// **The exact volume a shell of plane faces bounds read through their
/// records** (`[geom-brep.face-anchored.plane]`, `.strip`), each face given
/// as its closure rings, the points its anchor is taken over, and its
/// record's origin `o` and normal `N`: each face the plane inside the feet
/// of its rings and the strip that joins them, as the closed form reads it
/// ([`planar_face_about`]). About a point `c`, `2(N·N)` times its flux is
///
/// ```text
/// ((o − c)·N)·Σ det(N, rᵢ, rᵢ₊₁) − Σ (hᵢ + hᵢ₊₁)·det(N, rᵢ − c, rᵢ₊₁ − c)
/// ```
///
/// over its rings' segments, `hᵢ = (rᵢ − o)·N`, whose parts are summed
/// without rounding (`geom_core::exact`). `c` is the least corner of the box
/// of every face's anchor points, each coordinate a stored one: over closed
/// shells the faces and their strips close, so the volume does not depend on
/// `c`, and each face's term is its size times its lever from `c` rather
/// than from the world origin. Each face's term then rounds at its division
/// by `N·N`, and the terms' sum once per face, so the interval is a few ulps
/// of the faces' terms about `c` wide. `None` where a point, origin or
/// normal coordinate is not a point interval, or a sum overflows: the
/// stored geometry then has no exact `f64` coordinates to sum.
pub(super) fn exact_record_volume(faces: &[super::PlanePolygon]) -> Option<Interval> {
    use geom_core::Bounds;
    use geom_core::exact::{Expansion, triple_product};
    let exact = |p: &Point3<Interval>| {
        let c = [p.x, p.y, p.z];
        let one = |x: Interval| {
            let x = x.ends()?;
            (x.lo().to_bits() == x.hi().to_bits()).then_some(x.lo())
        };
        Some([one(c[0])?, one(c[1])?, one(c[2])?])
    };
    let enclose = |e: &Expansion| {
        e.is_finite().then(|| {
            e.components()
                .iter()
                .fold(Interval::zero(), |acc, &c| acc + Interval::point(c))
        })
    };
    let c = faces
        .iter()
        .flat_map(|(_, anchor, _, _)| anchor)
        .map(exact)
        .try_fold(None::<[f64; 3]>, |lo, p| {
            let p = p?;
            Some(Some(lo.map_or(p, |lo| [0, 1, 2].map(|k| lo[k].min(p[k])))))
        })??;
    let mut six_volume = Interval::zero();
    for (rings, _, origin, normal) in faces {
        let o = exact(origin)?;
        let n = exact(&Point3::new(normal.x, normal.y, normal.z))?;
        let mut along = Expansion::default();
        let mut strip = Expansion::default();
        for ring in rings {
            // Each point with its height over the record.
            let ring: Vec<([f64; 3], Expansion)> = ring
                .iter()
                .map(|p| {
                    let p = exact(p)?;
                    Some((p, Expansion::difference_dot(p, o, n).compressed()))
                })
                .collect::<Option<_>>()?;
            for (i, (p, h_p)) in ring.iter().enumerate() {
                let (q, h_q) = &ring[(i + 1) % ring.len()];
                let twice = triple_product(n, *p, *q);
                let mut heights = h_p.clone();
                heights.add_expansion(h_q);
                if !heights.components().is_empty() {
                    let mut about = twice.clone();
                    about.add_expansion(&triple_product(n, *q, c));
                    about.add_expansion(&triple_product(n, c, *p));
                    strip.add_expansion(&about.compressed().times(&heights.compressed()));
                }
                along.add_expansion(&twice);
            }
        }
        let mut num = along
            .compressed()
            .times(&Expansion::difference_dot(o, c, n).compressed());
        num.add_expansion(&strip.negated());
        six_volume = six_volume + enclose(&num)? / enclose(&Expansion::dot(n, n))?;
    }
    Some(six_volume / Interval::point(6.0))
}

/// The certified flux/area enclosures of one curved-cut face
/// (module docs of `geom_brep::props::quad`) over a [`RoundWindow`] —
/// the cylinder chart's closed-form lane plus the described-NURBS patch
/// lane (M6-3), entered and left where the window says;
/// [`super::QuadLane`] holds this. Each round is asked one question,
/// `resolution`: a round whose mean boundary displacement
/// ([`quad::mean_boundary_displacement`]) is at most that length ends the
/// call there. It is a sizing, so it is compared, not decided, and
/// nothing is recorded; `None` accepts no round, so the call ends at the
/// window's last round or the lane's own stop. A cone face never arrives:
/// the face walk routes it to the read off its boundary
/// ([`geom_brep::props::cone_face_contribution`]). A plane or torus face
/// reaches this lane only with a spiric on its boundary
/// ([`rim_face`]); a cylinder or sphere face takes the rotational lane
/// (`geom_brep::props::quad::rotational_cut_face_rounds`).
///
/// The tolerance is the hook's ([`super::QuadLane`]): no lane here reads
/// it, since each trim end's trig is formed at its parameter, not off its
/// vertex within `ε` ([`harmonic_carrier`]).
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
#[allow(clippy::too_many_arguments)]
pub(super) fn cut_face_rounds<T: Decide + Bounds + CertifiedEnclosure>(
    body: &Body<T>,
    surface: &Surface<T>,
    sense: geom_brep::FaceSense,
    loops: &[super::FlatLoop<T>],
    band: Band,
    _tol: Tol,
    window: RoundWindow,
    held: Option<quad::HeldFace>,
    centre: Option<Point3<Interval>>,
    resolution: Option<f64>,
) -> Result<LaneRun, PropsError> {
    let mut accept = accepting(resolution);
    cut_face_lane(
        body,
        surface,
        sense,
        loops,
        band,
        (window, held),
        centre,
        &mut accept,
    )
}

/// What a caller asks of a round ([`cut_face_rounds`]).
fn accepting(
    resolution: Option<f64>,
) -> impl FnMut(&FaceCutBounds, LaneStop) -> Result<bool, PropsError> {
    move |bounds, _| match resolution {
        None => Ok(false),
        Some(len) => Ok(quad::mean_boundary_displacement(bounds.flux, bounds.area)? <= len),
    }
}

/// [`cut_face_rounds`] of a face its side's reading entered
/// ([`material_sign`]).
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
pub(super) fn entered_face_rounds<T: Decide + geom_core::CertifiedBounds>(
    face: &super::EnteredFace<T>,
    sense: geom_brep::FaceSense,
    band: Band,
    window: RoundWindow,
    centre: Point3<Interval>,
    resolution: Option<f64>,
) -> Result<LaneRun, PropsError> {
    face.entered.rounds::<T>(
        sense.same_sense(),
        face.area.about(Some(centre)),
        band,
        window,
        &mut accepting(resolution),
    )
}

/// **A face's knot-span cells at `rounds`** ([`quad::CellsRun`]): a
/// described spline face on the rectangle lane, about `centre`; `None`
/// for every other face, which its lane reads as one cell
/// ([`cut_face_rounds`]).
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
#[allow(clippy::too_many_arguments)]
pub(super) fn cut_face_cells<T: Decide + Bounds + CertifiedEnclosure>(
    body: &Body<T>,
    surface: &Surface<T>,
    _sense: geom_brep::FaceSense,
    loops: &[super::FlatLoop<T>],
    band: Band,
    _tol: Tol,
    rounds: quad::CellRounds<'_>,
    centre: Option<Point3<Interval>>,
) -> Result<Option<quad::CellsRun>, PropsError> {
    let Some(payload) = surface.spline_chart() else {
        return Ok(None);
    };
    // The rectangle lane reads one loop; a face with a ring is one cell.
    let [one] = loops else {
        return Ok(None);
    };
    nurbs_face_cells(body, (surface, payload), one, band, rounds, centre)
}

/// [`cut_face_rounds`]' lanes, asking `accept` of every round.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
#[allow(clippy::too_many_arguments)]
fn cut_face_lane<T: Decide + Bounds + CertifiedEnclosure>(
    body: &Body<T>,
    surface: &Surface<T>,
    sense: geom_brep::FaceSense,
    loops: &[super::FlatLoop<T>],
    band: Band,
    (window, held): (RoundWindow, Option<quad::HeldFace>),
    centre: Option<Point3<Interval>>,
    accept: &mut Accept<'_>,
) -> Result<LaneRun, PropsError> {
    // The NURBS-patch lane (M6-3): a described NURBS face routes
    // to the patch engine over its stored iso-line pcurves.
    // The spline-patch lane (M6-3): a described spline face routes
    // to the patch engine over its stored iso-line pcurves. An
    // approximating face enters on its fit — the certificate's
    // bound is a statement about the DESCRIPTION and does not
    // widen this quadrature (the same deliberate omission the
    // mesh tolerance makes).
    if let Some(payload) = surface.spline_chart() {
        return nurbs_face(
            body,
            (surface, payload),
            loops,
            band,
            (window, held),
            centre,
            accept,
        );
    }
    // The structural curved-rim arm: a plane comes here only when a
    // spiric or a rational spline rim is on its boundary, a cone when a
    // trim its closed form does not read is ([`super::takes_quadrature`]).
    // A torus wall a spiric bounds is the rotational lane's, below.
    if matches!(surface, Surface::Plane { .. } | Surface::Cone(_)) {
        return rim_face(surface, loops, band, window, centre, accept);
    }
    if let Surface::Spheroid { .. } = surface {
        return spheroid_face(body, surface, sense, loops, band, window, centre, accept);
    }
    let (face, area) = rotational_face(body, surface, chart_of(surface)?, loops)?;
    let face = face.placed(sense.same_sense(), area.about(centre));
    quad::rotational_cut_face_rounds::<T>(&face, band, window, accept)
}

// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
impl<T: Decide + geom_core::CertifiedBounds> super::ChartArea<T> {
    /// Where the term is taken from for a flux about `centre` (the world
    /// origin where `None`).
    ///
    /// The flux about the chart's own origin, `−∮F du`, is where the
    /// face is; only the chart term carries its position. Taken about a
    /// centre it is `(origin − centre)·A⃗` in interval arithmetic, a lever
    /// the size of the body rather than of its distance from the world
    /// origin.
    ///
    /// Where the surface could store its origin anywhere along a direction
    /// `a`, as a cylinder could along its axis, only the offset across `a`
    /// is a lever (`[geom-brep.face-anchored]`). The face this lane reads is
    /// the region its pcurves bound on the wall, whose normal is square to
    /// `a`, so `a·A⃗ = 0` over it and the part along `a` adds nothing to its
    /// flux. Kept, it would lever the pad for the carriers standing off the
    /// wall by the distance to an origin the face does not read. The strip
    /// from the wall out to those carriers (`[geom-brep.face-anchored.strip]`)
    /// has a part along `a`, and this lane does not read it yet
    /// (`work/nearpoint/a-cylinder-face-off-its-surface-reads-no-strip.md`).
    fn about(&self, centre: Option<Point3<Interval>>) -> quad::ChartPlaceQ {
        let lever =
            self.origin.map(Interval::from_certified) - centre.unwrap_or_else(Point3::origin);
        let lever = match self.slides {
            Some(along) => {
                let along = along.map(Interval::from_certified);
                lever - along * lever.dot(along)
            }
            None => lever,
        };
        quad::ChartPlaceQ {
            closed: lever.dot(self.va),
            lever: rv(lever),
        }
    }
}

/// **A chart the rotational lane reads**, off its surface: its origin,
/// its shape, and the poles a sphere's has.
#[derive(Clone, Copy)]
struct LaneChart<T: Decide> {
    origin: Point3<T>,
    /// The direction the surface could store its origin elsewhere along: a
    /// cylinder's axis, whichever its section.
    slides: Option<geom_core::Vec3<T>>,
    chart: quad::RotationalChartQ,
    /// North first, along the chart's axis; `None` off the sphere.
    poles: Option<[Point3<T>; 2]>,
}

/// The lane's chart table: the cylinder of either kind, the sphere and the
/// torus.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
fn chart_of<T: Decide + geom_core::CertifiedBounds>(
    surface: &Surface<T>,
) -> Result<LaneChart<T>, PropsError> {
    let iv = Interval::from_certified;
    Ok(match surface {
        Surface::Cylinder { frame, radius, .. } => LaneChart {
            origin: frame.origin(),
            slides: Some(frame.axis()),
            chart: quad::RotationalChartQ::Cylinder {
                radius: iv(radius.get()),
            },
            poles: None,
        },
        Surface::EllipticCylinder { frame, section } => LaneChart {
            origin: frame.origin(),
            slides: Some(frame.axis()),
            chart: quad::RotationalChartQ::EllipticCylinder {
                semi: [iv(section.semi_u()), iv(section.semi_v())],
            },
            poles: None,
        },
        Surface::Sphere { frame, radius, .. } => LaneChart {
            origin: frame.origin(),
            slides: None,
            chart: quad::RotationalChartQ::Sphere {
                radius: iv(radius.get()),
                outward: true,
            },
            poles: Some(
                geom_brep::chart_singularity::sphere_poles(frame.axis_line(), radius.get())
                    .map(|(_, pole)| pole),
            ),
        },
        Surface::Torus { frame, ring, .. } => LaneChart {
            origin: frame.origin(),
            slides: None,
            chart: quad::RotationalChartQ::Torus {
                major: iv(ring.major_radius()),
                minor: iv(ring.minor_radius()),
                outward: true,
            },
            poles: None,
        },
        Surface::Spheroid { .. } => {
            return Err(PropsError::KindUnbuilt {
                kind: geom::SurfaceKind::Spheroid,
            });
        }
        _ => {
            return Err(PropsError::QuadratureUnsupported {
                what: "a trimmed face with no volume lane on its chart — a cone face is \
                       read off its boundary before this lane (`cone_face_contribution`), and the \
                       rotational lane's chart table holds the cylinder of either kind, the \
                       sphere and the torus",
            });
        }
    })
}

/// **A curved-cut face on a chart of revolution as the rotational lane
/// assembles it** ([`quad::UnplacedFaceQ`]): each loop's edge terms off
/// its stored pcurves and the chart term's carriers, and beside them the
/// [`super::ChartArea`] that places it. Nothing here reads the face's
/// sense or the point its flux is about.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
fn rotational_face<T: Decide + geom_core::CertifiedBounds>(
    body: &Body<T>,
    surface: &Surface<T>,
    LaneChart {
        origin,
        slides,
        chart,
        ..
    }: LaneChart<T>,
    loops: &[super::FlatLoop<T>],
) -> Result<(quad::UnplacedFaceQ, super::ChartArea<T>), PropsError> {
    let iv = Interval::from_certified;
    let lift = |p: Point3<T>| Point3::new(iv(p.x), iv(p.y), iv(p.z));
    // The chart term `o·A⃗`: each closed-form edge's vector area, and each
    // rational or spiric carrier's through its rule, read per round. The
    // loops close, so the area is any point's, and it is read about the
    // face's own corner, where it rounds at the face's size.
    let mut va = geom_core::Vec3::zero();
    let points = loops
        .iter()
        .flat_map(|(edges, _)| geom_brep::props::anchor_points(edges));
    let corner = geom_brep::props::face_anchor(points).ok_or(PropsError::DegenerateFace)?;
    let corner = lift(corner.lever);
    let mut rationals = Vec::new();
    let mut spirics = Vec::new();
    for (edges, _) in loops {
        for e in edges.iter().map(certified_edge) {
            match &e.carrier {
                Curve3::Nurbs(c) if geom_brep::props::is_rational(c) => {
                    rationals.push(rational_rim::rational_edge_q(
                        c, e.t0, e.t1, e.forward, corner,
                    )?);
                    // Read closed through its vertices, as every other
                    // edge is (`[geom-brep.face-anchored.closed]`).
                    va = va + geom_brep::props::closure_vector_area(&e, corner);
                }
                Curve3::Spiric { .. } => {
                    spirics.push(spiric_edge_q(&e, corner).ok_or(
                        PropsError::QuadratureUnsupported {
                            what: "a spiric carrier that is no spiric",
                        },
                    )?);
                    va = va + geom_brep::props::closure_vector_area(&e, corner);
                }
                Curve3::Nurbs(c)
                    if let Some(own) =
                        rational_rim::spline_vector_area(c, (e.t0, e.t1), corner) =>
                {
                    let own = if e.forward { own } else { -own };
                    va = va + own + geom_brep::props::closure_vector_area(&e, corner);
                }
                _ => va = va + loop_vector_area(core::slice::from_ref(&e), corner)?,
            }
        }
    }
    let mut terms = Vec::with_capacity(loops.len());
    // The carriers' half of the ribbon between them and their images, the
    // chart term's pad (`quad::ChartTermQ::ribbon`): each edge's envelope
    // times its carrier's length bound.
    let mut ribbon = Interval::zero();
    for (loop_edges, hes) in loops {
        let mut edges = Vec::with_capacity(loop_edges.len());
        let lifted = crate::pcurves::lifted_images(body, hes);
        for ((le, he), lifted) in loop_edges.iter().zip(hes).zip(&lifted) {
            let (Some(cache), Some(image)) = (body.pcurve(*he), lifted) else {
                return Err(PropsError::QuadratureUnsupported {
                    what: "curved-cut face half-edge carries no stored pcurve cache — \
                       caches mint in the split/boolean pipelines",
                });
            };
            let (t0, t1) = cache.params();
            let env = Interval::point(cache.certificate().envelope);
            let own = le;
            let le = certified_edge(le);
            let carrier_length = length_bound(&le)?;
            ribbon = ribbon + env * Interval::point(carrier_length);
            let pair = |p: geom_core::Point2<T>| (iv(p.x), iv(p.y));
            // The ends through the image's own evaluator, on the lane,
            // crossed into certification arithmetic.
            let ends = || [pair(image.eval(t0)), pair(image.eval(t1))];
            // An elliptic wall's area reads the section's speed along an
            // edge, which a plane section gives as the conic it is and not
            // by its image's channels.
            if let Some(section) = quad::ProjectedEdgeQ::of_section(
                (surface, &own.carrier),
                (t0, t1),
                le.forward,
                ends(),
                env,
                iv,
            ) {
                edges.push(quad::EdgeTermQ::Projected(section));
                continue;
            }
            // The lane reads a harmonic image channel by channel, and a
            // projected one through its carrier in the chart's frame. A
            // fitted or focal-section image has neither on an analytic
            // chart's Green reduction, and refuses typed.
            if let Some((p0, pa, pb, pl)) = image.stated_form() {
                harmonic_carrier(&le.carrier)?;
                let (t0, t1) = (iv(t0), iv(t1));
                edges.push(quad::EdgeTermQ::Harmonic(TrimEdgeQ {
                    u: chan(p0.x, pa.x, pb.x, pl.x)?,
                    v: chan(p0.y, pa.y, pb.y, pl.y)?,
                    t0,
                    t1,
                    forward: le.forward,
                    trig0: quad::trig_at_limit(t0),
                    trig1: Some(quad::trig_at_limit(t1)),
                    env,
                }));
                continue;
            }
            let ends = ends();
            if let Pcurve::Spiric {
                major,
                minor,
                image:
                    SpiricImage::Wall {
                        v0, sense, torus, ..
                    },
                ..
            } = image
            {
                edges.push(quad::EdgeTermQ::Spiric(spiric_wall_edge(
                    &le,
                    chart,
                    (iv(*major), iv(*minor)),
                    (iv(*v0), iv(*sense), *torus),
                    ends,
                    env,
                    lift(origin),
                )?));
                continue;
            }
            let Some(projected) = image.projected() else {
                return Err(PropsError::QuadratureUnsupported {
                    what: "curved-cut face half-edge carries a pcurve that is neither harmonic \
                       nor projected on an analytic chart (a FITTED image, or a cone \
                       section's or Villarceau circle's focal section) — its Green-form \
                       boundary integral is not wired",
                });
            };
            edges.push(quad::EdgeTermQ::Projected(quad::ProjectedEdgeQ::of_image(
                projected,
                chart,
                (iv(t0), iv(t1)),
                le.forward,
                ends,
                env,
                iv,
            )?));
        }
        terms.push(edges);
    }
    let ribbon = ribbon.ends().map_or(f64::INFINITY, Ends::hi);
    Ok((
        quad::UnplacedFaceQ::assembled(chart, rationals, spirics, ribbon, terms),
        super::ChartArea { origin, slides, va },
    ))
}

/// An upper bound on an edge's length: a line's speed `|dir|`, an arc's radius (an
/// ellipse's larger semi-axis) times its span, a spiric's piecewise
/// [`spiric::spiric_length_bound`], a B-spline's speed sup times its span.
fn length_bound(e: &LoopEdge<Interval>) -> Result<f64, PropsError> {
    let span = (e.t1 - e.t0).mag();
    Ok(match e.carrier {
        Curve3::Line(geom::Line { dir, .. }) => (dir.get().norm() * Interval::point(span)).mag(),
        Curve3::Circle(_) | Curve3::Ellipse(_) => match e.carrier.conic() {
            Some(k) => (k.speed_hi() * Interval::point(span)).mag(),
            None => unreachable!("a circle or an ellipse is a conic"),
        },
        Curve3::Spiric { .. } => spiric_edge_q(e, Point3::origin())
            .and_then(|q| spiric::spiric_length_bound(&q, spiric::LENGTH_PIECES))
            .ok_or(PropsError::QuadratureUnsupported {
                what: "a spiric edge with a piece whose f is not certified positive",
            })?,
        // The carrier's certified speed sup over its whole domain, crossed
        // to metres over the edge's span.
        Curve3::Nurbs(_) | Curve3::Periodic(_) => {
            let len = geom::carrier_speed::speed_sup(&e.carrier).to_meters(Interval::point(span));
            if !len.is_certified() {
                return Err(PropsError::QuadratureUnsupported {
                    what: "a B-spline rim whose speed bound is not certified",
                });
            }
            len.mag()
        }
    })
}

fn rv(p: geom_core::Vec3<Interval>) -> quad::RVec3 {
    [p.x, p.y, p.z]
}

/// One spiric edge for [`geom_brep::props::spiric`], its centre taken
/// relative to `reference`; `None` for any other carrier.
fn spiric_edge_q(
    e: &LoopEdge<Interval>,
    reference: Point3<Interval>,
) -> Option<spiric::SpiricEdgeQ> {
    let Curve3::Spiric {
        frame,
        ring,
        offset,
    } = e.carrier
    else {
        return None;
    };
    let major_radius = ring.major_radius();
    let minor_radius = ring.minor_radius();
    let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
    Some(spiric::SpiricEdgeQ {
        centre: rv(center - reference),
        axis: rv(axis),
        normal: rv(u_ref),
        major: major_radius,
        minor: minor_radius,
        offset,
        t0: e.t0,
        t1: e.t1,
        forward: e.forward,
    })
}

/// **A spiric edge of a torus wall as the rotational lane reads it**
/// ([`quad::SpiricWallQ`]): its carrier about the torus centre `origin`,
/// its exact `SpiricImage::Wall` (`v0`, its sense `σ` and which torus it
/// lies on), and its ends, read by the image's evaluator. The carrier's
/// radii and the image's must be the chart's brackets end for end, so
/// the arm's terms read one `R` and one `r`; an image on the carrier's
/// mirror torus through the cutting plane refuses typed until the arm
/// reads it (`the-spiric-wall-quadrature-lane-reads-only-the-own-torus`).
fn spiric_wall_edge(
    le: &LoopEdge<Interval>,
    chart: quad::RotationalChartQ,
    (image_major, image_minor): (Interval, Interval),
    (v0, sense, torus): (Interval, Interval, WallTorus),
    ends: [(Interval, Interval); 2],
    env: Interval,
    origin: Point3<Interval>,
) -> Result<quad::SpiricWallQ, PropsError> {
    let unsupported = |what| PropsError::QuadratureUnsupported { what };
    let quad::RotationalChartQ::Torus { major, minor, .. } = chart else {
        return Err(unsupported(
            "a spiric wall image on a chart other than a torus",
        ));
    };
    let edge = spiric_edge_q(le, origin)
        .ok_or_else(|| unsupported("a spiric wall image on an edge whose carrier is no spiric"))?;
    // The same stored datum: one bracket, end for end.
    let same = |a: Interval, b: Interval| a.ends().is_some() && a.ends() == b.ends();
    if !(same(edge.major, major)
        && same(edge.minor, minor)
        && same(image_major, major)
        && same(image_minor, minor))
    {
        return Err(unsupported(
            "a spiric wall edge whose carrier or image radii are not exactly its torus's",
        ));
    }
    if torus == WallTorus::Mirror {
        return Err(unsupported(
            "a spiric wall image on the carrier's mirror torus — the wall terms read the \
             carrier's own torus",
        ));
    }
    let sense = match exact_point(sense) {
        Some(s) if s == 1.0 || s == -1.0 => s,
        _ => {
            return Err(unsupported(
                "a spiric wall image whose sense is not exactly ±1",
            ));
        }
    };
    Ok(quad::SpiricWallQ {
        edge,
        image: spiric::WallImageQ { sense, v0, env },
        ends,
    })
}

/// **The curved-rim face lane**: a plane cap with a `Curve3::Spiric` or
/// a rational spline rim on its boundary, or a cone cap with a spiric or
/// a spline rim, past `geom_brep::props::require_cone_cap`'s gates, read
/// at the
/// interval scalar and handed to
/// [`spiric::rim_face_rounds`] (its module docs carry the formulation,
/// [`geom_brep::props::rational_rim`]'s a rational rim's). Reached only
/// from [`cut_face_rounds`]'s structural curved-rim arm, under
/// `QuadLane::certified`, so it is never formed at a
/// dual; the face walk hands it every loop of the face as it read them,
/// the outer loop first.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
fn rim_face<T: Decide + geom_core::CertifiedBounds>(
    surface: &Surface<T>,
    loops: &[super::FlatLoop<T>],
    band: Band,
    window: RoundWindow,
    centre: Option<Point3<Interval>>,
    accept: &mut Accept<'_>,
) -> Result<LaneRun, PropsError> {
    let centre = centre.unwrap_or_else(Point3::origin);
    let lift = certified_edge::<T>;
    let iv = Interval::from_certified;
    let (face, record) = match surface {
        Surface::Plane { frame } => {
            let loops: Vec<Vec<LoopEdge<Interval>>> = loops
                .iter()
                .map(|(edges, _)| edges.iter().map(lift).collect())
                .collect();
            let (origin, normal) = (frame.origin(), frame.axis());
            plane_cap(
                &loops,
                Point3::new(iv(origin.x), iv(origin.y), iv(origin.z)),
                geom_core::Vec3::new(iv(normal.x), iv(normal.y), iv(normal.z)),
                centre,
            )?
        }
        Surface::Cone(cone) => {
            let slope = cone.slope();
            let edges: Vec<&[LoopEdge<T>]> = loops.iter().map(|(e, _)| e.as_slice()).collect();
            geom_brep::props::require_cone_cap(
                (cone.apex(), cone.axis_unit(), slope),
                &edges,
                band,
            )?;
            let (apex, axis) = (cone.apex(), cone.axis());
            let loops: Vec<Vec<LoopEdge<Interval>>> = loops
                .iter()
                .map(|(edges, _)| edges.iter().map(lift).collect())
                .collect();
            let apex = Point3::new(iv(apex.x), iv(apex.y), iv(apex.z));
            let axis = geom_core::Vec3::new(iv(axis.x), iv(axis.y), iv(axis.z));
            let axis = axis / (axis.x.sqr() + axis.y.sqr() + axis.z.sqr()).sqrt();
            let (sin_a, _) = geom_brep::implicit::cone_sin_cos(slope, Interval::from_certified);
            let face = cap_about(&loops, apex, apex - centre)?;
            return spiric::cone_cap_rounds::<T>(&face, (rv(axis), sin_a), band, window, accept);
        }
        _ => {
            return Err(PropsError::QuadratureUnsupported {
                what: "a curved rim on a chart other than a plane's or a cone's",
            });
        }
    };
    spiric::rim_face_rounds::<T>(&face, record, band, window, accept)
}

/// A spheroid's face with an edge aslant
/// ([`geom_brep::props::spheroid_face_rounds`]), with the tips its loops'
/// chart images drop, which its side reads.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
#[allow(clippy::too_many_arguments)]
fn spheroid_face<T: Decide + geom_core::CertifiedBounds>(
    body: &Body<T>,
    surface: &Surface<T>,
    sense: geom_brep::FaceSense,
    loops: &[super::FlatLoop<T>],
    band: Band,
    window: RoundWindow,
    centre: Option<Point3<Interval>>,
    accept: &mut Accept<'_>,
) -> Result<LaneRun, PropsError> {
    let torn = PropsError::Defect {
        what: "a measured spheroid face whose loops name no face of their body",
    };
    let face = loops
        .first()
        .and_then(|(_, halves)| halves.first())
        .and_then(|&half| body.face_of_half_edge(half));
    let held =
        super::face_tips(body.proven_face(face.ok_or(torn)?)).map_err(|e| PropsError::Defect {
            what: match e {
                super::MassPropsError::Corrupt { what } => what,
                super::MassPropsError::NoCarrierEdge { .. } => {
                    "a measured spheroid face has a chart tip on an edge of no carrier"
                }
                super::MassPropsError::NoOutline(_) => "a measured spheroid face has no outline",
                _ => "a measured spheroid face whose chart tips are refused, which its walk read",
            },
        })?;
    let iv = Interval::from_certified;
    let held: Vec<_> = held
        .iter()
        .map(|p| Point3::new(iv(p.x), iv(p.y), iv(p.z)))
        .collect();
    let edges: Vec<Vec<LoopEdge<Interval>>> = loops
        .iter()
        .map(|(edges, _)| edges.iter().map(certified_edge::<T>).collect())
        .collect();
    let edges: Vec<&[LoopEdge<Interval>]> = edges.iter().map(Vec::as_slice).collect();
    geom_brep::props::spheroid_face_rounds::<T>(
        &certified_surface(surface),
        &edges,
        &held,
        sense,
        centre.unwrap_or_else(Point3::origin),
        band,
        window,
        accept,
    )
}

/// A loop set's anchor ([`geom_brep::props::loops_anchor`]), the point
/// every lane reads a plane face's flux about.
fn loops_anchor(
    loops: &[Vec<LoopEdge<Interval>>],
) -> Result<geom_brep::props::FaceAnchor<Interval>, PropsError> {
    geom_brep::props::loops_anchor(loops).ok_or(PropsError::DegenerateFace)
}

/// A plane cap bounded by a spiric or a rational spline rim, read as the
/// closed-form plane reads a face ([`planar_face_about`]): every loop
/// through its carriers and closed through its vertices, from the face's
/// lever corner `l`, through the record through `origin` normal to `normal`.
/// The closed-form edges' terms are summed here, each spiric's and each
/// rational rim's by the lane ([`spiric::PlaneCapQ`]). The flux is
/// `(l − centre)·A⃗ − (((l − o)·N)(A⃗·N) + ∮h dω)/(N·N)`: the lever
/// `l − centre − N·((l − o)·N)/(N·N)` dotted with `A⃗`, less the strip's sum.
fn plane_cap(
    loops: &[Vec<LoopEdge<Interval>>],
    origin: Point3<Interval>,
    normal: geom_core::Vec3<Interval>,
    centre: Point3<Interval>,
) -> Result<(spiric::RimFaceQ, spiric::PlaneCapQ), PropsError> {
    let corner = loops_anchor(loops)?.lever;
    let record = PlaneRecord::read_from(origin, normal, corner);
    let nn = normal.dot(normal);
    let mut strip = Interval::zero();
    for e in loops.iter().flatten() {
        // A carrier the lane reads by its own rule adds its strip there.
        let sums = match RimEdge::of(e, corner) {
            Some(_) => record.closure(e),
            None => record.edge(e)?,
        };
        strip = strip + sums.strip;
    }
    let lever = (corner - centre) - normal * (record.offset() / nn);
    Ok((
        cap_about(loops, corner, lever)?,
        spiric::PlaneCapQ {
            normal: rv(normal),
            offset: record.offset(),
            strip,
        },
    ))
}

/// **An edge that the rim lane reads by a rule of its own**, about a
/// reference point; every other carrier has a closed form. A cap's vector
/// area ([`cap_about`]) and a plane cap's strip ([`plane_cap`]) both split
/// their edges here.
enum RimEdge<'e> {
    Spiric(Box<spiric::SpiricEdgeQ>),
    /// Every spline, a polynomial one too, whose closed form's enclosure
    /// widens as its spans shorten
    /// (`geom_brep::props::closed_segment_term`).
    Spline(&'e geom::NurbsCurve3<Interval>),
}

impl<'e> RimEdge<'e> {
    fn of(e: &'e LoopEdge<Interval>, reference: Point3<Interval>) -> Option<Self> {
        if let Curve3::Nurbs(c) = &e.carrier {
            return Some(Self::Spline(c));
        }
        spiric_edge_q(e, reference).map(|q| Self::Spiric(Box::new(q)))
    }
}

/// A cap's loops read about `anchor`, their vector area summed about it
/// and the flux levered by `lever`, the offset of the point it is read
/// about from the centre. [`plane_cap`]'s reading takes the face's lever
/// corner ([`loops_anchor`]); [`spiric::cone_cap_rounds`] reads both about a
/// cone's apex.
fn cap_about(
    loops: &[Vec<LoopEdge<Interval>>],
    anchor: Point3<Interval>,
    lever: geom_core::Vec3<Interval>,
) -> Result<spiric::RimFaceQ, PropsError> {
    let mut closed_va = [Interval::zero(); 3];
    let mut spirics = Vec::new();
    let mut rationals = Vec::new();
    let mut perimeter = 0.0;
    // A carrier read through its own rule is still read closed through
    // its vertices (`[geom-brep.face-anchored.closed]`).
    let add_closure = |va: &mut [Interval; 3], e: &LoopEdge<Interval>| {
        let c = rv(geom_brep::props::closure_vector_area(e, anchor));
        *va = [0, 1, 2].map(|k| va[k] + c[k]);
    };
    for e in loops.iter().flatten() {
        perimeter += length_bound(e)?;
        match RimEdge::of(e, anchor) {
            Some(RimEdge::Spiric(q)) => {
                spirics.push(*q);
                add_closure(&mut closed_va, e);
            }
            Some(RimEdge::Spline(c)) => {
                rationals.push(rational_rim::rational_edge_q(
                    c, e.t0, e.t1, e.forward, anchor,
                )?);
                add_closure(&mut closed_va, e);
            }
            None => {
                let va = rv(loop_vector_area(core::slice::from_ref(e), anchor)?);
                closed_va = [0, 1, 2].map(|k| closed_va[k] + va[k]);
            }
        }
    }
    Ok(spiric::RimFaceQ {
        rationals,
        closed_va,
        spirics,
        lever: rv(lever),
        perimeter,
    })
}

/// **The NURBS-patch flux lane** (M6-3 Leg C; RATIONAL since
/// M8-3): certified volume flux + area of a described NURBS face whose
/// trim is a rectangle of its chart: four sides, each a run of iso
/// images on one chart line placed at an exact value (every loft/sweep
/// wall: its seams and rims are the chart's boundary columns and rows).
///
/// The rectangle is the lines the loop's images hold and their meets
/// ([`trim_rectangle`]), never an image's end, so a split's cut and an
/// end a re-mint reads through a measured map are never asked to be
/// exact; how far an end stands off its joint's point is padded
/// ([`joint_defect`]). A loop that is not that shape refuses typed,
/// naming the trimmed-NURBS lane as the cut-loft unit's. The direction
/// the loop walks its rectangle IS the S10 orientation input —
/// winding-derived end to end, like the cylinder lane; no sense bit is
/// read.
///
/// # Why the rectangle's flux is the face's, to within the pad
///
/// The certified flux is that of the patch over the rectangle `R`, widened
/// by `D · p_bound` (the area by `D`), with `D = Σ L·e + joint_defect`:
/// each image's carrier length bound `L` times its envelope `e`, plus the
/// joint term. The argument, with what it assumes:
///
/// 1. **Each image is within its envelope of its edge**: checks 3 and 4,
///    stored with the row. Tier 3's check 8 replays them at rest, after
///    check 7 in the one-pass battery and before it in
///    `validate_geometric`; at check 7's point in the one-pass battery
///    the stored certificate is taken as stated, as it always was.
/// 2. **Each image lies on its side's line**: its held channel's slope is
///    an exact zero, so every point of it holds that one value
///    ([`geom_brep::Pcurve::held_line`]); each side's pieces state one
///    exact value and run one decided way from the side before it to the
///    side after it ([`TrimRectangle::walked`]). So the images and `∂R`
///    differ only near the joints, where an image may stop short of its
///    joint's point or run past it.
/// 3. **Along the images** the strip between each image's surface curve
///    and its edge has area at most `L·e`, so `Σ L·e`, as before.
/// 4. **At each joint** ([`joint_defect`]) the stretch of `∂R` between an
///    image's end and the joint's point has length at most `a`, metred by
///    the net's stretch sups, and starts within `e` of its edge's end; the
///    fan from that edge end over it has area at most `a·(a + 2e)`.
///
/// What it assumes, and what the joint term buys:
///
/// - **(a) The strip and fan bounds are bounds on areas in `R³`**, the
///   ribbon between two curves and the fan over a stretch of line; that
///   they bound the area *on the surface* between the chart region and
///   the rectangle needs the surface to be regular there (its metric
///   comparable on the two sides of the bound), which the envelope pad
///   `Σ L·e` assumes too. It is the same assumption, not a new one.
/// - **(b) On a body whose edges are continuous**, the vertex lies within
///   `e` of both images' ends, so the strips already reach it and the
///   joint term is not what carries the bound; a measurement over 200,000
///   flat-chart trials held without it. What it buys is a bound that
///   does not rest on continuity having been checked first: a loop whose
///   joints gape (refused by tier 3, `PcurveMintError::LoopDiscontinuity`,
///   which runs after this check in the one-pass battery) is padded by
///   its gaps rather than certified past them.
/// - **(c) The stretch sups are sups over the knot domain**, so they do not
///   cover the stretch of an image that runs past the domain's edge. Check
///   4's domain gate (`geom_brep::IsoImageRead::Domain`, in `run_iso_checks`) decides an
///   iso image's escape past the domain `Zero` at the band and folds its
///   metred excursion into the envelope, so such an overshoot is at most
///   `ε` metric and inside `e`.
/// - **(d) `p_bound` is taken over the rectangle**, while the strips and
///   fans lie up to `a + e` outside it; the flux pad's lever there differs
///   by second-order terms, as on main.
/// - **(e) "Computed upward"**: the pad is summed in interval arithmetic,
///   outward at both scalars. Its inputs are read as their scalar states
///   them: at `Interval` the gaps and sups are certified enclosures and
///   their magnitudes are upper bounds; at `f64` they are the
///   round-to-nearest values the run reads as exact
///   (`[simple.conditioned]`).
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
#[allow(clippy::too_many_arguments)]
fn nurbs_face<T: Decide + Bounds + CertifiedEnclosure>(
    body: &Body<T>,
    (surface, payload): (&Surface<T>, &geom::NurbsSurface<T>),
    loops: &[super::FlatLoop<T>],
    band: Band,
    (window, held): (RoundWindow, Option<quad::HeldFace>),
    centre: Option<Point3<Interval>>,
    accept: &mut Accept<'_>,
) -> Result<LaneRun, PropsError> {
    // **The dispatch is by the loop's SHAPE in its chart**: a loop that
    // walks four sides of its chart once round takes the rectangle
    // certificate below; any other region, one a net image (a fit or a
    // stated net) bounds or a polygon of more than four coordinate lines,
    // takes the trimmed lane, whose chords are exact on an iso image (a
    // straight segment of the chart) and charge a net's row its envelope
    // ([`chord_envelope`]). A face with a ring is no rectangle, whatever
    // its outer loop walks.
    let patch = match loops {
        [(outer, hes)] => rectangle_patch(body, (surface, payload), outer, hes, centre)?,
        _ => None,
    };
    let Some(patch) = patch else {
        if let Some((screw, turn)) = screw_wall(body, (surface, payload), loops, centre)? {
            return Ok(screw
                .rounds::<T>(band, accept)?
                .map_bounds(|b| FaceCutBounds {
                    flux: turn.signed(b.flux),
                    area: b.area,
                }));
        }
        if surface.screw().is_some() && loops.len() > 1 {
            return Err(PropsError::ScrewWallHoled);
        }
        screw_took_general_route(surface, "the measure of a trimmed face");
        return trimmed_face(body, payload, loops, band, (window, held), centre, accept);
    };
    let out = if let Some(screw) = patch.screw(surface, centre) {
        screw.rounds::<T>(band, accept)?
    } else {
        screw_took_general_route(surface, "the measure of a face");
        quad::nurbs_patch_face_rounds::<T>(
            &patch.net(payload)?,
            patch.rect.corners(),
            patch.perimeter,
            patch.boundary_defect,
            band,
            window,
            accept,
        )?
    };
    // The winding carries the S10 orientation into the flux; the area
    // is unsigned. It applies at whichever round the window ended: the
    // turn is a property of the traversal, not of the refinement.
    Ok(out.map_bounds(|b| FaceCutBounds {
        flux: patch.turn.signed(b.flux),
        area: b.area,
    }))
}

/// [`nurbs_face`]'s knot-span cells at `rounds` ([`quad::CellsRun`]),
/// for a face on the rectangle lane; `None` for one whose loop is no
/// rectangle of its chart, which the trimmed lane reads as one cell.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
fn nurbs_face_cells<T: Decide + Bounds + CertifiedEnclosure>(
    body: &Body<T>,
    (surface, payload): (&Surface<T>, &geom::NurbsSurface<T>),
    one: &super::FlatLoop<T>,
    band: Band,
    rounds: quad::CellRounds<'_>,
    centre: Option<Point3<Interval>>,
) -> Result<Option<quad::CellsRun>, PropsError> {
    let (outer, hes) = one;
    let patch = rectangle_patch(body, (surface, payload), outer, hes, centre)?;
    let (mut out, turn) = if let Some(patch) = &patch
        && let Some(screw) = patch.screw(surface, centre)
    {
        (screw.cells(), patch.turn)
    } else if let Some(patch) = &patch {
        screw_took_general_route(surface, "the measure of a face's cells");
        let read = quad::nurbs_patch_face_cells::<T>(
            &patch.net(payload)?,
            patch.rect.corners(),
            patch.perimeter,
            patch.boundary_defect,
            band,
            rounds,
        )?;
        (read, patch.turn)
    } else if let Some((screw, turn)) =
        screw_wall(body, (surface, payload), core::slice::from_ref(one), centre)?
    {
        (screw.cells(), turn)
    } else {
        return Ok(None);
    };
    // The winding carries the S10 orientation into every cell's flux and
    // the face's rest, as into the whole face's ([`nurbs_face`]).
    for cell in out.cells.iter_mut().flatten() {
        cell.flux = turn.signed(cell.flux);
    }
    out.rest = turn.signed(out.rest);
    Ok(Some(out))
}

/// **A face on the rectangle lane, as the lane reads it**: its control
/// net about the walk's centre, its trim rectangle and the way its loop
/// walks it, its boundary's metric length and the defect its stored
/// pcurves leave against the rectangle.
struct RectanglePatch {
    control: Vec<[Interval; 3]>,
    rect: ChartRect,
    turn: Turn,
    perimeter: f64,
    boundary_defect: f64,
}

impl RectanglePatch {
    /// The patch net the rectangle lane reads: `payload`'s knots and
    /// weights over this control net.
    fn net<'p, T: geom_core::CertifiedBounds>(
        &'p self,
        payload: &'p geom::NurbsSurface<T>,
    ) -> Result<PatchNet<'p>, PropsError> {
        PatchNet::enclosed(
            payload.knots_u_f64_interim(),
            payload.knots_v_f64_interim(),
            &self.control,
            &payload.certified_weights(),
        )
        .map(|net| net.with_constant_weights(payload.weights_constant()))
    }
}

impl RectanglePatch {
    /// The rectangle measured from a flat section, on a wall that a screw
    /// sweeps; `None` on every other surface, and where the wall's net does
    /// not read as its screw's.
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
    // only through QuadLane::certified and never formed at a dual
    fn screw<T: Decide + Bounds + CertifiedEnclosure>(
        &self,
        surface: &Surface<T>,
        centre: Option<Point3<Interval>>,
    ) -> Option<quad::ScrewPatch> {
        let net = surface.approx()?.screw_net()?;
        quad::ScrewPatch::new(
            &net,
            self.rect.corners(),
            self.perimeter,
            self.boundary_defect,
            centre,
        )
    }
}

/// **A loop of a spline face whose images are all rows and columns of its
/// chart**, read once for every lane that takes such a loop.
struct IsoWalk<T: Decide> {
    lifted: crate::pcurves::Lift<T>,
    /// Each row's envelope, in the lift's order.
    envelopes: Vec<f64>,
    /// The boundary's metric length.
    perimeter: f64,
    /// The area that the rows' envelopes leave beside it.
    strips: f64,
}

// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
impl<T: Decide + Bounds + CertifiedEnclosure> IsoWalk<T> {
    /// The area between the true boundary and the chart lines that it is
    /// read as: the strips, and the joints' ([`joint_defect`]).
    fn defect(&self, surface: &Surface<T>, jumps: &[(usize, Side)]) -> f64 {
        let Ok((sup_u, sup_v)) = geom_brep::chart_stretch_sup(surface) else {
            unreachable!("a spline chart's partials have a sup of their own")
        };
        let mag = |x: T| Interval::from_certified(x).mag();
        let sups = (mag(sup_u.get()), mag(sup_v.get()));
        self.strips + joint_defect(&self.lifted, sups, &self.envelopes, jumps)
    }
}

/// [`IsoWalk`] of the loop `edges`, `hes` its half-edges: a face's outer loop
/// or a ring. `None` where a net image (fitted or general) bounds it, or it
/// passes the seam of its closed chart.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
fn iso_walk<T: Decide + Bounds + CertifiedEnclosure>(
    body: &Body<T>,
    payload: &geom::NurbsSurface<T>,
    edges: &[LoopEdge<T>],
    hes: &[HalfEdgeKey],
) -> Result<Option<IsoWalk<T>>, PropsError> {
    if hes
        .iter()
        .filter_map(|he| body.pcurve(*he))
        .any(|c| c.pcurve().net().is_some())
    {
        return Ok(None);
    }
    let mut envelopes = std::collections::HashMap::with_capacity(hes.len());
    let mut strips = 0.0f64;
    let mut perimeter = 0.0f64;
    for (le, he) in edges.iter().zip(hes) {
        let cache = body.pcurve(*he).ok_or(PropsError::QuadratureUnsupported {
            what: "NURBS face half-edge carries no stored pcurve cache — the \
                       loft assembly mints them; a body that lost its caches must \
                       re-mint before mass properties",
        })?;
        // Both iso classes lie on a row or a column of the chart:
        // `IsoLine` for seams and line rims, `IsoArc` for a rational
        // wall's arc rims (M8-3), the same line on another
        // parameterization of it.
        if !matches!(
            cache.pcurve(),
            Pcurve::IsoLine { .. } | Pcurve::IsoArc { .. }
        ) {
            return Err(PropsError::QuadratureUnsupported {
                what: "a NURBS-face half-edge carries a non-iso pcurve — a trimmed \
                       NURBS region's quadrature is the cut-loft unit's (the \
                       edge×NURBS-face boolean layer mints those trims)",
            });
        }
        // Metric boundary length bound + the map-residual defect.
        let (t0, t1) = cache.params();
        let len = carrier_metric_length(&le.carrier, t0, t1)?;
        let envelope = cache.certificate().envelope;
        perimeter += len;
        strips += len * envelope;
        envelopes.insert(*he, envelope);
    }
    let Some(r#loop) = hes
        .first()
        .and_then(|&first| body.get_half_edge(first))
        .map(|h| h.parent_loop)
    else {
        return Err(PropsError::QuadratureUnsupported {
            what: "a NURBS face with an empty loop reached the rectangle lane — an \
                   empty loop bounds no region",
        });
    };
    let lift = crate::pcurves::Lift::read(body, r#loop).map_err(|_| {
        PropsError::QuadratureUnsupported {
            what: "the NURBS face's loop has no lift to read — a half-edge stores no \
                   joint element on the joint into it, or its image is one its lift \
                   does not apply to",
        }
    })?;
    if lift.rows().len() != hes.len()
        || !lift
            .iter()
            .all(|row| envelopes.contains_key(&row.half_edge))
    {
        return Err(PropsError::QuadratureUnsupported {
            what: "the NURBS face's loop lift holds other half-edges than the face \
                   walk read — the loop's cycle and its flattened edges disagree",
        });
    }
    // A loop with a corner past the seam of its closed chart is no
    // rectangle of the net's own domain, which is all this lane reads.
    if past_its_seam(&lift, payload) {
        return Ok(None);
    }
    let envelopes = lift.iter().map(|row| envelopes[&row.half_edge]).collect();
    Ok(Some(IsoWalk {
        lifted: lift,
        envelopes,
        perimeter,
        strips,
    }))
}

/// **A screw's wall that its loops bound in rows and columns of its chart**,
/// measured from its flat section as a rectangle of it is
/// ([`quad::ScrewPatch`]), and the way its outer loop walks it: a wall turned
/// down or bored for part of its length, or one with a window in it. `None`
/// for any other face, and where the loops are not shown to bound one region
/// ([`region_parts`]).
///
/// The comparisons are of the chart lines, each one exact number, and what the
/// edges stray from those lines is the pads' to hold, of every loop.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
fn screw_wall<T: Decide + Bounds + CertifiedEnclosure>(
    body: &Body<T>,
    (surface, payload): (&Surface<T>, &geom::NurbsSurface<T>),
    loops: &[super::FlatLoop<T>],
    centre: Option<Point3<Interval>>,
) -> Result<Option<(quad::ScrewPatch, Turn)>, PropsError> {
    let Some(net) = surface.approx().and_then(|a| a.screw_net()) else {
        return Ok(None);
    };
    let mut walked = Vec::with_capacity(loops.len());
    let (mut perimeter, mut defect) = (Interval::zero(), Interval::zero());
    for (edges, hes) in loops {
        let Some(walk) = iso_walk(body, payload, edges, hes)? else {
            return Ok(None);
        };
        let (sides, jumps) = trim_sides(&walk.lifted, &[])?;
        perimeter = perimeter + Interval::point(walk.perimeter);
        defect = defect + Interval::point(walk.defect(surface, &jumps));
        walked.push(sides);
    }
    let Some((parts, turn)) = region_parts(&walked) else {
        return Ok(None);
    };
    let parts: Vec<_> = (parts.iter())
        .map(|&(taken, rect)| (taken, rect.corners()))
        .collect();
    let patch = quad::ScrewPatch::of_parts(&net, &parts, perimeter.mag(), defect.mag(), centre);
    Ok(patch.map(|p| (p, turn)))
}

/// The line of its chart that a [`LoopSide`] lies on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum ChartLine {
    /// `v` held at this value.
    Row(f64),
    /// `u` held at this value.
    Column(f64),
}

/// **A side of a loop between its two corners.** What a region asks of its
/// sides is asked here, of each kind of line: whether two meet
/// ([`Self::clear_of`]), and whether one passes over a point
/// ([`Self::passes_over`]).
#[derive(Clone, Copy, Debug, PartialEq)]
struct LoopSide {
    line: ChartLine,
    /// What it covers of the channel that it runs along, `.0 < .1`.
    over: (f64, f64),
    way: Way,
}

impl LoopSide {
    /// Whether it and `other`, which share no corner, have no point in common.
    fn clear_of(&self, other: &Self) -> bool {
        use ChartLine::{Column, Row};
        let holds = |(lo, hi): (f64, f64), x: f64| lo <= x && x <= hi;
        match (self.line, other.line) {
            (Row(a), Row(b)) | (Column(a), Column(b)) => {
                a != b || self.over.1 < other.over.0 || other.over.1 < self.over.0
            }
            (Row(a), Column(b)) | (Column(a), Row(b)) => {
                !(holds(self.over, b) && holds(other.over, a))
            }
        }
    }

    /// Whether the ray from `(u, v)` along `v` crosses it. Each side has its
    /// lower end and not its upper one, so a ray through a corner crosses the
    /// loop as often as one beside it; a column runs along the ray, and the
    /// sides at its ends say all of it.
    fn passes_over(&self, (u, v): (f64, f64)) -> bool {
        match self.line {
            ChartLine::Row(at) => at > v && self.over.0 <= u && u < self.over.1,
            ChartLine::Column(_) => false,
        }
    }

    /// One of its ends.
    fn corner(&self) -> (f64, f64) {
        match self.line {
            ChartLine::Row(at) => (self.over.0, at),
            ChartLine::Column(at) => (at, self.over.0),
        }
    }
}

/// `sides` as a closed walk of rows and columns by turns, each between its
/// neighbours' lines; `None` where they are not one, or it meets itself
/// anywhere but where one side ends and the next starts.
fn simple_loop(sides: &[Side]) -> Option<Vec<LoopSide>> {
    use geom_brep::ChartAxis;
    let n = sides.len();
    if n < 4 || !(0..n).all(|k| sides[k].axis != sides[(k + 1) % n].axis) {
        return None;
    }
    let walk: Vec<LoopSide> = (0..n)
        .map(|k| {
            let (from, to) = (sides[(k + n - 1) % n].value, sides[(k + 1) % n].value);
            let Side { axis, value, way } = sides[k];
            let over = match way {
                Way::WithChannel => (from, to),
                Way::AgainstChannel => (to, from),
            };
            let line = match axis {
                ChartAxis::V => ChartLine::Row(value),
                ChartAxis::U => ChartLine::Column(value),
            };
            (over.0 < over.1).then_some(LoopSide { line, over, way })
        })
        .collect::<Option<_>>()?;
    // A row and the column after it meet at their corner alone.
    let neighbours = |j: usize, k: usize| k == j + 1 || (j == 0 && k == n - 1);
    (0..n)
        .all(|j| (j + 1..n).all(|k| neighbours(j, k) || walk[j].clear_of(&walk[k])))
        .then_some(walk)
}

/// **The rectangles whose sum, each taken (`true`) or given back, is the
/// region that `loops` bound**, and the way its outer loop walks it: by
/// Green's sum over the loops' rows, each row's rectangle down to the lowest
/// row, taken or given back as the row runs.
///
/// `None` where the loops are not shown to bound one region: each is a closed
/// walk that meets itself nowhere ([`simple_loop`]), no two meet, one holds
/// every other and runs the other way round from each, and none of those holds
/// another. Which loop is the outer one is read off the loops, as a region of
/// a chart's own sheet has one that holds the rest, and not off their order.
fn region_parts(loops: &[Vec<Side>]) -> Option<(Vec<(bool, ChartRect)>, Turn)> {
    let loops: Vec<Vec<LoopSide>> = loops
        .iter()
        .map(|sides| simple_loop(sides))
        .collect::<Option<_>>()?;
    let apart = |a: &[LoopSide], b: &[LoopSide]| a.iter().all(|s| b.iter().all(|t| s.clear_of(t)));
    if !(0..loops.len()).all(|j| (0..j).all(|k| apart(&loops[j], &loops[k]))) {
        return None;
    }
    // Of loops that do not meet, one lies inside another with any point of it.
    let holds = |of: usize, inner: usize| {
        let at = loops[inner][0].corner();
        loops[of].iter().filter(|s| s.passes_over(at)).count() % 2 == 1
    };
    let outer = (0..loops.len())
        .find(|&of| (0..loops.len()).all(|inner| inner == of || holds(of, inner)))?;
    let holes = || (0..loops.len()).filter(|&k| k != outer);
    if holes().any(|of| holes().any(|inner| inner != of && holds(of, inner))) {
        return None;
    }
    // The outer loop's lowest row is below every hole.
    let (base, turn) = lowest_row(&loops[outer])?;
    for hole in holes() {
        if lowest_row(&loops[hole])?.1 == turn {
            return None;
        }
    }
    let with = match turn {
        Turn::CounterClockwise => Way::WithChannel,
        Turn::Clockwise => Way::AgainstChannel,
    };
    let parts = loops
        .iter()
        .flatten()
        .filter_map(|side| match side.line {
            ChartLine::Row(at) if at > base => {
                let rect = ChartRect {
                    u: side.over,
                    v: (base, at),
                };
                Some((side.way != with, rect))
            }
            ChartLine::Row(_) | ChartLine::Column(_) => None,
        })
        .collect();
    Some((parts, turn))
}

/// The value of a simple loop's lowest row and the way round that the loop
/// runs: what it encloses is above that row, so the row runs with `u` where
/// the walk is counter-clockwise.
fn lowest_row(walk: &[LoopSide]) -> Option<(f64, Turn)> {
    walk.iter()
        .filter_map(|side| match side.line {
            ChartLine::Row(at) => Some((at, side.way)),
            ChartLine::Column(_) => None,
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(at, way)| match way {
            Way::WithChannel => (at, Turn::CounterClockwise),
            Way::AgainstChannel => (at, Turn::Clockwise),
        })
}

/// [`RectanglePatch`] of a face whose loop walks a rectangle of its
/// chart; `None` where the loop is no rectangle of it: a net image
/// (fitted or general) bounds it, or its iso images walk a polygon of more than four sides
/// ([`trim_rectangle`]), the trimmed lane's.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
fn rectangle_patch<T: Decide + Bounds + CertifiedEnclosure>(
    body: &Body<T>,
    (surface, payload): (&Surface<T>, &geom::NurbsSurface<T>),
    outer: &[LoopEdge<T>],
    hes: &[HalfEdgeKey],
    centre: Option<Point3<Interval>>,
) -> Result<Option<RectanglePatch>, PropsError> {
    let Some(walk) = iso_walk(body, payload, outer, hes)? else {
        return Ok(None);
    };
    let collapsed = collapsed_sides(payload);
    let Some(TrimRectangle { rect, turn, jumps }) = trim_rectangle(&walk.lifted, &collapsed)?
    else {
        return Ok(None);
    };
    let boundary_defect = walk.defect(surface, &jumps);
    let control = about(
        payload
            .control()
            .iter()
            .map(|p| {
                [
                    Interval::from_certified(p.x),
                    Interval::from_certified(p.y),
                    Interval::from_certified(p.z),
                ]
            })
            .collect(),
        centre,
    );
    Ok(Some(RectanglePatch {
        control,
        rect,
        turn,
        perimeter: walk.perimeter,
        boundary_defect,
    }))
}

/// The sides of `payload`'s chart that are one point of the surface, each
/// held at its domain end's exact value.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
fn collapsed_sides<T: Decide + Bounds + CertifiedEnclosure>(
    payload: &geom::NurbsSurface<T>,
) -> Vec<(geom_brep::ChartSide, f64)> {
    geom_brep::chart_singularity::collapsed_sides(payload)
        .into_iter()
        .filter_map(|(side, _)| {
            let domain = match side.fixed {
                geom_brep::ChartAxis::U => payload.knot_values_u().domain(),
                geom_brep::ChartAxis::V => payload.knot_values_v().domain(),
            };
            let end = match side.end {
                geom_brep::ChartEnd::Low => domain.0,
                geom_brep::ChartEnd::High => domain.1,
            };
            exact_value(Interval::from_certified(end), false)
                .ok()
                .map(|value| (side, value))
        })
        .collect()
}

/// Whether `lift` moved a row by a period to a corner wholly outside the
/// net's knot domain. A line at an end of the domain moved one period is the
/// other end, and is inside it: each end is taken as the other moved a
/// period in certification arithmetic, which holds the move's rounding. A
/// corner that does not certify is not known to be inside.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
fn past_its_seam<T: Decide + Bounds + CertifiedEnclosure>(
    lift: &crate::pcurves::Lift<T>,
    payload: &geom::NurbsSurface<T>,
) -> bool {
    let ring = |x: T| Interval::from_certified(x);
    let outside = |x: T, (lo, hi): (T, T)| {
        let (x, lo, hi) = (ring(x), ring(lo), ring(hi));
        let period = hi - lo;
        !(certified_hi(x) >= certified_lo(hi - period)
            && certified_lo(x) <= certified_hi(lo + period))
    };
    let (du, dv) = (
        payload.knot_values_u().domain(),
        payload.knot_values_v().domain(),
    );
    (0..lift.rows().len())
        .filter(|&i| lift.rows()[i].lift != crate::joint::Deck::IDENTITY)
        .any(|i| {
            [lift.joint_point(i), lift.exit_point(i)]
                .iter()
                .any(|p| outside(p.x, du) || outside(p.y, dv))
        })
}

/// A rectangle of a chart, `u.0 < u.1` and `v.0 < v.1`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ChartRect {
    /// The columns, `(u0, u1)`.
    u: (f64, f64),
    /// The rows, `(v0, v1)`.
    v: (f64, f64),
}

impl ChartRect {
    /// `(u0, u1, v0, v1)`, the patch lane's spelling.
    fn corners(self) -> (f64, f64, f64, f64) {
        (self.u.0, self.u.1, self.v.0, self.v.1)
    }
}

/// The way a loop walks its rectangle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Turn {
    CounterClockwise,
    Clockwise,
}

impl Turn {
    /// A chart-normal flux under the loop's winding: the S10 orientation.
    fn signed(self, flux: Interval) -> Interval {
        match self {
            Self::CounterClockwise => flux,
            Self::Clockwise => -flux,
        }
    }
}

/// The way a piece runs along its line: with its moving channel or
/// against it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    WithChannel,
    AgainstChannel,
}

/// One side of a trim: the axis its line holds, the line's exact value,
/// and the way the side runs along it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Side {
    axis: geom_brep::ChartAxis,
    value: f64,
    way: Way,
}

/// The rectangle a NURBS face's trim states, and the way its loop walks
/// it. Formed only by [`TrimRectangle::walked`].
#[derive(Debug, PartialEq)]
struct TrimRectangle {
    rect: ChartRect,
    turn: Turn,
    /// The joints that walk a collapsed side: the row each enters, and
    /// the side.
    jumps: Vec<(usize, Side)>,
}

impl TrimRectangle {
    /// **The rectangle four consecutive sides walk**, or `None` where they
    /// walk none. Side `k` runs from the line of side `k − 1` to that of
    /// side `k + 1` (both hold the other axis): it must run from the one
    /// value strictly towards the other, the way it states, so two equal
    /// values refuse here too. Then the four meets are the
    /// rectangle's corners, the sides visit them once round, and the first
    /// row's way says which way round: counter-clockwise walks the bottom
    /// row with `u` and the top against it.
    fn walked(sides: [Side; 4]) -> Option<Self> {
        for k in 0..4 {
            let (from, to) = (sides[(k + 3) % 4], sides[(k + 1) % 4]);
            let runs_with = match sides[k].way {
                Way::WithChannel => to.value > from.value,
                Way::AgainstChannel => to.value < from.value,
            };
            if !runs_with {
                return None;
            }
        }
        let span = |a: f64, b: f64| (a.min(b), a.max(b));
        let (row, column) = match sides[0].axis {
            geom_brep::ChartAxis::V => (0, 1),
            geom_brep::ChartAxis::U => (1, 0),
        };
        let rect = ChartRect {
            u: span(sides[column].value, sides[column + 2].value),
            v: span(sides[row].value, sides[row + 2].value),
        };
        let bottom = sides[row].value == rect.v.0;
        let turn = if bottom == (sides[row].way == Way::WithChannel) {
            Turn::CounterClockwise
        } else {
            Turn::Clockwise
        };
        Some(Self {
            rect,
            turn,
            jumps: Vec::new(),
        })
    }
}

/// **The rectangle a NURBS face's trim states**, read off its loop's
/// lift ([`crate::pcurves::Lift::runs`]): the loop is a whole loop that
/// closes in its chart; it is images that lie on a row or a column of the
/// chart and nothing else; grouped into runs on one held axis there are
/// exactly four; every piece of a run holds one value, a single number,
/// and runs the same way along it, a decided sign; and the four sides walk
/// a rectangle ([`TrimRectangle::walked`]). The rectangle is the four held
/// values, its corners the meets of consecutive sides
/// ([`crate::pcurves::Lift::joint_point`]), read by comparisons alone, so
/// a rectangle whose sides are not dyadic (a sub-patch at a knot of
/// `1/9`) is read as exactly as `[0, 1]²`.
///
/// No end of any image is read. A cut, a joint between two images on
/// one line, is never asked to be exact, and a corner is the meet of two
/// lines, never an image's end; how far an end lies from its joint's
/// point is the pad's ([`joint_defect`]).
///
/// A loop of more than four sides on alternating axes, none a step
/// across a collapsed side, is no rectangle: `None`, a polygon of the
/// chart the trimmed lane reads.
///
/// A step between two lines of one axis is a side of the rectangle the
/// boundary walks with no edge on it: a collapsed side of the net
/// (`collapsed`, each side held at its domain end's exact value), which
/// the step's joint walks along and which [`joint_defect`] reads as that
/// side's two corners.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
fn trim_rectangle<T: Decide + Bounds + CertifiedEnclosure>(
    lift: &crate::pcurves::Lift<T>,
    collapsed: &[(geom_brep::ChartSide, f64)],
) -> Result<Option<TrimRectangle>, PropsError> {
    let refuse = |what| PropsError::QuadratureUnsupported { what };
    let (sides, jumps) = trim_sides(lift, collapsed)?;
    let sides = match <[Side; 4]>::try_from(sides) {
        Ok(sides) => sides,
        Err(sides) if sides.len() > 4 && jumps.is_empty() => {
            // A polygon walked once meets each of its corners once; a
            // rectangle walked twice (eight sides) repeats its own, and
            // the trimmed lane would count its area twice. Repeated
            // corners are the cheap check, not a simplicity proof.
            let corner = |k: usize| {
                let (a, b) = (sides[k], sides[(k + 1) % sides.len()]);
                let (u, v) = if a.axis == geom_brep::ChartAxis::U {
                    (a.value, b.value)
                } else {
                    (b.value, a.value)
                };
                (u.to_bits(), v.to_bits())
            };
            let corners: std::collections::BTreeSet<_> = (0..sides.len()).map(corner).collect();
            if corners.len() < sides.len() {
                return Err(refuse(
                    "the NURBS-face boundary meets one of its chart corners twice — a \
                     multiply-wound region is outside both lanes",
                ));
            }
            return Ok(None);
        }
        Err(_) => {
            return Err(refuse(
                "the NURBS-face boundary is not four sides of its chart — a trimmed \
                 or multiply-wound region is outside the rectangle lane (the \
                 cut-loft unit's)",
            ));
        }
    };
    let TrimRectangle { rect, turn, .. } = TrimRectangle::walked(sides).ok_or(refuse(
        "the NURBS-face boundary does not traverse its UV rectangle exactly once — \
         a trimmed or multiply-wound region is outside the rectangle lane (the \
         cut-loft unit's)",
    ))?;
    Ok(Some(TrimRectangle { rect, turn, jumps }))
}

/// A loop's chart lines in walk order, and its jumps ([`trim_sides`]).
type WalkedSides = (Vec<Side>, Vec<(usize, Side)>);

/// **The chart lines that a loop's images hold, in walk order**, and the
/// joints that walk a collapsed side ([`TrimRectangle::jumps`]):
/// [`trim_rectangle`]'s reading of the loop, whatever its sides walk.
///
/// # Errors
///
/// As [`trim_rectangle`]'s, for a loop that is no whole loop of such images.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
fn trim_sides<T: Decide + Bounds + CertifiedEnclosure>(
    lift: &crate::pcurves::Lift<T>,
    collapsed: &[(geom_brep::ChartSide, f64)],
) -> Result<WalkedSides, PropsError> {
    let refuse = |what| PropsError::QuadratureUnsupported { what };
    match lift.winding() {
        None => {
            return Err(refuse(
                "a NURBS-face boundary read as an open run, not a whole loop — the \
                 rectangle certificate reads a loop's lift",
            ));
        }
        Some(winding) if !winding.is_zero() => {
            return Err(refuse(
                "a NURBS-face boundary winds a period of its chart — a loop round a \
                 closed chart bounds no rectangle of it",
            ));
        }
        Some(_) => {}
    }
    let runs = lift.runs().map_err(|_| {
        refuse(
            "a NURBS-face pcurve is not an iso image — a trimmed NURBS region's \
             quadrature is the cut-loft unit's",
        )
    })?;
    // Each piece's held value and rate, crossed into certification
    // arithmetic, and whether the lift moved it by a period.
    let piece = |i: usize, line: &geom_brep::HeldLine<T>| Piece {
        value: Interval::from_certified(line.line.value),
        rate: Interval::from_certified(line.rate),
        moved: lift.rows()[i].lift != crate::joint::Deck::IDENTITY,
    };
    // A run splits where its held value steps: two lines on one axis,
    // joined across a collapsed side of the net (a pole the boundary
    // walks along with no edge on it). That side is the rectangle's too,
    // held at the domain's end the run before it reaches, and it runs
    // from that run's line to the next.
    let mut held: Vec<(geom_brep::ChartAxis, Vec<Piece>, usize)> = Vec::new();
    for run in &runs {
        for &(i, line) in &run.members {
            let p = piece(i, &line);
            let value = exact_value(p.value, p.moved)?;
            match held.last_mut() {
                Some((axis, pieces, _))
                    if *axis == run.axis
                        && pieces
                            .last()
                            .is_some_and(|q| exact_value(q.value, q.moved).ok() == Some(value)) =>
                {
                    pieces.push(p);
                }
                _ => held.push((run.axis, vec![p], i)),
            }
        }
    }
    let mut sides: Vec<Side> = Vec::with_capacity(4);
    let mut jumps: Vec<(usize, Side)> = Vec::new();
    let m = held.len();
    for k in 0..m {
        let (axis, pieces, _) = &held[k];
        let this = side(*axis, pieces)?;
        sides.push(this);
        let (next_axis, next_pieces, next_row) = &held[(k + 1) % m];
        if m > 1 && next_axis == axis {
            let next = side(*next_axis, next_pieces)?;
            let across = axis.other();
            let end = match this.way {
                Way::WithChannel => geom_brep::ChartEnd::High,
                Way::AgainstChannel => geom_brep::ChartEnd::Low,
            };
            let Some(&(_, value)) = collapsed
                .iter()
                .find(|(c, _)| c.fixed == across && c.end == end)
            else {
                return Err(refuse(
                    "a NURBS-face side's pieces lie on different chart lines, with no \
                     collapsed side of its chart between them — a stepped trim is outside \
                     the rectangle lane (the cut-loft unit's)",
                ));
            };
            let pole = Side {
                axis: across,
                value,
                way: if next.value > this.value {
                    Way::WithChannel
                } else {
                    Way::AgainstChannel
                },
            };
            sides.push(pole);
            jumps.push((*next_row, pole));
        }
    }
    Ok((sides, jumps))
}

/// One piece of a run as [`side`] reads it: its line's held value and its
/// rate in chain order, crossed into certification arithmetic, and
/// whether the lift moved its image by a period.
struct Piece {
    value: Interval,
    rate: Interval,
    moved: bool,
}

/// **One run's side**: the one exact value every piece of a run holds,
/// and the one way every piece runs along it.
fn side(axis: geom_brep::ChartAxis, pieces: &[Piece]) -> Result<Side, PropsError> {
    let refuse = |what| PropsError::QuadratureUnsupported { what };
    let mut held: Option<(f64, Way)> = None;
    for piece in pieces {
        let value = exact_value(piece.value, piece.moved)?;
        let way = way_along(piece.rate)?;
        let &mut (v, w) = held.get_or_insert((value, way));
        if v != value {
            return Err(refuse(
                "a NURBS-face side's pieces lie on different chart lines — a \
                 stepped trim is outside the rectangle lane (the cut-loft unit's)",
            ));
        }
        if w != way {
            return Err(refuse(
                "a NURBS-face side runs back on itself — a trim that doubles a \
                 side is outside the rectangle lane (the cut-loft unit's)",
            ));
        }
    }
    let (value, way) = held.ok_or(refuse("a NURBS-face run holds no piece"))?;
    Ok(Side { axis, value, way })
}

/// A held value as the exact number it is: a certified point bracket.
/// `moved` says whether the lift moved the image by a period, which is
/// the cause where the value is no point there.
fn exact_value(x: Interval, moved: bool) -> Result<f64, PropsError> {
    if let Some(x) = x.ends().and_then(Ends::point).filter(|x| x.is_finite()) {
        Ok(x)
    } else if moved {
        Err(PropsError::QuadratureUnsupported {
            what: "a NURBS-face line the lift moved by periods of a closed chart is held \
                   at a computed value, which is no single number — only a line at an end \
                   of the chart's domain, moved one period, is the other end exactly",
        })
    } else {
        Err(PropsError::QuadratureUnsupported {
            what: "a NURBS-face boundary line's held value is not exact structure — \
                   the rectangle-trim certificate needs each side's chart value as one \
                   number (a line placed at a measured foot is the cut-loft unit's)",
        })
    }
}

/// The way a piece runs along its line ([`geom_brep::HeldLine::rate`] in
/// chain order), decided by the rate's certified bracket lying wholly on
/// one side of zero.
fn way_along(x: Interval) -> Result<Way, PropsError> {
    if certified_lo(x) > 0.0 {
        Ok(Way::WithChannel)
    } else if certified_hi(x) < 0.0 {
        Ok(Way::AgainstChannel)
    } else {
        Err(PropsError::QuadratureUnsupported {
            what: "a NURBS-face boundary piece's way along its chart line is not \
                   decided — the rectangle-trim certificate reads each side's direction",
        })
    }
}

/// **How far the trim's images stand off the rectangle at its joints**,
/// as a metric area: step 4 of [`nurbs_face`]'s argument, the term added
/// to the envelope pad `Σ L·e`.
///
/// At the joint into row `i` the rectangle's boundary passes through the
/// joint's point `M` ([`crate::pcurves::Lift::joint_point`]), the row
/// before it leaves its line at `P` and row `i` enters at `Q`. The stretch
/// of line from `P` to `M` has metric length at most
/// `a = sup|S_u|·|ΔP_u| + sup|S_v|·|ΔP_v|`, and `b` from `M` to `Q`
/// likewise; the joint adds `a·(a + 2e₋) + b·(b + 2e₊)`, `e₋` and `e₊` the
/// arriving and leaving images' envelopes. A corner whose ends read as
/// its meet adds nothing; a joint tier 3 decides closed at the band
/// (`crate::pcurves::spline_gap_closes`, through the same sups) adds at
/// most `ε·(ε + 2e₋) + ε·(ε + 2e₊)`.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
fn joint_defect<T: Decide + Bounds + CertifiedEnclosure>(
    lift: &crate::pcurves::Lift<T>,
    (sup_u, sup_v): (f64, f64),
    envelopes: &[f64],
    jumps: &[(usize, Side)],
) -> f64 {
    let iv = Interval::from_certified;
    let (su, sv) = (Interval::point(sup_u), Interval::point(sup_v));
    let n = lift.rows().len();
    let mut defect = Interval::zero();
    for i in 0..n {
        let before = (i + n - 1) % n;
        let (exit, entry) = (
            lift.rows()[before].entry_exit_points().1,
            lift.rows()[i].entry_exit_points().0,
        );
        // Off the collapsed side a joint walks, each end against its own
        // corner of that side: the meet of the side with the end's line,
        // which differs from the end only in the side's channel.
        let pole = jumps
            .iter()
            .find(|(row, _)| *row == i)
            .map(|(_, side)| *side);
        let off = |x: Interval| Interval::point(x.mag());
        let reach = |p: Point2<T>, m: Point2<Interval>| {
            Interval::point((su * off(iv(p.x) - m.x) + sv * off(iv(p.y) - m.y)).mag())
        };
        let at = |p: Point2<T>| match pole {
            Some(Side {
                axis: geom_brep::ChartAxis::U,
                value,
                ..
            }) => Point2::new(Interval::point(value), iv(p.y)),
            Some(Side {
                axis: geom_brep::ChartAxis::V,
                value,
                ..
            }) => Point2::new(iv(p.x), Interval::point(value)),
            None => {
                let m = lift.joint_point(i);
                Point2::new(iv(m.x), iv(m.y))
            }
        };
        let (a, b) = (reach(exit, at(exit)), reach(entry, at(entry)));
        let (e0, e1) = (
            Interval::point(envelopes[before]),
            Interval::point(envelopes[i]),
        );
        let two = Interval::point(2.0);
        defect = defect + a * (a + two * e0) + b * (b + two * e1);
    }
    defect.mag()
}

/// A certified UPPER bound on a trim carrier's METRIC length, in
/// metres — the lever of both honesty pads (`Σ L·envelope` widens
/// the area, and `× p_bound` the flux) and of the extent gate's
/// perimeter. ONE home: the rectangle certificate and the trimmed
/// lane bound the same quantity the same way, and two spellings of
/// it would be two things to keep equal.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
fn carrier_metric_length<T: Decide + Bounds + CertifiedEnclosure>(
    carrier: &Curve3<T>,
    t0: T,
    t1: T,
) -> Result<f64, PropsError> {
    Ok(match carrier {
        Curve3::Line(geom::Line { dir, .. }) => {
            (Interval::from_certified(dir.get().norm()) * Interval::from_certified(t1 - t0)).mag()
        }
        // The control polygon bounds the spline's arc length
        // (the convex-hull/variation-diminishing fact).
        Curve3::Nurbs(c) => {
            let mut l = Interval::zero();
            for w in c.control().windows(2) {
                l = l + Interval::from_certified(w[0].distance(w[1]));
            }
            l.mag()
        }
        // An ARC cap rim on a rational wall (M8-3): the metric
        // length is exactly `r·Δθ` — the carrier's own parameter
        // IS the angle, so no bound is needed.
        Curve3::Circle(circle) => {
            let radius = circle.radius();
            (Interval::from_certified(radius) * Interval::from_certified(t1 - t0)).mag()
        }
        _ => {
            return Err(PropsError::QuadratureUnsupported {
                what: "a NURBS-face boundary carrier outside the loft inventory \
                       (line, spline and circle rims are the minted classes)",
            });
        }
    })
}

/// **What a trimmed chord is charged for its row**: the row's certified
/// envelope, a fit's as a stated net's. A fit's envelope bounds how far
/// another admissible fit could lie from it (DL5.2), so the chord reads
/// for every one.
fn chord_envelope<T: geom_core::CertifiedEnclosure>(cache: &geom_brep::PcurveCache<T>) -> f64 {
    #[cfg(test)]
    if matches!(cache.pcurve(), Pcurve::Fitted(_))
        && crate::fit_mutants::quad_fit_envelope_dropped()
    {
        return 0.0;
    }
    cache.certificate().envelope
}

/// **The TRIMMED-region flux lane** (TRIM-2): a described NURBS
/// face whose loops carry a net chart image (a fit or a stated net), or
/// that holds a ring, so its trim region is what its images bound rather
/// than a rectangle of the chart.
///
/// This function assembles; the certification is
/// [`quad::trimmed_patch_face_rounds`]'s, over loops that bound one region
/// ([`trim_lifts`]). The traversal's own
/// direction is carried per chord and the S10 winding is proved of the
/// images inside the engine, their lunes counted — winding-derived
/// end to end, exactly as the rectangle certificate and the cylinder
/// lane are.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
#[allow(clippy::too_many_arguments)]
fn trimmed_face<T: Decide + Bounds + CertifiedEnclosure>(
    body: &Body<T>,
    payload: &geom::NurbsSurface<T>,
    loops: &[super::FlatLoop<T>],
    band: Band,
    (window, held): (RoundWindow, Option<quad::HeldFace>),
    centre: Option<Point3<Interval>>,
    accept: &mut Accept<'_>,
) -> Result<LaneRun, PropsError> {
    let lifts = trim_lifts(body, loops, band)?;
    let mut chords = Vec::new();
    let mut ends = Vec::with_capacity(loops.len());
    for (walk, placed) in loops.iter().zip(&lifts) {
        chords.extend(loop_chords(body, payload, walk, placed, band)?);
        ends.push(chords.len());
    }
    // A boundary past the seam of its closed chart is read on the chart's
    // net repeated over the laps it touches, one net for every loop: the
    // lifts share a sheet, and a ring may lie on a lap the outer loop's
    // seam crossing opens.
    let (chords, chart) = quad::trim_in_cover(chords, payload, band)?;
    let control = about(
        chart.control().iter().map(|p| [p.x, p.y, p.z]).collect(),
        centre,
    );
    let net = PatchNet::enclosed(
        chart.knots_u_f64_interim(),
        chart.knots_v_f64_interim(),
        &control,
        &chart.certified_weights(),
    )?
    .with_constant_weights(chart.weights_constant());
    let mut rest = chords.as_slice();
    let mut start = 0;
    let chords: Vec<&[TrimChord]> = (ends.into_iter())
        .map(|end| {
            let (of, after) = rest.split_at(end - start);
            (rest, start) = (after, end);
            of
        })
        .collect();
    quad::trimmed_patch_face_rounds::<T>(&net, &chords, band, window, held, accept)
}

/// **Each loop's lift, all in one sheet of the chart**, in `loops`' order:
/// a face of one loop's own, and of a face with rings the ones shown to
/// bound one region ([`crate::spline_trim::loops::loops_bound_a_region`]), since
/// Green's sum over any other loops is a number for no face.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
fn trim_lifts<T: Decide + Bounds + CertifiedEnclosure>(
    body: &Body<T>,
    loops: &[super::FlatLoop<T>],
    band: Band,
) -> Result<Vec<crate::pcurves::Lift<T>>, PropsError> {
    let refuse = |what| PropsError::QuadratureUnsupported { what };
    let of = |hes: &[HalfEdgeKey]| -> Result<crate::entity::LoopKey, PropsError> {
        hes.first()
            .and_then(|&he| body.get_half_edge(he))
            .map(|h| h.parent_loop)
            .ok_or(refuse(
                "a spline face's loop holds no edge of its body — an empty loop bounds \
                 no region",
            ))
    };
    let keys = loops
        .iter()
        .map(|(_, hes)| of(hes))
        .collect::<Result<Vec<_>, _>>()?;
    if let [(_, hes)] = loops {
        let (lift, _) = crate::pcurves::lift_of_halves(body, hes).ok_or(refuse(UNMINTED_ROW))?;
        return Ok(vec![lift]);
    }
    let face = keys
        .first()
        .and_then(|&key| body.get_loop(key))
        .map(|l| l.face)
        .ok_or(refuse("a spline face with no loop bounds no region"))?;
    let placed =
        crate::spline_trim::loops::loops_bound_a_region(body, face, band).map_err(unread_loops)?;
    keys.iter()
        .map(|&key| {
            placed
                .rings()
                .iter()
                .find(|ring| ring.ring() == key)
                .map_or(placed.outer(), crate::pcurves::PlacedRing::lift)
        })
        .cloned()
        .map(Ok)
        .collect()
}

/// The lane's refusal of loops not shown to bound one region.
fn unread_loops(why: crate::spline_trim::loops::LoopsUnread) -> PropsError {
    use crate::spline_trim::loops::LoopsUnread as L;
    let in_band = |cause| PropsError::Escalated {
        cause,
        check: geom_brep::props::PropsCheck::Inventory,
    };
    let what = match why {
        L::InBand(_, cause) => return in_band(cause),
        L::WoundAlike(_) => return PropsError::RingWoundWithFace,
        L::Nesting(_, why) if let Some(cause) = why.in_band() => return in_band(cause),
        L::Unplaced(crate::pcurves::RingPlacementError::NoShift { .. }) => {
            "a spline face's ring lies outside its outer loop — it is no hole in the face"
        }
        L::Unplaced(_) => "a spline face's ring has no decided place inside its outer loop",
        L::Way(_, crate::spline_trim::CurvedSideWhy::NoOneRegion) => {
            "a loop of a spline face with a hole crosses itself, so it bounds no one region"
        }
        L::Way(_, crate::spline_trim::CurvedSideWhy::RanOut(_)) => {
            "which way round a loop of a spline face with a hole runs is not decided — its \
             edges were cut into as many pieces as the reading may take"
        }
        L::Way(_, crate::spline_trim::CurvedSideWhy::NotFound(_)) => {
            "which way round a loop of a spline face with a hole runs is not decided — no \
             point was found that it winds round and that stands farther than the tolerance \
             from its every edge"
        }
        L::Chain(_) | L::Way(..) => "a spline face's loop has no reading as one chain in its chart",
        L::Near(_) => {
            "two loops of a spline face are not shown apart — they cross or touch, or run \
             too close to tell"
        }
        L::Nested(..) => "one ring of a spline face lies inside another",
        L::Nesting(..) => "whether one ring of a spline face lies inside another is not decided",
    };
    PropsError::QuadratureUnsupported { what }
}

/// The refusal of a spline face's half-edge with no stored row.
const UNMINTED_ROW: &str = "NURBS face half-edge carries no stored pcurve cache — the loft \
                            assembly mints them; a body that lost its caches must re-mint \
                            before mass properties";

/// **One loop of a trimmed face as the trimmed lane reads it**: a chord per
/// half-edge, in the traversal's order, each beside its image in `lift`,
/// and one along each collapsed side the loop walks between two of them
/// ([`along_a_collapsed_side`]).
///
/// # Errors
///
/// [`PropsError::QuadratureUnsupported`] for a half-edge with no stored
/// cache or with an image the lane does not read.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
fn loop_chords<T: Decide + Bounds + CertifiedEnclosure>(
    body: &Body<T>,
    payload: &geom::NurbsSurface<T>,
    (edges, hes): &super::FlatLoop<T>,
    lift: &crate::pcurves::Lift<T>,
    band: Band,
) -> Result<Vec<TrimChord>, PropsError> {
    let ring = |x: T| Interval::from_certified(x);
    let mut chords: Vec<TrimChord> = Vec::with_capacity(edges.len());
    let unminted = || PropsError::QuadratureUnsupported { what: UNMINTED_ROW };
    for (le, he) in edges.iter().zip(hes) {
        let row = lift
            .rows()
            .iter()
            .position(|row| row.half_edge == *he)
            .ok_or_else(unminted)?;
        let cache = body.pcurve(*he).ok_or_else(unminted)?;
        let lifted = &lift.rows()[row].image;
        let image = lifted.stored_form();
        // A fit read beside its deck element (DL5.3) is its stored net
        // moved by the element's translation at every read.
        let (du, dv) = lifted
            .beside()
            .map_or((ring(T::zero()), ring(T::zero())), |(_, by)| {
                (ring(by.x), ring(by.y))
            });
        let (t0, t1) = cache.params();
        // The chord runs between the row's two joints in the lift: a
        // corner's meet where an iso row meets an iso column, the
        // image's own value everywhere else.
        let (pa, pb) = (lift.joint_point(row), lift.exit_point(row));
        let (a, b) = ((ring(pa.x), ring(pa.y)), (ring(pb.x), ring(pb.y)));
        let piece = match image {
            // An iso image is its chord: a straight segment of the
            // chart, so there is no arc to bound.
            Pcurve::IsoLine { .. } | Pcurve::IsoArc { .. } => None,
            // A stated net and a fit read alike: the envelope pad
            // (`Σ L·e`) charges the row's certified envelope, which bounds
            // how far another admissible fit could lie (DL5.2).
            Pcurve::General(_) | Pcurve::Fitted(_) => {
                let Some(image) = image.net() else {
                    unreachable!("a fitted or a general image draws a net")
                };
                // An edge may span part of its stored image: an offset
                // fitted face cut by planes, whose sections run across the
                // fit's window, and a child of `split_edge`, which carries
                // its parent's image. The engine subdivides the piece it is
                // handed whole, so it is handed the part the edge spans
                // ([`TrimPiece::over`]), whose ends are exact numbers. The
                // refusal first, for the reason the held-value read gives
                // ([`exact_value`]).
                let (r0, r1) = (ring(t0), ring(t1));
                let point = |r: Interval| r.ends().and_then(Ends::point);
                let (Some(r0), Some(r1)) = (point(r0), point(r1)) else {
                    return Err(PropsError::QuadratureUnsupported {
                        what: "a net trim image whose carrier interval's ends are no \
                               single numbers — the trimmed lane splits the stored \
                               image at them",
                    });
                };
                let Some(weights) = image.point_weights() else {
                    return Err(PropsError::QuadratureUnsupported {
                        what: "a net trim image whose weights are no single numbers — the \
                               trimmed lane reads an image of one constant weight",
                    });
                };
                let piece = TrimPiece::new(
                    image.knots_f64_interim().clone(),
                    image
                        .control()
                        .iter()
                        .map(|p| (ring(p.x) + du, ring(p.y) + dv))
                        .collect(),
                    weights.to_vec(),
                )?;
                Some(piece.over((r0, r1))?)
            }
            Pcurve::Harmonic { .. } => {
                return Err(PropsError::QuadratureUnsupported {
                    what: "a NURBS-face half-edge carries a HARMONIC pcurve — that is \
                           an analytic chart's closed form, and this chart is a \
                           spline patch",
                });
            }
            // Same ground as the harmonic arm, one kind over: a
            // spiric image certifies on its own cutting plane and
            // the two tori that hold it and on no spline chart at all, so a
            // cache that reached this lane is a corrupt one. Named
            // rather than folded in, because the two refusals name
            // two different classes.
            Pcurve::Spiric { .. } => {
                return Err(PropsError::QuadratureUnsupported {
                    what: "a NURBS-face half-edge carries a SPIRIC pcurve — a spiric's \
                           chart images live on its own cutting plane and the two tori \
                           that hold it, and this chart is a spline patch",
                });
            }
            Pcurve::FocalSection(_) => {
                return Err(PropsError::QuadratureUnsupported {
                    what: "a NURBS-face half-edge carries a FOCAL-SECTION pcurve — that \
                           image certifies on a cone or torus chart only, and this chart \
                           is a spline patch",
                });
            }
            Pcurve::Projected(_) => {
                return Err(PropsError::QuadratureUnsupported {
                    what: "a NURBS-face half-edge carries a PROJECTED pcurve — that image \
                           certifies on an analytic chart only, and this chart is a spline \
                           patch",
                });
            }
        };
        chords.push(TrimChord {
            a,
            b,
            piece,
            forward: le.forward,
            env: Interval::point(chord_envelope(cache)),
        });
    }
    // **A joint is one shared vertex, or a step along a collapsed side.**
    // A step is a chord of its own between the two images' ends
    // ([`along_a_collapsed_side`]), which stand at two chart points of one
    // point of the surface: each keeps its own bracket. At a shared vertex
    // two half-edges meet, and each reads it through its OWN pcurve —
    // an `IsoLine`'s `eval(t)` against a `General`'s clamped end —
    // so at `f64` the two reads can differ by the certification's
    // own size (2.2e-16 on the P-2 fixture, where the image's
    // control box is `u ∈ [2 − 2.2e-16, 2]` against the rim's exact
    // `u = 2`). Hulling the two makes the walk close there by construction
    // and hands the door the honest bracket for the vertex; the
    // door's own closure check then guards a CALLER, not this
    // assembler's rounding.
    let collapsed = collapsed_sides(payload);
    let mut along = Vec::new();
    for i in 0..chords.len() {
        let j = (i + 1) % chords.len();
        let step = (chords[i].b, chords[j].a);
        if let Some(side) = along_a_collapsed_side(payload, &collapsed, step, band) {
            along.push((i + 1, side));
            continue;
        }
        let merged = (
            Interval::hull(chords[i].b.0, chords[j].a.0),
            Interval::hull(chords[i].b.1, chords[j].a.1),
        );
        chords[i].b = merged;
        chords[j].a = merged;
    }
    // From the last, so that each place still counts the edges' chords.
    for (at, side) in along.into_iter().rev() {
        chords.insert(at, side);
    }
    Ok(chords)
}

/// **The chord a loop walks along a collapsed side of its chart**: where
/// one image ends and the next begins at two places of one side that is a
/// single point of the surface (`collapsed`, [`collapsed_sides`]), the
/// boundary of the region runs along the side between them, and no edge
/// lies there. `None` at every other joint, whose two readings are one
/// chart point.
///
/// The chord runs between the two images' own ends, and is charged how far
/// they stand off the side, as an edge's is its envelope. Which joints are
/// read so is a choice between two enclosures and records no decision: a
/// joint read as one point is given the hull of its two readings, which
/// holds the side's whole stretch as rounding.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
fn along_a_collapsed_side<T: Decide + Bounds + CertifiedEnclosure>(
    payload: &geom::NurbsSurface<T>,
    collapsed: &[(geom_brep::ChartSide, f64)],
    (from, to): ((Interval, Interval), (Interval, Interval)),
    band: Band,
) -> Option<TrimChord> {
    let (sup_u, sup_v) = payload.stretch_sup();
    collapsed.iter().find_map(|&(side, value)| {
        let (off, run) = match side.fixed {
            geom_brep::ChartAxis::U => ([from.0, to.0], [from.1, to.1]),
            geom_brep::ChartAxis::V => ([from.1, to.1], [from.0, to.0]),
        };
        let metres = Interval::from_certified(match side.fixed {
            geom_brep::ChartAxis::U => sup_u.get(),
            geom_brep::ChartAxis::V => sup_v.get(),
        });
        let parted = certified_lo(run[0] - run[1]) > 0.0 || certified_hi(run[0] - run[1]) < 0.0;
        let off = (off.iter())
            .map(|&x| ((x - Interval::point(value)) * metres).mag())
            .fold(0.0, geom_core::interval::max_bound);
        (parted && off <= band.zero()).then(|| TrimChord {
            a: from,
            b: to,
            piece: None,
            forward: true,
            env: Interval::point(off),
        })
    })
}

/// A patch's lifted control net carried by `−centre`, when the flux is
/// taken about a centre. The net is stored Euclidean, weights apart, so
/// the translated net is the translated patch, rational or not; and the
/// flux pad's position bound, read off the net's hull, becomes the bound
/// on `|x − centre|` it should be.
fn about(control: Vec<quad::RVec3>, centre: Option<Point3<Interval>>) -> Vec<quad::RVec3> {
    match centre {
        None => control,
        Some(c) => control
            .into_iter()
            .map(|x| [x[0] - c.x, x[1] - c.y, x[2] - c.z])
            .collect(),
    }
}

/// **The side a cylinder (of either kind) or sphere face's loops encode, read through the
/// rotational lane** ([`quad::rotational_material_sign`]), for a face no
/// closed form reads: its loops' chart images (`loops`, the face walk's
/// own) and, on the sphere, the poles among `held`, the face's wrap
/// tips. A sphere face a loop of which passes a pole (or whose incidence
/// with one is in band) reads no side, and is not assembled; nor is a
/// torus face, which refuses.
///
/// Beside the side, the face as it was entered, where every edge of it
/// was: what the face's volume is read from ([`entered_face_rounds`]).
///
/// # Errors
///
/// [`PropsError::QuadratureUnsupported`] on any other kind; the lane's
/// own refusals.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
pub(super) fn material_sign<T: Decide + geom_core::CertifiedBounds>(
    body: &Body<T>,
    surface: &Surface<T>,
    loops: &[super::FlatLoop<T>],
    held: &[Point3<T>],
    band: Band,
) -> super::SideRead<T> {
    let read = chart_of(surface).and_then(|chart| {
        chart.chart.side_radius()?;
        let Some(poles) = held_poles(&chart, loops, held, band) else {
            return Ok(None);
        };
        let (face, area) = rotational_face(body, surface, chart, loops)?;
        Ok(Some((face, poles, area)))
    });
    match read {
        Ok(Some((face, poles, area))) => {
            let (side, entered) = quad::rotational_material_sign::<T>(face, poles, band);
            (
                side,
                entered.map(|entered| super::EnteredFace { entered, area }),
            )
        }
        Ok(None) => (Ok(geom_brep::props::MaterialSign::Unencoded), None),
        Err(refusal) => (Err(refusal), None),
    }
}

/// **The cover census of a seam region by its members' areas**
/// ([`quad::region_cover_by_area`]) over what their fluxes are read
/// from: the closed form where it reads a member ([`closed_claim`]), else the
/// chart images, with each such member as it was entered to read it.
/// `rim_closes` is [`super::rim_closes`]'s answer, where the areas ask it.
///
/// # Errors
///
/// [`PropsError::DegenerateFace`] on a surface that does not close;
/// [`PropsError::QuadratureUnsupported`] for a member that neither reads,
/// and for one whose loops do not flatten; the lane's own refusals.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
pub(super) fn region_cover<T: Decide + geom_core::CertifiedBounds>(
    body: &Body<T>,
    surface: &Surface<T>,
    members: &[(crate::entity::FaceKey, bool)],
    rim_closes: &dyn Fn() -> bool,
    band: Band,
) -> super::RegionCover<T> {
    // The member across a half-edge, by its place among them.
    let across = |he: &crate::entity::HalfEdgeKey| {
        let beside = body.mate(*he).and_then(|m| body.face_of_half_edge(m));
        members.iter().position(|&(key, _)| Some(key) == beside)
    };
    let certified = certified_surface(surface);
    let whole = geom_brep::props::whole_surface(&certified, geom_brep::FaceSense::ALONG)?.area;
    let mut entered: Vec<(crate::entity::FaceKey, super::EnteredFace<T>)> = Vec::new();
    // Each member's claim, or its place among the entered.
    let mut claims = Vec::with_capacity(members.len());
    let mut beside = Vec::with_capacity(members.len());
    for &(key, _) in members {
        let face = body.proven_face(key);
        let loops = super::flat_loops(face).map_err(|_| PropsError::QuadratureUnsupported {
            what: "a cover census over a face whose loops do not flatten",
        })?;
        let claim = super::face_tips(face)
            .ok()
            .and_then(|held| closed_claim(surface, &loops, &held, face.sense(), band));
        claims.push(match claim {
            Some(claim) => Ok(claim),
            None => {
                let (face, area) = rotational_face(body, surface, chart_of(surface)?, &loops)?;
                let face = quad::EnteredFaceQ::enter(face)?;
                entered.push((
                    key,
                    super::EnteredFace {
                        entered: face,
                        area,
                    },
                ));
                Err(entered.len() - 1)
            }
        });
        beside.push(
            loops
                .iter()
                .map(|(_, run)| run.iter().map(across).collect())
                .collect(),
        );
    }
    let read: Vec<quad::RegionMemberQ<'_>> = members
        .iter()
        .zip(claims)
        .zip(beside)
        .map(|((&(_, sense), claim), across)| quad::RegionMemberQ {
            sense,
            face: claim.unwrap_or_else(|at| quad::RegionClaimQ::Entered(&entered[at].1.entered)),
            across,
        })
        .collect();
    let cover = quad::region_cover_by_area::<T>(whole, &read, rim_closes, band)?;
    Ok((cover, entered))
}

/// **What a face of a closed surface claims, by its closed form**: its area under its bit,
/// enclosed as a volume's sign is read ([`super::sums_enclose`]). Where the
/// walk's sums are enclosures it is the walk's own; where they round, the
/// closed form run again at the interval scalar over the stored geometry
/// ([`closed_form`]). `None` where the closed form does not read the face,
/// which is then the lane's to enter.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the quad_lane module, reached
// only through QuadLane::certified and never formed at a dual
pub(super) fn closed_claim<T: Decide + geom_core::CertifiedBounds>(
    surface: &Surface<T>,
    loops: &[super::FlatLoop<T>],
    held: &[Point3<T>],
    sense: geom_brep::FaceSense,
    band: Band,
) -> Option<quad::RegionClaimQ<'static>> {
    let edges = || loops.iter().flat_map(|(edges, _)| edges);
    if super::takes_quadrature(surface, edges().map(|e| &e.carrier)) {
        return None;
    }
    let runs = super::edges_of(loops);
    // The area is the same about every point.
    let area = if super::sums_enclose::<T>() {
        let read = super::closed_form_of(surface, &runs, held, sense, band).ok()?;
        Interval::from_certified(read.area)
    } else {
        let origin = Point3::origin();
        let (read, _) = closed_form(surface, &runs, held, sense, band, origin, None).ok()?;
        read.area
    };
    let lengths = edges()
        .map(|e| {
            let e = certified_edge(e);
            Some((e.carrier.conic()?.speed_hi() * (e.t1 - e.t0)).mag())
        })
        .collect::<Option<_>>()?;
    Some(quad::RegionClaimQ::Measured { area, lengths })
}

/// Which of `chart`'s poles, north first, are among `held`, the wrap
/// tips of a face of `loops`: neither off the sphere. `None` where a
/// loop passes a pole, or an incidence is in band.
fn held_poles<T: Decide>(
    chart: &LaneChart<T>,
    loops: &[super::FlatLoop<T>],
    held: &[Point3<T>],
    band: Band,
) -> Option<[bool; 2]> {
    let Some([north, south]) = chart.poles else {
        return Some([false; 2]);
    };
    let at = |a: Point3<T>, b: Point3<T>| {
        geom_brep::chart_singularity::vertex_at_singular_point(a, b, band)
    };
    let clear = loops.iter().flat_map(|(edges, _)| edges).all(|e| {
        [north, south]
            .iter()
            .all(|&p| at(e.traversal_start(), p) == Ok(false))
    });
    let holds = |p| {
        held.iter()
            .map(|&h| at(h, p))
            .collect::<Result<Vec<_>, _>>()
    };
    match (clear, holds(north), holds(south)) {
        (true, Ok(n), Ok(s)) => Some([n.contains(&true), s.contains(&true)]),
        _ => None,
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    /// **A spheroid is carried as every analytic kind is**: its centre
    /// moved and its axis, seam and radii kept, so a body holding one is
    /// not reported as a carrier with no datum to move.
    #[test]
    fn a_translated_spheroid_is_the_same_spheroid_elsewhere() {
        use geom_core::{Point3, Vec3};
        let frame = geom::Frame::new(Point3::new(1.0, 2.0, 3.0), Vec3::unit_z(), Vec3::unit_x());
        let of = |frame| geom::Surface::Spheroid {
            frame,
            radii: geom::SpheroidRadii::<f64>::fixture(2.0, 0.5, geom_core::Tol::witness()),
        };
        let by = Point3::new(0.25, -1.0, 4.0);
        let moved = super::translated_surface(&of(frame), by).expect("an analytic kind");
        let want = of(frame.with_origin(Point3::new(0.75, 3.0, -1.0)));
        assert!(moved.shares_content_by(&want, |x, y| x == y), "{moved:?}");
    }

    /// **A sphere face a loop of which passes a pole reads no side, and
    /// is not assembled** ([`super::material_sign`]): a meridian from the
    /// north pole, with no stored image to assemble. The same loop clear
    /// of both poles is handed to the assembly, which refuses for that. A
    /// pole in band of the loop reads no side either.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn a_sphere_face_with_a_pole_on_a_loop_is_not_assembled() {
        use geom_brep::props::{LoopEdge, MaterialSign, PropsError};
        use geom_core::{Point3, Tol, Vec3};
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let z = Vec3::new(0.0, 0.0, 1.0);
        let center = Point3::new(0.4, -0.2, 0.3);
        let sphere = geom::Surface::Sphere {
            frame: geom::Frame::new(center, Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(0.7, tol),
        };
        // A brick's half-edge stands in for the edge's: a plane's loop
        // stores no image, which the assembly wants first.
        let body = crate::test_support::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let (he, _) = body.half_edges().next().unwrap();
        // A meridian: the great circle about y, its start `from` off the pole.
        let side = |from: f64| {
            let circle = geom::Curve3::circle(
                center,
                Vec3::new(0.0, 1.0, 0.0),
                geom_core::Size::fixture(0.7),
                z,
            );
            let edge = LoopEdge::hand_built(circle, from, from + 1.0, true, 0, 1);
            super::material_sign(&body, &sphere, &[(vec![edge], vec![he])], &[], band)
        };
        for from in [0.0, 3.0 * tol.eps() / 0.7] {
            let (read, entered) = side(from);
            assert!(
                matches!(read, Ok(MaterialSign::Unencoded)) && entered.is_none(),
                "{from:e}: {read:?}"
            );
        }
        let (read, entered) = side(0.5);
        assert!(
            matches!(read, Err(PropsError::QuadratureUnsupported { .. })) && entered.is_none(),
            "clear of the poles: {read:?}"
        );
    }

    /// **A fit's chord is charged its envelope** ([`super::chord_envelope`],
    /// DL5.2): the trimmed lane charges a fit's row its certified envelope,
    /// as a stated net's. No fast body integrates a fit through the lane
    /// (`a_lofted_cylinder_less_a_ball_holds_its_volume` does, in the slow
    /// set, inside its pad either way), so the charge is pinned here. Built
    /// with `PCERT_RADIAL_PAIR_MUTANT=quad-fit-envelope-dropped`, it is
    /// zero.
    #[test]
    fn a_fits_chord_is_charged_its_envelope() {
        let row = crate::pcurves::fitted_row_for_tests();
        assert!(matches!(row.pcurve(), geom_brep::Pcurve::Fitted(_)));
        let envelope = row.certificate().envelope;
        assert!(
            envelope > 0.0,
            "the fit's envelope is a bound: {envelope:e}"
        );
        assert_eq!(
            super::chord_envelope(&row),
            envelope,
            "charged as certified"
        );
    }

    /// **Where on its axis a cylinder's origin is stored levers nothing**
    /// (`[geom-brep.face-anchored]`): the chart term's lever is the axis's
    /// offset from the point the flux is about, the same for origins ten
    /// kilometres apart. A torus's centre is part of its surface, and is
    /// levered whole.
    #[test]
    fn a_cylinders_origin_is_no_lever_along_its_axis() {
        use geom_core::interval::certification::Certification as _;
        use geom_core::test_support::RawEnds as _;
        use geom_core::{Interval, Point3};
        let axis = geom_core::Vec3::new(0.6, 0.0, 0.8);
        let foot = Point3::new(1.0, 2.0, 3.0);
        // Off the axis by 0.25 across it, along `y`.
        let about = Point3::new(1.0, 1.75, 3.0).map(Interval::point);
        let va = geom_core::Vec3::new(0.0, 1.0, 0.0).map(Interval::point);
        let place = |slide: f64, slides| {
            super::super::ChartArea {
                origin: foot + axis * slide,
                slides,
                va,
            }
            .about(Some(about))
        };
        for slide in [-1e4, 0.0, 1.5, 1e4] {
            let across = place(slide, Some(axis));
            for (got, want) in across.lever.iter().zip([0.0, 0.25, 0.0]) {
                assert!(
                    (got.lo() - want).abs() <= 1e-11 && (got.hi() - want).abs() <= 1e-11,
                    "slid {slide:e}: {:?}",
                    across.lever
                );
            }
        }
        let whole = place(1.5, None);
        assert!(
            (whole.lever[2].lo() - 1.2).abs() <= 1e-12,
            "a centre that cannot slide levers whole: {:?}",
            whole.lever
        );
    }

    /// **The spiric arm's builder refuses what its terms cannot read**
    /// ([`super::spiric_wall_edge`]), each guard alone: a chart that is
    /// not a torus, a carrier that is no spiric, a carrier's or an image's
    /// radii not exactly the torus's, an image on the carrier's mirror
    /// torus, and an image whose sense is not exactly `±1`. The unrefused
    /// reading beside them builds.
    #[allow(clippy::unwrap_used, clippy::panic)]
    mod spiric_wall_edge_rows {
        use geom::Curve3;
        use geom_brep::WallTorus;
        use geom_brep::props::quad::RotationalChartQ;
        use geom_brep::props::{LoopEdge, PropsError};
        use geom_core::interval::certification::Certification as _;
        use geom_core::{Interval, Point3, Vec3};

        use super::super::spiric_wall_edge;

        fn iv(x: f64) -> Interval {
            Interval::point(x)
        }

        fn spiric(major: f64, minor: f64) -> LoopEdge<Interval> {
            LoopEdge::hand_built(
                Curve3::Spiric {
                    frame: geom::Frame::new(
                        Point3::new(iv(0.0), iv(0.0), iv(0.0)),
                        Vec3::new(iv(0.0), iv(0.0), iv(1.0)),
                        Vec3::new(iv(1.0), iv(0.0), iv(0.0)),
                    ),
                    ring: geom::RingTorus::fixture(iv(major), iv(minor), geom_core::Tol::witness()),
                    offset: iv(0.05),
                },
                iv(0.3),
                iv(2.1),
                true,
                0,
                1,
            )
        }

        fn torus() -> RotationalChartQ {
            RotationalChartQ::Torus {
                major: iv(1.2),
                minor: iv(0.225),
                outward: true,
            }
        }

        fn read(
            le: &LoopEdge<Interval>,
            chart: RotationalChartQ,
            image: (f64, f64),
            (sense, torus): (f64, WallTorus),
        ) -> Result<(), PropsError> {
            spiric_wall_edge(
                le,
                chart,
                (iv(image.0), iv(image.1)),
                (iv(0.0), iv(sense), torus),
                [(iv(0.0), iv(0.3)), (iv(0.0), iv(2.1))],
                Interval::zero(),
                Point3::new(iv(0.0), iv(0.0), iv(0.0)),
            )
            .map(|_| ())
        }

        #[test]
        fn the_spiric_arms_builder_refuses_each_unread_image() {
            let own = (1.0, WallTorus::Own);
            let good = spiric(1.2, 0.225);
            assert!(
                read(&good, torus(), (1.2, 0.225), own).is_ok(),
                "the premise: an own-torus spiric builds"
            );
            let line = LoopEdge::hand_built(
                Curve3::line(
                    Point3::new(iv(0.0), iv(0.0), iv(0.0)),
                    geom_core::UnitVec3::exact_x(),
                ),
                iv(0.0),
                iv(1.0),
                true,
                0,
                1,
            );
            for (what, got) in [
                (
                    "a chart that is not a torus",
                    read(
                        &good,
                        RotationalChartQ::Cylinder { radius: iv(1.0) },
                        (1.2, 0.225),
                        own,
                    ),
                ),
                (
                    "a carrier that is no spiric",
                    read(&line, torus(), (1.2, 0.225), own),
                ),
                (
                    "a carrier's radius off the torus's",
                    read(&spiric(1.25, 0.225), torus(), (1.2, 0.225), own),
                ),
                (
                    "an image's radius off the torus's",
                    read(&good, torus(), (1.2, 0.2), own),
                ),
                (
                    "an image on the mirror torus",
                    read(&good, torus(), (1.2, 0.225), (1.0, WallTorus::Mirror)),
                ),
                (
                    "a sense not ±1",
                    read(&good, torus(), (1.2, 0.225), (0.5, WallTorus::Own)),
                ),
            ] {
                assert!(
                    matches!(got, Err(PropsError::QuadratureUnsupported { .. })),
                    "{what}: {got:?}"
                );
            }
        }
    }

    /// The plane cap ([`super::plane_cap`]) over hand-built loops: a rim
    /// whose kinds mix, and the length bound's spline arm.
    #[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    mod plane_cap_tests {
        use geom::Curve3;
        use geom_brep::props::LoopEdge;
        use geom_brep::props::rational_rim::rational_vector_area_split;
        use geom_core::interval::certification::Certification as _;
        use geom_core::spline::KnotVector;
        use geom_core::test_support::RawEnds as _;
        use geom_core::{Interval, Point3, Vec3};

        use super::super::{cap_about, length_bound, plane_cap};

        fn iv(x: f64) -> Interval {
            Interval::point(x)
        }

        fn ip(x: f64, y: f64) -> Point3<Interval> {
            Point3::new(iv(x), iv(y), iv(0.0))
        }

        fn line(a: Point3<Interval>, b: Point3<Interval>, tags: (u32, u32)) -> LoopEdge<Interval> {
            // The side is its chord, its span in metres.
            let (dir, len) = geom_core::UnitVec3::chord(b - a);
            LoopEdge::hand_built(Curve3::line(a, dir), iv(0.0), len, true, tags.0, tags.1)
        }

        fn nurbs(
            knots: Vec<f64>,
            degree: usize,
            pts: Vec<Point3<Interval>>,
            w: &[f64],
        ) -> Curve3<Interval> {
            Curve3::Nurbs(std::sync::Arc::new(
                geom::NurbsCurve3::new(
                    geom_core::spline::Knots::from(KnotVector::clamped(knots, degree).unwrap())
                        .fixture_at(geom_core::Real::from_f64),
                    pts,
                    w.iter().map(|&x| iv(x)).collect(),
                )
                .unwrap(),
            ))
        }

        /// **A cap whose rim mixes lines and a rational arc measures**: the
        /// quarter disc of radius 2, bounded by the line from its centre
        /// to `(2, 0)`, the quarter circle to `(0, 2)` as a rational
        /// quadratic, and the line back. The lines' terms enter in closed
        /// form, the arc's through the certified lane, about one anchor,
        /// and the sum holds the sector's vector area `πR²/4 ẑ`.
        #[test]
        fn a_cap_bounded_by_lines_and_a_rational_arc_holds_its_sector() {
            let r = 2.0;
            let (o, a, b) = (ip(0.0, 0.0), ip(r, 0.0), ip(0.0, r));
            let arc = LoopEdge::hand_built(
                nurbs(
                    vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
                    2,
                    vec![a, ip(r, r), b],
                    &[1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0],
                ),
                iv(0.0),
                iv(1.0),
                true,
                1,
                2,
            );
            let loops = vec![vec![line(o, a, (0, 1)), arc, line(b, o, (2, 0))]];
            let up = Vec3::new(iv(0.0), iv(0.0), iv(1.0));
            let (face, _) = plane_cap(&loops, Point3::origin(), up, Point3::origin()).unwrap();
            assert!(
                face.spirics.is_empty() && face.rationals.len() == 1,
                "two closed-form lines and one rational rim"
            );
            let (arc_va, _) = rational_vector_area_split(&face.rationals[0], 256);
            let va: [Interval; 3] = core::array::from_fn(|k| face.closed_va[k] + arc_va[k]);
            let truth = core::f64::consts::PI * r * r / 4.0;
            assert!(
                va[0].mag() == 0.0 && va[1].mag() == 0.0,
                "the sector lies in z = 0: {va:?}"
            );
            assert!(
                va[2].is_certified() && va[2].lo() <= truth && truth <= va[2].hi(),
                "{:?} ∌ πR²/4 = {truth}",
                va[2]
            );
        }

        /// **A plane cap reads its record and is read closed through its
        /// vertices** (`[geom-brep.face-anchored.plane]`, `.closed`): the
        /// quarter disc of radius 2 bounded by two lines and a rational
        /// arc, its arc's end vertex stated `2⁻¹⁰` off the arc's end, read
        /// through a record parallel to it `1/2` above it. The record term
        /// lifts the flux lever by `1/2` along the normal, `(a − o)·N` being
        /// `−1/2` at an anchor on `z = 0`; and the closed vector area holds
        /// the lines' terms and the arc's closure segments, in loop order,
        /// bit for bit. Dropping either the record term or the arc's
        /// closure turns it red.
        #[test]
        fn a_plane_cap_reads_its_record_and_its_rims_closure() {
            let r = 2.0;
            let (o, a, b) = (ip(0.0, 0.0), ip(r, 0.0), ip(0.0, r));
            let arc = LoopEdge::hand_built(
                nurbs(
                    vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
                    2,
                    vec![a, ip(r, r), b],
                    &[1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0],
                ),
                iv(0.0),
                iv(1.0),
                true,
                1,
                2,
            );
            let off = ip(2f64.powi(-10), r);
            let loops = vec![
                geom_brep::props::state_vertex_points(
                    vec![line(o, a, (0, 1)), arc, line(b, o, (2, 0))],
                    vec![o, a, off],
                )
                .unwrap(),
            ];
            let up = Vec3::new(iv(0.0), iv(0.0), iv(1.0));
            let record = Point3::new(iv(0.0), iv(0.0), iv(0.5));
            let (face, _) = plane_cap(&loops, record, up, Point3::origin()).unwrap();
            assert_eq!(
                (face.lever[2].lo(), face.lever[2].hi()),
                (0.5, 0.5),
                "the record term lifts the lever by the record's height: {:?}",
                face.lever
            );
            let anchor = geom_brep::props::loops_anchor(&loops).unwrap().lever;
            let mut want = [Interval::zero(); 3];
            for e in &loops[0] {
                let term = match e.carrier {
                    Curve3::Nurbs(_) => geom_brep::props::closure_vector_area(e, anchor),
                    _ => geom_brep::props::loop_vector_area(core::slice::from_ref(e), anchor)
                        .unwrap(),
                };
                want = [0, 1, 2].map(|k| want[k] + [term.x, term.y, term.z][k]);
            }
            let bits = |v: [Interval; 3]| v.map(|x| (x.lo().to_bits(), x.hi().to_bits()));
            assert!(
                geom_brep::props::closure_vector_area(&loops[0][1], anchor)
                    .z
                    .mag()
                    > 0.0,
                "the arc's end stands off its vertex"
            );
            assert_eq!(
                bits(face.closed_va),
                bits(want),
                "the lines' terms and the arc's closure, in loop order"
            );
        }

        /// **A cap that stands off its plane reads its rims' strip**, each
        /// rim through its own rule: a spiric (the torus `R = 2, r = 1` in
        /// `x = ½`, over `[−1, 1]`) closed by a line, and a rational
        /// quadratic leaning out of its plane closed by two, their vertices
        /// off the rims' ends, on records that lean across them. The
        /// references are 50-digit quadratures of the definition
        /// (`scripts/oracles/plane_cap_mpmath.py`), held at every round.
        #[test]
        fn a_cap_off_its_plane_reads_its_rims_strip() {
            use geom_brep::props::{quad, spiric};
            let at = |[x, y, z]: [f64; 3]| Point3::new(iv(x), iv(y), iv(z));
            let vec = |p: [f64; 3]| at(p) - Point3::origin();
            let closed = |edges, points: &[[f64; 3]]| {
                let points = points.iter().map(|&p| at(p)).collect();
                vec![geom_brep::props::state_vertex_points(edges, points).unwrap()]
            };
            let (start, end) = ([0.5, 2.5, -0.875], [0.5, 2.5, 0.8125]);
            let oval = Curve3::Spiric {
                frame: geom::Frame::new(
                    Point3::origin(),
                    vec([0.0, 0.0, 1.0]),
                    vec([1.0, 0.0, 0.0]),
                ),
                ring: geom::RingTorus::fixture(iv(2.0), iv(1.0), geom_core::Tol::witness()),
                offset: iv(0.5),
            };
            let by_spiric = closed(
                vec![
                    LoopEdge::hand_built(oval, iv(-1.0), iv(1.0), true, 0, 1),
                    line(at(end), at(start), (1, 0)),
                ],
                &[start, end],
            );
            let (o, a, b) = ([0.0; 3], [2.0, 0.0, 0.125], [2f64.powi(-10), 2.0, 0.25]);
            let arc = nurbs(
                vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
                2,
                [[2.0, 0.0, 0.0], [2.0, 2.0, 0.5], [0.0, 2.0, 0.25]]
                    .map(at)
                    .to_vec(),
                &[1.0, 0.75, 1.0],
            );
            let by_rational = closed(
                vec![
                    line(at(o), at(a), (0, 1)),
                    LoopEdge::hand_built(arc, iv(0.0), iv(1.0), true, 1, 2),
                    line(at(b), at(o), (2, 0)),
                ],
                &[o, a, b],
            );
            for (name, loops, origin, normal, flux, area) in [
                (
                    "a spiric",
                    by_spiric,
                    [0.625, 0.0, 0.0],
                    [1.0, 0.125, -0.25],
                    (0.222_820_809_824_055_08, 0.222_820_809_824_055_1),
                    (0.519_083_876_090_173_9, 0.519_083_876_090_174),
                ),
                (
                    "a rational rim",
                    by_rational,
                    [0.0, 0.0, 0.5],
                    [0.125, -0.25, 1.0],
                    (0.968_796_369_869_371_3, 0.968_796_369_869_371_5),
                    (3.139_844_835_800_461, 3.139_844_835_800_461_4),
                ),
            ] {
                let (face, record) =
                    plane_cap(&loops, at(origin), vec(normal), at([-0.5, 0.25, 1.0])).unwrap();
                let mut rounds = 0;
                let run = spiric::rim_face_rounds::<f64>(
                    &face,
                    record,
                    geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
                    quad::RoundWindow::schedule(quad::KERNEL_QUESTION_WORK),
                    &mut |bounds, _| {
                        rounds += 1;
                        for (what, got, (lo, hi)) in
                            [("flux", bounds.flux, flux), ("area", bounds.area, area)]
                        {
                            assert!(
                                got.lo() <= lo && hi <= got.hi(),
                                "{name}, round {rounds}: the {what} {got:?} must hold [{lo}, {hi}]"
                            );
                        }
                        Ok(bounds.flux.width() < 1e-11)
                    },
                )
                .unwrap();
                assert!(run.bounds.flux.width() < 1e-11, "{name}: {:?}", run.bounds);
            }
        }

        /// **The length bound reads a spline edge**: a polynomial spline,
        /// the chord of a spiric cap stated as a degree-1 B-spline, is
        /// bounded by its speed's supremum times its span, where before
        /// this lane read rational rims the bound refused any spline, and
        /// with it every spiric cap a spline edge closed. The cap is the
        /// census's spiric cap (the torus `R = 2, r = 1` in `x = ½`, over
        /// `[−π/2, π/2]`) closed by that spline; it now forms, its spline
        /// read through the certified lane, as every spline rim is, and
        /// its perimeter at least its chord's.
        #[test]
        fn the_length_bound_reads_a_spline_edge_so_a_spiric_cap_it_closes_forms() {
            use core::f64::consts::FRAC_PI_2;
            let spiric = Curve3::Spiric {
                frame: geom::Frame::new(
                    Point3::new(iv(0.0), iv(0.0), iv(0.0)),
                    Vec3::new(iv(0.0), iv(0.0), iv(1.0)),
                    Vec3::new(iv(1.0), iv(0.0), iv(0.0)),
                ),
                ring: geom::RingTorus::fixture(iv(2.0), iv(1.0), geom_core::Tol::witness()),
                offset: iv(0.5),
            };
            let (p0, p1) = (spiric.eval(iv(-FRAC_PI_2)), spiric.eval(iv(FRAC_PI_2)));
            let arc = LoopEdge::hand_built(spiric, iv(-FRAC_PI_2), iv(FRAC_PI_2), true, 0, 1);
            let chord = LoopEdge::hand_built(
                nurbs(vec![0.0, 0.0, 1.0, 1.0], 1, vec![p1, p0], &[1.0, 1.0]),
                iv(0.0),
                iv(1.0),
                true,
                1,
                0,
            );
            let span = (p1 - p0).norm().hi();
            let bound = length_bound(&chord).expect("a spline edge's length is bounded");
            assert!(bound >= span, "{bound} under the chord's {span}");
            let up = Vec3::new(iv(0.0), iv(0.0), iv(1.0));
            let (face, _) = plane_cap(&[vec![arc, chord]], p0, up, Point3::origin())
                .expect("a spiric cap a spline closes forms");
            assert!(
                face.spirics.len() == 1 && face.rationals.len() == 1 && face.perimeter >= span,
                "one spiric, the spline enclosed, perimeter {}",
                face.perimeter
            );
        }

        /// **An edge's certified length bound cuts each span of its spline
        /// once**, however many faces and readings ask: a loop edge and its
        /// copy in a second loop, each read at `Interval` twice, on a
        /// clamped spline and on a closed one. Red where a read builds a
        /// certified curve of its own.
        #[test]
        fn the_faces_of_an_edge_read_one_certified_curve() {
            let points = |n: u32| -> Vec<Point3<f64>> {
                (0..n)
                    .map(|i| {
                        let (s, c) = (f64::from(i) * core::f64::consts::FRAC_PI_4).sin_cos();
                        Point3::new(2.0 * c, s, 0.0)
                    })
                    .collect()
            };
            let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
            let arc = geom::NurbsCurve3::new(knots, points(3), vec![1.0; 3]);
            let lap = geom::PeriodicNurbs3::new(3, (0..8).map(f64::from).collect(), points(8), 8.0);
            for (carrier, spans) in [
                (Curve3::Nurbs(std::sync::Arc::new(arc.unwrap())), 1),
                (Curve3::Periodic(std::sync::Arc::new(lap.unwrap())), 8),
            ] {
                let kind = carrier.kind();
                let edge = LoopEdge::hand_built(carrier, 0.0, 1.0, true, 0, 1);
                let partner = LoopEdge {
                    forward: false,
                    ..edge.clone()
                };
                let bound =
                    |e: &LoopEdge<f64>| length_bound(&super::super::certified_edge(e)).unwrap();
                let (cuts, bounds) = geom::test_support::speed_cuts_by(|| {
                    [&edge, &partner, &edge, &partner].map(bound)
                });
                let certified = geom::test_support::SpanCuts { spans, again: 0 };
                assert_eq!(cuts.certified, certified, "{kind:?}: {bounds:?}");
                assert!(bounds.iter().all(|&b| b == bounds[0]));
            }
        }

        /// A cone as its apex, axis and slope.
        type Cone = (Point3<f64>, geom_core::UnitVec3<f64>, geom::ConeSlope<f64>);

        /// The cone `x² + y² = z²` (apex at the origin, `α = π/4`) and a
        /// cap on it: the parabola the plane `z = x + 2` cuts, `P(t) =
        /// ((t² − 4)/4, t, (t² + 4)/4)` over `t ∈ [0, 2]` as a polynomial
        /// quadratic with middle control point `mid`, the rim `z = 2` from
        /// `(0, 2, 2)` to `(−2, 0, 2)`, and the generator back to
        /// `(−1, 0, 1)`.
        fn parabola_cap(mid: Point3<f64>) -> (Cone, Vec<LoopEdge<f64>>) {
            use core::f64::consts::{FRAC_PI_2, PI};
            let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
            let cone = (
                frame.origin(),
                frame.axis_unit(),
                geom::ConeSlope::fixture(1.0),
            );
            let (a, b, c) = (
                Point3::new(-1.0, 0.0, 1.0),
                Point3::new(0.0, 2.0, 2.0),
                Point3::new(-2.0, 0.0, 2.0),
            );
            let parabola = Curve3::Nurbs(std::sync::Arc::new(
                geom::NurbsCurve3::new(
                    geom_core::spline::Knots::from(
                        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                    ),
                    vec![a, mid, b],
                    vec![1.0; 3],
                )
                .unwrap(),
            ));
            let rim = Curve3::circle(
                Point3::new(0.0, 0.0, 2.0),
                Vec3::unit_z(),
                geom_core::Size::fixture(2.0),
                Vec3::unit_x(),
            );
            let (dir, len) = geom_core::UnitVec3::chord(a - c);
            (
                cone,
                vec![
                    LoopEdge::hand_built(parabola, 0.0, 1.0, true, 0, 1),
                    LoopEdge::hand_built(rim, FRAC_PI_2, PI, true, 1, 2),
                    LoopEdge::hand_built(Curve3::line(c, dir), 0.0, len, true, 2, 0),
                ],
            )
        }

        /// **A cone cap a polynomial spline bounds is enclosed, and holds
        /// its closed form.** [`parabola_cap`]'s loop passes the cone cap
        /// gates, its parabola is read through the certified lane, and
        /// the axial vector area about the apex, the cap's area times
        /// `sin α`, holds the projected region's `π − 4/3` (the quarter
        /// disc of radius 2 less the parabola's lobe).
        #[test]
        fn a_cone_cap_a_polynomial_spline_bounds_holds_its_closed_form() {
            let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
            let (cone, edges) = parabola_cap(Point3::new(-1.0, 1.0, 1.0));
            geom_brep::props::require_cone_cap(cone, &[edges.as_slice()], band)
                .expect("the cap lies on one nappe");
            let lift = |e: &LoopEdge<f64>| {
                LoopEdge::hand_built(
                    e.carrier
                        .fixture_at(geom_core::lift::Stated(Interval::from_certified)),
                    iv(e.t0),
                    iv(e.t1),
                    e.forward,
                    e.start,
                    e.end,
                )
            };
            let loops = vec![edges.iter().map(lift).collect::<Vec<_>>()];
            let face = cap_about(
                &loops,
                Point3::origin(),
                Vec3::new(iv(0.0), iv(0.0), iv(1.0)),
            )
            .unwrap();
            assert!(
                face.spirics.is_empty() && face.rationals.len() == 1,
                "the parabola is enclosed, the rim and the generator in closed form"
            );
            let (arc_va, _) = rational_vector_area_split(&face.rationals[0], 256);
            let axial = face.closed_va[2] + arc_va[2];
            let truth = core::f64::consts::PI - 4.0 / 3.0;
            assert!(
                axial.is_certified() && axial.lo() <= truth && truth <= axial.hi(),
                "{axial:?} ∌ π − 4/3 = {truth}"
            );
        }

        /// **A cone cap whose spline's hull crosses the apex refuses**:
        /// [`parabola_cap`] with the parabola's middle control point moved
        /// to `z = −3`, where the curve itself dips to `z = −7/9` at
        /// `s = 4/9`, is no longer held on one nappe by its cover, and the
        /// gate refuses it before the quadrature.
        #[test]
        fn a_cone_cap_whose_spline_hull_crosses_the_apex_refuses() {
            let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
            let (cone, edges) = parabola_cap(Point3::new(-1.0, 1.0, -3.0));
            assert_eq!(
                geom_brep::props::require_cone_cap(cone, &[edges.as_slice()], band),
                Err(geom_brep::props::PropsError::NappeSpanning)
            );
        }
    }

    /// The scalar bracket seam, at the `Interval` scalar.
    ///
    /// A bracket can be sound and still inadmissible:
    /// `sqrt([−1, 4]) + 1` is `[1, 3]` with decoration `Trv`.
    /// The crossing into certification arithmetic reads the verdict
    /// here and caps the decoration at `Trv`, so the quadrature
    /// lane's scalars are refused HERE rather than a certified flux
    /// enclosure being built from a quantity that was clamped out of
    /// its own domain.
    #[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    mod bracket_seam_tests {
        use geom_core::test_support::RawEnds as _;
        use geom_core::{CertifiedEnclosure, Interval, Real};

        use super::super::chan;

        /// Finite, strictly positive, and unable to certify — the case
        /// where the laundered answer is a *usable* number.
        fn trv_pos() -> Interval {
            Interval::from_bounds(-1.0, 4.0).sqrt() + Interval::from_f64(1.0)
        }

        #[test]
        fn the_fixture_is_a_finite_bracket_that_cannot_certify() {
            let x = trv_pos();
            assert_eq!(
                (
                    geom_core::test_support::RawEnds::lo(x),
                    geom_core::test_support::RawEnds::hi(x)
                ),
                (1.0, 3.0)
            );
            assert!(x.certified_bracket().is_none());
        }

        #[test]
        fn the_certified_door_refuses_a_violated_scalar() {
            let r = Interval::from_certified(trv_pos());
            assert!(
                !r.is_certified(),
                "a domain-violated scalar crossed into certification arithmetic as {r:?} — \
                 the bracket door does not read decorations, so the \
                 quadrature lane certifies a flux built from it"
            );
            // Non-vacuity: a certified scalar crosses with its endpoints.
            let ok = Interval::from_certified(Interval::from_bounds(1.0, 4.0).sqrt());
            assert_eq!((ok.lo(), ok.hi()), (1.0, 2.0));
        }

        /// Where a violated scalar would have to come FROM. Every
        /// scalar this lane hands to [`Interval::from_certified`]
        /// is either read straight off
        /// the stored body or built from it by `dot`, `norm`,
        /// `distance` and arithmetic — and none of those can
        /// manufacture a domain violation: a norm is the square root of
        /// a sum of squares, which is never partly negative, so it
        /// certifies even where it is zero and the vector degenerate.
        /// A `Trv` reaching the door therefore has to have been STORED in
        /// the body, not produced here. That is a property of the
        /// arithmetic, not of any guard, so it is pinned rather than
        /// assumed.
        #[test]
        fn the_lanes_own_arithmetic_cannot_manufacture_a_violation() {
            use geom_core::Vec3;
            let iv = geom_core::Interval::from_f64;
            for v in [
                Vec3::new(iv(0.0), iv(0.0), iv(0.0)),
                Vec3::new(iv(-3.0), iv(4.0), iv(0.0)),
                Vec3::new(
                    geom_core::Interval::from_bounds(-1.0, 1.0),
                    iv(0.0),
                    iv(0.0),
                ),
            ] {
                assert!(
                    v.norm().certified_bracket().is_some(),
                    "a norm certified nothing for {v:?}"
                );
                assert!(Interval::from_certified(v.norm()).is_certified());
            }
        }

        /// The seam is per scalar, not per channel: one violated
        /// coefficient is refused in its own slot and leaves the rest
        /// intact, so the refusal reaches the flux algebra where it is
        /// visible.
        #[test]
        fn chan_refuses_only_the_violated_coefficient() {
            let one = Interval::from_f64(1.0);
            let c = chan(one, trv_pos(), one, one).expect("channel builds");
            assert!(!c.ca.is_certified(), "the violated coefficient survived");
            for (tag, r) in [("c0", c.c0), ("cb", c.cb), ("cl", c.cl)] {
                assert!(r.is_certified(), "{tag} refused a certified coefficient");
            }
        }
    }

    /// The polygon route of the role read's re-derivation
    /// (`props::shell_polygons`), against exact values: the dyadic sum of
    /// a shell's vertex polygons against its known volume, the interval
    /// sum against that dyadic sum, and a shell with a curved edge kept on
    /// the fan route bit for bit.
    #[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    mod polygon_tests {
        use geom_brep::props::quad::RoundWindow;
        use geom_core::exact::Dyadic;
        use geom_core::test_support::RawEnds as _;
        use geom_core::{Band, Interval, Point3, Real, Tol};

        use crate::body::Body;
        use crate::entity::{FaceKey, LoopBoundary};
        use crate::props::{
            FaceRun, QuadLane, References, corner_of, decide_faces_serially, face_flux, face_loops,
            flat_loops, rederive, round_hook, shell_polygons, vertex_rings,
        };

        use geom_core::test_support::exact as d;

        /// An exact fraction of two dyadics, its denominator positive.
        #[derive(Clone, Debug)]
        struct Frac {
            num: Dyadic,
            den: Dyadic,
        }

        impl Frac {
            fn plus(&self, o: &Self) -> Self {
                Self {
                    num: self.num.times(&o.den).plus(&o.num.times(&self.den)),
                    den: self.den.times(&o.den),
                }
            }
            /// `a ≤ self`.
            fn above(&self, a: &Dyadic) -> bool {
                a.times(&self.den).le(&self.num)
            }
            /// `self ≤ a`.
            fn below(&self, a: &Dyadic) -> bool {
                self.num.le(&a.times(&self.den))
            }
        }

        /// `body`'s faces as `(interval flux, exact doubled flux)` about
        /// its least vertex corner, summed, every face read as its vertex
        /// polygons on its plane.
        fn sums(body: &Body<f64>) -> (Interval, Frac) {
            let lane = QuadLane::<f64>::certified();
            let points: Vec<_> = body.vertex_points().map(|(_, p)| p).collect();
            let corner = points.iter().fold(points[0], |c, p| {
                Point3::new(c.x.min(p.x), c.y.min(p.y), c.z.min(p.z))
            });
            let centre = Point3::new(
                Interval::from_f64(corner.x),
                Interval::from_f64(corner.y),
                Interval::from_f64(corner.z),
            );
            let mut flux = Interval::zero();
            let mut exact = Frac {
                num: d(0.0),
                den: d(1.0),
            };
            for (key, _) in body.faces() {
                let face = body.proven_face(key);
                let surface = face.surface().unwrap();
                let loops = flat_loops(face).unwrap();
                let rings = vertex_rings(surface, &loops, lane)
                    .unwrap()
                    .expect("a planar face bounded by lines");
                let &geom::Surface::Plane { frame, .. } = surface else {
                    panic!("a planar face");
                };
                let normal = frame.axis();
                let lifted = geom_core::Vec3::new(
                    Interval::from_f64(normal.x),
                    Interval::from_f64(normal.y),
                    Interval::from_f64(normal.z),
                );
                let origin = frame.origin();
                let origin = Point3::new(
                    Interval::from_f64(origin.x),
                    Interval::from_f64(origin.y),
                    Interval::from_f64(origin.z),
                );
                let anchor = crate::props::lifted_anchor_points(&loops, lane);
                let f = super::super::polygon_face_about(&rings, &anchor, origin, lifted, centre)
                    .unwrap();
                flux = flux + f.flux;
                let rings: Vec<Vec<[f64; 3]>> = rings
                    .iter()
                    .map(|r| r.iter().map(|p| [p.x.lo(), p.y.lo(), p.z.lo()]).collect())
                    .collect();
                let xyz = |p: Point3<f64>| [p.x, p.y, p.z];
                let o = frame.origin();
                let read = (rings, xyz(o), [normal.x, normal.y, normal.z]);
                let (num, den) =
                    crate::props::exact_enclosure_rows::six_spanned(&read, xyz(corner));
                exact = exact.plus(&Frac { num, den });
            }
            (flux, exact)
        }

        /// A `2 m × w × w` box along a generic direction from `(2, 1, 1)`.
        fn sliver_box(w: f64, tol: Tol) -> Body<f64> {
            let long = [1.788_854_382, 0.894_427_191, 0.031_25];
            let side = [-0.447_213_595, 0.894_427_191, 0.0];
            let up = [-0.0156, -0.03125, 0.9993];
            crate::test_support::mapped_cube::<f64>(
                move |x, y, z| {
                    let at = |i: usize| {
                        [2.0, 1.0, 1.0][i] + long[i] * x + side[i] * w * y + up[i] * w * z
                    };
                    Point3::new(at(0), at(1), at(2))
                },
                tol,
            )
        }

        /// The exact doubled flux of a shell's vertex polygons is six
        /// times its volume where that is known (a wrong ring order, a
        /// dropped ring or a carrier end read for a vertex breaks it),
        /// and the interval sum holds it.
        #[test]
        fn a_planar_shells_polygon_enclosure_holds_its_exact_volume() {
            let tol = Tol::witness();
            let notch = [(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (2.0, 1.0), (0.0, 2.0)];
            let tiny = f64::from_bits((1023 - 60) << 52);
            let shells: [(&str, Body<f64>, Option<Dyadic>); 6] = [
                (
                    "a unit brick 900 m out",
                    crate::test_support::brick((9e2, 9e2 + 1.0), (0.0, 1.0), (0.0, 1.0), tol),
                    Some(d(1.0)),
                ),
                (
                    "a brick from −2⁻⁶⁰, whose differences round",
                    crate::test_support::brick((-tiny, 1.0), (0.0, 1.0), (0.0, 1.0), tol),
                    Some(d(1.0).plus(&d(tiny))),
                ),
                (
                    "the notch307 prism",
                    crate::test_support::prism::<f64>(&notch, 1.0, tol).body,
                    Some(d(6.0)),
                ),
                (
                    "a 3 × 2 × 2 block with a unit square hole",
                    crate::test_support::holed_block::<f64>(3.0, &[1.5], tol),
                    Some(d(10.0)),
                ),
                ("a 2 m sliver box 1e-4 wide", sliver_box(1e-4, tol), None),
                (
                    "a 2 m sliver box 1e-4 wide, inside out",
                    sliver_box(1e-4, tol).revert().unwrap(),
                    None,
                ),
            ];
            let holed = shells[3].1.faces().any(|(_, f)| !f.rings.is_empty());
            assert!(holed, "the holed block has a face with an inner ring");
            for (name, body, volume) in &shells {
                let (flux, exact) = sums(body);
                if let Some(volume) = volume {
                    let six = volume.times(&d(6.0));
                    assert!(
                        exact.above(&six) && exact.below(&six),
                        "{name}: the planes' doubled flux {exact:?} is six times the volume"
                    );
                }
                let two = d(2.0);
                let lo = d(flux.lo()).times(&two);
                let hi = d(flux.hi()).times(&two);
                assert!(
                    flux.is_certified() && exact.above(&lo) && exact.below(&hi),
                    "{name}: the enclosure [{:e}, {:e}] holds the exact flux {exact:?}",
                    flux.lo(),
                    flux.hi()
                );
            }
        }

        /// A brick's walk runs, measured as the role read measures them.
        fn runs(body: &Body<f64>, band: Band, tol: Tol) -> Vec<FaceRun<f64>> {
            let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
            let hook = round_hook(Some(QuadLane::<f64>::certified()));
            let refs = References::of(
                body,
                faces.iter().copied(),
                band,
                Some(crate::props::QuadLane::certified()),
                None,
            );
            decide_faces_serially(&faces, |&f| {
                face_flux(
                    body,
                    f,
                    band,
                    &hook,
                    tol,
                    crate::props::FaceRead::Window(RoundWindow::schedule(
                        geom_brep::props::quad::KERNEL_QUESTION_WORK,
                    )),
                    &refs,
                    Some(crate::test_support::pinned_len(tol)),
                )
            })
            .unwrap()
        }

        /// **All or nothing.** The notch307 prism with a disc planted in
        /// its top has planes bounded by lines and planes bounded by a
        /// circle, so no face takes the polygon route: its re-derivation
        /// is each face's own closed form about the corner, summed in walk
        /// order, bit for bit. A line-bounded plane read as its polygon
        /// reads the same closure (`[geom-brep.face-anchored.closed]`)
        /// rounded another way, so its bits would not match, which the
        /// row's premise checks. The prism alone takes the polygon route.
        #[test]
        fn a_shell_with_a_curved_edge_keeps_the_fan_route_bit_for_bit() {
            let tol = Tol::witness();
            let band = Band::linear(tol).unwrap();
            let lane = QuadLane::<f64>::certified();
            let notch = [(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (2.0, 1.0), (0.0, 2.0)];
            let p = crate::test_support::prism::<f64>(&notch, 1.0, tol);
            let mut body = p.body;
            assert!(
                shell_polygons(&body, lane, &runs(&body, band, tol))
                    .unwrap()
                    .is_some(),
                "the prism alone is read as its polygons"
            );
            let outer = body.get_face(p.top_face).unwrap().outer;
            let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
                panic!("the top's outer loop is a cycle");
            };
            crate::test_support::plant_disc_face(
                &mut body,
                first,
                Point3::new(1.0, 0.6, 1.0),
                0.4,
                tol,
            );
            let runs = runs(&body, band, tol);
            assert!(
                shell_polygons(&body, lane, &runs).unwrap().is_none(),
                "a disc in the top keeps every face off the polygon route"
            );
            let (mut flux, mut area) = (Interval::zero(), Interval::zero());
            let mut polygon = Interval::zero();
            for run in &runs {
                let centre = corner_of(lane, run);
                let face = body.proven_face(run.face);
                let surface = face.surface().unwrap();
                let loops = face_loops(face).unwrap();
                let (c, _) = super::super::closed_form(
                    surface,
                    &loops,
                    &crate::props::face_tips(face).unwrap(),
                    face.sense(),
                    band,
                    centre,
                    None,
                )
                .unwrap();
                flux = flux + c.flux;
                area = area + c.area;
                polygon = polygon
                    + match vertex_rings(surface, &flat_loops(face).unwrap(), lane).unwrap() {
                        Some(rings) => {
                            let &geom::Surface::Plane { frame, .. } = surface else {
                                panic!("a polygon face is a plane");
                            };
                            let normal = frame.axis();
                            let normal = geom_core::Vec3::new(
                                Interval::from_f64(normal.x),
                                Interval::from_f64(normal.y),
                                Interval::from_f64(normal.z),
                            );
                            let origin = frame.origin();
                            let origin = Point3::new(
                                Interval::from_f64(origin.x),
                                Interval::from_f64(origin.y),
                                Interval::from_f64(origin.z),
                            );
                            let anchor = crate::props::lifted_anchor_points(
                                &flat_loops(face).unwrap(),
                                lane,
                            );
                            super::super::polygon_face_about(
                                &rings, &anchor, origin, normal, centre,
                            )
                            .unwrap()
                            .flux
                        }
                        None => c.flux,
                    };
            }
            let bits = |x: Interval| (x.is_certified(), x.lo().to_bits(), x.hi().to_bits());
            assert_ne!(
                bits(polygon),
                bits(flux),
                "the premise: its line-bounded planes read differently as polygons"
            );
            let volume = flux / Interval::from_f64(3.0);
            for tight in [false, true] {
                let got = rederive(&body, band, tol, lane, &runs, tight).unwrap();
                assert_eq!(
                    (bits(got.volume), bits(got.area), got.recentred),
                    (bits(volume), bits(area), true),
                    "tight {tight}: the re-derivation is every face's closed form"
                );
            }
        }
    }

    /// **The rectangle certificate reads a loop's held lines**
    /// ([`super::super::trim_rectangle`]): loops of the unit square and
    /// their misshapen kin, stated row by row at `f64` and at `Interval`,
    /// each read as the rectangle its lines state or refused.
    ///
    /// The loops are stated, not built ([`LiftedRow::stated_for_tests`],
    /// [`Lift::stated_for_tests`]): a row on no half-edge, a winding no
    /// joint decided, consecutive images that need not meet, and envelopes
    /// the rows do not carry. Each row says where its loop is one no body
    /// could carry.
    #[allow(clippy::float_cmp, clippy::unwrap_used, clippy::panic)]
    mod trim_rectangle_rows {
        use super::super::{ChartRect, TrimRectangle, Turn, joint_defect, trim_rectangle};
        use crate::joint::{Deck, Winding};
        use crate::pcurves::{Lift, LiftedRow};
        use geom_brep::props::PropsError;
        use geom_brep::{ChartLine, Pcurve};
        use geom_core::test_support::RawEnds as _;
        use geom_core::{Interval, Point2, Real, Vec2};

        /// One side piece `p0 + pl·t` over `t ∈ [0, 1]`, traversed forward:
        /// the row through `p0` where the fixture's `pl` has no `v` part,
        /// the column through it otherwise (so `pl = (0, 0)` is a column
        /// that does not move).
        fn piece<T: geom_core::Decide>(p0: (T, T), pl: (f64, f64)) -> LiftedRow<T> {
            assert!(
                pl.0 == 0.0 || pl.1 == 0.0,
                "a side piece is a row or a column"
            );
            let pcurve = if pl.1 == 0.0 && pl.0 != 0.0 {
                Pcurve::IsoLine {
                    line: ChartLine::row(p0.1),
                    at0: p0.0,
                    rate: T::from_f64(pl.0),
                }
            } else {
                Pcurve::IsoLine {
                    line: ChartLine::column(p0.0),
                    at0: p0.1,
                    rate: T::from_f64(pl.1),
                }
            };
            LiftedRow::stated_for_tests(pcurve, (T::zero(), T::one()), true)
        }

        /// The piece from `a` to `b`, along one chart line.
        fn from_to<T: geom_core::Decide>(a: (f64, f64), b: (f64, f64)) -> LiftedRow<T> {
            let f = T::from_f64;
            piece((f(a.0), f(a.1)), (b.0 - a.0, b.1 - a.1))
        }

        /// The loop through `corners`, one piece per side.
        fn polygon<T: geom_core::Decide>(corners: &[(f64, f64)]) -> Vec<LiftedRow<T>> {
            (0..corners.len())
                .map(|i| from_to(corners[i], corners[(i + 1) % corners.len()]))
                .collect()
        }

        const SQUARE: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];

        /// The winding of a loop that closes in its chart.
        fn closed() -> Option<Winding> {
            Some(Winding::of(core::iter::empty()))
        }

        /// The rectangle `(u0, u1, v0, v1)`.
        fn rect(u0: f64, u1: f64, v0: f64, v1: f64) -> ChartRect {
            ChartRect {
                u: (u0, u1),
                v: (v0, v1),
            }
        }

        /// The two scalars a loop is read at, each reading its loop.
        trait Reads: geom_core::Decide {
            /// The loop's rectangle; `Ok(None)` where it is a polygon of
            /// the trimmed lane.
            fn read_loop(rows: Vec<LiftedRow<Self>>) -> Result<Option<TrimRectangle>, PropsError> {
                Self::read_collapsed_loop(rows, &[])
            }
            fn read_collapsed_loop(
                rows: Vec<LiftedRow<Self>>,
                collapsed: &[(geom_brep::ChartSide, f64)],
            ) -> Result<Option<TrimRectangle>, PropsError>;
            /// The loop's rectangle, where the row asks for one.
            fn read_collapsed(
                rows: Vec<LiftedRow<Self>>,
                collapsed: &[(geom_brep::ChartSide, f64)],
            ) -> Result<TrimRectangle, PropsError> {
                Self::read_collapsed_loop(rows, collapsed).map(|r| {
                    r.unwrap_or_else(|| panic!("{}: a polygon, not a rectangle", Self::NAME))
                })
            }
        }

        impl Reads for f64 {
            fn read_collapsed_loop(
                rows: Vec<LiftedRow<Self>>,
                collapsed: &[(geom_brep::ChartSide, f64)],
            ) -> Result<Option<TrimRectangle>, PropsError> {
                trim_rectangle(&Lift::stated_for_tests(rows, closed()), collapsed)
            }
        }

        impl Reads for Interval {
            fn read_collapsed_loop(
                rows: Vec<LiftedRow<Self>>,
                collapsed: &[(geom_brep::ChartSide, f64)],
            ) -> Result<Option<TrimRectangle>, PropsError> {
                trim_rectangle(&Lift::stated_for_tests(rows, closed()), collapsed)
            }
        }

        fn read<T: Reads>(rows: Vec<LiftedRow<T>>) -> Result<TrimRectangle, PropsError> {
            T::read_collapsed(rows, &[])
        }

        fn refused<T: Reads>(rows: Vec<LiftedRow<T>>, says: &str) {
            match T::read_loop(rows) {
                Err(PropsError::QuadratureUnsupported { what }) if what.contains(says) => {}
                other => panic!("{}: refused, saying {says:?}: {other:?}", T::NAME),
            }
        }

        /// A loop the rectangle lane hands to the trimmed lane.
        fn polygon_of_the_trimmed_lane<T: Reads>(rows: Vec<LiftedRow<T>>) {
            match T::read_loop(rows) {
                Ok(None) => {}
                other => panic!("{}: a polygon of the trimmed lane: {other:?}", T::NAME),
            }
        }

        fn both(check: impl Fn(&dyn Fn(Vec<(f64, f64)>) -> Result<TrimRectangle, PropsError>)) {
            check(&|c| read::<f64>(polygon(&c)));
            check(&|c| read::<Interval>(polygon(&c)));
        }

        /// The square once round reads `[0, 1]²` and its way: forward
        /// counter-clockwise, and reversed, or traversed backward, clockwise.
        #[test]
        fn the_square_once_round_reads_its_rectangle_and_its_way() {
            both(|read| {
                let ccw = TrimRectangle {
                    rect: rect(0.0, 1.0, 0.0, 1.0),
                    turn: Turn::CounterClockwise,
                    jumps: Vec::new(),
                };
                assert_eq!(read(SQUARE.to_vec()).unwrap(), ccw);
                let cw: Vec<_> = SQUARE.iter().rev().copied().collect();
                assert_eq!(read(cw).unwrap().turn, Turn::Clockwise, "clockwise");
                let mut started = SQUARE.to_vec();
                started.rotate_left(2);
                assert_eq!(read(started).unwrap(), ccw, "the start is gauge");
            });
            let mut backward = polygon::<f64>(&SQUARE);
            for row in &mut backward {
                let (entry, exit) = row.entry_exit_points();
                *row = from_to((exit.x, exit.y), (entry.x, entry.y));
                row.plus = false;
            }
            assert_eq!(
                read(backward).unwrap().turn,
                Turn::CounterClockwise,
                "each traversed backward"
            );
        }

        /// A sub-rectangle bounded by lines at values no chart edge has,
        /// `1/9` among them, reads as those lines: the certificate takes
        /// the rectangle the lines state, never the chart's domain.
        #[test]
        fn a_sub_rectangle_reads_its_own_lines() {
            let (a, b) = (1.0 / 9.0, 0.7);
            both(|read| {
                let r = read(vec![(a, 0.25), (b, 0.25), (b, 1.0 - a), (a, 1.0 - a)]).unwrap();
                assert_eq!(r.rect, rect(a, b, 0.25, 1.0 - a));
            });
        }

        /// **A cut is never asked to be exact.** The bottom side in two
        /// pieces meeting at a cut whose chart value is an enclosure: the
        /// square reads as before, and the joint's gap is padded.
        #[test]
        fn a_side_cut_at_an_inexact_value_reads_its_rectangle() {
            let cut = Interval::from_bounds(1.0 / 3.0 - 1e-16, 1.0 / 3.0 + 1e-16);
            let mut rows = polygon::<Interval>(&SQUARE);
            let (zero, one) = (Interval::zero(), Interval::one());
            let first = piece((zero, zero), (1.0, 0.0));
            let first_short = first.clone().piece_for_tests((zero, cut));
            let second = first.piece_for_tests((cut, one));
            rows.splice(0..1, [first_short, second]);
            let lift = Lift::stated_for_tests(rows, closed());
            assert_eq!(
                trim_rectangle(&lift, &[]).unwrap().unwrap(),
                TrimRectangle {
                    rect: rect(0.0, 1.0, 0.0, 1.0),
                    turn: Turn::CounterClockwise,
                    jumps: Vec::new(),
                }
            );
            let pad = joint_defect(&lift, (2.0, 2.0), &[0.0; 5], &[]);
            assert!(
                pad > 0.0 && pad < 1e-29,
                "the cut's gap is its enclosure's width, squared: {pad:e}"
            );
        }

        /// A corner whose image ends read as its meet adds nothing to the
        /// pad, and one an end stops short of adds its gap's reach. A gap
        /// of a quarter beside an envelope of `1e-3` is no body's (tier 3
        /// would refuse the loop); the row pins the term's arithmetic.
        #[test]
        fn a_corner_adds_its_gap_to_the_pad() {
            let lift = Lift::stated_for_tests(polygon::<f64>(&SQUARE), closed());
            assert_eq!(joint_defect(&lift, (2.0, 3.0), &[1e-3; 4], &[]), 0.0);
            let mut short = polygon::<f64>(&SQUARE);
            short[0] = from_to((0.0, 0.0), (0.75, 0.0));
            let lift = Lift::stated_for_tests(short, closed());
            assert_eq!(
                trim_rectangle(&lift, &[]).unwrap().unwrap().rect,
                rect(0.0, 1.0, 0.0, 1.0)
            );
            // The bottom's end stands 0.25 short of `(1, 0)`: a reach of
            // 0.5 at `sup |S_u| = 2`, swept against its envelope.
            let pad = joint_defect(&lift, (2.0, 3.0), &[1e-3; 4], &[]);
            assert!((pad - 0.5 * (0.5 + 2e-3)).abs() < 1e-12, "{pad}");
        }

        /// The joint term's other half: the right column ENTERS a quarter
        /// above the bottom-right corner, so the joint into it measures
        /// `b = 0.25·sup|S_v| = 0.75` from the meet `(1, 0)`, against the
        /// column's own envelope, while the bottom's exit adds nothing.
        /// (A quarter's gap is no body's; the row pins the arithmetic.)
        #[test]
        fn an_entry_short_of_its_corner_adds_its_gap() {
            let mut rows = polygon::<f64>(&SQUARE);
            rows[1] = from_to((1.0, 0.25), (1.0, 1.0));
            let lift = Lift::stated_for_tests(rows, closed());
            assert_eq!(
                trim_rectangle(&lift, &[]).unwrap().unwrap().rect,
                rect(0.0, 1.0, 0.0, 1.0)
            );
            let e = [1e-3, 2e-3, 1e-3, 1e-3];
            let pad = joint_defect(&lift, (2.0, 3.0), &e, &[]);
            let want = 0.75 * (0.75 + 2.0 * 2e-3);
            assert!((pad - want).abs() < 1e-12, "{pad} against {want}");
        }

        /// A side that runs out and back along its line refuses.
        #[test]
        fn a_back_and_forth_side_refuses() {
            fn each<T: Reads>() {
                let mut rows = polygon::<T>(&SQUARE);
                rows.splice(
                    0..1,
                    [
                        from_to((0.0, 0.0), (1.0, 0.0)),
                        from_to((1.0, 0.0), (0.5, 0.0)),
                        from_to((0.5, 0.0), (1.0, 0.0)),
                    ],
                );
                refused::<T>(rows, "runs back");
            }
            each::<f64>();
            each::<Interval>();
        }

        /// **A side that runs against its neighbours refuses**: the square
        /// with its right column traversed downward, so the bottom arrives
        /// at `(1, 0)` and the column leaves from `(1, 1)`. Four alternating
        /// runs, one value and one way each, so only the walk's own test
        /// ([`TrimRectangle::walked`]) stands between this loop and a
        /// rectangle read with the bottom's way as its winding.
        #[test]
        fn a_side_against_its_neighbours_refuses() {
            fn each<T: Reads>() {
                let mut rows = polygon::<T>(&SQUARE);
                rows[1] = from_to((1.0, 1.0), (1.0, 0.0));
                refused::<T>(rows, "exactly once");
            }
            each::<f64>();
            each::<Interval>();
        }

        /// Three sides, five, and a notch refuse: none is four sides on
        /// four lines.
        #[test]
        fn three_five_and_notched_sides_refuse() {
            fn each<T: Reads>() {
                // Three: the bottom, the right side and the top, the top's
                // row joined to the bottom's across a side no net
                // collapses (`a_collapsed_side_is_a_side_of_the_rectangle`).
                let three = vec![
                    from_to((0.0, 0.0), (1.0, 0.0)),
                    from_to((1.0, 0.0), (1.0, 1.0)),
                    from_to((1.0, 1.0), (0.0, 1.0)),
                ];
                refused::<T>(three, "different chart lines");
                // Five: the square with its left side stopped half way
                // and a row at `v = 1/2` back to the start's column.
                let five = vec![
                    from_to((0.0, 0.0), (1.0, 0.0)),
                    from_to((1.0, 0.0), (1.0, 1.0)),
                    from_to((1.0, 1.0), (0.0, 1.0)),
                    from_to((0.0, 1.0), (0.0, 0.5)),
                    from_to((0.0, 0.5), (0.5, 0.5)),
                ];
                refused::<T>(five, "different chart lines");
                // A notch: the bottom steps up a tenth half way along.
                let notch = polygon::<T>(&[
                    (0.0, 0.0),
                    (0.5, 0.0),
                    (0.5, 0.1),
                    (1.0, 0.1),
                    (1.0, 1.0),
                    (0.0, 1.0),
                ]);
                polygon_of_the_trimmed_lane::<T>(notch);
                // The square walked twice: eight alternating sides that
                // meet each corner twice, refused rather than handed to
                // the trimmed lane, which would count the area twice.
                let twice = polygon::<T>(&[
                    (0.0, 0.0),
                    (1.0, 0.0),
                    (1.0, 1.0),
                    (0.0, 1.0),
                    (0.0, 0.0),
                    (1.0, 0.0),
                    (1.0, 1.0),
                    (0.0, 1.0),
                ]);
                refused::<T>(twice, "meets one of its chart corners twice");
                // A step with no riser: the bottom's two pieces on two rows.
                let mut stepped = polygon::<T>(&SQUARE);
                stepped.splice(
                    0..1,
                    [
                        from_to((0.0, 0.0), (0.5, 0.0)),
                        from_to((0.5, 0.1), (1.0, 0.1)),
                    ],
                );
                refused::<T>(stepped, "different chart lines");
            }
            each::<f64>();
            each::<Interval>();
        }

        /// **A collapsed side is a side of the rectangle**: the three
        /// sides above, the top's row joined to the bottom's across the
        /// net's collapsed `u = 0` column, read the whole square, with
        /// the joint into the bottom row walking that column; across the
        /// collapsed `u = 1` column instead, which the top row does not
        /// reach, they refuse.
        #[test]
        fn a_collapsed_side_is_a_side_of_the_rectangle() {
            use geom_brep::{ChartAxis, ChartEnd, ChartSide};
            fn each<T: Reads>() {
                let three = || {
                    vec![
                        from_to::<T>((0.0, 0.0), (1.0, 0.0)),
                        from_to((1.0, 0.0), (1.0, 1.0)),
                        from_to((1.0, 1.0), (0.0, 1.0)),
                    ]
                };
                let side = |end| ChartSide {
                    fixed: ChartAxis::U,
                    end,
                };
                let read = |collapsed: &[(ChartSide, f64)]| T::read_collapsed(three(), collapsed);
                let got = read(&[(side(ChartEnd::Low), 0.0)]).unwrap();
                assert_eq!(
                    (got.rect, got.turn),
                    (rect(0.0, 1.0, 0.0, 1.0), Turn::CounterClockwise),
                    "{}: the square",
                    T::NAME
                );
                assert_eq!(
                    got.jumps
                        .iter()
                        .map(|(row, s)| (*row, s.axis, s.value))
                        .collect::<Vec<_>>(),
                    vec![(0, ChartAxis::U, 0.0)],
                    "{}: the joint into the bottom row walks the column",
                    T::NAME
                );
                assert!(
                    matches!(
                        read(&[(side(ChartEnd::High), 1.0)]),
                        Err(PropsError::QuadratureUnsupported { what })
                            if what.contains("different chart lines")
                    ),
                    "{}: the other column is not the one the top row reaches",
                    T::NAME
                );
            }
            each::<f64>();
            each::<Interval>();
        }

        /// A side that is no line the certificate reads refuses, naming
        /// why: a slanted line (a curve in UV: no iso image holds one), a
        /// harmonic image (no iso image at all), and an iso image that
        /// does not move, whose way along its line is undecided.
        #[test]
        fn a_side_on_no_held_line_refuses_and_says_why() {
            fn each<T: Reads>() {
                // A slanted line is no iso image: it is stated as a curve
                // in UV, which holds no line however straight its net.
                let f = T::from_f64;
                let mut diagonal = polygon::<T>(&SQUARE);
                let slanted = geom::NurbsCurve2::new(
                    geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
                    vec![Point2::new(1.0, 0.0), Point2::new(1.0 + 1e-3, 1.0)],
                    vec![1.0, 1.0],
                )
                .unwrap();
                diagonal[1].image = geom_brep::LiftedImage::Placed(Pcurve::General(
                    std::sync::Arc::new(slanted.fixture_at(f)),
                ));
                refused::<T>(diagonal, "not an iso image");
                let mut harmonic = polygon::<T>(&SQUARE);
                harmonic[1].image = geom_brep::LiftedImage::Placed(Pcurve::free_harmonic(
                    Point2::new(f(1.0), f(0.0)),
                    Vec2::new(f(0.0), f(0.0)),
                    Vec2::new(f(1e-3), f(0.0)),
                    Vec2::new(f(0.0), f(1.0)),
                ));
                refused::<T>(harmonic, "not an iso image");
                let mut point = polygon::<T>(&SQUARE);
                point.insert(1, piece((T::one(), T::zero()), (0.0, 0.0)));
                refused::<T>(point, "not decided");
            }
            each::<f64>();
            each::<Interval>();
        }

        /// **A held value that is not a point refuses**: a column placed
        /// at a measured foot, its value an enclosure some ulps wide.
        #[test]
        fn a_held_value_that_is_not_a_point_refuses() {
            let foot = Interval::from_bounds(0.75 - 1e-16, 0.75 + 1e-16);
            let zero = Interval::zero();
            let mut rows = polygon::<Interval>(&[(0.0, 0.0), (0.75, 0.0), (0.75, 1.0), (0.0, 1.0)]);
            rows[1] = piece((foot, zero), (0.0, 1.0));
            refused::<Interval>(rows.clone(), "measured foot");
            // The same column at its point reads.
            rows[1] = piece((Interval::from_f64(0.75), zero), (0.0, 1.0));
            assert_eq!(read(rows).unwrap().rect, rect(0.0, 0.75, 0.0, 1.0));
        }

        /// A side whose way along its line is undecided refuses: its rate
        /// an enclosure of zero.
        #[test]
        fn a_side_whose_way_is_undecided_refuses() {
            let mut rows = polygon::<Interval>(&SQUARE);
            let LiftedRow { image, .. } = &mut rows[0];
            *image = geom_brep::LiftedImage::Placed(Pcurve::IsoLine {
                line: geom_brep::ChartLine::row(Interval::zero()),
                at0: Interval::zero(),
                rate: Interval::from_bounds(-1e-300, 1.0),
            });
            refused::<Interval>(rows, "not decided");
        }

        /// A loop that winds a period of its chart bounds no rectangle of
        /// it, and an open run is no loop: each refuses, saying which. The
        /// winding is stated, as the joints of a loop round a closed chart
        /// compose to one period.
        #[test]
        fn a_loop_that_does_not_close_in_its_chart_refuses_saying_how() {
            let says = |lift: Lift<f64>, text: &str| match trim_rectangle(&lift, &[]) {
                Err(PropsError::QuadratureUnsupported { what }) if what.contains(text) => {}
                other => panic!("refused saying {text:?}: {other:?}"),
            };
            let once_round = Winding {
                deck: Deck {
                    u: 1,
                    v: 0,
                    twin: false,
                },
            };
            says(
                Lift::stated_for_tests(polygon(&SQUARE), Some(once_round)),
                "winds a period",
            );
            says(Lift::stated_for_tests(polygon(&SQUARE), None), "open run");
        }

        /// **A wall trimmed short of its chart's edge certifies the lines
        /// it holds**: a flat patch at `z = 1` over `[0, 2] × [0, 3]`, its
        /// trim's left column one ulp, and then a tenth of the band, in
        /// from the chart's `u = 0`. The rectangle is the column's value,
        /// never the chart's domain, and the flux the patch lane certifies
        /// over it holds the trimmed wall's own, `z·area = 6·(1 − δ)`; over
        /// the domain it would be `6`, which the tenth of the band puts
        /// outside the bracket. The pad is the certificate's own, `Σ L·e`
        /// for images at an envelope `e = 1e-12` plus the joint term, and it
        /// widens the flux by at least `2·D` (the position bound is at
        /// least the plane's height, 1).
        #[test]
        fn a_wall_trimmed_short_of_its_chart_certifies_the_lines_it_holds() {
            use geom_brep::props::quad::{self, PatchNet};
            use geom_core::spline::KnotVector;
            use geom_core::{Band, Tol};
            fn trim<T: Reads>(delta: f64) -> Vec<LiftedRow<T>> {
                polygon(&[(delta, 0.0), (1.0, 0.0), (1.0, 1.0), (delta, 1.0)])
            }
            let tol = Tol::witness();
            let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
            let p = |x: f64, y: f64| [x, y, 1.0].map(Interval::from_f64);
            let control = vec![p(0.0, 0.0), p(0.0, 3.0), p(2.0, 0.0), p(2.0, 3.0)];
            let net = PatchNet::new(&kv, &kv, &control, &[1.0; 4]).unwrap();
            let e = 1e-12;
            // `δ` in chart units: the chart's `u` runs 2 m.
            for delta in [f64::EPSILON / 2.0, tol.eps() / 20.0] {
                let perimeter = 2.0 * 2.0 * (1.0 - delta) + 2.0 * 3.0;
                let lift = Lift::stated_for_tests(trim::<f64>(delta), closed());
                let pad = perimeter * e + joint_defect(&lift, (2.0, 3.0), &[e; 4], &[]);
                for (scalar, r) in [
                    ("f64", read::<f64>(trim(delta)).unwrap()),
                    ("Interval", read::<Interval>(trim(delta)).unwrap()),
                ] {
                    assert_eq!(
                        r.rect,
                        rect(delta, 1.0, 0.0, 1.0),
                        "{scalar}: the column's own value"
                    );
                    let run = quad::nurbs_patch_face::<f64>(
                        &net,
                        r.rect.corners(),
                        perimeter,
                        pad,
                        Band::linear(tol).unwrap(),
                        &mut |_, _| Ok(true),
                    )
                    .unwrap();
                    let flux = run.bounds.flux;
                    let trimmed =
                        Interval::from_f64(6.0) * (Interval::one() - Interval::from_f64(delta));
                    assert!(
                        flux.lo() <= trimmed.lo() && trimmed.hi() <= flux.hi(),
                        "{scalar}, δ = {delta:e}: the certified flux {flux:?} holds the trimmed \
                         wall's {trimmed:?}"
                    );
                    assert!(
                        flux.hi() - flux.lo() >= 2.0 * pad,
                        "{scalar}: the pad {pad:e} widens the flux {flux:?}"
                    );
                    if delta > 1e-12 {
                        assert!(
                            flux.hi() < 6.0,
                            "{scalar}: the domain's flux 6 is outside {flux:?}"
                        );
                    }
                }
            }
        }

        /// **A seam column moved one period of a closed chart is its
        /// domain's other end**, on domains that do not start at 0, end
        /// to end: the column stored at `lo` is moved by the lift's own
        /// door ([`crate::joint::Deck::apply`] on a chart whose `u`
        /// domain is `[lo, hi]`, which moves an iso image's held value
        /// through [`geom_brep::Period::moved`]), and the moved image is
        /// held at `hi` itself, so the certificate reads the rectangle
        /// `[lo, hi]` at `f64` and at `Interval` alike. The sum
        /// `lo + (hi − lo)` it replaces has width at `Interval` on every
        /// one of these domains and at `f64` misses `hi` by an ulp on
        /// three of them. A column that is NOT at an end lands its offset
        /// off the other end, a computed value that at `Interval` is no
        /// point here, and the certificate refuses it, naming the move.
        ///
        /// Red under `Period::moved` adding `k·(hi − lo)` to every value:
        /// the `Interval` rectangles refuse and three `f64` ones miss `hi`.
        #[test]
        fn a_seam_column_moved_one_period_is_the_domains_other_end() {
            const ONCE: Deck = Deck {
                u: 1,
                v: 0,
                twin: false,
            };
            /// The bilinear chart over `[lo, hi] × [0, 1]`.
            fn chart<T: geom_core::Decide>(lo: f64, hi: f64) -> geom::Surface<T> {
                use geom_core::spline::KnotVector;
                let ku = KnotVector::clamped(vec![lo, lo, hi, hi], 1).unwrap();
                let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
                let control = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)]
                    .map(|(x, y)| geom_core::Point3::new(x, y, 0.0))
                    .to_vec();
                let net = geom::NurbsSurface::new(ku, kv, control, vec![1.0; 4]).unwrap();
                geom::Surface::Nurbs(std::sync::Arc::new(net.fixture_at(T::from_f64)))
            }
            /// The square on `[lo, hi] × [0, 1]` whose far column is the
            /// column stored at `at`, as the lift moves it one period of
            /// the chart's `u` channel.
            fn moved<T: Reads + geom_core::Decide>(
                (lo, hi): (f64, f64),
                at: f64,
            ) -> Result<TrimRectangle, PropsError> {
                let f = T::from_f64;
                let mut rows = polygon::<T>(&[(lo, 0.0), (hi, 0.0), (hi, 1.0), (lo, 1.0)]);
                let surface = chart::<T>(lo, hi);
                let periods = crate::pcurves::ChartPeriods::stated(&surface);
                let stored = piece((f(at), T::zero()), (0.0, 1.0));
                // The chart states a `u` period, so the move is made.
                let image = ONCE
                    .apply(stored.image.placed().unwrap(), &surface, periods)
                    .unwrap();
                let mut lifted = stored.moved_for_tests(ONCE);
                lifted.image = geom_brep::LiftedImage::Placed(image);
                rows[1] = lifted;
                read(rows)
            }
            fn each<T: Reads + geom_core::Decide>() {
                for (lo, hi) in [(0.3, 1.7), (0.4, 1.7), (0.6, 1.7), (0.7, 3.1)] {
                    assert_eq!(
                        moved::<T>((lo, hi), lo).unwrap().rect,
                        rect(lo, hi, 0.0, 1.0),
                        "the seam at {lo} lifted one period of [{lo}, {hi}] is the column {hi}"
                    );
                }
            }
            each::<f64>();
            each::<Interval>();
            // A column an ulp inside the domain is no end: it lands that
            // ulp past the other end, which at `Interval` is no point.
            let (lo, hi) = (0.4_f64, 1.7_f64);
            match moved::<Interval>((lo, hi), f64::from_bits(lo.to_bits() + 1)) {
                Err(PropsError::QuadratureUnsupported { what })
                    if what.contains("computed value") => {}
                other => panic!("Interval: a moved interior column is no point: {other:?}"),
            }
        }
    }
}

#[cfg(test)]
mod mid_pad_rows {
    use super::mid_pad;
    use geom_core::interval::Interval;

    /// **`mid ± pad` holds the enclosure it was read off**, its ends
    /// rebuilt in interval arithmetic: on enclosures where a half-width
    /// rounded to nearest, `(hi − lo)·½`, leaves the low end or the high
    /// end an ulp outside (found by an exact-rational search).
    #[test]
    fn mid_plus_or_minus_pad_holds_the_enclosure() {
        for (lo, hi) in [
            (0.840_811_422_411_517_7, 1.874_867_653_513_096),
            (-0.555_095_128_477_667_3, -0.055_770_339_481_059_97),
            (-2.174_618_942_546_717_7, -1.881_877_249_111_732),
            (-4.560_847_759_856_657, -3.752_172_494_037_313),
        ] {
            let (mid, pad) = mid_pad(Interval::from_bounds(lo, hi));
            let rebuilt = Interval::from_bounds(mid, mid) + Interval::from_bounds(-pad, pad);
            let (r_lo, r_hi) = (
                geom_core::test_support::RawEnds::lo(rebuilt),
                geom_core::test_support::RawEnds::hi(rebuilt),
            );
            assert!(
                r_lo <= lo && hi <= r_hi,
                "[{lo}, {hi}] rebuilt as [{r_lo}, {r_hi}]"
            );
        }
    }
}

/// [`region_parts`] by the area of the region, against the loops' own
/// shoelace sums.
#[cfg(test)]
#[allow(clippy::expect_used)]
mod region_parts_rows {
    use super::*;
    use geom_brep::ChartAxis;

    /// A loop by its corners, in walk order.
    type Corners = Vec<(f64, f64)>;

    /// The sides of the walk through `corners`, whose first side holds `v`.
    fn walk(corners: &[(f64, f64)]) -> Vec<Side> {
        let n = corners.len();
        (0..n)
            .map(|k| {
                let (a, b) = (corners[k], corners[(k + 1) % n]);
                let (axis, value, up) = if a.1 == b.1 {
                    (ChartAxis::V, a.1, b.0 > a.0)
                } else {
                    (ChartAxis::U, a.0, b.1 > a.1)
                };
                let way = if up {
                    Way::WithChannel
                } else {
                    Way::AgainstChannel
                };
                Side { axis, value, way }
            })
            .collect()
    }

    fn shoelace(corners: &[(f64, f64)]) -> f64 {
        let n = corners.len();
        let twice = |k: usize| {
            let (a, b) = (corners[k], corners[(k + 1) % n]);
            a.0 * b.1 - b.0 * a.1
        };
        (0..n).map(twice).sum::<f64>() / 2.0
    }

    /// *Red where* a part is taken that should be given back, or the turn is
    /// read off the wrong row: the shapes are a rectangle, a step, a notch in
    /// the top and one in the foot, and a mouth in a side.
    #[test]
    fn the_parts_sum_to_the_region_from_any_corner_and_either_way() {
        let shapes: [&[(f64, f64)]; 5] = [
            &[(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0)],
            &[
                (0.0, 0.0),
                (4.0, 0.0),
                (4.0, 3.0),
                (2.0, 3.0),
                (2.0, 1.0),
                (0.0, 1.0),
            ],
            &[
                (0.0, 0.0),
                (6.0, 0.0),
                (6.0, 4.0),
                (4.0, 4.0),
                (4.0, 1.0),
                (1.0, 1.0),
                (1.0, 3.0),
                (0.0, 3.0),
            ],
            &[
                (0.0, 0.0),
                (2.0, 0.0),
                (2.0, 1.0),
                (3.0, 1.0),
                (3.0, 0.5),
                (6.0, 0.5),
                (6.0, 4.0),
                (0.0, 4.0),
            ],
            &[
                (0.0, 0.0),
                (5.0, 0.0),
                (5.0, 1.0),
                (2.0, 1.0),
                (2.0, 2.0),
                (4.0, 2.0),
                (4.0, 3.0),
                (0.0, 3.0),
            ],
        ];
        for shape in shapes {
            for from in 0..shape.len() {
                for turn in [Turn::CounterClockwise, Turn::Clockwise] {
                    let mut corners = shape.to_vec();
                    corners.rotate_left(from);
                    if turn == Turn::Clockwise {
                        corners.reverse();
                    }
                    let (parts, read) = region_parts(&[walk(&corners)]).expect("a simple walk");
                    let area = |&(taken, r): &(bool, ChartRect)| {
                        let whole = (r.u.1 - r.u.0) * (r.v.1 - r.v.0);
                        if taken { whole } else { -whole }
                    };
                    let sum: f64 = parts.iter().map(area).sum();
                    assert_eq!(sum, shoelace(shape), "{corners:?}: {parts:?}");
                    assert!(read == turn, "{corners:?}");
                }
            }
        }
    }

    /// *Red where* a walk that crosses or touches itself is summed, whose
    /// parts are no region's.
    #[test]
    fn a_walk_that_meets_itself_has_no_parts() {
        let crossing = [
            (0.0, 0.0),
            (3.0, 0.0),
            (3.0, 2.0),
            (1.0, 2.0),
            (1.0, -1.0),
            (2.0, -1.0),
            (2.0, 3.0),
            (0.0, 3.0),
        ];
        let touching = [
            (0.0, 0.0),
            (4.0, 0.0),
            (4.0, 3.0),
            (3.0, 3.0),
            (3.0, 0.0),
            (1.0, 0.0),
            (1.0, 3.0),
            (0.0, 3.0),
        ];
        for corners in [crossing, touching] {
            assert!(region_parts(&[walk(&corners)]).is_none(), "{corners:?}");
        }
        assert!(region_parts(&[walk(&crossing)[..3].to_vec()]).is_none());
    }

    /// A rectangle's corners, counter-clockwise from its lowest.
    fn block((u0, u1): (f64, f64), (v0, v1): (f64, f64)) -> Corners {
        vec![(u0, v0), (u1, v0), (u1, v1), (u0, v1)]
    }

    fn reversed(mut corners: Corners) -> Corners {
        corners.reverse();
        corners
    }

    /// The loops of a stepped wall with three windows in it, the outer one
    /// first. A window's corner stands at a height and over a column where the
    /// outer loop has corners too, and one window is stepped.
    fn windowed() -> Vec<Corners> {
        let stepped = [
            (0.0, 0.0),
            (9.0, 0.0),
            (9.0, 6.0),
            (4.0, 6.0),
            (4.0, 4.0),
            (0.0, 4.0),
        ];
        let window = [
            (6.0, 1.0),
            (8.0, 1.0),
            (8.0, 5.0),
            (7.0, 5.0),
            (7.0, 4.0),
            (6.0, 4.0),
        ];
        vec![
            stepped.to_vec(),
            reversed(block((1.0, 2.0), (1.0, 3.0))),
            reversed(block((4.0, 5.0), (1.0, 3.5))),
            reversed(window.to_vec()),
        ]
    }

    /// The signed sum of the parts of `loops`, and the way round that is read.
    fn summed(loops: &[Corners]) -> Option<(f64, Turn)> {
        let walks: Vec<_> = loops.iter().map(|corners| walk(corners)).collect();
        region_parts(&walks).map(|(parts, turn)| {
            let area = |&(taken, r): &(bool, ChartRect)| {
                let whole = (r.u.1 - r.u.0) * (r.v.1 - r.v.0);
                if taken { whole } else { -whole }
            };
            (parts.iter().map(area).sum(), turn)
        })
    }

    /// *Red where* a hole is added or left out, or the outer loop is taken to
    /// be the first of the list.
    #[test]
    fn holes_are_given_back_in_any_order_and_either_way() {
        let want: f64 = windowed().iter().map(|corners| shoelace(corners)).sum();
        for from in 0..windowed().len() {
            for corner in 0..4 {
                let mut loops = windowed();
                loops.rotate_left(from);
                for corners in &mut loops {
                    corners.rotate_left(corner);
                }
                assert_eq!(summed(&loops), Some((want, Turn::CounterClockwise)));
                let back: Vec<_> = loops.into_iter().map(reversed).collect();
                assert_eq!(summed(&back), Some((want, Turn::Clockwise)));
            }
        }
    }

    /// *Red where* loops that bound no one region are summed: a hole that
    /// crosses or touches the outer loop or another hole, that lies outside,
    /// in a notch of the outer loop or in another hole, or that runs the way
    /// the outer loop does.
    #[test]
    fn loops_that_bound_no_one_region_have_no_parts() {
        let notched = vec![
            (0.0, 0.0),
            (9.0, 0.0),
            (9.0, 6.0),
            (6.0, 6.0),
            (6.0, 2.0),
            (3.0, 2.0),
            (3.0, 6.0),
            (0.0, 6.0),
        ];
        let hole = |u, v| reversed(block(u, v));
        let one = || hole((1.0, 2.0), (1.0, 5.0));
        let cases: [(&str, Vec<Corners>); 11] = [
            ("crosses the outer", vec![hole((8.0, 10.0), (1.0, 2.0))]),
            ("touches along a side", vec![hole((8.0, 9.0), (1.0, 2.0))]),
            ("touches at a corner", vec![hole((2.0, 3.0), (1.0, 2.0))]),
            ("outside", vec![hole((10.0, 11.0), (1.0, 2.0))]),
            ("below", vec![hole((1.0, 2.0), (-2.0, -1.0))]),
            ("in the notch", vec![hole((4.0, 5.0), (3.0, 5.0))]),
            (
                "over the notch's columns",
                vec![hole((1.0, 8.0), (3.0, 5.0))],
            ),
            ("crosses a hole", vec![one(), hole((1.5, 2.5), (1.0, 1.5))]),
            ("touches a hole", vec![one(), hole((2.0, 2.5), (5.0, 5.5))]),
            ("in a hole", vec![one(), hole((1.25, 1.75), (2.0, 3.0))]),
            ("runs alike", vec![block((1.0, 2.0), (1.0, 5.0))]),
        ];
        assert!(summed(&[notched.clone(), one()]).is_some());
        for (what, holes) in cases {
            let mut loops = vec![notched.clone()];
            loops.extend(holes);
            for _ in 0..loops.len() {
                loops.rotate_left(1);
                assert!(summed(&loops).is_none(), "{what}");
            }
        }
        assert!(region_parts(&[]).is_none());
    }

    /// A loop's corners on the lattice that the drawn loops stand on.
    type Steps = Vec<(usize, usize)>;
    /// How many cells of the lattice are in a row, and in a column.
    const CELLS: usize = 5;

    /// What `loops` bound, read cell by cell and with nothing of
    /// [`region_parts`]: how many cells, and the way the loops run round
    /// them. `None` where the boundary passes one lattice point twice, a cell
    /// is wound other than once or not at all, or the cells wound fall apart.
    fn by_cells(loops: &[Steps]) -> Option<(usize, Turn)> {
        let mut passed = [[false; CELLS + 1]; CELLS + 1];
        let mut wound = [[0_i32; CELLS]; CELLS];
        for corners in loops {
            for (k, &(mut u, mut v)) in corners.iter().enumerate() {
                let to = corners[(k + 1) % corners.len()];
                while (u, v) != to {
                    if core::mem::replace(&mut passed[u][v], true) {
                        return None;
                    }
                    let (was, by) = (v, to.1.cmp(&v) as i32);
                    u = u.saturating_add_signed(to.0.cmp(&u) as isize);
                    v = v.saturating_add_signed(by as isize);
                    // A step up has the cells before it on its left.
                    if by != 0 {
                        for column in &mut wound[..u] {
                            column[was.min(v)] += by;
                        }
                    }
                }
            }
        }
        let cells = || (0..CELLS).flat_map(|u| (0..CELLS).map(move |v| (u, v)));
        let first = cells().find(|&(u, v)| wound[u][v] != 0)?;
        let way = wound[first.0][first.1];
        let count = cells().filter(|&(u, v)| wound[u][v] != 0).count();
        if way.abs() != 1 || cells().any(|(u, v)| ![0, way].contains(&wound[u][v])) {
            return None;
        }
        let (mut open, mut met) = (vec![first], 0);
        wound[first.0][first.1] = 0;
        while let Some((u, v)) = open.pop() {
            met += 1;
            let beside = [
                (u + 1, v),
                (u.wrapping_sub(1), v),
                (u, v + 1),
                (u, v.wrapping_sub(1)),
            ];
            for (u, v) in beside {
                if u < CELLS && v < CELLS && wound[u][v] != 0 {
                    wound[u][v] = 0;
                    open.push((u, v));
                }
            }
        }
        let turn = if way > 0 {
            Turn::CounterClockwise
        } else {
            Turn::Clockwise
        };
        (met == count).then_some((count, turn))
    }

    /// The boundary of `cells`, each loop with them on its left. Where four
    /// cells meet at a point and two are in, a loop takes either way on.
    fn bounds(cells: [[bool; CELLS]; CELLS], draws: &mut test_utils::fuzz::Rng) -> Vec<Steps> {
        let held = |u: usize, v: usize| u < CELLS && v < CELLS && cells[u][v];
        let mut steps: std::collections::BTreeMap<(usize, usize), Steps> = Default::default();
        for (u, v) in (0..CELLS).flat_map(|u| (0..CELLS).map(move |v| (u, v))) {
            if !held(u, v) {
                continue;
            }
            for (open, from, to) in [
                (!held(u, v.wrapping_sub(1)), (u, v), (u + 1, v)),
                (!held(u + 1, v), (u + 1, v), (u + 1, v + 1)),
                (!held(u, v + 1), (u + 1, v + 1), (u, v + 1)),
                (!held(u.wrapping_sub(1), v), (u, v + 1), (u, v)),
            ] {
                if open {
                    steps.entry(from).or_default().push(to);
                }
            }
        }
        let mut loops = Vec::new();
        while let Some((&from, _)) = steps.iter().find(|(_, to)| !to.is_empty()) {
            let (mut at, mut path) = (from, Vec::new());
            loop {
                path.push(at);
                let on = steps.get_mut(&at).expect("a boundary goes on");
                at = on.swap_remove(draws.below(on.len()));
                if at == from {
                    break;
                }
            }
            let n = path.len();
            let turns = |&k: &usize| {
                let (a, b) = (path[(k + n - 1) % n], path[(k + 1) % n]);
                a.0 != b.0 && a.1 != b.1
            };
            loops.push((0..n).filter(turns).map(|k| path[k]).collect());
        }
        loops
    }

    /// **The parts are what the cells say, and there are none where the cells
    /// say that the loops bound no one region**: the boundary of drawn cells,
    /// as it is or with a loop left out, turned round or set down beside it.
    ///
    /// *Red where* a loop's corner over another's, a hole beside a hole or a
    /// notch that runs round one is read wrong: the fixed shapes above are few.
    #[test]
    fn drawn_loops_are_summed_as_their_cells_are_counted() {
        let mut draws = test_utils::fuzz::start("region_parts_rows::drawn_loops");
        for _ in 0..test_utils::fuzz::scaled(20_000) {
            let full = draws.below(4) + 2;
            let cells = core::array::from_fn(|_| core::array::from_fn(|_| draws.below(6) < full));
            let mut loops = bounds(cells, &mut draws);
            if loops.is_empty() {
                continue;
            }
            let (one, other) = (draws.below(loops.len()), draws.below(loops.len()));
            loops.swap(one, other);
            match draws.below(6) {
                0 => drop(loops.swap_remove(one)),
                1 => loops[one].reverse(),
                2 => loops.iter_mut().for_each(|corners| corners.reverse()),
                3 => {
                    let mut ends = || {
                        let lo = draws.below(CELLS);
                        (lo, lo + 1 + draws.below(CELLS - lo))
                    };
                    let (u, v) = (ends(), ends());
                    let mut beside = vec![(u.0, v.0), (u.1, v.0), (u.1, v.1), (u.0, v.1)];
                    if draws.below(2) == 0 {
                        beside.reverse();
                    }
                    loops.push(beside);
                }
                _ => {}
            }
            #[allow(clippy::cast_precision_loss)] // a few cells
            let corners: Vec<Corners> = (loops.iter())
                .map(|steps| steps.iter().map(|&(u, v)| (u as f64, v as f64)).collect())
                .collect();
            #[allow(clippy::cast_precision_loss)]
            let want = by_cells(&loops).map(|(count, turn)| (count as f64, turn));
            assert_eq!(
                summed(&corners),
                want,
                "{loops:?} {}",
                test_utils::fuzz::replay()
            );
        }
    }
}

/// The step a loop walks along a collapsed side ([`along_a_collapsed_side`]).
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod collapsed_step_rows {
    /// A bidegree (1, 1) wall over `[0, 1]²` on `control`, in the order
    /// `(0, 0), (0, 1), (1, 0), (1, 1)`.
    fn wall(control: [[f64; 3]; 4], weights: [f64; 4]) -> geom::NurbsSurface<f64> {
        let knots = || geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        geom::NurbsSurface::new(
            knots(),
            knots(),
            control
                .map(|[x, y, z]| geom_core::Point3::new(x, y, z))
                .to_vec(),
            weights.to_vec(),
        )
        .unwrap()
    }

    /// The chord a loop walks on `wall` between the chart points `from` and
    /// `to`: its two ends and its charge.
    fn step_on(
        wall: &geom::NurbsSurface<f64>,
        from: (f64, f64),
        to: (f64, f64),
    ) -> Option<([f64; 4], f64)> {
        use geom_core::interval::certification::Certification as _;
        use geom_core::interval::{Interval, certified_hi};
        let at = |(u, v)| (Interval::point(u), Interval::point(v));
        let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
        super::along_a_collapsed_side(
            wall,
            &super::collapsed_sides(wall),
            (at(from), at(to)),
            band,
        )
        .map(|c| {
            assert!(c.piece.is_none(), "a step is a straight chord");
            (
                [c.a.0, c.a.1, c.b.0, c.b.1].map(certified_hi),
                certified_hi(c.env),
            )
        })
    }

    /// **A step is a chord only on a side that is one stored point**
    /// ([`super::along_a_collapsed_side`]): either way along it, whatever
    /// the side's weights and whichever side it is, and charged how far its
    /// ends stand off it. A side a tenth of the band's zero long is no
    /// collapsed side, and a step off the side, from it, across a corner to
    /// another or with no length is none.
    ///
    /// Red against: a side read collapsed by its length, a step's charge
    /// dropped, and either end of the step left unread.
    #[test]
    fn a_step_is_walked_only_along_a_collapsed_side() {
        let zero = geom_core::Band::linear(geom_core::Tol::witness())
            .unwrap()
            .zero();
        let (p, far) = ([3.0, 1.0, 2.0], [[4.0, 1.0, 2.0], [3.5, 2.0, 2.5]]);
        let one = [1.0; 4];
        let low_u = wall([p, p, far[0], far[1]], one);
        let (up, down) = (((0.0, 0.2), (0.0, 0.9)), ((0.0, 0.9), (0.0, 0.2)));
        assert_eq!(
            step_on(&low_u, up.0, up.1),
            Some(([0.0, 0.2, 0.0, 0.9], 0.0))
        );
        assert_eq!(
            step_on(&low_u, down.0, down.1),
            Some(([0.0, 0.9, 0.0, 0.2], 0.0))
        );
        let weighted = wall([p, p, far[0], far[1]], [1.0, 2.0, 1.0, 1.0]);
        assert!(step_on(&weighted, up.0, up.1).is_some(), "unequal weights");
        let high_v = wall([far[0], p, far[1], p], one);
        assert!(step_on(&high_v, (0.7, 1.0), (0.1, 1.0)).is_some());
        // Both ends collapsed: each side has its own step, and no step runs
        // from one to the other.
        let both = wall([p, p, far[0], far[0]], one);
        assert!(step_on(&both, (0.0, 0.0), (0.0, 1.0)).is_some());
        assert!(step_on(&both, (1.0, 1.0), (1.0, 0.0)).is_some());
        assert!(step_on(&both, (0.0, 0.0), (1.0, 0.0)).is_none());

        let short = wall([p, [p[0] + 0.1 * zero, p[1], p[2]], far[0], far[1]], one);
        assert!(step_on(&short, up.0, up.1).is_none(), "a short side");
        assert!(step_on(&low_u, (1.0, 0.2), (1.0, 0.9)).is_none());
        assert!(step_on(&low_u, (0.0, 0.4), (0.0, 0.4)).is_none());
        // Off the side by a part of the band: charged at least that far.
        let off = 0.25 * zero;
        for (a, b) in [(off, 0.0), (0.0, off)] {
            let (_, charge) = step_on(&low_u, (a, 0.2), (b, 0.9)).unwrap();
            assert!(charge >= off && charge <= zero, "charged {charge:e}");
        }
        for (a, b) in [(1e3 * zero, 0.0), (0.0, 1e3 * zero)] {
            assert!(step_on(&low_u, (a, 0.2), (b, 0.9)).is_none());
        }
    }
}
