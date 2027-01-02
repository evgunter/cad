//! An edge's description re-stated for an offset — the rules the three
//! offset doors ([`crate::replace_faces_offset`],
//! [`crate::offset_charts_together`],
//! [`crate::offset_planes_together`]) share, in one
//! home none of them owns.
//!
//! A door here moves some charts and holds others; each side of an
//! edge is the key it wears and whether its chart moves
//! ([`chart_moves`]). A declaration is 3-space sketch data and travels
//! with the edge: [`carried_record`] says which record follows which
//! move, and [`reauthor`] draws one again between an edge's moved ends.

use geom::Curve3;
use geom_brep::{EdgeAuthority, EdgeDescription, EdgeDescriptionSpec, MappedCurve};
use geom_core::k_stats::decide;
use geom_core::{Affine3, Band, Decide, InfSpeed, Margin, Point3, Real, Sign, UnitVec3, Vec3};

use crate::entity::EdgeKey;
use crate::geometry::SurfaceKey;
use crate::replace_face::ReplaceFaceError;

geom_core::decisions! {
    /// Whether a chart asked to offset moves.
    pub enum OffsetRestateRead {
        /// The distance asked for is not zero.
        ChartMotion,
        /// A segment's start is on its sketch plane.
        ReauthorSegmentStart,
        /// A segment's end is on its sketch plane.
        ReauthorSegmentEnd,
        /// An arc's start is on the moved circle about its centre.
        ReauthorArcStart,
        /// An arc's end is on the moved circle about its centre.
        ReauthorArcEnd,
        /// An edge keeps the turn it had.
        KeepTurn,
        /// A recorded extrusion has a length.
        ReauthorTravel,
        /// An extrusion's start is where it was recorded.
        ReauthorExtrudeStart,
        /// An extrusion's end is where it was recorded.
        ReauthorExtrudeEnd,
        /// An extrusion's moved ends are on one line along its vector.
        ReauthorExtrudeLine,
        /// A revolved point is off its axis.
        ReauthorRadius,
        /// A revolution's start is in the half plane where it was recorded.
        ReauthorStart,
        /// A revolution's end is in the half plane where it was recorded.
        ReauthorEnd,
        /// A moved end in that plane is on the recorded side of the axis.
        ReauthorSide,
        /// A revolution's moved ends are at one height.
        ReauthorHeight,
        /// A revolution's moved ends are at one distance from the axis.
        ReauthorRing,
        /// A moved sketch point is on the sketch plane.
        ReauthorPlane,
    }
}

/// Whether a chart asked to offset by `distance` moves at all: a chart
/// asked to move nothing holds, and keeps its key.
pub(crate) fn chart_moves<T: Decide>(distance: T, band: Band) -> Result<bool, ReplaceFaceError<T>> {
    match decide(OffsetRestateRead::ChartMotion, Margin::of(distance), band) {
        Ok(Sign::Zero) => Ok(false),
        Ok(_) => Ok(true),
        Err(source) => Err(ReplaceFaceError::Escalated {
            source: source.erased(),
        }),
    }
}

/// `description` re-stated for the moved edge, whose new carrier meets
/// its new mid-parameter at `mid`.
///
/// - an **intrinsic** one keeps its (about to be remapped) surfaces
///   with the witness at `mid`;
/// - a **chart image** in a chart that holds while the edge's other
///   side moves has left the locus it draws, and is re-asked as the
///   moved pair below. Any other image is derived afresh
///   from the moved carrier (`image: None`, the spec's request to
///   derive it) when the edge `slides` within its chart, and kept when
///   it does not — the chart moves rigidly with the edge, or neither
///   moves;
/// - a **pair** the two surfaces under-determined, and such an image,
///   is re-asked the must-carry rule against the moved pair through
///   `re_ask`
///   ([`re_ask_on_pair`]), which the door supplies with the edge's two
///   sides' moved surfaces and its moved carrier, handed the
///   declaration to carry where the rule reads the pair conventional;
/// - an image the door keeps (not a wrap) is asked the rule again
///   through `re_ask_chart` ([`re_ask_chart`]), against the pair as the
///   door leaves it: the rule may demand the intrinsic form where the
///   surfaces moved or the edge slid. No valid body in the suites
///   reaches that demand (an image kept on two distinct surfaces there
///   reads under-determined); a hand-stated image on a corner does;
/// - a **declaration** or a **scaffold** is 3-space sketch data, and
///   rides `carried` — only where the restated edge keeps it, so a
///   declaration the rule's intrinsic reading drops is never asked to
///   travel.
///
/// `sides` is each side's key and whether its chart moves. Nothing
/// stated here is trusted: the attach layer certifies the spec against
/// the new carrier and refuses a mismatch.
#[allow(clippy::too_many_arguments)]
pub(crate) fn restate<T: geom_core::SpanLocate>(
    description: EdgeDescription<T>,
    authority: EdgeAuthority<T>,
    sides: [(SurfaceKey, bool); 2],
    slides: bool,
    (carrier, t0, t1): (&geom::Curve3<T>, T, T),
    carried: impl Fn(MappedCurve<T>) -> Result<MappedCurve<T>, ReplaceFaceError<T>>,
    re_ask: impl FnOnce(
        &dyn Fn() -> Result<Option<MappedCurve<T>>, ReplaceFaceError<T>>,
    ) -> Result<EdgeDescriptionSpec<T>, ReplaceFaceError<T>>,
    re_ask_chart: impl FnOnce() -> Result<Option<EdgeDescriptionSpec<T>>, ReplaceFaceError<T>>,
) -> Result<EdgeDescriptionSpec<T>, ReplaceFaceError<T>> {
    let declared = || authority.declared().map(&carried).transpose();
    let pinned = |mut spec| {
        repin(&mut spec, (carrier, t0, t1));
        spec
    };
    Ok(match description {
        EdgeDescription::Intersection { pair, selector } => {
            pinned(EdgeDescriptionSpec::Intersection { pair, selector })
        }
        EdgeDescription::TangentIntersection { pair, witness } => {
            pinned(EdgeDescriptionSpec::TangentIntersection { pair, witness })
        }
        EdgeDescription::OnPair { .. } => re_ask(&declared)?,
        EdgeDescription::Chart(c) => match beside_moving(c.surface, sides) {
            // The image names no key the moving side wears after the
            // move, and the edge has left the locus it draws: it lies on
            // the moved pair, which the rule is asked again, and it
            // stores what the rule reads, declared or not.
            Some(_) => re_ask(&declared)?,
            None => match (!c.wrap).then(re_ask_chart).transpose()?.flatten() {
                Some(intrinsic) => intrinsic,
                None => EdgeDescriptionSpec::Chart {
                    surface: c.surface,
                    image: (!slides).then_some(c.pcurve),
                    wrap: c.wrap,
                    declared: declared()?,
                },
            },
        },
        EdgeDescription::Scaffold(m) => EdgeDescriptionSpec::Scaffold(carried(m)?),
    })
}

/// **An intrinsic description's witness follows its edge's range**: pinned
/// to the middle of `carrier` over `(t0, t1)`, the one rule for a crossing's
/// selector and a tangent pair's witness. The other forms hold none.
///
/// A shared row's images stay as they are, not placed again over the new
/// range ([`geom_brep::EdgeCurveSpec::placed`]). The planar and draft doors
/// move lines alone, whose rows have no turn to choose, and the general door
/// states a moved wall's row as a witness. No body of the axial door holds a
/// row that turns: its smooth rims are latitudes of coaxial walls, whose
/// curvatures differ by one amount all the way round, so each is certified as
/// a tangency and states no row.
pub(crate) fn repin<T: geom_core::SpanLocate>(
    spec: &mut EdgeDescriptionSpec<T>,
    (carrier, t0, t1): (&geom::Curve3<T>, T, T),
) {
    match spec {
        EdgeDescriptionSpec::Intersection { selector, .. } => {
            *selector = selector.repinned(carrier, t0, t1);
        }
        EdgeDescriptionSpec::TangentIntersection { witness, .. } => {
            *witness = carrier.mid_point(t0, t1);
        }
        EdgeDescriptionSpec::OnPair { .. }
        | EdgeDescriptionSpec::Chart { .. }
        | EdgeDescriptionSpec::Scaffold(_) => {}
    }
}

/// **What a reader of an edge on `carrier` over `span` reads**, before the
/// edge is made: what [`geom_brep::EdgeCurve::carrier`] hands of it after
/// ([`geom_brep::reading_of`]), a loop's clamped view over the span, and any
/// other carrier as it is. The edge itself is stated on `carrier`, never on this.
///
/// # Errors
///
/// [`ReplaceFaceError::CarrierLaneUnsupported`] for a loop with no view over
/// the span.
pub(crate) fn as_read<T: Decide>(
    edge: EdgeKey,
    carrier: &Curve3<T>,
    span: (T, T),
) -> Result<std::borrow::Cow<'_, Curve3<T>>, ReplaceFaceError<T>> {
    match geom_brep::reading_of(carrier, span) {
        Ok(None) => Ok(std::borrow::Cow::Borrowed(carrier)),
        Ok(Some(view)) => Ok(std::borrow::Cow::Owned(view)),
        Err(_) => Err(ReplaceFaceError::CarrierLaneUnsupported {
            edge,
            what: "its closed spline has no clamped spline over the moved edge",
        }),
    }
}

/// **An `OnPair` edge whose pair or extent a door changed**, re-asked
/// the must-carry rule as it now stands ([`geom_brep::reask_pair`]):
/// `surfaces` are the pair's two surfaces after the door, each with the
/// key the edge's description names, and `carrier` over `(t0, t1)` is
/// the edge after it, its wedge levered at `reach`, its faces' extent as
/// the body stands before the door moves them ([`fn@crate::wedge_reach`]).
/// `declared`
/// is the edge's declaration as the
/// door transports it, asked only where the rule reads the pair
/// conventional: an intrinsic reading drops it, so its transport
/// cannot refuse there.
///
/// # Errors
///
/// [`ReplaceFaceError::MixedEdge`] where the moved edge reads a corner
/// at one station and smooth at its neighbour;
/// [`ReplaceFaceError::Escalated`] where a station is in band; and
/// whatever `declared` refuses, where the reading keeps it.
pub(crate) fn re_ask_on_pair<T: Decide>(
    edge: crate::entity::EdgeKey,
    surfaces: [(SurfaceKey, &geom::Surface<T>); 2],
    carrier: &geom::Curve3<T>,
    (t0, t1): (T, T),
    reach: geom_brep::ReachBounds<'_, T>,
    declared: impl FnOnce() -> Result<Option<MappedCurve<T>>, ReplaceFaceError<T>>,
    band: Band,
) -> Result<EdgeDescriptionSpec<T>, ReplaceFaceError<T>> {
    let carrier = as_read(edge, carrier, (t0, t1))?;
    let read = geom_brep::reask_pair(surfaces, &carrier, (t0, t1), reach, None, band)
        .map_err(|refusal| pair_refusal(edge, refusal))?;
    Ok(match read {
        EdgeDescriptionSpec::OnPair { pair, .. } => EdgeDescriptionSpec::OnPair {
            pair,
            declared: declared()?,
        },
        intrinsic => intrinsic,
    })
}

/// **A chart image an offset door keeps, re-asked the must-carry rule**
/// ([`geom_brep::reask_chart`]) between `surfaces`, the edge's two sides
/// after the door, over `carrier` on `(t0, t1)` levered at `reach`
/// ([`fn@crate::wedge_reach`]): `Some` is the intrinsic
/// description the rule now demands, `None` keeps the image.
///
/// # Errors
///
/// As [`re_ask_on_pair`].
pub(crate) fn re_ask_chart<T: Decide>(
    edge: crate::entity::EdgeKey,
    surfaces: [(SurfaceKey, &geom::Surface<T>); 2],
    carrier: &geom::Curve3<T>,
    (t0, t1): (T, T),
    reach: geom_brep::ReachBounds<'_, T>,
    band: Band,
) -> Result<Option<EdgeDescriptionSpec<T>>, ReplaceFaceError<T>> {
    let carrier = as_read(edge, carrier, (t0, t1))?;
    geom_brep::reask_chart(surfaces, &carrier, (t0, t1), reach, band)
        .map_err(|refusal| pair_refusal(edge, refusal))
}

/// An offset door's refusal of the rule's reading of `edge`: a mixed
/// edge, or an in-band station.
pub(crate) fn pair_refusal<T: Real>(
    edge: crate::entity::EdgeKey,
    refusal: geom_brep::PairRefusal,
) -> ReplaceFaceError<T> {
    match refusal {
        geom_brep::PairRefusal::Mixed(stations) => ReplaceFaceError::MixedEdge { edge, stations },
        geom_brep::PairRefusal::InBand(escalation) => ReplaceFaceError::Escalated {
            source: escalation.diag(),
        },
    }
}

/// The moving side's key, where the chart `named` is the edge's other
/// side and holds still; each side is its key and whether it moves.
pub(crate) fn beside_moving(
    named: SurfaceKey,
    sides: [(SurfaceKey, bool); 2],
) -> Option<SurfaceKey> {
    match sides {
        [(held, false), (moving, true)] | [(moving, true), (held, false)] if held == named => {
            Some(moving)
        }
        _ => None,
    }
}

/// **The sketch record of an edge an offset transported onto `carrier`
/// over `(t0, t1)`**: under a rigid shift `delta` it is shifted whole, and
/// under a transport that is none it is drawn again between the edge's
/// ends.
///
/// # Errors
///
/// As [`reauthor`], where there is no shift.
pub(crate) fn carried_record<T: Decide>(
    mapped: MappedCurve<T>,
    delta: Option<Vec3<T>>,
    (carrier, t0, t1): (&Curve3<T>, T, T),
    edge: EdgeKey,
    band: Band,
) -> Result<MappedCurve<T>, ReplaceFaceError<T>> {
    match delta {
        Some(delta) => Ok(shifted(mapped, delta)),
        None => {
            let ends = (carrier.eval(t0), carrier.eval(t1));
            reauthor(mapped, carrier, ends, edge, band)
        }
    }
}

/// `mapped` under the translation `delta`: its placement, and the axis of
/// a revolution, shifted by it.
fn shifted<T: Real>(mapped: MappedCurve<T>, delta: Vec3<T>) -> MappedCurve<T> {
    use geom_brep::MappedSource::{ExtrudedPoint, PlacedSegment, RevolvedPoint};
    let source = match mapped.source {
        PlacedSegment { segment, place } => PlacedSegment {
            segment,
            place: place_shifted(place, delta),
        },
        ExtrudedPoint { point, place, vec } => ExtrudedPoint {
            point,
            place: place_shifted(place, delta),
            vec,
        },
        RevolvedPoint {
            point,
            place,
            axis,
            angle,
        } => RevolvedPoint {
            point,
            place: place_shifted(place, delta),
            axis: geom::Line {
                origin: axis.origin + delta,
                dir: axis.dir,
            },
            angle,
        },
    };
    MappedCurve {
        source,
        range: mapped.range,
    }
}

fn place_shifted<T: Real>(place: Affine3<T>, delta: Vec3<T>) -> Affine3<T> {
    Affine3::from_parts(place.linear, place.translation + delta)
}

/// `margin` metres decided zero under `name`, an undecided one escalated.
fn is_zero<T: Decide>(
    name: OffsetRestateRead,
    margin: T,
    band: Band,
) -> Result<bool, ReplaceFaceError<T>> {
    match decide(name, Margin::of(margin), band) {
        Ok(sign) => Ok(sign == Sign::Zero),
        Err(source) => Err(ReplaceFaceError::Escalated {
            source: source.erased(),
        }),
    }
}

/// **Whether a point stands `off` where it was recorded**, which only says
/// how its record is written. A record moved by `off` is right wherever the
/// point is, so one is written wherever the point is not shown to stand
/// still, and a hair's move is no refusal.
fn moved_off<T: Decide>(name: OffsetRestateRead, off: T, band: Band) -> bool {
    geom_core::k_stats::one_sided(
        name,
        Margin::of(off),
        band,
        "a proof: the record moved by what is read is the point's, whether it moved or not",
    )
    .prunes(geom_core::SizedPass::Zero)
    .is_none()
}

/// **A sketch record drawn again between the two points its moved edge
/// runs between**, on `carrier`. What each kind takes from the old record
/// is checked against the moved ends, and refuses where it does not hold:
///
/// - a **segment** keeps its sketch plane, which both ends must be on. A
///   line is drawn whole between them. An arc is drawn whole about its own
///   centre, since the offset of a meridian arc is concentric, and both
///   ends must be on the moved carrier's circle about it. Its sweep is the
///   angle they subtend there, on the turn nearest the one the edge covered
///   ([`keep_turn`]);
/// - an **extruded point** keeps its vector, which both ends must be on one
///   line along. An end that travelled along the vector moves its end of
///   the range, and a start that moved across it moves the point;
/// - a **revolved point** keeps its axis, which both ends must be on one
///   circle about. An end that turned about the axis moves its end of the
///   range, and a start at another height or radius moves the point.
///
/// How a point's sketch plane lies to its vector or its axis is no part of
/// either: a STEP import states every such record on a horizontal plane.
/// A moved point is stated on the plane it had, or on that plane shifted
/// along its normal where the point left it ([`point_on`]).
///
/// # Errors
///
/// [`ReplaceFaceError::CarrierLaneUnsupported`] for a record the moved ends
/// do not fit, and for an ellipse arc, whose offset is no ellipse; as
/// [`keep_turn`]; and [`ReplaceFaceError::Escalated`] in the band.
pub(crate) fn reauthor<T: Decide>(
    mapped: MappedCurve<T>,
    carrier: &Curve3<T>,
    (p_start, p_end): (Point3<T>, Point3<T>),
    edge: EdgeKey,
    band: Band,
) -> Result<MappedCurve<T>, ReplaceFaceError<T>> {
    let refuse = |what: &'static str| ReplaceFaceError::CarrierLaneUnsupported { edge, what };
    let zero = |name, margin| is_zero(name, margin, band);
    let range = mapped.range;
    let placed = |place: Affine3<T>, p: geom_core::Point2<T>| {
        place.transform_point(Point3::new(p.x, p.y, T::zero()))
    };
    Ok(match mapped.source {
        geom_brep::MappedSource::PlacedSegment { segment, place } => {
            let inv = place.inverse();
            let (start, end) = (inv.transform_point(p_start), inv.transform_point(p_end));
            if !zero(OffsetRestateRead::ReauthorSegmentStart, start.z)? {
                return Err(refuse(
                    "its moved start stands off the plane its sketch record is drawn in",
                ));
            }
            if !zero(OffsetRestateRead::ReauthorSegmentEnd, end.z)? {
                return Err(refuse(
                    "its moved end stands off the plane its sketch record is drawn in",
                ));
            }
            let flat = |q: Point3<T>| geom_core::Point2::new(q.x, q.y);
            let (a, b) = (flat(start), flat(end));
            let segment = match segment {
                geom_brep::SketchSegment::Line(_) => geom_brep::SketchSegment::Line(
                    geom_brep::SketchLine::through(a, b)
                        .map_err(|r| ReplaceFaceError::declared_line(r, edge))?,
                ),
                // The curve a fixed distance from an ellipse is no
                // ellipse, so no moved carrier can be one.
                geom_brep::SketchSegment::Ellipse { .. } => {
                    return Err(refuse("a sketch ellipse arc, whose offset is no ellipse"));
                }
                geom_brep::SketchSegment::Arc { arc: was, .. } => {
                    let Curve3::Circle(circle) = carrier else {
                        return Err(refuse(
                            "a sketch arc with no moved circle to be redrawn about",
                        ));
                    };
                    let (centre, radius) = (was.centre, circle.radius());
                    let (u, v) = (a - centre, b - centre);
                    if !(zero(OffsetRestateRead::ReauthorArcStart, u.norm() - radius)?
                        && zero(OffsetRestateRead::ReauthorArcEnd, v.norm() - radius)?)
                    {
                        return Err(refuse(
                            "a sketch arc whose moved circle is not about the arc's own centre",
                        ));
                    }
                    // atan2: turn — the angle between two directions, atan2(cross, dot)
                    let read = u.perp_dot(v).atan2(u.dot(v));
                    let covered = range.span().map_or(was.sweep, |span| was.sweep * span);
                    let sweep = keep_turn(covered, read, InfSpeed::new(radius), edge, band)?;
                    geom_brep::SketchSegment::Arc {
                        a,
                        b,
                        arc: geom_core::Arc2 {
                            centre,
                            radius,
                            sweep,
                        },
                    }
                }
            };
            MappedCurve::whole(geom_brep::MappedSource::PlacedSegment { segment, place })
        }
        geom_brep::MappedSource::ExtrudedPoint { point, place, vec } => {
            // Each end's station `u` along the whole strut, `p =
            // place(point) + vec·u`, moves by the end's travel along the
            // vector, a length, over the vector's own.
            let (along, length) = UnitVec3::chord(vec);
            if zero(OffsetRestateRead::ReauthorTravel, length)? {
                return Err(refuse("an extruded point whose extrusion has no length"));
            }
            let from = placed(place, point);
            let shift_as = |name, p: Point3<T>, station: Option<T>| {
                let reached = (p - from).dot(along.get());
                let off = station.map_or(reached, |u| reached - length * u);
                moved_off(name, off, band).then(|| off / length)
            };
            let moved = range.moved(
                shift_as(
                    OffsetRestateRead::ReauthorExtrudeStart,
                    p_start,
                    range.start(),
                ),
                shift_as(
                    OffsetRestateRead::ReauthorExtrudeEnd,
                    p_end,
                    Some(range.at(T::one())),
                ),
            );
            let apart = geom::Line {
                origin: p_start,
                dir: along,
            }
            .distance(p_end);
            if !zero(OffsetRestateRead::ReauthorExtrudeLine, apart)? {
                return Err(refuse(
                    "an extruded point whose moved ends are on no one line along its extrusion",
                ));
            }
            let at = moved.start().map_or(p_start, |u| p_start - vec * u);
            let (point, place) = point_on(place, at, band);
            MappedCurve {
                source: geom_brep::MappedSource::ExtrudedPoint { point, place, vec },
                range: moved,
            }
        }
        geom_brep::MappedSource::RevolvedPoint {
            point,
            place,
            axis,
            angle,
        } => {
            // Each moved end is turned back about the axis by the sweep it
            // was recorded at, and read against the placed point: across
            // its half plane, a length that is zero where the end did not
            // turn, and along it.
            let (a, axis_line) = (axis.dir, axis);
            let back = |theta: Option<T>, p: Point3<T>| {
                theta.map_or(p, |theta| {
                    Affine3::rotate_point_about_axis(axis.origin, axis.dir.get(), -theta, p)
                })
            };
            let was = axis_line.offset(placed(place, point));
            let radius = axis_line.distance(placed(place, point));
            if zero(OffsetRestateRead::ReauthorRadius, radius)? {
                return Err(refuse("a revolved point that is on its own axis"));
            }
            let turn_as = |name, theta: Option<T>, p: Point3<T>| {
                let to = axis_line.offset(back(theta, p));
                let (across, along) = (a.get().dot(was.cross(to)), was.dot(to));
                if moved_off(name, across / radius, band) {
                    // atan2: turn — the angle between two directions, atan2(cross, dot)
                    return Ok(Some(across.atan2(along)));
                }
                match decide(
                    OffsetRestateRead::ReauthorSide,
                    Margin::of(along / radius),
                    band,
                ) {
                    Ok(Sign::Positive) => Ok(None),
                    Ok(Sign::Zero | Sign::Negative) => Err(refuse(
                        "a revolved point whose moved end reached or crossed its axis",
                    )),
                    Err(source) => Err(ReplaceFaceError::Escalated {
                        source: source.erased(),
                    }),
                }
            };
            let start = range.start().map(|u| u * angle);
            let start_turn = turn_as(OffsetRestateRead::ReauthorStart, start, p_start)?;
            let end_turn = turn_as(
                OffsetRestateRead::ReauthorEnd,
                Some(range.at(T::one()) * angle),
                p_end,
            )?;
            let ring = |p| axis_line.distance(p);
            if !(zero(
                OffsetRestateRead::ReauthorHeight,
                (p_end - p_start).dot(a.get()),
            )? && zero(OffsetRestateRead::ReauthorRing, ring(p_end) - ring(p_start))?)
            {
                return Err(refuse(
                    "a revolved point whose moved ends are on no one circle about its axis",
                ));
            }
            let read_at = match (start, start_turn) {
                (start, None) => start,
                (None, Some(phi)) => Some(phi),
                (Some(start), Some(phi)) => Some(start + phi),
            };
            let (point, place) = point_on(place, back(read_at, p_start), band);
            MappedCurve {
                source: geom_brep::MappedSource::RevolvedPoint {
                    point,
                    place,
                    axis,
                    angle,
                },
                range: range.moved(
                    start_turn.map(|phi| phi / angle),
                    end_turn.map(|phi| phi / angle),
                ),
            }
        }
    })
}

/// **The sketch point that `place` puts at `at`**, and the placement it is
/// stated on: `place`, or `place` shifted along its normal onto `at` where
/// `at` is off its plane.
fn point_on<T: Decide>(
    place: Affine3<T>,
    at: Point3<T>,
    band: Band,
) -> (geom_core::Point2<T>, Affine3<T>) {
    let q = place.inverse().transform_point(at);
    let place = if moved_off(OffsetRestateRead::ReauthorPlane, q.z, band) {
        place_shifted(place, place.linear.c2 * q.z)
    } else {
        place
    };
    (geom_core::Point2::new(q.x, q.y), place)
}

/// **The turn-keeping rule**: a re-read sweep `read` of a periodic
/// carrier, taken the whole number of turns from it that lands nearest
/// the `old` sweep it replaces — the moved edge keeps the old one's
/// side of every cut. Shared by `offset_axial::on_the_old_turn` and
/// an arc's sweep in [`reauthor`].
///
/// The number of turns is decided as structure
/// ([`geom_brep::Period::decide`]): sign decisions at the half-turn
/// marks of `read − old`, metered at `rate` ([`Margin::metered`]), so
/// it is a literal at every scalar, and `offset_axial::on_the_old_turn`'s
/// `OffsetAxialRead::EdgeTurn` reads `kept − read` as the constant it is.
/// A mark decided either way admits a turn, so the rate is the carrier's
/// speed FLOOR; an arc's re-authored sweep meters at its circle's radius.
///
/// **Why a miss refuses rather than reading both branches** (as
/// `chart_region`'s fold and `solid_contain`'s torus walk do): the two
/// branches astride a mark keep two forward spans a whole turn apart,
/// two different moved edges, so no answer is shared to keep.
///
/// # Errors
///
/// - [`ReplaceFaceError::Escalated`] where a mark is in band.
/// - [`ReplaceFaceError::TogetherAxialEdge`] where a mark decides Zero.
///   A mark decides Zero where
///   `read` sits half a turn from `old`, and everywhere on a carrier
///   whose slowest speed is under the band per half turn: there no turn
///   is told from the next.
pub(crate) fn keep_turn<T: Decide>(
    old: T,
    read: T,
    rate: InfSpeed<T>,
    edge: EdgeKey,
    band: Band,
) -> Result<T, ReplaceFaceError<T>> {
    let (gap, period) = (read - old, geom_brep::Period::angle());
    match period
        .decide(
            OffsetRestateRead::KeepTurn,
            gap,
            |g| Margin::metered(g, rate),
            band,
        )
        .map_err(|stop| stop.miss)
    {
        Ok(k) => Ok(old + (gap - period.times(k))),
        Err(geom_brep::BranchMiss::Undecided(source)) => {
            Err(ReplaceFaceError::Escalated { source })
        }
        Err(geom_brep::BranchMiss::OnMark(_)) => Err(ReplaceFaceError::TogetherAxialEdge {
            edge,
            what: "a moved edge's re-read sweep cannot be told a turn of its carrier from the \
                       old one: it sits half a turn out, or the carrier is too slow for half a \
                       turn to clear the band",
        }),
    }
}

/// **A record re-authored** ([`reauthor`]) and its translated twin.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod reauthor_rows {
    use super::*;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Arc2, Interval};

    /// A revolve rim at `at` over a whole turn — the placed point
    /// `at + (2, 2, 0)`, one metre off a `+z` axis through `at + (1, 2, 0)`
    /// — at the scalar `lift` builds.
    fn rim<T: Decide>(at: [f64; 3], lift: impl Fn(f64) -> T) -> geom_brep::MappedCurve<T> {
        let [x, y, z] = at;
        geom_brep::MappedCurve::whole(geom_brep::MappedSource::RevolvedPoint {
            point: geom_core::Point2::new(lift(2.0), lift(2.0)),
            place: Affine3::translation(Vec3::new(lift(x), lift(y), lift(z))),
            axis: geom::Line {
                origin: Point3::new(lift(1.0 + x), lift(2.0 + y), lift(z)),
                dir: geom_core::UnitVec3::exact_z(),
            },
            angle: lift(core::f64::consts::TAU),
        })
    }

    /// A rim on a tilted placement: the sketch plane shifted to `at`
    /// and then turned 0.7 rad about `(0.2, 1, −0.4)` through the
    /// origin, so its frame is no coordinate frame; the axis runs
    /// through the sketch point `(0.5, 1)` along the in-plane `(1, 0.4)`,
    /// and the rim sweeps 1.9 rad about it.
    fn tilted_rim<T: Decide>(at: [f64; 3], lift: impl Fn(f64) -> T) -> geom_brep::MappedCurve<T> {
        let place = Affine3::rotation_about_axis(
            Point3::new(lift(0.0), lift(0.0), lift(0.0)),
            Vec3::new(lift(0.2), lift(1.0), lift(-0.4)),
            lift(0.7),
        ) * Affine3::translation(Vec3::new(lift(at[0]), lift(at[1]), lift(at[2])));
        geom_brep::MappedCurve::whole(geom_brep::MappedSource::RevolvedPoint {
            point: geom_core::Point2::new(lift(2.0), lift(2.0)),
            place,
            axis: geom::Line {
                origin: place.transform_point(Point3::new(lift(0.5), lift(1.0), lift(0.0))),
                // `(1, 0.4, 0)`, lifted, then turned by the rigid `place`.
                dir: geom_core::UnitVec3::along(
                    place.linear * Vec3::new(lift(1.0), lift(0.4), lift(0.0)),
                ),
            },
            angle: lift(1.9),
        })
    }

    /// An `f64` rim lifted to `Interval` scalar by scalar, so every
    /// input is an exact point and the widths a row reads are the
    /// arithmetic's own.
    fn lifted(mapped: geom_brep::MappedCurve<f64>) -> geom_brep::MappedCurve<Interval> {
        let geom_brep::MappedCurve {
            source:
                geom_brep::MappedSource::RevolvedPoint {
                    point,
                    place,
                    axis,
                    angle,
                    ..
                },
            ..
        } = mapped
        else {
            panic!("a revolved point");
        };
        let iv = Interval::from_f64;
        let p3 = |p: Point3<f64>| Point3::new(iv(p.x), iv(p.y), iv(p.z));
        let v3 = |v: Vec3<f64>| Vec3::new(iv(v.x), iv(v.y), iv(v.z));
        geom_brep::MappedCurve::whole(geom_brep::MappedSource::RevolvedPoint {
            point: geom_core::Point2::new(iv(point.x), iv(point.y)),
            place: Affine3::from_parts(
                geom_core::Mat3::from_cols(
                    v3(place.linear.c0),
                    v3(place.linear.c1),
                    v3(place.linear.c2),
                ),
                v3(place.translation),
            ),
            axis: geom::Line {
                origin: p3(axis.origin),
                dir: axis.dir.fixture_at(iv),
            },
            angle: iv(angle),
        })
    }

    /// The parts of a revolved point, for the rows to rebuild main's
    /// composed reading from.
    struct Rim<T: Real> {
        point: geom_core::Point2<T>,
        place: Affine3<T>,
        axis: geom::Line<T>,
        angle: T,
    }

    fn parts<T: Decide>(mapped: geom_brep::MappedCurve<T>) -> Rim<T> {
        let geom_brep::MappedCurve {
            source:
                geom_brep::MappedSource::RevolvedPoint {
                    point,
                    place,
                    axis,
                    angle,
                    ..
                },
            ..
        } = mapped
        else {
            panic!("a revolved point");
        };
        Rim {
            point,
            place,
            axis,
            angle,
        }
    }

    /// The placed sketch point, read straight off the placement.
    fn placed<T: Decide>(rim: &Rim<T>) -> Point3<T> {
        rim.place
            .transform_point(Point3::new(rim.point.x, rim.point.y, T::zero()))
    }

    /// `mapped` re-authored between `p_start` and its own unmoved end
    /// sample.
    fn reauthored<T: Decide>(
        mapped: geom_brep::MappedCurve<T>,
        p_start: Point3<T>,
        band: Band,
    ) -> geom_brep::MappedCurve<T> {
        let carrier = Curve3::line(
            Point3::new(T::zero(), T::zero(), T::zero()),
            geom_core::UnitVec3::exact_x(),
        );
        reauthor(
            mapped,
            &carrier,
            (p_start, mapped.eval(T::one())),
            EdgeKey::default(),
            band,
        )
        .expect("the rim re-authors")
    }

    /// `rim`'s placed point turned `theta` about its own axis — a start
    /// corner an offset moved round the axis.
    fn turned<T: Decide>(rim: &Rim<T>, theta: T) -> Point3<T> {
        Affine3::rotate_point_about_axis(rim.axis.origin, rim.axis.dir.get(), theta, placed(rim))
    }

    /// The turn main read off a moved start: the azimuth about the axis
    /// from the radial of its start sample — the placed point under the
    /// rotation by `0·angle` — to the corner's.
    fn main_turn<T: Decide>(rim: &Rim<T>, corner: Point3<T>) -> T {
        let a = rim.axis.dir.get().normalize();
        let radial = |p: Point3<T>| {
            let v = p - rim.axis.origin;
            v - a * v.dot(a)
        };
        let start = Affine3::rotation_about_axis(
            rim.axis.origin,
            rim.axis.dir.get(),
            T::zero() * rim.angle,
        )
        .transform_point(placed(rim));
        let (from, to) = (radial(start), radial(corner));
        a.dot(from.cross(to)).atan2(from.dot(to))
    }

    /// Main's reading of a start turned by `phi`: the turn composed into
    /// the placement and the corner read back through that composite.
    fn composed_reading<T: Decide>(rim: &Rim<T>, phi: T, p: Point3<T>) -> (Point3<T>, Affine3<T>) {
        let plane =
            Affine3::rotation_about_axis(rim.axis.origin, rim.axis.dir.get(), phi) * rim.place;
        (plane.inverse().transform_point(p), plane)
    }

    fn width(e: Interval) -> f64 {
        e.hi() - e.lo()
    }

    /// The band the f64 and exact-corner rows decide at.
    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }
    const NEAR: [f64; 3] = [0.0, 0.0, 3.0];
    const FAR: [f64; 3] = [1000.0, -700.0, 300.0];
    const FARTHER: [f64; 3] = [1.0e5, 3.0e4, -2.0e4];

    /// **An unmoved start stores what its placement reads, and nothing
    /// else.** A rim whose start corner did not move keeps its whole
    /// range, and its sketch point is `place⁻¹` of the corner — at
    /// `Interval` bit for bit what that one map gives, so an exact
    /// corner on a translated placement stores width 0, near and a
    /// thousand metres out, and a tilted placement's corner pays only
    /// its own inverse. Turning the corner back through `I − R(−0)`
    /// first stored an ulp of the coordinates each side (6.7e-16 near,
    /// 2.3e-13 far), and through `R(0)·place` the rotation's diagonal
    /// enclosure (3.1e-14 near, 1.1e-11 far).
    #[test]
    fn an_unmoved_revolved_point_stores_what_its_placement_reads() {
        for at in [NEAR, FAR] {
            for (shape, mapped) in [
                ("translated", rim(at, Interval::from_f64)),
                ("tilted", tilted_rim(at, Interval::from_f64)),
            ] {
                let rim = parts(mapped);
                let corner = placed(&rim);
                let geom_brep::MappedCurve {
                    source: geom_brep::MappedSource::RevolvedPoint { point, angle, .. },
                    range,
                } = reauthored(mapped, corner, band())
                else {
                    panic!("a revolved point re-authors as one");
                };
                let read = rim.place.inverse().transform_point(corner);
                let bits = |e: Interval| (e.lo().to_bits(), e.hi().to_bits());
                assert_eq!(
                    (bits(point.x), bits(point.y)),
                    (bits(read.x), bits(read.y)),
                    "{shape} at {at:?}: the unmoved start stored {point:?}, not place⁻¹ of \
                     its corner {read:?}"
                );
                assert!(
                    range.start().is_none() && range.span().is_none(),
                    "{shape} at {at:?}: an unmoved rim's range moved: {range:?}"
                );
                assert_eq!(
                    bits(angle),
                    bits(Interval::from_f64(if shape == "tilted" {
                        1.9
                    } else {
                        core::f64::consts::TAU
                    })),
                    "{shape} at {at:?}: an unmoved rim's angle moved"
                );
                if shape == "translated" {
                    let stored = width(point.x).max(width(point.y));
                    assert!(
                        stored == 0.0,
                        "at {at:?} the exact corner re-authored to a sketch point {stored:e} wide"
                    );
                }
            }
        }
    }

    /// At `f64` an unmoved rim re-authors to its own data bit for bit:
    /// the whole range, the angle, and the point read straight off the
    /// placement.
    #[test]
    fn an_unmoved_revolved_point_reauthors_bit_for_bit_at_f64() {
        for at in [NEAR, FAR] {
            let mapped = rim(at, |x| x);
            let geom_brep::MappedCurve {
                source: geom_brep::MappedSource::RevolvedPoint { point, angle, .. },
                range,
            } = reauthored(mapped, placed(&parts(mapped)), band())
            else {
                panic!("a revolved point re-authors as one");
            };
            assert_eq!(
                (point.x.to_bits(), point.y.to_bits()),
                (2.0f64.to_bits(), 2.0f64.to_bits()),
                "at {at:?} the re-authored point moved: {point:?}"
            );
            assert_eq!(
                (angle.to_bits(), range.start(), range.span()),
                (core::f64::consts::TAU.to_bits(), None, None),
                "at {at:?} the re-authored sweep moved: {angle:e} over {range:?}"
            );
        }
    }

    /// **A turned start on a tilted far placement stores its sketch
    /// point within a few ulps of the coordinates of exact.** At `f64`,
    /// over 200 turns in `[−3, 3]`, the stored point is carried forward
    /// at `Interval` — placed, then turned by the `φ` re-authoring read,
    /// from the same `f64` data — and that enclosure's far endpoint
    /// bounds its distance from the corner, which is exact data. The
    /// placement is rigid, so that distance is the stored point's
    /// error. The turn is checked against the stored range's start over
    /// the angle, to a few ulps of the turn. Measured (an upper bound,
    /// the reference's own width included): 4.5e-13 at 1e3 and
    /// 4.4e-11 at 1e5, four and three ulps of the coordinates, under a
    /// five-ulp bar. A corner read back through the composite
    /// `(R(φ)·place)⁻¹` stores a point 9 and 6 ulps off, past it at both.
    #[test]
    fn a_turned_start_on_a_tilted_far_placement_stores_within_ulps_of_the_exact_read_back() {
        let iv = Interval::from_f64;
        for at in [FAR, FARTHER] {
            let mapped = tilted_rim(at, |x| x);
            let rim = parts(mapped);
            let lift = |p: Point3<f64>| Point3::new(iv(p.x), iv(p.y), iv(p.z));
            let place = rim.place;
            let place_iv = Affine3::from_parts(
                place.linear.map(iv),
                Vec3::new(
                    iv(place.translation.x),
                    iv(place.translation.y),
                    iv(place.translation.z),
                ),
            );
            let (q, n) = (rim.axis.origin, rim.axis.dir);
            let (mut ours, mut composite) = (0.0f64, 0.0f64);
            for k in 0..200 {
                let theta = -3.0 + 6.0 * f64::from(k) / 199.0;
                let corner = turned(&rim, theta);
                let a = n.get().normalize();
                let radial = |p: Point3<f64>| {
                    let v = p - q;
                    v - a * v.dot(a)
                };
                let (from, to) = (radial(mapped.eval(0.0)), radial(corner));
                let phi = a.dot(from.cross(to)).atan2(from.dot(to));
                let geom_brep::MappedCurve {
                    source: geom_brep::MappedSource::RevolvedPoint { point, angle, .. },
                    range,
                } = reauthored(mapped, corner, band())
                else {
                    panic!("a revolved point re-authors as one");
                };
                let read = range.start().expect("a turned start moves its range") * angle;
                assert!(
                    (read - phi).abs() <= 4.0 * f64::EPSILON * phi.abs().max(1.0),
                    "at {at:?}, turn {theta}: re-authoring read the turn {read}, not {phi}"
                );
                // The stored point carried forward exactly, enclosed:
                // placed, then turned by `φ`, at `Interval` from the
                // same `f64` data. The placement is rigid, so its
                // distance from the corner is the stored point's error.
                let off = |x: f64, y: f64| {
                    let f = Affine3::rotate_point_about_axis(
                        lift(q),
                        Vec3::new(iv(n.get().x), iv(n.get().y), iv(n.get().z)),
                        iv(phi),
                        place_iv.transform_point(Point3::new(iv(x), iv(y), iv(0.0))),
                    );
                    [(corner.x, f.x), (corner.y, f.y), (corner.z, f.z)]
                        .into_iter()
                        .map(|(c, r)| (c - r.lo()).abs().max((r.hi() - c).abs()))
                        .fold(0.0, f64::max)
                };
                ours = ours.max(off(point.x, point.y));
                let (main, _) = composed_reading(&rim, phi, corner);
                composite = composite.max(off(main.x, main.y));
            }
            let scale = at.iter().fold(0.0f64, |m, c| m.max(c.abs()));
            let ulp = scale.next_up() - scale;
            println!(
                "at {at:?}: stored point within {ours:e} of exact ({:.1} ulps), composite \
                 read-back {composite:e} ({:.1} ulps)",
                ours / ulp,
                composite / ulp
            );
            assert!(
                ours <= 5.0 * ulp,
                "at {at:?} a turned start stored a point {ours:e} from the exact read-back, \
                 over five ulps of the coordinates ({ulp:e} each; the composite read-back \
                 is {composite:e} off)"
            );
        }
    }

    /// **At `Interval` a turned start stores a thousand times tighter
    /// than composing the turn into the placement.** On the tilted far
    /// placement, at four turns, the stored sketch point is 2.3e-11 to
    /// 3.9e-11 wide, the turn's width times the radius, where the
    /// composite `(R(φ)·place)⁻¹` reads the same corner 3.5e-7 to
    /// 5.2e-7 wide, the turn's width times the coordinates. The corner
    /// is read at the ordinary band: its out-of-plane coordinate, read
    /// on the turned offset, fits inside it, where the composite's does
    /// not and the re-authoring escalates.
    #[test]
    fn a_turned_start_on_a_tilted_far_placement_stores_far_tighter_than_composing() {
        let iv = Interval::from_f64;
        for at in [FAR] {
            let mapped = lifted(tilted_rim(at, |x| x));
            let rim = parts(mapped);
            for theta in [0.3, 1.7, -1.1, -2.9] {
                let corner = turned(&rim, iv(theta));
                let geom_brep::MappedCurve {
                    source: geom_brep::MappedSource::RevolvedPoint { point, .. },
                    ..
                } = reauthored(mapped, corner, band())
                else {
                    panic!("a revolved point re-authors as one");
                };
                let (q, _) = composed_reading(&rim, main_turn(&rim, corner), corner);
                let ours = width(point.x).max(width(point.y));
                let main = width(q.x).max(width(q.y));
                println!("at {at:?}, turn {theta}: stored width {ours:e}, composed {main:e}");
                assert!(
                    ours <= 1e-3 * main,
                    "at {at:?} a start turned {theta} stored a point {ours:e} wide, over a \
                     thousandth of the composed placement's {main:e}"
                );
            }
        }
    }

    /// **A sketch line re-authored between two ends that coincide is
    /// refused, typed** ([`ReplaceFaceError::DeclaredLineCollapses`]):
    /// the line between them has no direction; between two ends whose
    /// difference overflows too
    /// ([`ReplaceFaceError::DeclaredLineBeyondRange`]). An end that is
    /// not finite reaches the sketch plane as NaN through the
    /// placement's inverse (`0·∞`), and refuses as not apart. Two ends apart re-author
    /// a whole line through them, the start verbatim.
    #[test]
    fn a_line_re_authored_onto_one_point_is_refused() {
        let line = geom_brep::MappedCurve::whole(geom_brep::MappedSource::PlacedSegment {
            segment: geom_brep::SketchSegment::Line(
                geom_brep::SketchLine::through(
                    geom_core::Point2::new(1.0, 0.0),
                    geom_core::Point2::new(1.0, 2.0),
                )
                .expect("two distinct points"),
            ),
            place: Affine3::identity(),
        });
        let carrier = Curve3::line(Point3::new(1.5, 0.0, 0.0), geom_core::UnitVec3::exact_y());
        let p = Point3::new(1.5, 1.0, 0.0);
        let edge = EdgeKey::default();
        assert!(
            matches!(
                reauthor(line, &carrier, (p, p), edge, band()),
                Err(ReplaceFaceError::DeclaredLineCollapses { .. })
            ),
            "both ends on one point"
        );
        assert!(
            matches!(
                reauthor(
                    line,
                    &carrier,
                    (Point3::new(1.5, -1e308, 0.0), Point3::new(1.5, 1e308, 0.0)),
                    edge,
                    band()
                ),
                Err(ReplaceFaceError::DeclaredLineBeyondRange { .. })
            ),
            "two ends whose difference overflows"
        );
        let q = Point3::new(1.5, 2.5, 0.0);
        let moved = reauthor(line, &carrier, (p, q), edge, band())
            .expect("two ends apart re-author a line");
        let start = moved.eval(0.0);
        assert_eq!(
            [start.x, start.y, start.z],
            [p.x, p.y, p.z],
            "the start, verbatim"
        );
        assert!(
            moved.eval(1.0).distance(q) <= 4.0 * f64::EPSILON * 2.5,
            "the end, to its rounding"
        );
    }

    /// **A segment's record ends where the moved edge ends**, whole, off
    /// a part of its sketch chord. An end off the sketch plane refuses,
    /// and the refusal names it.
    #[test]
    fn a_segment_re_authors_between_its_moved_ends() {
        let chord = geom_brep::MappedCurve::whole(geom_brep::MappedSource::PlacedSegment {
            segment: geom_brep::SketchSegment::Line(
                geom_brep::SketchLine::through(
                    geom_core::Point2::new(0.0, 0.0),
                    geom_core::Point2::new(4.0, 2.0),
                )
                .expect("two distinct points"),
            ),
            place: Affine3::translation(Vec3::new(1.0, 2.0, 3.0)),
        })
        .restrict(0.25, 0.75);
        let carrier = Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_x());
        let at = |ends| reauthor(chord, &carrier, ends, EdgeKey::default(), band());
        let (p, q) = (chord.eval(0.0), chord.eval(1.0));
        let up = Vec3::new(0.0, 0.0, 0.5);
        for (label, ends) in [
            ("the start moved", (Point3::new(1.5, 2.75, 3.0), q)),
            ("the end moved", (p, Point3::new(4.5, 3.25, 3.0))),
        ] {
            let moved = at(ends).expect(label);
            assert!(moved.range.is_whole(), "{label}");
            for (got, want) in [(moved.eval(0.0), ends.0), (moved.eval(1.0), ends.1)] {
                assert!(
                    got.distance(want) < 1e-14,
                    "{label}: {got:?}, want {want:?}"
                );
            }
        }
        for (named, ends) in [("moved start", (p + up, q)), ("moved end", (p, q + up))] {
            let Err(ReplaceFaceError::CarrierLaneUnsupported { what, .. }) = at(ends) else {
                panic!("an end off the plane refuses")
            };
            assert!(what.contains(named), "{what}");
        }
    }

    /// **An extruded point's record keeps to the part of its strut that
    /// the moved edge covers**, off a whole strut and off a part of one.
    #[test]
    fn a_strut_re_authors_over_its_moved_part() {
        let strut = geom_brep::MappedCurve::whole(geom_brep::MappedSource::ExtrudedPoint {
            point: geom_core::Point2::new(0.0, 0.0),
            place: Affine3::identity(),
            vec: Vec3::new(0.0, 0.0, 1.0),
        });
        let carrier = Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_z());
        let z = |z| Point3::new(0.0, 0.0, z);
        for range in [strut, strut.restrict(0.25, 0.75)] {
            let (p, q) = (range.eval(0.0), range.eval(1.0));
            for ends in [(z(-0.5), q), (z(0.5), q), (p, z(0.625)), (p, z(2.0))] {
                let moved = reauthor(range, &carrier, ends, EdgeKey::default(), band())
                    .expect("a strut's end moves along it");
                for (got, want) in [(moved.eval(0.0), ends.0), (moved.eval(1.0), ends.1)] {
                    assert!(got.distance(want) < 1e-15, "{got:?}, want {want:?}");
                }
            }
        }
    }

    /// The largest distance between `record` and `want` over the edge.
    fn off(record: &MappedCurve<f64>, want: impl Fn(f64) -> Point3<f64>) -> f64 {
        (0..=8)
            .map(|k| f64::from(k) / 8.0)
            .map(|s| record.eval(s).distance(want(s)))
            .fold(0.0, f64::max)
    }

    /// The records a STEP import states, each on a horizontal plane at the
    /// seam's start: a straight seam from `p` along `vec`, which lies in
    /// that plane or askew to it, and a turned one about the axis through
    /// the origin along `dir`, which the plane does not hold.
    fn imported_strut(p: Point3<f64>, vec: Vec3<f64>) -> MappedCurve<f64> {
        MappedCurve::whole(geom_brep::MappedSource::ExtrudedPoint {
            point: geom_core::Point2::new(0.0, 0.0),
            place: Affine3::translation(p - Point3::origin()),
            vec,
        })
    }
    fn imported_turn(
        p: Point3<f64>,
        dir: geom_core::UnitVec3<f64>,
        angle: f64,
    ) -> MappedCurve<f64> {
        MappedCurve::whole(geom_brep::MappedSource::RevolvedPoint {
            point: geom_core::Point2::new(0.0, 0.0),
            place: Affine3::translation(p - Point3::origin()),
            axis: geom::Line {
                origin: Point3::origin(),
                dir,
            },
            angle,
        })
    }

    /// **A strut follows its line whatever plane its point is stated on**:
    /// its ends along its vector, and the whole of it across, however little:
    /// red where whether an end moved has to be decided. Two ends on
    /// no one line along the vector refuse, and a vector of no length.
    #[test]
    fn a_strut_moves_along_and_across_its_vector_on_any_plane() {
        let p = Point3::new(1.0, 2.0, 3.0);
        let carrier = Curve3::line(p, geom_core::UnitVec3::exact_x());
        for vec in [Vec3::new(2.0, 0.0, 0.0), Vec3::new(1.0, 2.0, 2.0)] {
            let strut = imported_strut(p, vec);
            let at = |ends| reauthor(strut, &carrier, ends, EdgeKey::default(), band());
            let aside = Vec3::new(0.0, 1.0, -1.0);
            // The last two move by a hair, inside the band.
            let hair = 3.0 * band().zero();
            for (u0, u1, across) in [
                (-0.5, 1.0, 0.0),
                (0.0, 1.25, 0.0),
                (0.25, 0.75, 0.5),
                (0.0, 1.0 + hair, 0.0),
                (hair, 1.0, hair),
            ] {
                let on = |s: f64| p + aside * across + vec * (u0 + (u1 - u0) * s);
                let moved = at((on(0.0), on(1.0))).expect("it follows its line");
                assert!(off(&moved, on) < 1e-14, "{vec:?}, {u0} to {u1}");
            }
            let bent = at((p, p + vec + aside));
            assert!(
                matches!(bent, Err(ReplaceFaceError::CarrierLaneUnsupported { .. })),
                "{bent:?}"
            );
        }
        let none = imported_strut(p, Vec3::new(0.0, 0.0, 0.0));
        let got = reauthor(none, &carrier, (p, p), EdgeKey::default(), band());
        assert!(
            matches!(got, Err(ReplaceFaceError::CarrierLaneUnsupported { .. })),
            "{got:?}"
        );
    }

    /// **A turned point follows its circle whatever plane it is stated
    /// on**: each end turned about the axis, and the circle at another
    /// radius and height. Ends on two circles refuse, and one across the
    /// axis.
    #[test]
    fn a_turned_point_moves_about_its_axis_on_any_plane() {
        let askew = geom_core::UnitVec3::along(Vec3::new(2.0, -1.0, 2.0));
        for dir in [geom_core::UnitVec3::exact_z(), askew] {
            let a: Vec3<f64> = dir.get();
            let out = a.cross(Vec3::new(1.0, 1.0, 0.0)).normalize();
            let on = |r: f64, h: f64, turn: f64| {
                Affine3::rotate_point_about_axis(
                    Point3::origin(),
                    a,
                    turn,
                    Point3::origin() + a * h + out * r,
                )
            };
            let (sweep, start) = (1.5, on(2.0, 0.5, 0.0));
            let record = imported_turn(start, dir, sweep);
            let carrier = Curve3::circle(
                Point3::origin() + a * 0.5,
                a,
                geom_core::Size::fixture(2.0),
                out,
            );
            let at = |ends| reauthor(record, &carrier, ends, EdgeKey::default(), band());
            let hair = 3.0 * band().zero();
            for (r, h, t0, t1) in [
                (2.0, 0.5, 0.0, 1.75),
                (2.0, 0.5, -0.25, 1.5),
                (1.5, 0.5, 0.0, 1.5),
                (1.75, 0.875, 0.125, 1.25),
                // By a hair, inside the band.
                (2.0, 0.5, 0.0, 1.5 + hair),
                (2.0, 0.5 + hair, hair, 1.5),
            ] {
                let want = |s: f64| on(r, h, t0 + (t1 - t0) * s);
                let moved = at((want(0.0), want(1.0))).expect("it follows its circle");
                assert!(off(&moved, want) < 1e-14, "{a:?}: {r}, {h}, {t0} to {t1}");
            }
            for (label, end) in [
                ("another radius", on(1.5, 0.5, sweep)),
                ("another height", on(2.0, 0.75, sweep)),
                ("across the axis", on(-2.0, 0.5, sweep)),
            ] {
                let got = at((start, end));
                assert!(
                    matches!(got, Err(ReplaceFaceError::CarrierLaneUnsupported { .. })),
                    "{label}: {got:?}"
                );
            }
        }
    }

    /// **A record under a rigid shift is the same record, shifted**, a
    /// turned point's axis with it. Under a transport that is no shift it
    /// ends where the moved carrier does.
    #[test]
    fn a_carried_record_shifts_whole_or_is_drawn_between_the_carriers_ends() {
        let p = Point3::new(2.0, 0.0, 0.5);
        let turn = imported_turn(p, geom_core::UnitVec3::exact_z(), 1.5);
        let strut = imported_strut(p, Vec3::new(0.0, 0.0, 1.0));
        let circle = |r| {
            Curve3::circle(
                Point3::new(0.0, 0.0, 0.5),
                Vec3::unit_z(),
                geom_core::Size::fixture(r),
                Vec3::unit_x(),
            )
        };
        let line = |x| Curve3::line(Point3::new(x, 0.0, 0.5), geom_core::UnitVec3::exact_z());
        let by = Vec3::new(0.5, -1.0, 0.25);
        for (record, was, moved, end) in [
            (turn, circle(2.0), circle(1.25), 1.5),
            (strut, line(2.0), line(1.25), 1.0),
        ] {
            let carried = |delta, onto: &Curve3<f64>| {
                carried_record(record, delta, (onto, 0.0, end), EdgeKey::default(), band())
                    .expect("the record follows")
            };
            let shifted = carried(Some(by), &was);
            assert!(off(&shifted, |s| was.eval(end * s) + by) < 1e-15, "shifted");
            let drawn = carried(None, &moved);
            assert!(off(&drawn, |s| moved.eval(end * s)) < 1e-15, "drawn again");
        }
    }

    /// **A restricted arc re-authors on the turn its edge covers.** A
    /// 1.9π sketch arc restricted to `[0.1, 0.35]` covers 0.475π; offset
    /// concentrically, its moved ends subtend that same 0.475π at the
    /// centre. The re-authored segment is whole and turns 0.475π, the
    /// subtended angle read nearest the covered turn. Read nearest the
    /// whole 1.9π instead, it would turn 2.475π — more than a full turn,
    /// and off the moved end.
    #[test]
    fn a_restricted_arc_re_authors_on_its_covered_turn() {
        use core::f64::consts::PI;
        let on = |r: f64, theta: f64| geom_core::Point2::new(r * theta.cos(), r * theta.sin());
        let sweep = 1.9 * PI;
        let whole = geom_brep::MappedCurve::whole(geom_brep::MappedSource::PlacedSegment {
            segment: geom_brep::SketchSegment::Arc {
                a: on(1.0, 0.0),
                b: on(1.0, sweep),
                arc: Arc2 {
                    centre: geom_core::Point2::new(0.0, 0.0),
                    radius: 1.0,
                    sweep,
                },
            },
            place: Affine3::identity(),
        });
        let edge = whole.restrict(0.1, 0.35);
        let (t0, t1) = (0.1 * sweep, 0.35 * sweep);
        let lift = |p: geom_core::Point2<f64>| Point3::new(p.x, p.y, 0.0);
        let (p_start, p_end) = (lift(on(1.5, t0)), lift(on(1.5, t1)));
        let carrier = Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(1.5),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let moved = reauthor(edge, &carrier, (p_start, p_end), EdgeKey::default(), band())
            .expect("a concentric offset of a sketch arc re-authors");
        assert!(moved.range.is_whole(), "the re-authored segment is whole");
        let geom_brep::MappedSource::PlacedSegment {
            segment: geom_brep::SketchSegment::Arc { arc, .. },
            ..
        } = moved.source
        else {
            panic!("a placed arc re-authors as one");
        };
        let covered = 0.25 * sweep;
        assert!(
            (arc.sweep - covered).abs() < 1e-12,
            "the re-authored sweep is {} rad, not the covered {covered} rad",
            arc.sweep
        );
        for (s, want) in [
            (0.0, p_start),
            (0.5, lift(on(1.5, 0.5 * (t0 + t1)))),
            (1.0, p_end),
        ] {
            let got = moved.eval(s);
            assert!(
                got.distance(want) < 1e-12,
                "the re-authored arc at s = {s} is {got:?}, off the moved edge's {want:?}"
            );
        }
    }
}
