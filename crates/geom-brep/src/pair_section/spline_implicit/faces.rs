//! **The two faces asked first**: whether a closed loop of the section of
//! a spline wall and an implicit partner can lie inside both faces, read by
//! the regularity sweep ([`super::sweep`]) alone, before the boundary pass
//! and whatever the surfaces do off the faces. It is the interior-loop
//! guard's first stage (C5), and it only ever clears: a decline says
//! nothing of the pair, which is then read as its surfaces are.
//!
//! # What is set aside
//!
//! A cell of the wall that is neither excluded nor regular may still hold
//! no loop inside both faces, because the partner's face is not there.
//! The face's **ends** ([`FaceEnds`]) are read along the partner's own
//! coordinates, each as a half-space the face lies out of (or the overlap
//! of two), so a cell's stand against one is a linear reading of the
//! wall's net, exact on a row of it:
//!
//! - **decided past an end**, the cell holds no point of the face and is
//!   set aside;
//! - **at an end**, past it only to within the band's zero, the cell may
//!   hold points of the face, all within the band's zero of that end along
//!   the coordinate. It is read so only where the face has an *edge* at
//!   the end, so that such a point is within the band of an edge: a cap's
//!   pole, a tube's crown and a cone's apex are ends of a range and no
//!   edge, and a cell there is only ever past one.
//!
//! A **patch** is a class of the cells at an end and the *live* ones (the
//! regular cells, neither excluded nor set aside), two joined where they
//! meet along a border decided neither past an end nor off the partner. A
//! patch with no live cell is set aside whole, and all the section does in
//! it with it: a loop, a touch, a tangency along a stretch of the end. In
//! one with a live cell every cell at an end is live, and one that is not
//! regular declines.
//!
//! # What a clear proves
//!
//! Let `γ` be a closed loop of the section inside both faces, and let the
//! sweep read loop-free. No point of `γ` lies in an excluded cell or in one
//! past an end, nor on a border decided so, so `γ` passes from cell to cell
//! within one patch.
//!
//! `γ` may leave the wall's chart through a side that is no edge of the
//! wall's face, a seam or a collapsed side, and come back through another,
//! so in the chart it is one closed curve or several **pieces**, each from
//! side to side and each in a patch of its own.
//!
//! - **No piece's patch holds a live cell**: `γ` lies whole within the band
//!   of an end that is an edge of the partner's face, and so *on* that
//!   edge. This is the premise **S′** (`topo`'s `section_cert`), and the
//!   stage leans on it, of a touch or a tangency there as of a loop: it
//!   says nothing of any, and the reading of that edge against the wall
//!   answers for it. That reading refuses such a
//!   loop at every depth to the band's far edge, where the stage stops
//!   setting it aside at ε (`faces/rows.rs` puts the two side by side).
//! - **Some piece's patch holds a live cell**: every cell that piece meets
//!   is live, and so regular. If the piece is `γ` whole, closed in the
//!   chart, it bounds a disc there, and `φ` has a critical point inside, in
//!   a cell that is not regular. The sweep joins that cell to the
//!   rectangle's boundary through cells `γ` does not meet, and a cell at an
//!   end that `γ` does not meet is no exception: one it met would be of its
//!   own patch. The join must cross `γ`, so there is none. Otherwise the
//!   piece ends on sides of the rectangle, in live cells. Those sides are
//!   the answer ([`FacesRead::Clear`]), whatever the other pieces' patches
//!   hold, and the caller clears the pair only where each of them bounds
//!   the wall's face, which a seam and a collapsed side do not.
//!
//! The wall's own outline inside the rectangle is not read. It needs none:
//! a loop inside a smaller face is a loop inside the rectangle, and one that
//! leaves through an outline is no closed loop of both interiors.
//!
//! **Surfaces that coincide**, or whose distance reads in band everywhere
//! ([`super::Hull`]), have no level set the band parts from its neighbours,
//! and a regular cell of the wall says nothing there. They clear only where
//! the whole wall is set aside.
//!
//! A critical point decided Zero, a touch or a node, declines: it is a
//! contact and no loop, and the classification lists it. One whose point is
//! past an end of the partner's face is no contact of the faces, and one
//! *at* an end is the patch's to answer for, as the cells about it are: the
//! wall there is split until it is set aside or taken at the end. So are two
//! walls that run smoothly on into each other, and whose faces meet at one
//! corner.
//!
//! # Two implicit faces
//!
//! A cylinder, cone, sphere or torus is, over a rectangle of its chart, a
//! rational patch exactly, so two implicit faces are read by the same rule
//! ([`read_implicit`]): one of the two is the wall, its patch over the
//! rectangle that holds its face ([`patch`]), and then the other where the
//! first says nothing. Two things differ.
//!
//! - **Nothing is taken at an end**, only past one, so no loop, touch or
//!   tangency is left to an edge's own reading, and S′ is not leaned on. Two
//!   faces that share a rim they are tangent along decline here.
//! - **The rectangle's sides are the reading's to judge**
//!   ([`Patch::bounds`]): one bounds the face unless the face is held a whole
//!   turn there, to within the band, or runs to a pole or an apex.
//!
//! # The budget
//!
//! The stage runs before a reading that may need no such work, so it
//! declines once it has spent [`WORK`], counted in control points read
//! ([`NurbsBoxes::read_so_far`]) and not in cells: a cell of a fine net of
//! high degree costs a hundred times one of a bilinear patch.
//!
//! A pair that touches, or lies on one surface, would spend most of that to
//! decline, so a point that no cell about it settles is looked for before
//! the sweep ([`open`]). It only ever declines sooner, and what it reads is
//! not counted.

use core::cell::Cell;
use core::convert::Infallible;
use std::sync::Arc;

use geom::{NurbsSurface, Surface};
use geom_core::interval::certification::Certification;
use geom_core::k_stats::{AttemptEnd, Ended, decide, read_in_turn};
use geom_core::{Band, Bounds, Interval, Margin, Point3, Sign, Vec3};

use super::super::ChartReach;
use super::sweep::{self, Declined, Faces, Stands, Sweep};
use super::{Hull, SplineImplicitPose, curved};
use crate::intersect::SectionError;
use crate::screw_stand::{ScrewStand, screw_stand};
use crate::ssi::boundary::{ChartEnd, SIDES};
use crate::ssi::enclose::{NurbsBoxes, refused_box};
use crate::ssi::exhaust::UvRect;
use crate::ssi::residual::ImplicitForm;
use crate::ssi::{ChartAxis, ChartSide};

mod ends;
mod open;
mod patch;
pub use ends::{FaceChart, FaceEnds, ImplicitFace, RingAngles};
use patch::Patch;

/// **What the two faces say of a loop inside both** (module docs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FacesRead {
    /// No closed loop of the section lies inside both faces, with two
    /// exceptions left to the reader: one that crosses a side named here,
    /// where that side does not bound the wall's face; and, of a spline
    /// wall alone, one that lies whole within the band of an edge of the
    /// partner's face. Read of two implicit faces it names no side.
    Clear(ChartReach),
    /// Nothing is proved.
    Declined(FacesDeclined),
}

/// Why the two faces' reading declined.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FacesDeclined {
    /// The pair's form, net or sweep does not read.
    Unread,
    /// The surfaces are not decided apart anywhere, and not all of the wall
    /// is off the partner's face.
    Coincident,
    /// A cell at an end of the partner's face is not regular and has a live
    /// cell in its patch.
    AtEnd,
    /// A critical point a loop may enclose.
    Enclosed,
    /// A touch or a node of the surfaces, not off the partner's face, or a
    /// point there decided neither off the partner nor of a slope off zero.
    Touch,
    /// A critical point not decided, or a cell not settled at the floor.
    Undecided,
    /// The work budget ([`WORK`]).
    Budget,
    /// Two implicit faces' alone: the sweep finds no loop, but a live cell
    /// touches a side of the wall's rectangle that does not bound its face
    /// (a seam, a pole or an apex), and a loop could cross there.
    Crosses,
}

/// **The most control points the stage reads** (module docs).
///
/// A stage that spends it hands the pair to the reading of the whole
/// surfaces, so the count picks which of the two answers.
///
/// Measured on 2026-12-24, and re-taken by no row: the
/// walls of the tour's rim-tangent loft that clear read 1 395 to 19 449, and the
/// costliest wall of `faces/cases.txt` with no loop that clears reads
/// 85 992. The loops there that no width of cell settles run on past a
/// million.
// work-bound: construction — the reading of the whole surfaces answers in the stage's place
const WORK: usize = 100_000;

/// The widest a cell is taken at an end, as a fraction of the rectangle, on
/// each run of the sweep in turn. A wide cell at an end can meet a live one
/// that a narrower one, the wall past the end between them, does not; and a
/// narrow one costs cells. A run follows a decline a finer one may mend, all
/// of them within the one budget.
const AT_MOST: [f64; 2] = [1.0, 1.0 / 8.0];

geom_core::decisions! {
    /// What a cell of the wall is decided on against the ends of the
    /// partner's face.
    pub enum FaceEndRead {
        /// How far past the ends of the face the wall over the cell stands
        /// at least, how far an end stands from a pole, a crown, an apex or
        /// the angles that hold the face, and how far short of a turn those
        /// angles stop, in metres.
        Past,
        /// The decision each attempt of [`Self::Past`] takes: how far past
        /// one end.
        PastOne,
    }
}

geom_core::decisions! {
    /// What the patch that an implicit face is read by is decided on, in
    /// metres.
    pub enum ImplicitPatch {
        /// The gap an angle that holds the face leaves of a whole turn, past
        /// which the patch's sides there bound the face.
        Gap,
    }
}

/// **A half-space a face lies out of**, as a reading of one coordinate.
#[derive(Clone, Copy, Debug)]
struct Beyond {
    /// Which of the ends' directions it reads ([`Ends::dirs`]).
    dir: usize,
    /// Whether it lies above `at` along the direction.
    above: bool,
    /// Where the face ends.
    at: f64,
    /// How far past `at` the face may still reach.
    slack: f64,
    /// Metres along the partner's coordinate to a metre along the
    /// direction, at the end; `None` where the face has no edge there. The
    /// face reaches no farther past `at` than its edges do, so what of it
    /// lies past `at` is as near an edge as what lies at `at`, though a
    /// curved edge is at `at` only where it reaches farthest.
    edge: Option<f64>,
}

/// A partner's face's ends in one frame.
struct Ends {
    origin: Point3<f64>,
    /// The directions read, unused ones zero.
    dirs: [Vec3<f64>; 3],
    /// Each end, the overlap of its half-spaces.
    ends: Vec<Vec<Beyond>>,
}

impl Ends {
    /// The ends of `face` on `partner`. It declines where a range stated is
    /// not two finite ends in order ([`FaceEnds::reads`]), since a fold over
    /// the ends drops what is no number; on a partner the face is not stated
    /// for; where the angles that hold a torus's face leave out an edge's
    /// image, or pass it by more than the band reaches; and where it is not
    /// decided whether the face has an edge at an end.
    fn of(partner: &Surface<f64>, face: &FaceEnds<f64>, band: Band) -> Result<Self, FacesDeclined> {
        if !face.reads() {
            return Err(FacesDeclined::Unread);
        }
        let zero = Vec3::new(0.0, 0.0, 0.0);
        // Whether `m` metres are past the band.
        let positive = |m: f64| {
            decide(FaceEndRead::Past, Margin::of(m), band)
                .map(|sign| sign == Sign::Positive)
                .map_err(|_| FacesDeclined::Undecided)
        };
        // The two ends of a range along one direction, each with its edge.
        type Edge<'a> = &'a dyn Fn(f64) -> Result<Option<f64>, FacesDeclined>;
        let both = |dir: usize, (lo, hi): (f64, f64), slack: f64, edge: Edge<'_>| {
            let end = |above, at| {
                Ok(vec![Beyond {
                    dir,
                    above,
                    at,
                    slack,
                    edge: edge(at)?,
                }])
            };
            Ok([end(false, lo)?, end(true, hi)?])
        };
        // On a circle of radius `r` about height zero, as a sphere's meridian
        // and a torus's tube are: a point `d` below the height `h` stands
        // `d·r/√(r² − h²)` along the circle from it, and past the top there
        // is no edge to stand at. The factor is the slope at the end, and
        // toward the top the circle flattens, so a face that holds the top
        // reaches farther for the same `d`. An end is read as an edge only
        // where it is past the band from the top, where the circle at `h` is
        // far wider than the band and the slope hardly turns over it. A
        // cover's end may round past the top, where there is no slope.
        let on_circle = |r: f64| {
            move |h: f64| Ok(positive(r - h.abs())?.then(|| r / ((r - h) * (r + h)).sqrt()))
        };
        Ok(match (partner, *face) {
            (Surface::Plane { frame }, FaceEnds::Plane([x, y])) => Self {
                origin: frame.origin(),
                dirs: [frame.u_ref(), frame.v_ref(), zero],
                ends: both(0, x, 0.0, &|_| Ok(Some(1.0)))?
                    .into_iter()
                    .chain(both(1, y, 0.0, &|_| Ok(Some(1.0)))?)
                    .collect(),
            },
            (Surface::Cylinder { frame, .. }, FaceEnds::Axial(z)) => Self {
                origin: frame.origin(),
                dirs: [frame.axis(), zero, zero],
                ends: both(0, z, 0.0, &|_| Ok(Some(1.0)))?.into(),
            },
            // Along a ruling, away from the apex or toward it, a face ends
            // at an edge unless it ends at the apex.
            (Surface::Cone(cone), FaceEnds::Axial(z)) => Self {
                origin: cone.apex(),
                dirs: [cone.axis(), zero, zero],
                ends: both(0, z, 0.0, &|h| {
                    Ok(positive(h.abs())?.then(|| 1.0 / cone.slope().cos()))
                })?
                .into(),
            },
            (Surface::Sphere { frame, radius }, FaceEnds::Axial(z)) => Self {
                origin: frame.origin(),
                dirs: [frame.axis(), zero, zero],
                ends: both(0, z, 0.0, &on_circle(radius.get()))?.into(),
            },
            (Surface::Torus { frame, ring }, FaceEnds::Ring { edges, holds }) => {
                let minor = ring.minor_radius();
                let Some((_, Some(period))) = partner.angle_periods() else {
                    return Err(FacesDeclined::Unread);
                };
                // Both angles have it.
                let whole = period.length();
                // A point past an image and within the angles that hold the
                // face is taken as at the edge there, so those angles may
                // pass the images by no more than the band reaches, on the
                // least circle each turns a point along.
                let close = |(edge, held): ((f64, f64), (f64, f64)), r: f64| {
                    let room = [edge.0 - held.0, held.1 - edge.1];
                    let most = r * room[0].max(room[1]);
                    Ok(room.iter().all(|&x| x >= 0.0) && positive(2.0 * band.escalate() - most)?)
                };
                // An angle ends somewhere only where it is held less than a
                // turn by a gap past the band on that circle: a whole turn's
                // width can round short of a turn.
                let parts = |held: (f64, f64), r: f64| positive((whole - (held.1 - held.0)) * r);
                let inner = ring.major_radius() - minor;
                let (turn_ends, tube_ends) = (parts(holds.turn, inner)?, parts(holds.tube, minor)?);
                if (turn_ends && !close((edges.turn, holds.turn), inner)?)
                    || (tube_ends && !close((edges.tube, holds.tube), minor)?)
                {
                    return Err(FacesDeclined::Unread);
                }
                let mut dirs = [frame.axis(), zero, zero];
                let mut ends = Vec::new();
                // How far the face may reach past an edge's image at an angle
                // `a`, held only to `b`: the chord between the two, no less
                // than a height or a distance off the image's half-plane
                // over the turn between them.
                let apart = |[a, b]: [(f64, f64); 2]| {
                    (partner.eval(a.0, a.1) - partner.eval(b.0, b.1)).norm()
                };
                // Round the tube, by the height over the ring's plane: the
                // face's highest point is at an edge unless it holds the
                // tube's crown.
                let at = edges.turn.0;
                let slack = apart([(at, edges.tube.0), (at, holds.tube.0)])
                    .max(apart([(at, edges.tube.1), (at, holds.tube.1)]));
                let turns_to = |v: f64| {
                    let k = ((holds.tube.0 - v) / whole).ceil();
                    !tube_ends || v + k * whole <= holds.tube.1
                };
                let quarter = core::f64::consts::FRAC_PI_2;
                let height = |v: f64| (partner.eval(at, v) - frame.origin()).dot(frame.axis());
                let (a, b) = (height(edges.tube.0), height(edges.tube.1));
                let z = (
                    if turns_to(-quarter) { -minor } else { a.min(b) },
                    if turns_to(quarter) { minor } else { a.max(b) },
                );
                ends.extend(both(0, z, slack, &on_circle(minor))?);
                // About the axis: at each end the half-plane through the
                // axis there, past which a point turns out of the face. A
                // face no wider than a half turn lies on one side of each; a
                // wider one leaves the wedge that is past both. The face
                // reaches farthest past an image on the ring's outside.
                if turn_ends {
                    dirs[1] = frame.tangential(edges.turn.0).get();
                    dirs[2] = frame.tangential(edges.turn.1).get();
                    let slack = apart([(edges.turn.0, 0.0), (holds.turn.0, 0.0)])
                        .max(apart([(edges.turn.1, 0.0), (holds.turn.1, 0.0)]));
                    let [mut low, mut high] = [(1, false), (2, true)].map(|(dir, above)| {
                        vec![Beyond {
                            dir,
                            above,
                            at: 0.0,
                            slack,
                            edge: Some(1.0),
                        }]
                    });
                    if edges.turn.1 - edges.turn.0 <= core::f64::consts::PI {
                        ends.extend([low, high]);
                    } else {
                        low.append(&mut high);
                        ends.push(low);
                    }
                }
                Self {
                    origin: frame.origin(),
                    dirs,
                    ends,
                }
            }
            _ => return Err(FacesDeclined::Unread),
        })
    }

    /// These ends with no cell read *at* one, only past it.
    fn past_alone(&mut self) {
        for beyond in self.ends.iter_mut().flatten() {
            beyond.edge = None;
        }
    }

    /// The wall read in the ends' directions: its net with each point's
    /// coordinate along each. Each is rounded, by at most the pad answered.
    fn coordinates(&self, net: &NurbsSurface<f64>) -> Option<(NurbsSurface<f64>, f64)> {
        let pad = Cell::new(0.0_f64);
        let o = self.origin.map(Interval::point);
        let read = net.map_points(|p| {
            let q = p.map(Interval::point) - o;
            let [x, y, z] = self.dirs.map(|d| {
                let Some(c) = q.dot(d.map(Interval::point)).ends() else {
                    pad.set(f64::INFINITY);
                    return f64::NAN;
                };
                let m = geom::mid_param(c.lo(), c.hi());
                pad.set(pad.get().max(c.hi() - m).max(m - c.lo()));
                m
            });
            Point3::new(x, y, z)
        });
        // A coordinate that does not certify leaves the pad endless.
        let finite = |p: &Point3<f64>| [p.x, p.y, p.z].iter().all(|c| c.is_finite());
        (read.control().iter().all(finite) && pad.get().is_finite()).then(|| (read, pad.get()))
    }

    /// How the wall over `cell` stands against the face, `at` its box in
    /// the ends' directions ([`Self::coordinates`]).
    fn stands(&self, at: Vec3<Interval>, pad: f64, band: Band) -> Stands {
        let (Some(x), Some(y), Some(z)) = (at.x.ends(), at.y.ends(), at.z.ends()) else {
            return Stands::On;
        };
        let at = [x, y, z];
        // How far past each half-space of `end` the cell stands at least.
        let past = |b: &Beyond| {
            let x = at[b.dir];
            (if b.above {
                x.lo() - b.at
            } else {
                b.at - x.hi()
            }) - pad
        };
        let least = |end: &[Beyond], read: &dyn Fn(&Beyond) -> f64| {
            end.iter().map(read).fold(f64::INFINITY, f64::min)
        };
        // A point of the face `d` short of the end along the direction is
        // `edge·d` short of it along the coordinate.
        let short = |b: &Beyond| {
            b.edge.map_or(f64::NEG_INFINITY, |edge| {
                let past = past(b);
                past.min(past * edge)
            })
        };
        // Past some end first, and then at one.
        let past_one = self.ends.iter().map(|end| (end, true));
        let at_one = self.ends.iter().map(|end| (end, false));
        let read = read_in_turn(
            FaceEndRead::Past,
            past_one.chain(at_one),
            |(end, wholly)| {
                let metres = if wholly {
                    least(end, &|b| past(b) - b.slack)
                } else {
                    least(end, &short)
                };
                let sign = match decide(FaceEndRead::PastOne, Margin::of(metres), band) {
                    Ok(Sign::Positive) if wholly => Ok(Sign::Positive),
                    Ok(Sign::Zero | Sign::Positive) if !wholly => Ok(Sign::Zero),
                    Ok(_) => Err(AttemptEnd::Unread),
                    Err(why) => Err(why.erased().into()),
                };
                Ok::<_, Infallible>(sign.map_err(|ending| Ended { ending, report: () }))
            },
        );
        match read {
            Ok(Ok(Sign::Positive)) => Stands::Past,
            Ok(Ok(_)) => Stands::AtEnd,
            _ => Stands::On,
        }
    }
}

/// **Whether a closed loop of the pair's section can lie inside both
/// faces** (module docs), `face` the partner's face's ends.
pub(in crate::pair_section) fn read(
    pose: &SplineImplicitPose<f64>,
    face: &FaceEnds<f64>,
    band: Band,
) -> FacesRead {
    match screw_stand(&pose.wall, &pose.partner, band) {
        Some(Ok(ScrewStand::Clear)) => return FacesRead::Clear(ChartReach::default()),
        // The section is one row of the chart, which closes nowhere in it.
        Some(Ok(ScrewStand::Row { end, .. })) => {
            return FacesRead::Clear(super::known_lines::rims(ChartAxis::V, end));
        }
        // Nor does a column.
        Some(Ok(ScrewStand::Columns(columns))) => {
            let rims = (columns.iter()).map(|c| super::known_lines::rims(ChartAxis::U, c.end));
            return FacesRead::Clear(rims.fold(ChartReach::default(), ChartReach::or));
        }
        Some(_) => {
            geom::surfaces::screw::screw_took_general_route(&pose.wall, "a loop inside two faces");
        }
        None => {}
    }
    swept(pose, face, true, band).unwrap_or_else(FacesRead::Declined)
}

/// **[`read`] of two implicit faces**: either surface read as the spline
/// wall it is over its face's rectangle ([`patch`]), against the other
/// face's ends. It clears where one of the two readings does and the loop
/// crosses no side of that rectangle inside the face, and otherwise answers
/// the last one's decline. No part of a wall is set aside *at* an end here,
/// only past one, so no loop is left to an edge's own reading.
pub(in crate::pair_section) fn read_implicit(
    pair: [(&Surface<f64>, &ImplicitFace<f64>); 2],
    band: Band,
) -> FacesRead {
    let [a, b] = pair;
    let mut read = FacesRead::Declined(FacesDeclined::Unread);
    for ((wall, face), (partner, other)) in [(a, b), (b, a)] {
        read = patched((wall, &face.chart), (partner, &other.ends), band)
            .unwrap_or_else(FacesRead::Declined);
        if let FacesRead::Clear(_) = read {
            break;
        }
    }
    read
}

/// [`read_implicit`] with one of the two read as the wall.
fn patched(
    (wall, chart): (&Surface<f64>, &FaceChart<f64>),
    (partner, ends): (&Surface<f64>, &FaceEnds<f64>),
    band: Band,
) -> Result<FacesRead, FacesDeclined> {
    let patch = Patch::of(wall, chart, band).ok_or(FacesDeclined::Unread)?;
    let spline = Surface::Nurbs(Arc::new(patch.wall.clone()));
    let pose = SplineImplicitPose::of(partner, &spline).ok_or(FacesDeclined::Unread)?;
    match swept(&pose, ends, false, band)? {
        FacesRead::Clear(reach) if patch.holds(reach) => {
            Ok(FacesRead::Clear(ChartReach::default()))
        }
        FacesRead::Clear(_) => Err(FacesDeclined::Crosses),
        declined @ FacesRead::Declined(_) => Ok(declined),
    }
}

/// [`read`], a pair that does not read as an error; `edged` whether a cell
/// is taken at an end as well as past one.
fn swept(
    pose: &SplineImplicitPose<f64>,
    face: &FaceEnds<f64>,
    edged: bool,
    band: Band,
) -> Result<FacesRead, FacesDeclined> {
    let unread = |_| FacesDeclined::Unread;
    let mut ends = Ends::of(pose.partner(), face, band)?;
    if !edged {
        ends.past_alone();
    }
    // Whether the surfaces are decided apart somewhere, so that a regular
    // cell says something of their section.
    let part = |hull: Result<Hull, SectionError>| match hull {
        Ok(_) => Ok(true),
        Err(SectionError::CoincidentSurfaces | SectionError::Escalated(_)) => Ok(false),
        Err(_) => Err(FacesDeclined::Unread),
    };
    if pose.is_plane() {
        let part = part(pose.hull(band))?;
        let pivot = pose.pivot();
        let (reading, band) = pivot.reading(pose, band).map_err(unread)?;
        return over(pose, &reading, part, (&ends, edged), band);
    }
    let form = ImplicitForm::of(pose.partner()).map_err(|_| FacesDeclined::Unread)?;
    let part = part(curved::hull(&form, pose.net(), band))?;
    let reading = crate::ImplicitSection::of(pose.partner(), pose.net(), pose.domain(), band)
        .map_err(|_| FacesDeclined::Unread)?;
    over(pose, &reading, part, (&ends, edged), band)
}

/// The sweep over the wall read for the two faces, its cells at an end
/// taken narrower on each run ([`AT_MOST`]).
fn over(
    pose: &SplineImplicitPose<f64>,
    reading: &crate::ImplicitSection<'_>,
    part: bool,
    (ends, edged): (&Ends, bool),
    band: Band,
) -> Result<FacesRead, FacesDeclined> {
    let (net, pad) = ends.coordinates(pose.net()).ok_or(FacesDeclined::Unread)?;
    let coordinates = NurbsBoxes::new(&net);
    let boxes = reading.boxes();
    let stands = |cell: UvRect| {
        let b = cell
            .window()
            .map_or_else(refused_box, |w| coordinates.points_box(w));
        ends.stands(Vec3::new(b.x, b.y, b.z), pad, band)
    };
    // A point the sweep cannot settle is looked for first: a touch on a
    // joint of the wall's arcs, or two faces of one surface, would
    // otherwise be halved to the floor. Not where cells are read at an end,
    // which settles a cell the point alone would not.
    if !edged
        && open::point(pose, |at| {
            sweep::holds_open(
                boxes,
                reading.form(),
                at,
                &stands,
                band,
                pose.ball().certified_diameter(),
            )
        })
    {
        return Err(if part {
            FacesDeclined::Touch
        } else {
            FacesDeclined::Coincident
        });
    }
    // The budget is the sweep's alone: the search has its own bound, in its
    // starts and steps, and costs no pair near the limit its answer.
    let read = || boxes.read_so_far() + coordinates.read_so_far();
    let searched = read();
    let spent = || read() - searched > WORK;
    let mut declined = FacesDeclined::Unread;
    for at_most in AT_MOST {
        let faces = Faces {
            stands: &stands,
            at_most,
            spent: &spent,
            live: Default::default(),
            joined: Default::default(),
        };
        let swept = sweep::sweep_for(
            boxes,
            reading.form(),
            reading.account_floor(),
            band,
            pose.ball().certified_diameter(),
            Some(&faces),
        );
        let live = faces.live.take();
        declined = match swept {
            Sweep::LoopFree(_) if part || live.is_empty() => {
                let root = boxes.domain();
                return Ok(FacesRead::Clear(sides(&live, root, &|b| {
                    sweep::barred(boxes, reading.form(), &stands, b, band)
                })));
            }
            Sweep::LoopFree(_) => FacesDeclined::Coincident,
            Sweep::Declined(Declined::AtEnd(_)) => FacesDeclined::AtEnd,
            Sweep::Enclosing { .. } | Sweep::Declined(Declined::Enclosed(_)) => {
                FacesDeclined::Enclosed
            }
            Sweep::Declined(why) => {
                return Err(match why {
                    Declined::Touch(_) => FacesDeclined::Touch,
                    Declined::Budget => FacesDeclined::Budget,
                    Declined::Crease | Declined::Unread => FacesDeclined::Unread,
                    _ => FacesDeclined::Undecided,
                });
            }
        };
        // A narrower cell at an end parts only what this run joined.
        if !faces.joined.get() {
            break;
        }
    }
    Err(declined)
}

/// **The sides of the rectangle a loop may cross**: those a `live` cell
/// touches, along a stretch `barred` does not hold.
fn sides(live: &[UvRect], root: UvRect, barred: &dyn Fn(UvRect) -> bool) -> ChartReach {
    let mut reach = ChartReach::default();
    for side @ ChartSide { fixed, end } in SIDES {
        let on = |r: (f64, f64)| match end {
            ChartEnd::Low => (r.0, r.0),
            ChartEnd::High => (r.1, r.1),
        };
        let touches = live.iter().any(|&c| {
            let (stretch, touching) = match fixed {
                ChartAxis::U => (UvRect { u: on(c.u), ..c }, on(c.u) == on(root.u)),
                ChartAxis::V => (UvRect { v: on(c.v), ..c }, on(c.v) == on(root.v)),
            };
            touching && !barred(stretch)
        });
        if touches {
            reach = reach.or(ChartReach::side(side));
        }
    }
    reach
}

#[cfg(test)]
mod implicit_fuzz;
#[cfg(test)]
mod implicit_rows;
#[cfg(test)]
mod rows;
