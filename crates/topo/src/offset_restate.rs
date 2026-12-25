//! An edge's description re-stated for an offset — the rules the three
//! offset doors ([`crate::replace_faces_offset`],
//! [`crate::offset_charts_together`],
//! [`crate::offset_planes_together`]) share, in one
//! home none of them owns.
//!
//! A door here moves some charts and holds others; each side of an
//! edge is the key it wears and whether its chart moves
//! ([`chart_moves`]). A declaration is 3-space sketch data and travels
//! with the edge: [`carried_record`] where the door transports the
//! edge, [`reauthor`] where it reads the edge between solved corners.

use geom::Curve3;
use geom_brep::{EdgeAuthority, EdgeDescription, EdgeDescriptionSpec, MappedCurve};
use geom_core::k_stats::decide;
use geom_core::{
    Affine3, Arc2, Band, Decide, InfSpeed, Margin, Point3, Real, Sign, UnitVec3, Vec3,
};

use crate::entity::EdgeKey;
use crate::geometry::SurfaceKey;
use crate::replace_face::ReplaceFaceError;

geom_core::decisions! {
    /// Whether a chart asked to offset moves.
    pub enum OffsetRestateRead {
        /// The distance asked for is not zero.
        ChartMotion,
        /// An edge keeps the turn it had.
        KeepTurn,
        /// A segment's start is on its sketch plane.
        ReauthorSegmentStart,
        /// A segment's end is on its sketch plane.
        ReauthorSegmentEnd,
        /// A recorded extrusion has a rise.
        ReauthorRise,
        /// An extrusion's start is where it was recorded.
        ReauthorExtrudeStart,
        /// An extrusion's end is where it was recorded.
        ReauthorExtrudeEnd,
        /// An end's plane holds the axis.
        ReauthorPlane,
        /// A revolution's end is where it was recorded.
        ReauthorEnd,
        /// A revolution's end moved by some angle.
        ReauthorAzimuth,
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
    let read = geom_brep::reask_pair(surfaces, carrier, (t0, t1), reach, None, band)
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
    geom_brep::reask_chart(surfaces, carrier, (t0, t1), reach, band)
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
/// over `(t0, t1)`**: moved bodily under the rigid shift `delta`, and,
/// where the transport is none, a revolved point's drawn again between the
/// edge's ends: its circle stays about its own axis.
///
/// # Errors
///
/// [`ReplaceFaceError::CarrierLaneUnsupported`] for a revolved point under
/// a shift, and for any other record under a transport that is none; and
/// as [`reauthor`].
pub(crate) fn carried_record<T: Decide>(
    mapped: MappedCurve<T>,
    delta: Option<Vec3<T>>,
    (carrier, t0, t1): (&Curve3<T>, T, T),
    edge: EdgeKey,
    band: Band,
) -> Result<MappedCurve<T>, ReplaceFaceError<T>> {
    let refuse = |what| ReplaceFaceError::CarrierLaneUnsupported { edge, what };
    match (delta, mapped.source) {
        (Some(delta), _) => translate_mapped(mapped, delta).ok_or(refuse(
            "it was swept by a rotation, and its sweep does not shift with the face",
        )),
        (None, geom_brep::MappedSource::RevolvedPoint { .. }) => {
            let ends = (carrier.eval(t0), carrier.eval(t1));
            reauthor(mapped, carrier, ends, edge, band)
        }
        (None, _) => Err(refuse(
            "its declared sketch record cannot follow the face, whose offset is not a rigid shift",
        )),
    }
}

/// **The sketch record of an edge whose carrier stayed and whose ends
/// moved to `ends`**, drawn again between them.
///
/// # Errors
///
/// [`ReplaceFaceError::CarrierLaneUnsupported`] for a sketch arc and a
/// sketch ellipse; and as [`reauthor`].
pub(crate) fn record_between<T: Decide>(
    mapped: MappedCurve<T>,
    carrier: &Curve3<T>,
    ends: (Point3<T>, Point3<T>),
    edge: EdgeKey,
    band: Band,
) -> Result<MappedCurve<T>, ReplaceFaceError<T>> {
    match mapped.source {
        geom_brep::MappedSource::PlacedSegment {
            segment: geom_brep::SketchSegment::Arc { .. } | geom_brep::SketchSegment::Ellipse { .. },
            ..
        } => Err(ReplaceFaceError::CarrierLaneUnsupported {
            edge,
            what: "it is drawn from a sketch arc, which the offset cannot redraw between its \
                   moved ends",
        }),
        _ => reauthor(mapped, carrier, ends, edge, band),
    }
}

/// `mapped` under the translation `delta` — the placement's own
/// translation absorbs it. `None` on the rotation family, whose
/// trajectory is not a rigid function of the placement's translation.
fn translate_mapped<T: Real>(
    mapped: geom_brep::MappedCurve<T>,
    delta: Vec3<T>,
) -> Option<geom_brep::MappedCurve<T>> {
    let shifted = |place: Affine3<T>| Affine3::from_parts(place.linear, place.translation + delta);
    let source = match mapped.source {
        geom_brep::MappedSource::PlacedSegment { segment, place } => {
            geom_brep::MappedSource::PlacedSegment {
                segment,
                place: shifted(place),
            }
        }
        geom_brep::MappedSource::ExtrudedPoint { point, place, vec } => {
            geom_brep::MappedSource::ExtrudedPoint {
                point,
                place: shifted(place),
                vec,
            }
        }
        geom_brep::MappedSource::RevolvedPoint { .. } => return None,
    };
    Some(geom_brep::MappedCurve {
        source,
        range: mapped.range,
    })
}

/// A mapped description re-authored in its own sketch plane from the
/// two points the moved edge runs between.
///
/// A SEGMENT is written afresh, whole, between the two points, each
/// decided on its sketch plane: a LINE takes them, and an ARC takes them, the moved carrier itself (its
/// centre and radius), and the included angle the points subtend at
/// that centre — the offset of a meridian arc is concentric, so the
/// centre is the datum that does not move and the sweep is what the
/// endpoints say it is, on the turn of the edge it replaces: the
/// subtended angle is read nearest the turn that edge covers (the
/// segment's sweep times its range's span), so a half turn (a
/// pole-to-pole meridian) keeps its side of the atan2 cut. A POINT's
/// trajectory — extruded along a vector, or revolved about an axis —
/// is the same trajectory of the moved point: the vector and the axis
/// are the operand's own conventional data and are carried. A revolved
/// point's edge stays a circle about that axis, so the rotation of the
/// moved corner IS the moved latitude circle; what an offset can move is
/// where on that circle each end stands. A moved meridian cap stops
/// containing the axis and turns the corner on it out of its old
/// sketch plane, so each end's out-of-plane coordinate — a length — is
/// decided: an end still in its plane keeps its azimuth, and an end
/// turned out of it moves its end of the sweep range by the turn over
/// the angle, the placement staying as built. A start turned onto its
/// own azimuth and still out of the plane — a sketch plane that does
/// not contain the axis — refuses typed. Refuses also an arc
/// whose moved carrier is no circle to subtend at, and an ellipse arc,
/// whose offset is no ellipse.
pub(crate) fn reauthor<T: Decide>(
    mapped: geom_brep::MappedCurve<T>,
    carrier: &Curve3<T>,
    ends: (Point3<T>, Point3<T>),
    edge: EdgeKey,
    band: Band,
) -> Result<geom_brep::MappedCurve<T>, ReplaceFaceError<T>> {
    let refuse = |what: &'static str| ReplaceFaceError::CarrierLaneUnsupported { edge, what };
    let (p_start, p_end) = ends;
    let range = mapped.range;
    Ok(match mapped.source {
        geom_brep::MappedSource::PlacedSegment { segment, place } => {
            let inv = place.inverse();
            for (name, p, what) in [
                (
                    OffsetRestateRead::ReauthorSegmentStart,
                    p_start,
                    "its moved start stands off the plane its sketch record is drawn in",
                ),
                (
                    OffsetRestateRead::ReauthorSegmentEnd,
                    p_end,
                    "its moved end stands off the plane its sketch record is drawn in",
                ),
            ] {
                match decide(name, Margin::of(inv.transform_point(p).z), band) {
                    Ok(Sign::Zero) => {}
                    Ok(_) => return Err(refuse(what)),
                    Err(source) => {
                        return Err(ReplaceFaceError::Escalated {
                            source: source.erased(),
                        });
                    }
                }
            }
            let flat = |p: Point3<T>| {
                let q = inv.transform_point(p);
                geom_core::Point2::new(q.x, q.y)
            };
            let (a, b) = (flat(p_start), flat(p_end));
            geom_brep::MappedCurve::whole(geom_brep::MappedSource::PlacedSegment {
                segment: match segment {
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
                        let radius = circle.radius();
                        #[expect(
                            clippy::disallowed_methods,
                            reason = "a reporter into a centre-form format: a sketch arc written back is an `Arc2` about its centre"
                        )]
                        let centre = flat(circle.centre().coordinates());
                        #[expect(
                            clippy::disallowed_methods,
                            reason = "a decision on the circle's stored centre (the turn the arc keeps, `keep_turn`), owed a reading through the position (work/conic/a-circles-centre-is-read-as-a-datum-under-the-conic-gate.md)"
                        )]
                        let about = flat(circle.frame().origin());
                        let (u, v) = (a - about, b - about);
                        let covered = range.span().map_or(was.sweep, |span| was.sweep * span);
                        geom_brep::SketchSegment::Arc {
                            a,
                            b,
                            arc: Arc2 {
                                // atan2: turn — the angle between two directions, atan2(cross, dot)
                                centre,
                                radius,
                                sweep: keep_turn(
                                    covered,
                                    u.perp_dot(v).atan2(u.dot(v)),
                                    InfSpeed::new(radius),
                                    edge,
                                    band,
                                )?,
                            },
                        }
                    }
                },
                place,
            })
        }
        geom_brep::MappedSource::ExtrudedPoint { place, vec, .. } => {
            // Each moved end's station `u` along the whole strut, `p =
            // place(point) + vec·u`: its height off the sketch plane
            // over the vector's own. An end still at its station keeps
            // it, decided on the height it would be off by — a length;
            // a moved one shifts its end of the range by that height
            // over the rise.
            let inv = place.inverse();
            let rise = inv.transform_vec(vec).z;
            match decide(OffsetRestateRead::ReauthorRise, Margin::of(rise), band) {
                Ok(Sign::Positive | Sign::Negative) => {}
                Ok(Sign::Zero) => {
                    return Err(refuse(
                        "an extruded point whose extrusion vector lies in its own sketch \
                         plane, so no station along it is read",
                    ));
                }
                Err(source) => {
                    return Err(ReplaceFaceError::Escalated {
                        source: source.erased(),
                    });
                }
            }
            let shift_as = |name: OffsetRestateRead, p: Point3<T>, station: Option<T>| {
                let height = inv.transform_point(p).z;
                let off = match station {
                    None => height,
                    Some(u) => height - rise * u,
                };
                match decide(name, Margin::of(off), band) {
                    Ok(Sign::Zero) => Ok(None),
                    Ok(_) => Ok(Some(off / rise)),
                    Err(source) => Err(ReplaceFaceError::Escalated {
                        source: source.erased(),
                    }),
                }
            };
            let range = range.moved(
                shift_as(
                    OffsetRestateRead::ReauthorExtrudeStart,
                    p_start,
                    range.start(),
                )?,
                shift_as(
                    OffsetRestateRead::ReauthorExtrudeEnd,
                    p_end,
                    Some(range.at(T::one())),
                )?,
            );
            let q = inv.transform_point(match range.start() {
                None => p_start,
                Some(u) => p_start - vec * u,
            });
            geom_brep::MappedCurve {
                source: geom_brep::MappedSource::ExtrudedPoint {
                    point: geom_core::Point2::new(q.x, q.y),
                    place,
                    vec,
                },
                range,
            }
        }
        geom_brep::MappedSource::RevolvedPoint {
            place, axis, angle, ..
        } => {
            // A corner read on the sketch plane turned `theta` about
            // the axis: turned back on its offset from the axis, then
            // through `place⁻¹` — `place` itself at a whole sweep's
            // exact start. A moved start is read on its own plane
            // turned by the measured turn, and its range moves by that
            // turn over the angle.
            let inv = place.inverse();
            let read = |theta: Option<T>, p: Point3<T>| {
                inv.transform_point(match theta {
                    None => p,
                    Some(theta) => geom_core::Affine3::rotate_point_about_axis(
                        axis.origin,
                        axis.dir.get(),
                        -theta,
                        p,
                    ),
                })
            };
            let turn_as = |name, theta: Option<T>, s: T, moved: Point3<T>| {
                azimuth_turn_as(
                    name,
                    read(theta, moved).z,
                    axis,
                    mapped.eval(s),
                    moved,
                    band,
                )
            };
            let start = range.start().map(|u| u * angle);
            let start_turn = turn_as(OffsetRestateRead::ReauthorPlane, start, T::zero(), p_start)?;
            let end_turn = turn_as(
                OffsetRestateRead::ReauthorEnd,
                Some(range.at(T::one()) * angle),
                T::one(),
                p_end,
            )?;
            let read_at = match (start, start_turn) {
                (start, None) => start,
                (None, Some(phi)) => Some(phi),
                (Some(start), Some(phi)) => Some(start + phi),
            };
            let range = range.moved(
                start_turn.map(|phi| phi / angle),
                end_turn.map(|phi| phi / angle),
            );
            let q = read(read_at, p_start);
            if start_turn.is_some() {
                match decide(OffsetRestateRead::ReauthorAzimuth, Margin::of(q.z), band) {
                    Ok(Sign::Zero) => {}
                    Ok(_) => {
                        return Err(refuse(
                            "a revolved point's moved corner stands out of its family's sketch \
                             plane even turned to its own azimuth, so no rotation of the sketch \
                             point passes through it",
                        ));
                    }
                    Err(source) => {
                        return Err(ReplaceFaceError::Escalated {
                            source: source.erased(),
                        });
                    }
                }
            }
            geom_brep::MappedCurve {
                source: geom_brep::MappedSource::RevolvedPoint {
                    point: geom_core::Point2::new(q.x, q.y),
                    place,
                    axis,
                    angle,
                },
                range,
            }
        }
    })
}

/// How far about the axis a revolved point's end moved: `None` when the
/// moved corner still stands in that end's own sketch plane (`off`, its
/// out-of-plane coordinate there, a length, decided under `name`), and
/// otherwise the signed turn about `axis` from the old corner's
/// azimuth to the moved one's.
fn azimuth_turn_as<N: geom_core::decision::Names, T: Decide>(
    name: N,
    off: T,
    geom::Line { origin, dir }: geom::Line<T>,
    old: Point3<T>,
    moved: Point3<T>,
    band: Band,
) -> Result<Option<T>, ReplaceFaceError<T>> {
    match decide(name, Margin::of(off), band) {
        Ok(Sign::Zero) => Ok(None),
        Ok(_) => {
            let a = UnitVec3::squared(dir.get());
            let axis_line = geom::Line { origin, dir: a };
            let radial = |p: Point3<T>| axis_line.offset(p);
            let (from, to) = (radial(old), radial(moved));
            // atan2: turn — the angle between two directions, atan2(cross, dot)
            Ok(Some(a.get().dot(from.cross(to)).atan2(from.dot(to))))
        }
        Err(source) => Err(ReplaceFaceError::Escalated {
            source: N::erase(source),
        }),
    }
}

/// **The turn-keeping rule**: a re-read sweep `read` of a periodic
/// carrier, taken the whole number of turns from it that lands nearest
/// the `old` sweep it replaces — the moved edge keeps the old one's
/// side of every cut. Shared by [`forward_window`] and an arc's
/// re-authored sweep in [`reauthor`].
///
/// The number of turns is decided as structure
/// ([`geom_brep::Period::decide`]): sign decisions at the half-turn
/// marks of `read − old`, metered at `rate` ([`Margin::metered`]), so
/// it is a literal at every scalar, and [`forward_window`]'s
/// `OffsetAxialRead::EdgeTurn` reads `kept − read` as the constant it is. A mark decided either way admits
/// a turn, so the rate is the carrier's speed FLOOR ([`param_speeds`]'
/// rule for a decision whose sign admits); an arc's re-authored sweep
/// meters at its circle's radius.
///
/// **Why a miss refuses rather than reading both branches** (as
/// `chart_region`'s fold and `solid_contain`'s torus walk do): the two
/// branches astride a mark keep two forward spans a whole turn apart,
/// two different moved edges, so no answer is shared to keep.
///
/// # Errors
///
/// - [`ReplaceFaceError::Escalated`] where a mark is in band.
/// - [`ReplaceFaceError::CarrierLaneUnsupported`] where a mark decides Zero.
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
        Err(geom_brep::BranchMiss::OnMark(_)) => Err(ReplaceFaceError::CarrierLaneUnsupported {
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
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;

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
                // `(1, 0.4, 0)` over its length, lifted, then turned by the
                // rigid `place`.
                dir: {
                    let len = 1.16_f64.sqrt();
                    geom_core::UnitVec3::checked(Vec3::new(1.0 / len, 0.4 / len, 0.0))
                        .fixture_at(&lift)
                        .through_isometry(place.linear)
                        .0
                },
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
