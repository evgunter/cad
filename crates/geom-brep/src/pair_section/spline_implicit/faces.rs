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
//! patch with no live cell is set aside whole. In one with a live cell
//! every cell at an end is live, and one that is not regular declines.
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
//!   stage leans on it: it says nothing of such a loop, and the reading of
//!   that edge against the wall answers for it. That reading refuses such a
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
//! contact and no loop, and the classification lists it.
//!
//! # The budget
//!
//! The stage runs before a reading that may need no such work, so it
//! declines once it has spent [`WORK`], counted in control points read
//! ([`NurbsBoxes::read_so_far`]) and not in cells: a cell of a fine net of
//! high degree costs a hundred times one of a bilinear patch.

use geom::cover::Cover;
use geom::{NurbsSurface, Surface};
use geom_core::interval::certification::Certification;
use geom_core::k_stats::decide;
use geom_core::{Band, Bounds, Interval, Margin, Point3, Real, Sign, Vec3};

use super::super::ChartReach;
use super::sweep::{self, Declined, Faces, Stands, Sweep};
use super::{Hull, SplineImplicitPose, curved};
use crate::intersect::SectionError;
use crate::ssi::boundary::{ChartEnd, SIDES};
use crate::ssi::enclose::{NurbsBoxes, refused_box};
use crate::ssi::exhaust::UvRect;
use crate::ssi::residual::ImplicitForm;
use crate::ssi::{ChartAxis, ChartSide};

/// **Where a face on an implicit surface ends, along the surface's own
/// coordinates**: the range of each that holds the face, from its frame.
#[derive(Clone, Copy, Debug)]
pub enum FaceEnds<T: Real> {
    /// A plane's face, along the frame's two directions in the plane.
    Plane([(T, T); 2]),
    /// A cylinder's, cone's or sphere's face, by its heights along the
    /// axis.
    Axial((T, T)),
    /// A torus's face, by its angles about the axis and round the tube.
    Ring {
        /// The angles about the axis its edges' images span.
        turn: (T, T),
        /// The angles round the tube its edges' images span.
        tube: (T, T),
        /// How far, in metres, an edge may sit off its image.
        allowance: T,
    },
}

impl<T: Real> FaceEnds<T> {
    /// The ends of a face on `surface` that `cover` holds: `None` on a
    /// torus, whose face's angles its cover holds only to a slack wider
    /// than the band ([`FaceEnds::Ring`]), and on a surface with no
    /// implicit form.
    pub fn of_cover(surface: &Surface<T>, cover: &Cover<T>) -> Option<Self> {
        let along = |frame: &geom::Frame<T>, dir| {
            crate::extent::cover_range_from(cover, frame.origin(), dir)
        };
        match surface {
            Surface::Plane { frame } => Some(Self::Plane([
                along(frame, frame.u_ref()),
                along(frame, frame.v_ref()),
            ])),
            Surface::Cylinder { frame, .. }
            | Surface::Cone { frame, .. }
            | Surface::Sphere { frame, .. } => Some(Self::Axial(along(frame, frame.axis()))),
            _ => None,
        }
    }
}

/// **What the two faces say of a loop inside both** (module docs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FacesRead {
    /// No closed loop of the section lies inside both faces, but one that
    /// crosses a side named here, where that side does not bound the
    /// wall's face, and one that lies whole within the band of an edge of
    /// the partner's face.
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
    /// A touch or a node of the surfaces, not off the partner's face.
    Touch,
    /// A critical point not decided, or a cell not settled at the floor.
    Undecided,
    /// The work budget ([`WORK`]).
    Budget,
}

/// **The most control points the stage reads** (module docs), a named
/// resource wall. Measured once, on 2026-12-23, and re-taken by no row: the
/// walls of the tour's bottle that clear read 1 395 to 19 449, and the
/// costliest wall of `faces/cases.txt` with no loop that clears reads
/// 72 528. The loops there that no width of cell settles run on past a
/// million.
const WORK: usize = 100_000;

/// The widest a cell is taken at an end, as a fraction of the rectangle, on
/// each run of the sweep in turn. A wide cell at an end can meet a live one
/// that a narrower one, the wall past the end between them, does not; and a
/// narrow one costs cells. A run follows a decline a finer one may mend, all
/// of them within the one budget.
const AT_MOST: [f64; 3] = [1.0, 1.0 / 8.0, 1.0 / 64.0];

/// The decision of a cell against an end of the partner's face: how far
/// past the end the wall over the cell stands at least, in metres.
const PAST_AN_END: &str = "spline_sweep_past_an_end";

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
    /// direction, at the end; `None` where the face has no edge there, or
    /// its slack is past the band, so that a point of it past `at` may
    /// stand off the edge.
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
    /// The ends of `face` on `partner`; no end on a partner the face is not
    /// stated for.
    fn of(partner: &Surface<f64>, face: &FaceEnds<f64>, band: Band) -> Option<Self> {
        let zero = Vec3::new(0.0, 0.0, 0.0);
        let positive =
            |m: f64| matches!(decide(PAST_AN_END, Margin::of(m), band), Ok(Sign::Positive));
        // The two ends of a range along one direction, each with its edge.
        let both =
            |dir: usize, (lo, hi): (f64, f64), slack: f64, edge: &dyn Fn(f64) -> Option<f64>| {
                [(false, lo), (true, hi)].map(|(above, at)| {
                    vec![Beyond {
                        dir,
                        above,
                        at,
                        slack,
                        edge: edge(at).filter(|_| !positive(slack)),
                    }]
                })
            };
        // On a circle of radius `r` about height zero, as a sphere's meridian
        // and a torus's tube are: a point `d` below the height `h` stands
        // `d·r/√(r² − h²)` along the circle from it, and past the top there
        // is no edge to stand at. The factor is the slope at the end, and
        // toward the top the circle flattens, so a face that holds the top
        // reaches farther for the same `d`. An end is read as an edge only
        // where it is past the band from the top, where the circle at `h` is
        // far wider than the band and the slope hardly turns over it.
        let on_circle =
            |r: f64| move |h: f64| positive(r - h.abs()).then(|| r / (r * r - h * h).sqrt());
        Some(match (partner, *face) {
            (Surface::Plane { frame }, FaceEnds::Plane([x, y])) => Self {
                origin: frame.origin(),
                dirs: [frame.u_ref(), frame.v_ref(), zero],
                ends: both(0, x, 0.0, &|_| Some(1.0))
                    .into_iter()
                    .chain(both(1, y, 0.0, &|_| Some(1.0)))
                    .collect(),
            },
            (Surface::Cylinder { frame, .. }, FaceEnds::Axial(z)) => Self {
                origin: frame.origin(),
                dirs: [frame.axis(), zero, zero],
                ends: both(0, z, 0.0, &|_| Some(1.0)).into(),
            },
            // Along a ruling, away from the apex or toward it, a face ends
            // at an edge unless it ends at the apex.
            (Surface::Cone { frame, half_angle }, FaceEnds::Axial(z)) => Self {
                origin: frame.origin(),
                dirs: [frame.axis(), zero, zero],
                ends: both(0, z, 0.0, &|h| {
                    positive(h.abs()).then(|| 1.0 / half_angle.cos())
                })
                .into(),
            },
            (Surface::Sphere { frame, radius }, FaceEnds::Axial(z)) => Self {
                origin: frame.origin(),
                dirs: [frame.axis(), zero, zero],
                ends: both(0, z, 0.0, &on_circle(radius.get())).into(),
            },
            (
                Surface::Torus { frame, ring },
                FaceEnds::Ring {
                    turn,
                    tube,
                    allowance,
                },
            ) => {
                let (major, minor) = (ring.major_radius(), ring.minor_radius());
                let mut dirs = [frame.axis(), zero, zero];
                let mut ends = Vec::new();
                // Round the tube, by the height over the ring's plane: the
                // face's highest point is at an edge unless it holds the
                // tube's crown.
                let slack = crate::chord_slack(allowance, minor)? * minor;
                let turns_to = |v: f64| {
                    let k = ((tube.0 - v) / core::f64::consts::TAU).ceil();
                    v + k * core::f64::consts::TAU <= tube.1
                };
                let quarter = core::f64::consts::FRAC_PI_2;
                let (a, b) = (minor * tube.0.sin(), minor * tube.1.sin());
                let z = (
                    if turns_to(-quarter) { -minor } else { a.min(b) },
                    if turns_to(quarter) { minor } else { a.max(b) },
                );
                ends.extend(both(0, z, slack, &on_circle(minor)));
                // About the axis: at each end the half-plane through the
                // axis there, past which a point turns out of the face. A
                // face no wider than a half turn lies on one side of each; a
                // wider one leaves the wedge that is past both.
                let angle = crate::chord_slack(allowance, major - minor)?;
                let width = turn.1 - turn.0;
                if width + 2.0 * angle < core::f64::consts::TAU {
                    dirs[1] = frame.tangential(turn.0);
                    dirs[2] = frame.tangential(turn.1);
                    let slack = angle * (major + minor);
                    let [mut low, mut high] = [(1, false), (2, true)].map(|(dir, above)| {
                        vec![Beyond {
                            dir,
                            above,
                            at: 0.0,
                            slack,
                            edge: (!positive(slack)).then_some(1.0),
                        }]
                    });
                    if width <= core::f64::consts::PI {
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
            _ => return None,
        })
    }

    /// The wall read in the ends' directions: its net with each point's
    /// coordinate along each. Each is rounded, by at most the pad answered.
    fn coordinates(&self, net: &NurbsSurface<f64>) -> Option<(NurbsSurface<f64>, f64)> {
        let mut pad = 0.0_f64;
        let o = self.origin.map(Interval::point);
        let control = net
            .control()
            .iter()
            .map(|&p| {
                let q = p.map(Interval::point) - o;
                let [x, y, z] = self.dirs.map(|d| {
                    let c = q.dot(d.map(Interval::point));
                    let m = geom::mid_param(c.lo(), c.hi());
                    pad = pad.max(c.hi() - m).max(m - c.lo());
                    m
                });
                Point3::new(x, y, z)
            })
            .collect();
        NurbsSurface::new(
            net.knots_u_f64_interim().clone(),
            net.knots_v_f64_interim().clone(),
            control,
            net.weights().to_vec(),
        )
        .ok()
        .map(|n| (n, pad))
    }

    /// How the wall over `cell` stands against the face, `at` its box in
    /// the ends' directions ([`Self::coordinates`]).
    fn stands(&self, at: Vec3<Interval>, pad: f64, band: Band) -> Stands {
        let sign = |m: f64| decide(PAST_AN_END, Margin::of(m), band).ok();
        let at = [at.x, at.y, at.z];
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
        let mut out = Stands::On;
        for end in &self.ends {
            if sign(least(end, &|b| past(b) - b.slack)) == Some(Sign::Positive) {
                return Stands::Past;
            }
            // A point of the face `d` short of the end along the direction is
            // `edge·d` short of it along the coordinate.
            let short = least(end, &|b| {
                b.edge.map_or(f64::NEG_INFINITY, |edge| {
                    let past = past(b);
                    past.min(past * edge)
                })
            });
            if short.is_finite() && matches!(sign(short), Some(Sign::Zero | Sign::Positive)) {
                out = Stands::AtEnd;
            }
        }
        out
    }
}

/// **Whether a closed loop of the pair's section can lie inside both
/// faces** (module docs), `face` the partner's face's ends.
pub(in crate::pair_section) fn read(
    pose: &SplineImplicitPose<f64>,
    face: &FaceEnds<f64>,
    band: Band,
) -> FacesRead {
    swept(pose, face, band).unwrap_or_else(FacesRead::Declined)
}

/// [`read`], a pair that does not read as an error.
fn swept(
    pose: &SplineImplicitPose<f64>,
    face: &FaceEnds<f64>,
    band: Band,
) -> Result<FacesRead, FacesDeclined> {
    let unread = |_| FacesDeclined::Unread;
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
        return over(pose, &reading, part, face, band);
    }
    let form = ImplicitForm::of(pose.partner()).map_err(|_| FacesDeclined::Unread)?;
    let part = part(curved::hull(&form, pose.net(), band))?;
    let reading = crate::ImplicitSection::of(pose.partner(), pose.net(), pose.domain(), band)
        .map_err(|_| FacesDeclined::Unread)?;
    over(pose, &reading, part, face, band)
}

/// The sweep over the wall read for the two faces, its cells at an end
/// taken narrower on each run ([`AT_MOST`]).
fn over(
    pose: &SplineImplicitPose<f64>,
    reading: &crate::ImplicitSection<'_>,
    part: bool,
    face: &FaceEnds<f64>,
    band: Band,
) -> Result<FacesRead, FacesDeclined> {
    let ends = Ends::of(pose.partner(), face, band).ok_or(FacesDeclined::Unread)?;
    let (net, pad) = ends.coordinates(pose.net()).ok_or(FacesDeclined::Unread)?;
    let coordinates = NurbsBoxes::new(&net);
    let boxes = reading.boxes();
    let stands = |cell: UvRect| {
        let b = cell
            .window()
            .map_or_else(refused_box, |w| coordinates.points_box(w));
        ends.stands(Vec3::new(b.x, b.y, b.z), pad, band)
    };
    let spent = || boxes.read_so_far() + coordinates.read_so_far() > WORK;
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
mod rows;
