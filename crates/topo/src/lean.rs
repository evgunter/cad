//! **Which way a face leans against a pull direction** ([`face_lean`]):
//! the measure behind the selector that picks a mould's walls
//! (`docs/SELECT-DESIGN.md` §1, "Which way a face leans").
//!
//! **What is measured is a displacement.** Where a face's outward normal
//! `n` has the sine `s = n·p` against the pull `p`, a step `dl` along the
//! face's steepest line moves it `s·dl` sideways, so a face leans one way
//! by the sideways displacement it runs up while `s` keeps that sign. On
//! a plane that is the levered sine, `s` times the face's extent along
//! that line. On a curved face `s` falls to zero at the silhouette, and
//! what the face runs up past it is of second order. The extent is the
//! leaning part's reach along that direction, and not the longest line in
//! it, which at a face's corner is shorter.
//!
//! **It is the face that is read, never its carrier past the face.** Each
//! way is bounded from both sides ([`LeanRun`]): from below at points
//! that are the face's own, from above over a region that holds it
//! ([`face_cover`]). The caller decides, and what the two bounds do not
//! agree on is undecided.
//!
//! The steepest line's extent is read off `t = p − s·n`, whose length is
//! `√(1 − s²)`, unnormalized: a face square to the pull has no steepest
//! line, and every direction in it serves.

use geom::cover::Cover;
use geom::{Frame, Surface, SurfaceKind};
use geom_core::{Band, Point3, Real, UnitVec3, Vec3, is_finite_length};

use crate::body::Body;
use crate::cover::{
    FaceUncovered, RowAllowance, bounded_chart_window, face_cover, face_crests, face_support_along,
};
use crate::entity::FaceKey;
use crate::live::{BoundaryMember, FaceView};

/// How many equal steps of its parameter each boundary edge is read at
/// for points of the face. More of them only bring the bound from below
/// nearer the truth.
const STEPS: u32 = 8;

/// **How far a face runs sideways leaning one way**, in metres, bounded
/// from both sides. Zero is a face that nowhere leans that way.
#[derive(Clone, Copy, Debug)]
pub struct LeanRun<T> {
    /// No more than it runs.
    pub below: T,
    /// No less than it runs.
    pub above: T,
}

/// **How a face leans against a pull**, each way. A face can run both
/// ways, as a rod lying across the pull does.
#[derive(Clone, Copy, Debug)]
pub struct FaceLean<T> {
    /// Where its outward normal leans with the pull, so the face shows to
    /// whoever looks back along it.
    pub with: LeanRun<T>,
    /// Where its outward normal leans against the pull.
    pub against: LeanRun<T>,
}

/// Why a face's lean was not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeanUnread {
    /// The face does not resolve, or has no surface.
    NoSurface,
    /// Nothing here bounds the normal of a face on this kind of surface.
    Kind(SurfaceKind),
    /// The region the face occupies is not bounded.
    Uncovered(FaceUncovered),
}

impl core::fmt::Display for LeanUnread {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NoSurface => f.write_str("the face does not resolve to a surface"),
            Self::Kind(kind) => write!(
                f,
                "which way a face on a {} surface leans is not bounded",
                kind.name()
            ),
            Self::Uncovered(why) => write!(f, "{why}"),
        }
    }
}

impl std::error::Error for LeanUnread {}

/// **How `face` leans against `pull`**, by its outward (material) normal.
///
/// # Errors
///
/// [`LeanUnread`]: a spindle or a spline face, whose normal nothing here
/// bounds, and a face with no cover.
///
/// # Panics
///
/// As [`face_cover`].
pub fn face_lean<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    pull: UnitVec3<T>,
    band: Band,
) -> Result<FaceLean<T>, LeanUnread> {
    let view = body.face(face).ok_or(LeanUnread::NoSurface)?;
    let surface = view.surface().map_err(|_| LeanUnread::NoSurface)?;
    // Read once for the refusal: a kind that has them has them along every
    // direction.
    let normals = |e| normals(surface, e).ok_or(LeanUnread::Kind(surface.kind()));
    normals(pull.get())?;
    // cover-reader: refuses — the face's cover bounds its rise and its
    // width from above, and a looser one only widens the bound from above,
    // which leaves more undecided.
    let cover = face_cover(body, face, band).map_err(LeanUnread::Uncovered)?;
    // The readings below take the normal the face's sense is told
    // against, which on a cone points off its axis on either nappe, so the
    // pull is turned where the material is on that normal's side.
    let with = if view.sense().same_sense() || mutant() == 1 {
        pull.get()
    } else {
        -pull.get()
    };
    let points = points_of(body, view, with, band);
    let one_way = |e: Vec3<T>| {
        Ok(LeanRun {
            below: run_below(surface, &points, e, band),
            above: run_above(body, face, normals(e)?, &cover, e, band),
        })
    };
    if mutant() == 2 {
        return Ok(FaceLean {
            with: one_way(-with)?,
            against: one_way(with)?,
        });
    }
    Ok(FaceLean {
        with: one_way(with)?,
        against: one_way(-with)?,
    })
}

/// Points of the face: along each boundary edge, its lone vertices, and
/// the points inside it where its normal is `±e`.
fn points_of<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    view: FaceView<'_, T>,
    e: Vec3<T>,
    band: Band,
) -> Vec<Point3<T>> {
    // cover-reader: refuses — the crests are points decided to lie on the
    // face: one missed lowers the bound from below, which leaves more
    // undecided.
    let mut points = face_crests(body, view.key(), &[e, -e], band);
    if mutant() == 17 {
        points.clear();
    }
    for member in view.boundary() {
        match member {
            BoundaryMember::Isolated { point, .. } => points.push(point),
            BoundaryMember::Edge { edge, .. } => {
                let Some(curve) = edge.certified() else {
                    continue;
                };
                if mutant() == 18 {
                    continue;
                }
                let (t0, t1) = curve.params();
                points.extend((0..=STEPS).map(|k| {
                    let part = T::integer(k) / T::integer(STEPS);
                    curve.carrier().eval(t0 + (t1 - t0) * part)
                }));
            }
        }
    }
    points
}

/// `v`'s part off the unit `axis`, as a double cross product: `v` less
/// its part along the axis would cancel where the two are near parallel.
fn off_axis<T: Real>(axis: Vec3<T>, v: Vec3<T>) -> Vec3<T> {
    axis.cross(v.cross(axis))
}

/// **What bends the lean at one point of a face**: its sine against `e`,
/// and the length `arm/fall` over which it falls to zero per unit of
/// sine, `arm` from below. `fall` zero is a sine that keeps.
struct Bend<T> {
    sine: T,
    arm: T,
    fall: T,
}

/// The normal at `x` that a sense on `surface` is told against, and its [`Bend`] against `e`.
/// `None` where `x` has no normal, or on a kind [`face_lean`] refuses.
fn at<T: Real>(
    surface: &Surface<T>,
    x: Point3<T>,
    e: Vec3<T>,
    band: Band,
) -> Option<(Vec3<T>, Bend<T>)> {
    let bend = |n: Vec3<T>, arm: T, fall: T| {
        (
            n,
            Bend {
                sine: n.dot(e),
                arm,
                fall,
            },
        )
    };
    Some(match surface {
        Surface::Plane { frame } => bend(frame.axis(), T::one(), T::zero()),
        Surface::Cylinder { frame, radius } => {
            let r = radius.get();
            let n = off_axis(frame.axis(), x - frame.origin()) * (T::one() / r);
            bend(
                n,
                r,
                if mutant() == 20 {
                    T::one()
                } else {
                    off_axis(frame.axis(), e).norm_squared()
                },
            )
        }
        Surface::Sphere { frame, radius } => {
            let r = radius.get();
            bend((x - frame.origin()) * (T::one() / r), r, T::one())
        }
        Surface::Cone { frame, half_angle } => {
            let (sin, cos) = half_angle.sin_cos();
            let from_apex = x - frame.origin();
            let out = off_axis(frame.axis(), from_apex);
            let rho = out.norm();
            // The nappe is the sign of the height, and the height over
            // the radius is that sign over the tangent.
            let slope = from_apex.dot(frame.axis()) * (sin / cos) / rho;
            let n = if mutant() == 15 {
                out * (cos / rho) + frame.axis() * (sin * slope)
            } else {
                out * (cos / rho) - frame.axis() * (sin * slope)
            };
            if !(is_finite_length(n.x) && is_finite_length(n.y) && is_finite_length(n.z)) {
                return None;
            }
            // The normal within the band of the apex is the rounding's.
            let off_apex = rho - band.escalate_width().at();
            let steep = (T::one() - n.dot(e).powi(2)).max(T::zero()).sqrt();
            let (n, mut bend) = bend(
                n,
                if mutant() == 41 {
                    rho / cos
                } else {
                    rho / cos * steep
                },
                off_axis(frame.axis(), e).norm_squared(),
            );
            if mutant() != 14 {
                bend.sine = off_apex.select_le_zero(T::zero(), bend.sine);
            }
            (n, bend)
        }
        Surface::Torus { frame, ring } => {
            let (major, minor) = (ring.major_radius(), ring.minor_radius());
            let out = off_axis(frame.axis(), x - frame.origin());
            let spine = frame.origin() + out * (major / out.norm());
            // The tightest a ring torus bends: its tube, or the inside of
            // its hole.
            bend(
                (x - spine) * (T::one() / minor),
                if mutant() == 19 {
                    minor
                } else {
                    minor.min(major - minor)
                },
                T::one(),
            )
        }
        Surface::Spindle { .. } | Surface::Nurbs(_) | Surface::Approx(_) => return None,
    })
}

/// **How far the face runs leaning along `e`, from below**: at each of
/// its points, the sine times how far the face reaches along its steepest
/// line there, or the lesser displacement at which the sine has bent to
/// zero.
fn run_below<T: Real>(surface: &Surface<T>, points: &[Point3<T>], e: Vec3<T>, band: Band) -> T {
    // A plane reads the same at every point.
    let sites = match surface {
        Surface::Plane { .. } => &points[..points.len().min(1)],
        _ => points,
    };
    sites
        .iter()
        .filter_map(|&x| {
            let (n, Bend { sine, arm, fall }) = at(surface, x, e, band)?;
            let steepest = e - n * sine;
            let (mut back, mut on, mut across) = (T::zero(), T::zero(), T::zero());
            for &y in points {
                let along = (y - x).dot(steepest);
                back = back.min(along);
                on = on.max(along);
                across = across.max((y - x).norm());
            }
            let rise = on - back;
            // Toward the pull's square every direction is as steep, and
            // the steepest line's own length is lost to its scale.
            let square = T::from_f64(0.75) - sine.powi(2);
            let extent = match mutant() {
                5 => rise.max(across),
                31 => rise,
                _ => square.select_le_zero(rise.max(across), rise),
            };
            let straight = sine * extent;
            let two = T::from_f64(2.0);
            let bent = sine.powi(2) * arm / (two * fall);
            let run = match mutant() {
                4 => straight,
                32 => bent,
                _ => (two * fall * extent - sine * arm).select_le_zero(straight, bent),
            };
            if mutant() == 3 {
                return Some(run.abs());
            }
            Some(sine.select_le_zero(T::zero(), run))
        })
        .fold(T::zero(), T::max)
}

/// **How far the face runs leaning along `e`, from above**: the greatest
/// sine a region holding the face reads, times the longest its steepest
/// line can be, or the lesser displacement at which the sine must have
/// bent to zero.
///
/// The steepest line climbs `√(1 − s²)` a metre, so over a face `rise`
/// high along the pull it is no longer than `rise/√(1 − s²)`. The term in
/// the diameter holds that quotient, and a face square to the pull, whose
/// rise is nothing.
fn run_above<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    normals: Normals<T>,
    cover: &Cover<T>,
    e: Vec3<T>,
    band: Band,
) -> T {
    let Greatest { sine, bent, past } = greatest(body, face, normals, cover, e, band);
    let sine = sine.max(T::zero()).min(T::one());
    let (lo, hi) = cover.range_along(e);
    let (_, radius) = cover.ball();
    let straight = if mutant() == 6 {
        sine * (hi - lo)
    } else {
        sine * ((hi - lo) + sine * radius * T::from_f64(4.0))
    };
    let bent = if mutant() == 7 { None } else { bent };
    let run = match bent {
        Some(Bent { displaced, .. }) if mutant() == 22 && is_finite_length(displaced) => {
            straight.min(displaced)
        }
        // Read up to 45° past the silhouette, where the bound is within
        // twice the truth.
        Some(Bent { displaced, of }) if is_finite_length(displaced) => {
            (sine.powi(2) * T::from_f64(2.0) - of).select_le_zero(straight.min(displaced), straight)
        }
        _ => straight,
    };
    if mutant() == 8 {
        return run;
    }
    run + past
}

/// The greatest sine over a face, from above ([`greatest`]).
struct Greatest<T> {
    sine: T,
    bent: Option<Bent<T>>,
    /// The displacement of what the region leaves out of the face.
    past: T,
}

/// **The displacement at which the sine has bent to zero**, from above,
/// which holds where the sine's square is at most half of `of`.
struct Bent<T> {
    displaced: T,
    of: T,
}

/// **A carrier's normals read against a direction `e`**, by kind: what
/// turns a region that holds the face into a bound on their sine.
enum Normals<T: Real> {
    /// One normal, at this sine.
    Flat(T),
    /// The sine at `x` is `(x − from)·along / radius`, and its square falls
    /// to zero from at most `square`: a cylinder and a sphere.
    Round {
        from: Point3<T>,
        along: Vec3<T>,
        radius: T,
        square: T,
    },
    /// A cone: the sine at `x` is `(x − apex)·along` over `x`'s distance
    /// from the axis, which is the height over `slope`. The rulings of the
    /// nappe that opens along the axis read at most `opening`, and the
    /// other's at most `mirror`.
    Ruled {
        apex: Point3<T>,
        axis: Vec3<T>,
        along: Vec3<T>,
        slope: T,
        opening: T,
        mirror: T,
    },
    /// A torus, whose normal at a chart point is the unit sphere's there.
    /// `round` is the square of `e`'s part off the axis.
    Tube {
        frame: Frame<T>,
        major: T,
        minor: T,
        round: T,
    },
}

/// `surface`'s [`Normals`] against `e`; `None` on a kind that has none
/// here.
fn normals<T: Real>(surface: &Surface<T>, e: Vec3<T>) -> Option<Normals<T>> {
    Some(match surface {
        Surface::Plane { frame } => Normals::Flat(frame.axis().dot(e)),
        Surface::Cylinder { frame, radius } => {
            let along = off_axis(frame.axis(), e);
            Normals::Round {
                from: frame.origin(),
                along,
                radius: radius.get(),
                square: along.norm_squared(),
            }
        }
        Surface::Sphere { frame, radius } => Normals::Round {
            from: frame.origin(),
            along: e,
            radius: radius.get(),
            square: T::one(),
        },
        Surface::Cone { frame, half_angle } => {
            let (sin, cos) = half_angle.sin_cos();
            let (axis, w) = (frame.axis(), off_axis(frame.axis(), e));
            let (across, up) = (cos * w.norm(), sin * e.dot(axis));
            let slope = sin / cos;
            Normals::Ruled {
                apex: frame.origin(),
                axis,
                along: w * cos - axis * (up * slope),
                slope,
                opening: across - up,
                mirror: across + up,
            }
        }
        Surface::Torus { frame, ring } => Normals::Tube {
            frame: *frame,
            major: ring.major_radius(),
            minor: ring.minor_radius(),
            round: off_axis(frame.axis(), e).norm_squared(),
        },
        Surface::Spindle { .. } | Surface::Nurbs(_) | Surface::Approx(_) => return None,
    })
}

/// **The greatest sine of the normal the face's sense is told against,
/// against `e`, over `face`**, from above.
///
/// A cylinder's and a sphere's normal is linear in the point, and a
/// cone's is once scaled by the distance from its axis, so each is the
/// face's own support along one direction. A torus's normals over its
/// chart window are the points of the unit sphere's patch over the same
/// window.
fn greatest<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    normals: Normals<T>,
    cover: &Cover<T>,
    e: Vec3<T>,
    band: Band,
) -> Greatest<T> {
    let half = T::from_f64(0.5);
    let support = |o: Point3<T>, w: Vec3<T>| {
        // cover-reader: refuses — the face's support bounds the sine from
        // above, and a looser one leaves more undecided.
        face_support_along(body, face, w, band).map(|most| most - (o - Point3::origin()).dot(w))
    };
    let of = |sine: T| Greatest {
        sine,
        bent: None,
        past: T::zero(),
    };
    match normals {
        Normals::Flat(sine) => of(sine),
        Normals::Round {
            from,
            along,
            radius,
            square,
        } => {
            let whole = square.sqrt();
            let sine = if mutant() == 9 {
                whole
            } else {
                support(from, along).map_or(whole, |most| whole.min(most / radius))
            };
            Greatest {
                bent: (mutant() != 40).then_some(Bent {
                    displaced: if mutant() == 13 {
                        half * radius * sine.powi(2) / square
                    } else {
                        half * radius * sine.powi(2) / (square - sine.powi(2))
                    },
                    of: square,
                }),
                ..of(sine)
            }
        }
        Normals::Ruled {
            apex,
            axis,
            along,
            slope,
            opening,
            mirror,
        } => {
            let base = (apex - Point3::origin()).dot(axis);
            let (lo, hi) = cover.range_along(axis);
            let (lo, hi) = (lo - base, hi - base);
            // Each nappe's rulings, where the face goes past the apex by
            // more than the tolerance.
            let eps = band.zero_width().at::<T>();
            let none = -T::one();
            let (opening, mirror) = if mutant() == 16 {
                (mirror, opening)
            } else {
                (opening, mirror)
            };
            let whole = if mutant() == 43 {
                opening.max(mirror)
            } else {
                (hi - eps)
                    .select_le_zero(none, opening)
                    .max((-lo - eps).select_le_zero(none, mirror))
            };
            if mutant() == 10 {
                return of(whole);
            }
            let nearest = if mutant() == 34 {
                hi.max(-lo) * slope
            } else {
                lo.max(-hi).max(T::zero()) * slope
            };
            of(support(apex, along).map_or(whole, |scaled| {
                let sine = scaled.select_le_zero(T::zero(), scaled / nearest);
                if is_finite_length(sine) {
                    whole.min(sine)
                } else {
                    whole
                }
            }))
        }
        Normals::Tube {
            frame,
            major,
            minor,
            round,
        } => {
            // cover-reader: refuses — the window's patch of the unit sphere
            // holds the face's normals, and a looser one leaves more
            // undecided.
            let allowance = if mutant() == 37 {
                RowAllowance::decided_within(band.zero_width())
            } else {
                RowAllowance::none()
            };
            let patch = bounded_chart_window(body, face, allowance)
                .and_then(|window| Some((window.u?.turn.window(), window.v?.window())))
                .and_then(|(u, v)| Cover::patch(&frame, (T::zero(), T::one()), u, v));
            let Some(patch) = patch else {
                return of(T::one());
            };
            if mutant() == 11 {
                return of(T::one());
            }
            let sine = patch.support(e) - (frame.origin() - Point3::origin()).dot(e);
            let inner = major - minor;
            // The steepest line runs round the axis by at most this
            // square, and bends the other way at most as the hole does.
            let left = T::one() - sine.powi(2);
            let round = if mutant() == 21 { round } else { round / left };
            let bend = if mutant() == 12 {
                (T::one() - round) / minor
            } else {
                (T::one() - round) / minor - round / inner
            };
            let displaced = if mutant() == 46 {
                half * sine.powi(2) / bend
            } else {
                half * sine.powi(2) / (bend * left.max(T::zero()).sqrt())
            };
            // The stored window can stand off the face's own by the
            // tolerance, a strip that turns by that over the tightest
            // radius.
            let eps = band.zero_width().at::<T>();
            Greatest {
                sine,
                bent: Some(Bent {
                    displaced: bend.select_le_zero(T::one() / T::zero(), displaced),
                    of: T::one(),
                }),
                past: if mutant() == 35 {
                    T::zero()
                } else {
                    eps.powi(2) / minor.min(inner)
                },
            }
        }
    }
}

/// REVIEW PROBE: the mutant the run asks for (0 is the code as written).
pub(crate) fn mutant() -> u32 {
    static M: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *M.get_or_init(|| {
        std::env::var("LEAN_MUTANT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0)
    })
}
