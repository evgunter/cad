//! **How two faces that may touch are read at rest**: the line or circle their
//! carriers are tangent along, whether both faces hold any of it, and the
//! `Tangent` table along it. Each reads a body, faces and a band, and nothing of
//! a Boolean. The census asks them of a body's own faces, and the Boolean's glue
//! door of a face of each operand.

// census-origin: crates/topo/src/boolean/mod.rs (the readings at rest, which it
// declared)

use geom_brep::PairSide;
use geom_core::decision::Escalation;
use geom_core::{Band, Decide, Indeterminate, Margin, MarginDiag, Point3, Real, Sign};

use crate::body::Body;
use crate::contact_verify;
use crate::entity::FaceKey;
use crate::faces_meet::{FacesMeet, faces_meet, meet_ball};
use crate::line_runs::{FaceUnread, LineRun, line_runs_through_faces, line_through_both_faces};
use crate::tangent_line::ReaderFault;

geom_core::decisions! {
    /// Whether two faces that touch hold any of the line or circle they
    /// touch along.
    pub enum TouchLocusRead {
        /// Two faces' extents overlap along a tangent line.
        LineOverlap,
        /// A face stands off the circle its carrier would touch the other
        /// along.
        OffTouch,
        /// A face's axis is along the line or circle that it touches along.
        RunAxis,
    }
}

/// **The closed-form tangent line of two faces' carriers** (DEV-1,
/// [`geom_brep::tangent_locus`]: plane × cylinder of either section along
/// a ruling, parallel cylinders) and both faces' extents along it: the one
/// witness a glued tangency (`boolean::verify_distinct`) and a
/// face–face record on two carriers at rest ([`tangent_pair_at_rest`])
/// are verified along.
pub(crate) struct TangentLine<T: Real> {
    /// The line, `origin + t·dir` with `dir` unit.
    pub(crate) carrier: geom::Curve3<T>,
    /// The union of the two faces' extents along it, widened by the
    /// band's pad ([`crate::tangent_line::witness_pad`]).
    pub(crate) span: (T, T),
    /// Where both faces' extents along it meet: empty where `.0 > .1`.
    pub(crate) overlap: (T, T),
    /// The margin that decided the carriers tangent.
    pub(crate) gap: MarginDiag,
}

/// [`TangentLine`] of `fa` on `a` and `fb` on `b`, their surfaces given,
/// the carriers read across `reach` ([`crate::tangent_line::of_faces`]),
/// the two faces' meet (`boolean::tangent_extent`).
///
/// # Errors
///
/// The outer [`UnreadFace`] where a face's extent or boundary cannot be
/// read; the inner [`geom_brep::TangentLocusError`] where the carriers
/// derive no line.
pub(crate) fn tangent_line<T: geom_brep::ScalarLanes>(
    (a, fa, sa): (&Body<T>, FaceKey, &geom::Surface<T>),
    (b, fb, sb): (&Body<T>, FaceKey, &geom::Surface<T>),
    reach: geom_brep::ExtentBall<T>,
    band: Band,
) -> Result<Result<TangentLine<T>, geom_brep::TangentLocusError>, UnreadFace> {
    match crate::tangent_line::of_faces((a, fa, sa), (b, fb, sb), reach, band) {
        Ok(geom_brep::TangentLocus::Line { line, gap, .. }) => {
            let (span, overlap) = witness_span(a, fa, b, fb, &line, band)?;
            Ok(Ok(TangentLine {
                carrier: geom::Curve3::Line(line),
                span,
                overlap,
                gap,
            }))
        }
        Err(e) => Ok(Err(e)),
    }
}

/// What a face–face record on two carriers reads at rest
/// ([`tangent_pair_at_rest`]).
pub(crate) enum RestTangent<T: Real> {
    /// The two faces' extents along their tangent line are definitely
    /// disjoint or meet at one point, as the glue door reads them
    /// (`boolean::locus_through_both_faces`): no span of the line is in both,
    /// so their interiors do not meet along it. Or the two carriers are
    /// walls on parallel axes that meet nowhere
    /// ([`geom_brep::TangentLocusError::NoMeeting`]).
    // The Boolean has another `Apart`, which this is not.
    // engine-leaves: row work/ciw/census-engine-items-are-private-to-their-engine
    Apart,
    /// The two carriers derive no closed-form tangent line
    /// ([`geom_brep::TangentLocusError::Unsupported`]) and no coaxial
    /// circle ([`geom_brep::coaxial_tangent`]), and the line's reading did
    /// not decide them crossed ([`geom_brep::Crossed`]). `skew`: they are two
    /// cylinders whose axes are definitely not parallel
    /// ([`geom_brep::Crossed::Skew`]), tangent, if anywhere, at one point
    /// of the axes' common perpendicular, which the point-touch lane
    /// reads; otherwise the pair is outside the locus lane.
    NoLocus {
        /// Two cylinders on skew axes.
        skew: bool,
    },
    /// The two carriers are definitely not tangent
    /// ([`geom_brep::TangentLocusError::NotTangent`]): what the census
    /// reads against a record ([`crate::ContactVerdict::NotTangent`]).
    NotTangent(crate::contact::ContactVerdict),
    /// The faces' extents along the locus meet over `overlap` (a coaxial
    /// circle's whole turn); whether the locus lies in the two faces there
    /// is the caller's to read ([`rest_line_in_both_faces`]), and only then
    /// whether the table holds along it ([`tangent_table_at_rest`]).
    Locus {
        /// The tangent line, or a coaxial pair's tangent circle.
        carrier: geom::Curve3<T>,
        /// The parameter span both faces' extents hold.
        overlap: (T, T),
        /// The extent the touch along it is read over ([`touch_reach_of`]).
        reach: contact_verify::TouchReach<T>,
    },
}

/// What a search for tangent lines makes of the pair: clear where the two
/// faces are decided to share no span of one, standing where one may lie in
/// both, and unread where no reading of the two carriers is built.
impl<T: Real> From<RestTangent<T>> for geom_core::k_stats::CandidateRead {
    fn from(rest: RestTangent<T>) -> Self {
        match rest {
            RestTangent::Apart
            | RestTangent::NotTangent(_)
            | RestTangent::NoLocus { skew: true } => Self::Clear,
            RestTangent::Locus { .. } => Self::Stands,
            RestTangent::NoLocus { skew: false } => Self::Unread,
        }
    }
}

/// **A face–face record on two carriers, read at rest** (C3): the
/// closed-form line their carriers derive ([`tangent_line`]) and the two
/// faces' extents along it. The `Tangent` table along it, material
/// sides included, is [`tangent_table_at_rest`], which reads only a
/// line known to run through both faces ([`RestLineInBothFaces`]): a
/// pair the line misses does not meet, whatever its sides.
///
/// # Errors
///
/// [`crate::contact::ContactRefusal::Escalated`] where a margin is in
/// band, and `NotCertifiable` where the tangent line cannot be read
/// (naming why).
///
/// # Panics
///
/// Where `fa` or `fb`, faces the census or a record names, does not
/// resolve.
pub(crate) fn tangent_pair_at_rest<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    fa: FaceKey,
    fb: FaceKey,
    band: Band,
) -> Result<RestTangent<T>, crate::contact::ContactRefusal> {
    use crate::contact::ContactRefusal;
    let ((sa, _), (sb, _)) = (record_face(body, fa), record_face(body, fb));
    // Read over the two faces' meet, the extent a touch is used over
    // (`[topology.tiers]`, tier 3′'s consumed extent): a face whose cover
    // does not read leaves no meet, and the pair is unread.
    let unmet = |_| MEET_UNREAD;
    let faces = faces_meet((body, fa), (body, fb), band).map_err(unmet)?;
    let reach = meet_ball(&faces.meet).map_err(unmet)?;
    // A face the line's reading could not read: a reading that failed,
    // not a pair outside every lane.
    let line = tangent_line((body, fa, sa), (body, fb, sb), reach, band).map_err(|e| {
        ContactRefusal::NotCertifiable {
            what: e.what,
            reach: crate::contact::ContactReach::Unread,
        }
    })?;
    let line = match line {
        Ok(line) => line,
        Err(geom_brep::TangentLocusError::Escalated(margin)) => {
            return Err(ContactRefusal::Escalated {
                diag: margin.reading(),
            });
        }
        Err(geom_brep::TangentLocusError::NotTangent { apart, decided, .. }) => {
            return Ok(RestTangent::NotTangent(
                crate::contact::ContactVerdict::NotTangent { apart, by: decided },
            ));
        }
        Err(geom_brep::TangentLocusError::NoMeeting) => return Ok(RestTangent::Apart),
        Err(geom_brep::TangentLocusError::Unread { what }) => {
            return Err(ContactRefusal::NotCertifiable {
                what,
                reach: crate::contact::ContactReach::Unread,
            });
        }
        Err(geom_brep::TangentLocusError::Unsupported { crossed, .. }) => {
            return match coaxial_pair_at_rest((sa, sb), &faces, reach, band)? {
                RestTangent::NoLocus { skew: false } => Ok(crossed_at_rest(crossed)),
                read => Ok(read),
            };
        }
    };
    let (t0, t1) = line.overlap;
    match tangent_extents_meet((t0, t1), band) {
        Ok(true) => {}
        Ok(false) => return Ok(RestTangent::Apart),
        Err(why) => return Err(ContactRefusal::Escalated { diag: why.erased() }),
    }
    Ok(RestTangent::Locus {
        reach: touch_reach_of(&faces, (&line.carrier, line.overlap), band).map_err(unmet)?,
        carrier: line.carrier,
        overlap: line.overlap,
    })
}

/// The refusal of a face pair whose two faces' meet does not read: a
/// face with no cover or no surface, or a meet whose ball does not.
pub(crate) const MEET_UNREAD: crate::contact::ContactRefusal =
    crate::contact::ContactRefusal::NotCertifiable {
        what: "the two faces' meet does not read: a face has no cover or no surface, or the \
               meet's ball does not read",
        reach: crate::contact::ContactReach::Unread,
    };

/// **The extent a face pair's touch along `locus` is read over**
/// ([`contact_verify::TouchReach`], tier 3′): the two faces' meet's
/// diameter, and how far both faces run off the locus, a line or a
/// coaxial circle ([`geom_brep::shared_run()`]), each face's run its own
/// sheet's ([`face_run`]). The one spelling of the rule, at the glue door,
/// at rest and at [`contact_verify::tangent_pair_relation`], each over the
/// faces' covers it has read ([`faces_meet`]).
///
/// The common normal is the first face's surface's at one point of the
/// locus, and the direction across it is read there. Neither varies along
/// the locus: along a tangent line the carriers it reads (a plane, a
/// cylinder whose ruling it is) keep one normal and one chart direction
/// across it, and round a coaxial circle every carrier it reads is a
/// surface of revolution about the circle's axis. A face's boundary may
/// vary along the locus (a trim that leans, a ring, a band beside a
/// complementary band): each face's run is the enclosure of its first exit
/// over the whole locus ([`geom_brep::FaceRun::of_chart`]), its nearest
/// boundary and its farthest, and the run answers only where the two ends
/// agree.
///
/// # Errors
///
/// [`geom_brep::PairSide::First`] where the first face's surface does not
/// resolve, and [`geom_brep::PairSide::Second`] where the meet's ball does
/// not read.
pub(crate) fn touch_reach_of<T: geom_brep::ScalarLanes>(
    faces: &FacesMeet<'_, T>,
    (locus, (t0, t1)): (&geom::Curve3<T>, (T, T)),
    band: Band,
) -> Result<contact_verify::TouchReach<T>, geom_brep::PairSide> {
    let whole = meet_ball(&faces.meet)?.diameter();
    let [(a, fa), (b, fb)] = faces.faces;
    let surface = a
        .proven_face(fa)
        .surface()
        .map_err(|_| geom_brep::PairSide::First)?;
    let at = locus.ders1(T::zero()).0;
    let normal = geom_brep::implicit_gradient(surface, at);
    let site = locus.as_line().map(|line| RunSite::Line(line)).or_else(|| {
        locus.as_circle().and_then(|circle| {
            match crate::rim_wedge::Rim::of_circle(circle).around() {
                geom::cover::Around::Circle(core) => Some(RunSite::Circle(core)),
                _ => None,
            }
        })
    });
    let [ca, cb] = &faces.covers;
    let mut sides = None;
    let across = match site {
        None => geom_brep::SharedRun::Unread(geom_brep::RunUnread::Locus),
        Some(site) => {
            let run_locus = match site {
                RunSite::Line(line) => geom_brep::RunLocus::line(line, normal),
                RunSite::Circle(core) => geom_brep::RunLocus::circle(core, at, normal),
            };
            // A tangent line's runs through both faces' interiors, between
            // each face's own boundary crossings of it, the reading the glue
            // door and the census's confirm make
            // ([`line_runs_through_faces`]); a coaxial circle is read
            // over its whole turn, and has no ends.
            let runs = match locus.as_line() {
                None => Ok(Vec::new()),
                Some(_) => line_runs_through_faces(
                    faces.faces,
                    locus,
                    (t0, t1),
                    (band, true),
                    |_, why: FaceUnread, held: &mut Vec<_>| held.push(why.reading()),
                )
                .map(|runs| {
                    runs.into_iter()
                        .map(|LineRun { span: (r0, r1), .. }| {
                            (locus.ders1(r0).0, locus.ders1(r1).0)
                        })
                        .collect::<Vec<_>>()
                }),
            };
            match runs {
                // A station or a crossing in band of a face's boundary: the
                // two faces run beside each other a sliver of the locus.
                Err(why) if why.iter().any(Option::is_some) => {
                    why.into_iter().flatten().next().map_or(
                        geom_brep::SharedRun::Unread(geom_brep::RunUnread::Crossings),
                        geom_brep::SharedRun::InBand,
                    )
                }
                Err(_) => geom_brep::SharedRun::Unread(geom_brep::RunUnread::Crossings),
                // A line the two faces hold no run of: they meet along no
                // length of it, only where they cross it.
                Ok(runs) if runs.is_empty() && locus.as_line().is_some() => {
                    geom_brep::SharedRun::NoLength
                }
                Ok(runs) => {
                    let read = |face, cover| {
                        face_run(face, cover, (&site, at, normal, &runs), whole, band)
                    };
                    match (read((a, fa), ca), read((b, fb), cb)) {
                        (Ok(ra), Ok(rb)) => {
                            sides = Some(RunSides {
                                across: run_locus.across(),
                                runs: geom_brep::shared_run_by_side((ra, rb), &run_locus, band),
                            });
                            geom_brep::shared_run((ra, rb), &run_locus, band)
                        }
                        (Err(why), _) | (_, Err(why)) => why,
                    }
                }
            }
        }
    };
    Ok(contact_verify::TouchReach {
        whole,
        across,
        sides,
    })
}

/// **How far a glued tangency's two faces both run off the locus the door
/// kept, side by side** (`boolean::GluedPairs::shared_run`): the arm a sector
/// reading of one direction off the locus is levered at
/// (`boolean::sectors::SecondArm`). The pair's own run, the greater side, is
/// the census's and the table's ([`contact_verify::TouchReach`]).
#[derive(Clone, Copy, Debug)]
pub(crate) enum GluedRun<T: geom_core::Real> {
    /// The faces' runs read: each side's run.
    Sides(RunSides<T>),
    /// The faces share no length of the locus
    /// ([`geom_brep::SharedRun::NoLength`]).
    NoLength,
    /// The pair's run is in the sliver band where the faces' runs, or the
    /// line's crossings, are read.
    InBand(Indeterminate),
    /// The run does not read, or straddles.
    Unread,
}

impl<T: geom_core::Real> GluedRun<T> {
    /// The glued run a touch's reach reads ([`touch_reach_of`]).
    pub(crate) fn of(reach: &contact_verify::TouchReach<T>) -> Self {
        match (reach.sides, reach.across) {
            (Some(sides), _) => Self::Sides(sides),
            (None, geom_brep::SharedRun::NoLength) => Self::NoLength,
            (None, geom_brep::SharedRun::InBand(diag)) => Self::InBand(diag),
            (None, _) => Self::Unread,
        }
    }
}

/// **How far two faces both run off a locus on each side of it**
/// ([`geom_brep::shared_run_by_side`]), read where the faces' runs read:
/// the arm a reading of one direction off the locus is levered at.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RunSides<T: geom_core::Real> {
    /// The unit direction across the locus, toward the first side.
    pub(crate) across: geom_core::Vec3<T>,
    /// The run along `across`, then against it.
    pub(crate) runs: [geom_brep::SharedRun<T>; 2],
}

/// A tangent line's runs through both faces' interiors, each by its two
/// ends ([`touch_reach_of`]); none for a coaxial circle, read over its
/// whole turn.
type LocusEnds<'r, T> = &'r [(Point3<T>, Point3<T>)];

/// The locus a shared run is read off ([`touch_reach_of`]).
#[derive(Clone, Copy)]
enum RunSite<T: geom_core::Real> {
    /// A tangent line.
    Line(geom::Line<T>),
    /// A coaxial circle's core.
    Circle(geom::cover::Core<T>),
}

/// **How far one face's own sheet runs off the locus**
/// ([`geom_brep::FaceRun`]), read at `at` on it with `normal` the pair's
/// common normal there:
///
/// - along a tangent line, a plane's support across it, and a cylinder's,
///   round or elliptic, first exit in `u` from the ruling the line is;
/// - round a coaxial circle, a plane's distance range from the axis, a
///   cylinder's support along the axis, a cone's along the ruling, and a
///   torus's or sphere's first exit in `v` from the circle, where its axis
///   is the circle's.
///
/// A first exit is read off the face's own boundary, each box widened by
/// its chord slack, the allowance it states
/// (`geom_brep::FaceRun::of_chart`).
///
/// # Errors
///
/// [`geom_brep::SharedRun::Unread`] for any other face (a spline; a face
/// whose axis is not decided along the locus's; one whose boundary does not
/// read), never its cover's support: a support or a row reads a curved
/// face's far side, not its run beside the locus.
fn face_run<T: geom_brep::ScalarLanes>(
    (body, face): (&Body<T>, FaceKey),
    cover: &geom::cover::Cover<T>,
    (site, at, normal, ends): (&RunSite<T>, Point3<T>, geom_core::Vec3<T>, LocusEnds<'_, T>),
    whole: geom_core::Lever<T>,
    band: Band,
) -> Result<geom_brep::FaceRun<T>, geom_brep::SharedRun<T>> {
    use geom::SurfaceKind;
    use geom_brep::RunUnread;
    let unread = |why| Err(geom_brep::SharedRun::Unread(why));
    let surface = body
        .proven_face(face)
        .surface()
        .map_err(|_| geom_brep::SharedRun::Unread(geom_brep::RunUnread::NoSurface))?;
    // Whether `axis` stands along `along`, decided at the meet's diameter.
    let along = |axis: geom_core::Vec3<T>, along: geom_core::Vec3<T>| {
        let sin = axis.normalize().cross(along.normalize()).norm();
        matches!(
            // A face's axis along the locus's (a cylinder's along a tangent
            // line, a surface of revolution's along a coaxial circle's),
            // before its first exit or row is read across it.
            crate::validate::decide(
                TouchLocusRead::RunAxis,
                geom_core::Margin::levered(sin, whole),
                band,
            ),
            Ok(geom_core::Sign::Zero)
        )
    };
    match (site, surface.kind()) {
        (RunSite::Line(line), SurfaceKind::Plane) => {
            let t = line.dir.get().cross(normal).normalize();
            Ok(geom_brep::FaceRun::of_support(cover, line.origin, t))
        }
        (RunSite::Line(line), SurfaceKind::Cylinder | SurfaceKind::EllipticCylinder) => {
            let Some(frame) = surface.frame() else {
                return unread(RunUnread::NoFrame);
            };
            if !along(frame.axis(), line.dir.get()) {
                return unread(RunUnread::AxisOff);
            }
            chart_first_exit((body, face), surface, (at, ends), ChartRow::U, band)
        }
        (RunSite::Circle(core), SurfaceKind::Plane) => {
            let Some(frame) = surface.frame() else {
                return unread(RunUnread::NoFrame);
            };
            if !along(frame.axis(), core.axis.dir.get()) {
                return unread(RunUnread::AxisOff);
            }
            let axis = core.axis.dir.get().normalize();
            let offset = at - core.axis.origin;
            let radial = (offset - axis * offset.dot(axis)).normalize();
            Ok(geom_brep::FaceRun::of_radial_row(cover, *core, radial))
        }
        (RunSite::Circle(core), SurfaceKind::Cylinder) => {
            let Some(frame) = surface.frame() else {
                return unread(RunUnread::NoFrame);
            };
            if !along(frame.axis(), core.axis.dir.get()) {
                return unread(RunUnread::AxisOff);
            }
            let axis = core.axis.dir.get().normalize();
            Ok(geom_brep::FaceRun::of_support(cover, at, axis))
        }
        (RunSite::Circle(core), SurfaceKind::Cone) => {
            let Some(cone) = surface.cone() else {
                return unread(RunUnread::NoFrame);
            };
            if !along(cone.axis(), core.axis.dir.get()) {
                return unread(RunUnread::AxisOff);
            }
            Ok(geom_brep::FaceRun::of_ruling_support(
                cover,
                core.axis.dir.get().normalize(),
                at - cone.apex(),
                at,
            ))
        }
        (RunSite::Circle(core), SurfaceKind::Torus | SurfaceKind::Sphere) => {
            let Some(frame) = surface.frame() else {
                return unread(RunUnread::NoFrame);
            };
            if !along(frame.axis(), core.axis.dir.get()) {
                return unread(RunUnread::AxisOff);
            }
            chart_first_exit((body, face), surface, (at, &[]), ChartRow::V, band)
        }
        _ => unread(RunUnread::Kind),
    }
}

/// Which chart parameter a face's run off the locus is read in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ChartRow {
    /// Round the axis: a cylinder's, across a ruling.
    U,
    /// Along the meridian: a torus's or a sphere's, across a parallel.
    V,
}

/// **A face's first exit from the locus at `at`**
/// ([`geom_brep::FaceRun::of_chart`]): the face's boundary in its chart
/// (`crate::cover::chart_boundary`, every step boxed on its loop's stored
/// lift, a seam read as one place of the turn), the locus's parameter across it in
/// `row`, and the chart's direction of increasing parameter there. The
/// allowance along the locus is the chord slack of the band's zero width
/// on the circle `u` turns on, or that width itself along a cylinder's
/// axis.
///
/// # Errors
///
/// [`geom_brep::SharedRun::Unread`] where the surface has no frame or
/// chart channel to read in, where a boundary step's chart image does not
/// box, and as `of_chart`.
fn chart_first_exit<T: geom_brep::ScalarLanes>(
    (body, face): (&Body<T>, FaceKey),
    surface: &geom::Surface<T>,
    (at, ends): (Point3<T>, LocusEnds<'_, T>),
    row: ChartRow,
    band: Band,
) -> Result<geom_brep::FaceRun<T>, geom_brep::SharedRun<T>> {
    use geom_brep::RunUnread;
    let unread = |why| geom_brep::SharedRun::Unread(why);
    let frame = surface.frame().ok_or(unread(RunUnread::NoFrame))?;
    // A latitude is read off the point below as a circle's angle, which a
    // spheroid's meridian is not.
    let channels = match surface {
        geom::Surface::Spheroid { .. } => None,
        _ => crate::cover::ChartChannels::of(surface),
    }
    .ok_or(unread(RunUnread::Kind))?;
    let zero = band.zero_width().at::<T>();
    let (k, x) = (frame.axis_unit().get(), frame.u_ref());
    let d = at - frame.origin();
    let (px, py, h) = (d.dot(x), d.dot(k.cross(x)), d.dot(k));
    let (u_at, v_at, radius, along_tol) = match row {
        ChartRow::U => (
            {
                // An elliptic wall's chart angle is its unit circle's.
                let (x, y) = match surface {
                    geom::Surface::EllipticCylinder { section, .. } => section.unit_of(&frame, d),
                    _ => (px, py),
                };
                geom::Azimuth::of(y, x).near(T::zero())
            },
            h,
            channels.u.ok_or(unread(RunUnread::Kind))?,
            zero,
        ),
        ChartRow::V => {
            let major = match surface.kind() {
                geom::SurfaceKind::Torus => surface.revolved_radii().0,
                _ => T::zero(),
            };
            let rho = (px.powi(2) + py.powi(2)).sqrt();
            let around = channels.u.ok_or(unread(RunUnread::Kind))?;
            // cover-reader: namesake — the token is the cover module's chord_slack, which wraps geom_brep's one spelling: the allowance along the locus a step at an end of it is read within, no cover of a face
            let tol =
                crate::cover::chord_slack(zero, around).ok_or(unread(RunUnread::Allowance))?;
            (
                geom::Azimuth::of(py, px).near(T::zero()),
                geom::Azimuth::of(h, rho - major).near(T::zero()),
                channels.v.ok_or(unread(RunUnread::Kind))?,
                tol,
            )
        }
    };
    // The locus's runs along it, a cylinder's height at each end (only a
    // tangent line, along a ruling, has ends).
    let height = |p: Point3<T>| (p - frame.origin()).dot(k);
    let locus_runs = if row == ChartRow::U {
        ends.iter()
            .map(|&(e0, e1)| (height(e0), height(e1)))
            .collect()
    } else {
        Vec::new()
    };
    // cover-reader: two-sided — a curved face's boundary in its chart is how far its own sheet runs from the locus, the one face's side of the pair's shared run (geom_brep::shared_run) that levers the table's second order: a run read too long reads a sagitta definite sooner and a pair that meets only on the locus as running beside it; one read too short reads a definite sagitta in band, or a run Zero, and glues a touch the faces leave
    let boundary =
        crate::cover::chart_boundary(body, face, row == ChartRow::U, (along_tol, locus_runs))
            .ok_or(unread(RunUnread::Boundary))?;
    let (toward, at_param) = match row {
        ChartRow::U => (surface.deriv_u(u_at, v_at), u_at),
        ChartRow::V => (surface.deriv_v(u_at, v_at), v_at),
    };
    // Along an ellipse the chart's rate runs between the two semi-axes, the
    // lesser of which is the channel's.
    let rates = match surface {
        geom::Surface::EllipticCylinder { section, .. } => (radius, section.greatest()),
        _ => (radius, radius),
    };
    geom_brep::FaceRun::of_chart(toward, &boundary, (at_param, rates), band)
}

/// [`tangent_pair_at_rest`] of a pair outside both the line and the
/// coaxial circle: a plane across a cylinder's axis is tangent to it
/// nowhere and the carriers cross, two cylinders on skew axes are read
/// for a point touch, and any other pair is outside the lane.
fn crossed_at_rest<T: Real>(crossed: Option<geom_brep::Crossed>) -> RestTangent<T> {
    match crossed {
        Some(geom_brep::Crossed::Tilted(by)) => {
            RestTangent::NotTangent(crate::contact::ContactVerdict::NotTangent { apart: false, by })
        }
        Some(geom_brep::Crossed::Skew) => RestTangent::NoLocus { skew: true },
        None => RestTangent::NoLocus { skew: false },
    }
}

/// [`tangent_pair_at_rest`] of a pair outside the witness lane's line:
/// the circle a coaxial pair's pose reading certifies
/// ([`circle_of`]), over its whole turn, or no locus.
fn coaxial_pair_at_rest<T: geom_brep::ScalarLanes>(
    (sa, sb): (&geom::Surface<T>, &geom::Surface<T>),
    faces: &FacesMeet<'_, T>,
    reach: geom_brep::ExtentBall<T>,
    band: Band,
) -> Result<RestTangent<T>, crate::contact::ContactRefusal> {
    use crate::contact::ContactRefusal;
    let read =
        circle_of(geom_brep::coaxial_tangent(sa, sb, reach.lever(), band)).map_err(|_| {
            ContactRefusal::NotCertifiable {
                what: "a face-face record's coaxial tangency reads a locus that is not a circle",
                reach: crate::contact::ContactReach::Unread,
            }
        })?;
    match read {
        Ok(geom_brep::CoaxialRead::Along((circle, ..))) => {
            let carrier = geom::Curve3::Circle(circle);
            Ok(RestTangent::Locus {
                reach: touch_reach_of(
                    faces,
                    (&carrier, crate::rim_wedge::Locus::<T>::period()),
                    band,
                )
                .map_err(|_| MEET_UNREAD)?,
                carrier,
                overlap: crate::rim_wedge::Locus::<T>::period(),
            })
        }
        Ok(geom_brep::CoaxialRead::NoCurve | geom_brep::CoaxialRead::Unread) => {
            Ok(RestTangent::NoLocus { skew: false })
        }
        Err(geom_brep::SectionError::Escalated(margin)) => Err(ContactRefusal::Escalated {
            diag: margin.reading(),
        }),
        Err(_) => Err(ContactRefusal::NotCertifiable {
            what: "a face-face record's coaxial pose did not read",
            reach: crate::contact::ContactReach::Unread,
        }),
    }
}

/// A face of a face–face record on two carriers, a face of `body` a
/// record or the census names: its surface and sense.
#[track_caller]
fn record_face<T: Real>(body: &Body<T>, f: FaceKey) -> (&geom::Surface<T>, bool) {
    let face = body.proven_face(f);
    (face.expect_described(), face.sense().same_sense())
}

/// **The straight line two faces of a confirmed face–face record touch
/// along, where it is one stretch inside both**, and that stretch of it: the
/// line and the runs of it as the record's confirm reads them
/// ([`tangent_pair_at_rest`], [`line_runs_through_faces`]), every run
/// read. The gate's tie of the two faces ([`crate::rest_facts::TouchTie`])
/// reads it, and decides nothing of the touch itself, which the confirm did.
///
/// # Errors
///
/// What is in band or is not read, as a census pass reports it. Else the
/// inner error is what the pair reads instead:
///
/// - [`crate::UnreadTie::FaceFacePoint`] where they are two cylinders on
///   skew axes, or a sphere on a plane, a cylinder or a sphere with no
///   circle derived: they touch at a point, if anywhere;
/// - [`crate::UnreadTie::FaceFaceCurvedLocus`] along a circle, where the
///   kernel derives no line for any other two, and where the two could meet
///   again off the line (`rest_facts::meet_along_one_line`);
/// - [`crate::UnreadTie::FaceFaceNotOneTouch`] where the line is not one
///   stretch inside both;
/// - [`crate::UnreadTie::FaceFaceUnread`] where they are read apart, or not
///   tangent: the record's confirm refuses either first.
#[allow(clippy::type_complexity)] // the line and its stretch, and each way it is none
pub(crate) fn touch_line_at_rest<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    [a, b]: [FaceKey; 2],
    band: Band,
) -> Result<Result<(geom::Curve3<T>, (T, T)), crate::UnreadTie>, Vec<crate::ValidationError>> {
    use crate::UnreadTie::{
        FaceFaceCurvedLocus, FaceFaceNotOneTouch, FaceFacePoint, FaceFaceUnread,
    };
    // A sphere touches a plane, a cylinder or another sphere at one point,
    // but for the circle of a coaxial pair, which is derived. Against a cone
    // or a torus it may seat along a circle that is not.
    let at_a_point = |a, b| {
        use geom::Surface::{Cylinder, Plane, Sphere};
        let of = |f| record_face(body, f).0;
        matches!(of(a), Sphere { .. })
            && matches!(of(b), Plane { .. } | Cylinder { .. } | Sphere { .. })
    };
    let kind = |kind| Ok(Err(kind));
    let (carrier, overlap) = match tangent_pair_at_rest(body, a, b, band) {
        Ok(RestTangent::Locus {
            carrier, overlap, ..
        }) if carrier.as_line().is_some()
            && crate::rest_facts::meet_along_one_line(
                record_face(body, a).0,
                record_face(body, b).0,
            ) =>
        {
            (carrier, overlap)
        }
        Ok(RestTangent::Locus { .. }) => return kind(FaceFaceCurvedLocus),
        Ok(RestTangent::NoLocus { skew }) => {
            return kind(if skew || at_a_point(a, b) || at_a_point(b, a) {
                FaceFacePoint
            } else {
                FaceFaceCurvedLocus
            });
        }
        Ok(RestTangent::Apart | RestTangent::NotTangent(_)) => return kind(FaceFaceUnread),
        Err(refusal) => {
            return Err(vec![crate::census::pair_lane_refused(a, b, refusal)]);
        }
    };
    let runs = line_runs_through_faces(
        [(body, a), (body, b)],
        &carrier,
        overlap,
        (band, true),
        crate::census::line_unread(a, b),
    )?;
    match runs[..] {
        [run] if run.interior => Ok(Ok((carrier, run.span))),
        _ => kind(FaceFaceNotOneTouch),
    }
}

/// A record's tangent line known to run through both faces' interiors
/// ([`rest_line_in_both_faces`], the only constructor): what
/// [`tangent_table_at_rest`] reads, so the sides are never read for a
/// pair the line misses.
pub(crate) struct RestLineInBothFaces<'b, T: Real> {
    body: &'b Body<T>,
    faces: [FaceKey; 2],
    carrier: geom::Curve3<T>,
    overlap: (T, T),
    reach: contact_verify::TouchReach<T>,
}

/// [`line_through_both_faces`] for a face–face record's line at rest
/// ([`RestTangent::Locus`]): `Some` where the line runs through both
/// faces' interiors, `None` where it does not.
///
/// # Errors
///
/// What [`line_through_both_faces`] leaves unread.
pub(crate) fn rest_line_in_both_faces<'b, T: geom_brep::ScalarLanes, E>(
    body: &'b Body<T>,
    faces: [FaceKey; 2],
    (carrier, overlap, reach): (geom::Curve3<T>, (T, T), contact_verify::TouchReach<T>),
    band: Band,
    unread: impl Fn(usize, FaceUnread, &mut Vec<E>),
) -> Result<Option<RestLineInBothFaces<'b, T>>, Vec<E>> {
    let through =
        line_through_both_faces(faces.map(|f| (body, f)), &carrier, overlap, band, unread)?;
    Ok(through.then_some(RestLineInBothFaces {
        body,
        faces,
        carrier,
        overlap,
        reach,
    }))
}

/// The C4 `Tangent` table of two faces on two carriers along their
/// tangent line, where it runs through both faces
/// ([`RestLineInBothFaces`]) ([`contact_verify::tangent_locus_relation`]):
/// the touch and the material sides, read as the glue door reads a
/// tangency, whether a record cites the pair or the census discovers it,
/// its lever arms over the two faces' meet as the glue door's are
/// ([`RestTangent::Locus`]'s reach), whatever route the record reached
/// rest by.
pub(crate) fn tangent_table_at_rest<T: Decide + crate::props::AtRestPolicy>(
    line: &RestLineInBothFaces<'_, T>,
    band: Band,
) -> crate::contact::TangentVerdict {
    let [fa, fb] = line.faces;
    let ((sa, sense_a), (sb, sense_b)) = (record_face(line.body, fa), record_face(line.body, fb));
    contact_verify::tangent_locus_relation_within(
        sa,
        sense_a,
        sb,
        sense_b,
        &line.carrier,
        line.overlap,
        Some(line.reach),
        band,
    )
}

/// **The C4 `Tangent` table of two faces along a line both lie on**, over
/// `span` of it: the edge–face form of [`tangent_table_at_rest`], whose
/// locus is the edge's own carrier and not one the pair derives
/// (`crates/topo/README.md`, C3). Its lever arms are read as the face
/// pair's are, over the two faces' meet and their runs off the line
/// ([`touch_reach_of`]), one of them ending on it where it is a wall of
/// the edge.
///
/// # Errors
///
/// [`MEET_UNREAD`] where the two faces' meet does not read.
///
/// # Panics
///
/// Where a face, one the census names, does not resolve.
pub(crate) fn tangent_table_along<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    [fa, fb]: [FaceKey; 2],
    (line, span): (&geom::Curve3<T>, (T, T)),
    band: Band,
) -> Result<crate::contact::TangentVerdict, crate::contact::ContactRefusal> {
    let faces = faces_meet((body, fa), (body, fb), band).map_err(|_| MEET_UNREAD)?;
    let reach = touch_reach_of(&faces, (line, span), band).map_err(|_| MEET_UNREAD)?;
    let ((sa, sense_a), (sb, sense_b)) = (record_face(body, fa), record_face(body, fb));
    Ok(contact_verify::tangent_locus_relation_within(
        sa,
        sense_a,
        sb,
        sense_b,
        line,
        span,
        Some(reach),
        band,
    ))
}

/// A coaxial tangency's circle, the margins that decided it and the
/// radius its carriers part at across it
/// ([`geom_brep::CoaxialTangent::parting`]), where the pose reading gives
/// one, and otherwise whether it says that there is none ([`circle_of`]).
pub(crate) type CoaxialCircle<T> = geom_brep::CoaxialRead<(geom::Circle<T>, MarginDiag, T)>;

/// **The coaxial circle two faces' carriers are tangent along**, with the
/// margins that decided it, or why there is none: of `read`,
/// [`geom_brep::tangent_curve`]'s or [`geom_brep::coaxial_tangent`]'s, across
/// the two faces' meet (`boolean::tangent_extent`).
///
/// # Errors
///
/// The outer [`ReaderFault`] where the pose
/// reading's locus is not a circle; the inner
/// [`geom_brep::SectionError`], the pose reading's refusal.
pub(crate) fn circle_of<T: geom_brep::ScalarLanes>(
    read: Result<geom_brep::CoaxialRead<geom_brep::CoaxialTangent<T>>, geom_brep::SectionError>,
) -> Result<Result<CoaxialCircle<T>, geom_brep::SectionError>, ReaderFault> {
    use geom_brep::CoaxialRead;
    Ok(match read {
        Ok(CoaxialRead::Along(geom_brep::CoaxialTangent {
            circle: geom::Curve3::Circle(circle),
            margin,
            parting,
            ..
        })) => Ok(CoaxialRead::Along((circle, margin, parting))),
        Ok(CoaxialRead::Along(_)) => {
            return Err(ReaderFault {
                what: "a coaxial tangency's locus is not a circle",
            });
        }
        Ok(CoaxialRead::NoCurve) => Ok(CoaxialRead::NoCurve),
        Ok(CoaxialRead::Unread) => Ok(CoaxialRead::Unread),
        Err(e) => Err(e),
    })
}

/// A face of a pair whose extent along a line does not read: its side of the pair
/// and why ([`witness_span`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct UnreadFace {
    pub(crate) side: PairSide,
    pub(crate) what: &'static str,
}

/// The parameter spans of the line `origin + t·dir` (`dir` unit) the
/// two faces reach along it: their union, and their overlap, where both
/// faces' extents meet (`boolean::locus_through_both_faces`), the extent the
/// glue door's table meters the witness over where it is a length. Each
/// face's span is its cover's range along the line
/// ([`crate::cover::face_cover`], [`geom::cover::Cover::range_along`]),
/// which holds every point of the face. The union is widened by the
/// band's pad ([`crate::tangent_line::witness_pad`], a tolerance: a witness point stands
/// within the band of each face, not on it), which can only meter the
/// witness over more. The overlap is not: widened, it would read extents
/// meeting at one point as meeting along a length, where no interiors
/// meet.
#[allow(clippy::type_complexity)]
pub(crate) fn witness_span<T: geom_brep::ScalarLanes>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    line: &geom::Line<T>,
    band: Band,
) -> Result<((T, T), (T, T)), UnreadFace> {
    let span = |body: &Body<T>, f, side| -> Result<(T, T), UnreadFace> {
        let invalid = |what| UnreadFace { side, what };
        body.face(f)
            .ok_or(invalid("declared face's boundary is unwalkable"))?;
        // cover-reader: examines — each face's cover's range along the tangent line bounds the witness span: a bigger range admits a pair to the exact line reading and lengthens the metered span, which only refuses more
        let cover = crate::cover::face_cover(body, f, band)
            .map_err(|_| invalid("a face of the pair has no cover to meter the tangent witness"))?;
        Ok(cover.range_along(line.origin, line.dir.get() / line.dir.get().norm_squared()))
    };
    let (sa, sb) = (
        span(a, fa, PairSide::First)?,
        span(b, fb, PairSide::Second)?,
    );
    let pad = crate::tangent_line::witness_pad::<T>(band);
    Ok((
        (sa.0.min(sb.0) - pad, sa.1.max(sb.1) + pad),
        (sa.0.max(sb.0), sa.1.min(sb.1)),
    ))
}

/// Whether two faces' extents along their tangent line meet along a
/// length: the one gate the op's interiors read
/// (`boolean::locus_through_both_faces`) and the census's face–face confirm
/// ([`tangent_pair_at_rest`]) pass before reading the line. Extents
/// meeting at one point meet at an end of each, on both faces'
/// boundaries, where the interiors do not meet: `false`, as for extents
/// apart.
///
/// # Errors
///
/// The overlap's length in band.
pub(crate) fn tangent_extents_meet<T: Decide>(
    overlap: (T, T),
    band: Band,
) -> Result<bool, Escalation<TouchLocusRead>> {
    Ok(crate::validate::decide(
        TouchLocusRead::LineOverlap,
        Margin::of(overlap.1 - overlap.0),
        band,
    )? == Sign::Positive)
}
