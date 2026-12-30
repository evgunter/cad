//! **Two moved faces meet only along the edges between them**: the reading
//! that every door which moves a body's faces asks of each two it made that
//! share an edge ([`crate::replace_face::moved_boundary_holds`]).
//!
//! The surfaces of two such faces can meet in more than the edges between
//! them: a drilled hole's wall and its rod's meet where the hole goes in and
//! where it would come out, and a flat wall cuts a round one in two lines. A
//! hole that stops short of the far wall has no edge on the second loop. Moved
//! in, the far wall can pass the hole's floor. The two faces then cross on that
//! loop, and nothing else in the move reads it: every edge is where it should
//! be, and tier 3 reads no two faces against each other.
//!
//! So the section of the two surfaces is read whole, and what of it runs along
//! none of their edges is read against the two faces
//! ([`crate::line_runs::line_runs_through_faces`]). A stretch of it strictly
//! inside both is where they cross. A stretch inside one that is the other's own
//! boundary is where they touch: the rim of a hole's floor comes to lie on the
//! far wall, and the body's inside is cut through there with nothing between.
//!
//! **What it does not read.** Two faces that share no edge, which cross as
//! silently, and two flat ones, which the shell reads for itself
//! (`shell::walls_cross`). A pair whose section is not at hand: one with a
//! spline wall, and one whose march does not run to its end over a ball that
//! holds one of the faces, or at a scalar that has no march; and one that is
//! tangent somewhere, which no section carries. The cavity gate reads every pair, and at
//! `f64` it does not ask yet
//! (`work/shell/the-f64-cavity-gate-refuses-thirty-two-valid-shells.md`).

use std::collections::{BTreeMap, BTreeSet};

use geom_brep::CarriedComponent;
use geom_core::k_stats::{Answer, Answered, AttemptEnd, Pick, Says, ask_of_several, steer};
use geom_core::{Band, Indeterminate, Margin, Sign};

use crate::body::Body;
use crate::contain::FaceContainment;
use crate::entity::{EdgeKey, FaceKey};
use crate::geometry::SurfaceKey;
use crate::line_runs::{FaceUnread, LineRun, line_runs_through_faces, station_place};
use crate::replace_face::ReplaceFaceRead;
use crate::validate::decide;

/// Two moved faces that are not shown to meet at their edges alone.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WallsMeet {
    /// The two.
    pub(crate) faces: [FaceKey; 2],
    /// What the reading came to.
    pub(crate) how: HowWallsMeet,
}

/// What two faces that refuse read as ([`WallsMeet`]).
#[derive(Clone, Copy, Debug)]
pub(crate) enum HowWallsMeet {
    /// They cross.
    Cross,
    /// One's boundary lies on the other along a run.
    Touch,
    /// A decision of the reading fell in the band.
    Undecided(Indeterminate),
    /// The reading did not run to an answer.
    Unread,
}

/// **What the question answers**: whether two faces cross or touch, and which.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WallsStand {
    /// No two do.
    Clear,
    /// These cross.
    Cross([FaceKey; 2]),
    /// None cross, and these touch.
    Touch([FaceKey; 2]),
}

impl Answer for WallsStand {
    fn says(self) -> Says {
        match self {
            Self::Clear => Sign::Negative,
            Self::Touch(_) => Sign::Zero,
            Self::Cross(_) => Sign::Positive,
        }
        .says()
    }
}

/// **Whether two faces of `body` that share an edge of `moved` cross
/// or touch anywhere off their edges** (module docs). `marched` gives an edge's pair's
/// section where the move followed it whole; any other is read here, over one
/// of the two faces.
///
/// Faces that cross refuse ahead of any left undecided, and those ahead of any
/// that touch.
///
/// # Errors
///
/// The two faces.
pub(crate) fn walls_meet_at_their_edges<'m, T: crate::AtRestPolicy + geom::StoresFoot>(
    body: &Body<T>,
    moved: &BTreeSet<EdgeKey>,
    marched: &dyn Fn(EdgeKey) -> Option<&'m [CarriedComponent<T>]>,
    band: Band,
) -> Result<(), WallsMeet> {
    let answer = ask_of_several(
        ReplaceFaceRead::MovedWallsCross,
        || match pairs_stand_clear(body, moved, marched, band) {
            Ok(()) => Ok(Answered::<_, ()>::bare(WallsStand::Clear)),
            Err(WallsMeet {
                faces,
                how: HowWallsMeet::Cross,
            }) => Ok(Answered::bare(WallsStand::Cross(faces))),
            Err(WallsMeet {
                faces,
                how: HowWallsMeet::Touch,
            }) => Ok(Answered::bare(WallsStand::Touch(faces))),
            Err(open) => Err(open),
        },
        |open| match open.how {
            HowWallsMeet::Undecided(source) => AttemptEnd::Undecided(source),
            HowWallsMeet::Unread | HowWallsMeet::Cross | HowWallsMeet::Touch => {
                AttemptEnd::Unsettled
            }
        },
        |mut open| {
            if let HowWallsMeet::Undecided(source) = &mut open.how {
                *source = source.a_split_may_decide();
            }
            open
        },
    );
    match answer?.answer {
        WallsStand::Clear => Ok(()),
        WallsStand::Cross(faces) => Err(WallsMeet {
            faces,
            how: HowWallsMeet::Cross,
        }),
        WallsStand::Touch(faces) => Err(WallsMeet {
            faces,
            how: HowWallsMeet::Touch,
        }),
    }
}

/// The pairs of [`walls_meet_at_their_edges`], in turn.
fn pairs_stand_clear<'m, T: crate::AtRestPolicy + geom::StoresFoot>(
    body: &Body<T>,
    moved: &BTreeSet<EdgeKey>,
    marched: &dyn Fn(EdgeKey) -> Option<&'m [CarriedComponent<T>]>,
    band: Band,
) -> Result<(), WallsMeet> {
    let on = |face: FaceKey| body.proven_face(face).record().surface;
    // The pairs of surfaces that `moved` has an edge between, with the first
    // such edge, and all the edges between any two.
    let mut pairs: BTreeMap<[SurfaceKey; 2], EdgeKey> = BTreeMap::new();
    let mut between: BTreeMap<[SurfaceKey; 2], Vec<EdgeKey>> = BTreeMap::new();
    for view in body.edge_views() {
        let edge = view.key();
        let [a, b] = crate::edge_faces(body, edge).map(on);
        if a == b {
            continue;
        }
        let pair = [a.min(b), a.max(b)];
        between.entry(pair).or_default().push(edge);
        if moved.contains(&edge) {
            pairs.entry(pair).or_insert(edge);
        }
    }
    let mut worn: BTreeMap<SurfaceKey, Vec<FaceKey>> = BTreeMap::new();
    for view in body.face_views() {
        worn.entry(on(view.key())).or_default().push(view.key());
    }
    let mut undecided: Option<WallsMeet> = None;
    let mut touching: Option<WallsMeet> = None;
    for (pair, edge) in pairs {
        let sides = crate::edge_faces(body, edge);
        let clock = std::time::Instant::now();
        let read = section_of_pair(body, sides, marched(edge), band);
        if std::env::var_os("FAR_LOG").is_some() {
            let kinds = sides.map(|f| body.proven_face(f).surface().map(|s| s.kind()).ok());
            eprintln!(
                "FAR {kinds:?} hand={} read={} {:.3}s",
                marched(edge).is_some(),
                read.is_some(),
                clock.elapsed().as_secs_f64()
            );
        }
        let Some(section) = read else {
            continue;
        };
        for component in section.iter() {
            for stretch in off_the_edges(body, component, &between[&pair], band) {
                for &a in &worn[&pair[0]] {
                    for &b in &worn[&pair[1]] {
                        if body.solid_of_face(a) != body.solid_of_face(b) {
                            continue;
                        }
                        let faces = [a, b];
                        let met = stretch_in_both(body, faces, component, stretch, band);
                        if std::env::var_os("FAR_LOG").is_some() && met.is_some() {
                            let c = component.carrier().curve();
                            eprintln!(
                                "FAR? {faces:?} {met:?} span {:?} stretch {stretch:?} ends {:?} {:?}",
                                component.span(),
                                c.eval(stretch.0),
                                c.eval(stretch.1)
                            );
                        }
                        match met {
                            None => {}
                            Some(how @ HowWallsMeet::Cross) => {
                                return Err(WallsMeet { faces, how });
                            }
                            Some(how @ HowWallsMeet::Touch) => {
                                touching.get_or_insert(WallsMeet { faces, how });
                            }
                            Some(how) => {
                                undecided.get_or_insert(WallsMeet { faces, how });
                            }
                        }
                    }
                }
            }
        }
    }
    undecided.or(touching).map_or(Ok(()), Err)
}

/// How two faces of `body` meet along `stretch` of `component`, which runs along
/// no edge between them: `None` where they do not.
fn stretch_in_both<T: crate::AtRestPolicy>(
    body: &Body<T>,
    faces: [FaceKey; 2],
    component: &CarriedComponent<T>,
    stretch: (T, T),
    band: Band,
) -> Option<HowWallsMeet> {
    let of = faces.map(|face| (body, face));
    let carrier = component.carrier().curve();
    let read = |all| {
        line_runs_through_faces(
            of,
            carrier,
            stretch,
            (band, all),
            |_, why: FaceUnread, held| {
                let how = why.reading();
                held.push(how.map_or(HowWallsMeet::Unread, HowWallsMeet::Undecided));
            },
        )
    };
    match read(true) {
        Ok(runs) if runs.iter().any(|run| run.interior) => Some(HowWallsMeet::Cross),
        // Where one holds the run inside it, the other does along its boundary.
        // Where neither does, the run is along an edge of each.
        Ok(runs) => {
            let inside_one = |run: &LineRun<T>| {
                let at = carrier.eval(geom::mid_param(run.span.0, run.span.1));
                let held = crate::held::Held::settled(at);
                faces.iter().any(|&face| {
                    let place = crate::contain::placement_on_carrier(body, face, held, band);
                    matches!(
                        station_place(place.map(|(at, ..)| at)),
                        Ok(FaceContainment::In)
                    )
                })
            };
            runs.iter().any(inside_one).then_some(HowWallsMeet::Touch)
        }
        // A run left unread does not hide another where the two cross.
        Err(why) => match read(false) {
            Ok(runs) if runs.iter().any(|run| run.interior) => Some(HowWallsMeet::Cross),
            _ => Some(why.first().copied().unwrap_or(HowWallsMeet::Unread)),
        },
    }
}

/// The section of two faces' surfaces: `marched`, or what is read over a ball
/// that holds one of the two, which is enough, since where they cross is inside
/// both. The ball is a quarter wider than the face's own, which its corners can
/// stand at the rim of: a stretch from a corner out to the rim is then never too
/// short to place. Where the section does not read over it, a wider one is tried.
/// `None` for two flat faces, and where no reading gives one (module
/// docs).
fn section_of_pair<'m, T: crate::AtRestPolicy>(
    body: &Body<T>,
    sides: [FaceKey; 2],
    marched: Option<&'m [CarriedComponent<T>]>,
    band: Band,
) -> Option<std::borrow::Cow<'m, [CarriedComponent<T>]>> {
    if let Some(marched) = marched {
        return Some(marched.into());
    }
    let [a, b] = sides.map(|face| body.proven_face(face).surface().ok());
    let (a, b) = (a?, b?);
    let flat = |s: &geom::Surface<T>| matches!(s, geom::Surface::Plane { .. });
    if flat(a) && flat(b) || !geom_brep::pair_section::serves(a.kind(), b.kind()) {
        return None;
    }
    let balls = sides.into_iter().filter_map(|face| {
        let cover = crate::cover::face_cover(body, face, band).ok()?;
        Some(geom_brep::Reach::Region(cover).ball())
    });
    // Either ball will do, and the lesser is the less work.
    let ball = balls.reduce(|a, b| {
        let less = Margin::of(a.radius() - b.radius());
        match steer(ReplaceFaceRead::LesserFaceBall, less, "F109") {
            Pick::Positive => b,
            Pick::Negative | Pick::Tie => a,
        }
    })?;
    let march = T::ssi_lane();
    [1.25, 1.5].into_iter().find_map(|wide| {
        let over = Some(ball.widened(T::from_f64(wide)));
        let Ok(geom_brep::SectionRead::Built(section)) =
            geom_brep::pair_section(a, b, over, march, band)
        else {
            return None;
        };
        let carried = section.carry(march, band).ok()?;
        Some(carried.components().to_vec().into())
    })
}

/// **The stretches of `component` that run along none of `edges`**: it is cut
/// where an edge on it ends, and a stretch is along an edge where its middle is
/// on one.
fn off_the_edges<T: geom_brep::ScalarLanes + geom::StoresFoot>(
    body: &Body<T>,
    component: &CarriedComponent<T>,
    edges: &[EdgeKey],
    band: Band,
) -> Vec<(T, T)> {
    use crate::offset_derive::passes_nearest;
    let (carrier, (lo, hi)) = (component.carrier().curve(), component.span());
    let near = |gap| {
        matches!(
            decide(ReplaceFaceRead::SectionBesideEdge, Margin::of(gap), band),
            Ok(Sign::Zero)
        )
    };
    let curves = edges.iter().filter_map(|&edge| {
        let curve = body.edge(edge)?.certified()?;
        Some((curve.carrier(), curve.params()))
    });
    let along: Vec<_> = curves
        .filter(|(curve, (t0, t1))| {
            near(passes_nearest(carrier, (lo, hi), curve.mid_point(*t0, *t1), band).1)
        })
        .collect();
    let mut cuts = vec![lo, hi];
    for (curve, (t0, t1)) in &along {
        for t in [*t0, *t1] {
            let at = passes_nearest(carrier, (lo, hi), curve.eval(t), band).0;
            cuts.push(at.max(lo).min(hi));
        }
    }
    // `min` and `max` order any scalar.
    for i in 0..cuts.len() {
        for j in (i + 1)..cuts.len() {
            let (a, b) = (cuts[i].min(cuts[j]), cuts[i].max(cuts[j]));
            cuts[i] = a;
            cuts[j] = b;
        }
    }
    let on_an_edge = |t| {
        let at = carrier.eval(t);
        along.iter().any(|&(curve, span)| {
            let near = geom::mid_param(span.0, span.1);
            let edge = geom_brep::curve_pair::Span::new(curve, span);
            matches!(edge.contact(at, near, band), Ok(Some(_)))
        })
    };
    cuts.windows(2)
        .map(|w| (w[0], w[1]))
        .filter(|&(a, b)| !on_an_edge(geom::mid_param(a, b)))
        .collect()
}
