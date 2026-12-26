//! **Whether faces have a least draft** ([`least_draft`]): whether each
//! leans from the pull by at least an asked angle at every point
//! (`docs/DRAFT-DESIGN.md` DR6).
//!
//! # The question
//!
//! A face's **lean** at a point is the angle `δ` between it and the pull
//! `p`, from none where it is upright to a right angle where it is square
//! to the pull: `sin δ = |n·p|`. Which way it leans is no part of it, so
//! the answer is the same along `−p`. No point is let off: a ball is
//! upright at its equator, and has no draft.
//!
//! It is a fact of the faces and not of the part: it does not ask whether
//! the part releases, which is [`crate::releases_along`]'s question.
//!
//! **What is decided is a length.** Going up a face by `dh` along the pull,
//! a face at `δ` moves `dh·tan δ` sideways, and one at the asked angle `θ`
//! moves `dh·tan θ`. A face is **short** by the farthest that any one of
//! its steepest lines falls behind so, `∫ (tan θ − tan δ) dh` over the part
//! of the line that leans by less than `θ`. Along the line `dh = cos δ dl`,
//! so that is `∫ sin(θ − δ)/cos θ dl`. The faces have the draft where each
//! is short by no more than ε.
//!
//! # The two bounds
//!
//! **From above**, the shortfall at the least lean that the face can have
//! ([`mod@crate::lean`]'s bound of its normal, read either way) times the
//! longest that its steepest line can be. On a sphere the integral has a
//! closed form: `r·(1 − cos(θ − α))/cos θ` from the least lean `α` on, and
//! twice it where the face can turn over between.
//!
//! **From below**, at points decided to be inside the face. The steepest
//! line there stays on the face for a length each way, over which its lean
//! grows by no more than the surface bends. With `D = θ − δ` at the point
//! and `b` the bend, `sin(D − b·l) ≥ sin D − b·l`, so a length `m` falls
//! behind by at least `(m·sin D − b·m²/2)/cos θ`.

use geom_core::k_stats::decide;
use geom_core::{Angle, Band, Margin, Point3, Real, Sign, UnitVec3, Vec3, is_finite_length};

use crate::body::Body;
use crate::cover::face_cover;
use crate::entity::FaceKey;
use crate::lean::{
    Below, LeanUnread, Shape, Spot, claimed, direction, greatest, off_axis, quotient,
};

geom_core::decisions! {
    /// What the reading of a least draft decides.
    pub enum LeastDraftRead {
        /// How far, at most, a face falls behind the asked angle.
        Held,
        /// How far, at least, the face that falls the farthest behind does.
        Short,
    }
}

/// **Whether faces lean from a pull by at least an angle** (module docs).
#[derive(Clone, Debug)]
pub enum LeastDraft<T: Real> {
    /// Every face does, at every point, or is short by no more than ε.
    Held,
    /// A face is short by more than K·ε: of those that are, the one that is
    /// certain to be short by the most.
    Short(ShortFace<T>),
    /// None is shown short, and this one, the first, is not shown to hold.
    NotDecided {
        /// The face.
        face: FaceKey,
        /// What kept it from being decided.
        why: DraftUndecided<T>,
    },
}

/// **A face that leans by less than was asked.**
#[derive(Clone, Copy, Debug)]
pub struct ShortFace<T: Real> {
    /// The face.
    pub face: FaceKey,
    /// The point of it that leans the least, of those read.
    pub at: Point3<T>,
    /// The sine of its lean at [`Self::at`].
    pub sine: T,
    /// The sine of a lean that no point of the face is under.
    pub least: T,
    /// How far sideways it falls behind, in metres.
    pub short: WithinEnds<T>,
    /// How tall the part of it that leans by less than was asked is: from
    /// its lowest point along the pull to its highest, in metres.
    pub tall: WithinEnds<T>,
}

/// A number bounded from both sides.
#[derive(Clone, Copy, Debug)]
pub struct WithinEnds<T> {
    /// No more than it.
    pub below: T,
    /// No less than it.
    pub above: T,
}

/// Why a face's least draft was not decided.
#[derive(Clone, Debug)]
pub enum DraftUndecided<T> {
    /// Nothing bounds how it leans.
    Unread(LeanUnread),
    /// How far it falls behind, in metres, is not bounded to one side of
    /// the band.
    Unsettled(WithinEnds<T>),
}

/// **An angle that no least draft is asked at**: a right angle or more, less
/// than none, or no number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AskedDraft<T> {
    /// The angle given, in radians.
    pub angle: T,
}

impl<T: Real> core::fmt::Display for AskedDraft<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "a least draft of {} is not between 0 and 90 degrees",
            geom_core::prose::computed(&self.angle, geom_core::Dimension::Angle)
        )
    }
}

impl<T: Real> std::error::Error for AskedDraft<T> {}

/// **Whether each of `faces` leans from `pull` by at least `asked` at every
/// point.** Of no faces it holds.
///
/// # Errors
///
/// [`AskedDraft`] where `asked` is not from zero to below a right angle.
///
/// # Panics
///
/// As [`face_cover`].
pub fn least_draft<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    faces: &[FaceKey],
    pull: UnitVec3<T>,
    asked: Angle<T>,
    band: Band,
) -> Result<LeastDraft<T>, AskedDraft<T>> {
    let angle = asked.get();
    let (sin, cos) = asked.sin_cos();
    let square = T::pi() * T::from_f64(0.5);
    let below_square = (square - angle).structure_positive() && cos.structure_positive();
    if !is_finite_length(angle) || (-angle).structure_positive() || !below_square {
        return Err(AskedDraft { angle });
    }
    let asked = Asked {
        pull: pull.get(),
        sin,
        cos,
    };
    let mut open = None;
    let mut worst = None::<ShortFace<T>>;
    for &face in faces {
        let why = match asked.of_face(body, face, band) {
            Ok(Reading::Held) => continue,
            Ok(Reading::Short(found)) => {
                let more = |worst: &ShortFace<T>| {
                    (found.short.below - worst.short.below).structure_positive()
                };
                if worst.as_ref().is_none_or(more) {
                    worst = Some(found);
                }
                continue;
            }
            Ok(Reading::Open(short)) => DraftUndecided::Unsettled(short),
            Err(why) => DraftUndecided::Unread(why),
        };
        open.get_or_insert((face, why));
    }
    let shown = worst.filter(|found| {
        matches!(
            decide(LeastDraftRead::Short, Margin::of(found.short.below), band),
            Ok(Sign::Positive)
        )
    });
    Ok(match (shown, open) {
        (Some(found), _) => LeastDraft::Short(found),
        (None, Some((face, why))) => LeastDraft::NotDecided { face, why },
        (None, None) => LeastDraft::Held,
    })
}

/// How one face stands to the asked angle.
enum Reading<T: Real> {
    Held,
    Short(ShortFace<T>),
    Open(WithinEnds<T>),
}

/// The pull, and the asked angle's sine and cosine.
struct Asked<T: Real> {
    pull: Vec3<T>,
    sin: T,
    cos: T,
}

impl<T: geom_brep::ScalarLanes> Asked<T> {
    /// **`sin(θ − δ)`** where the lean has the sine `lean`: above zero where
    /// it is short.
    fn behind(&self, lean: T) -> T {
        let level = (T::one() - lean.powi(2)).max(T::zero()).sqrt();
        self.sin * level - self.cos * lean
    }

    fn of_face(&self, body: &Body<T>, face: FaceKey, band: Band) -> Result<Reading<T>, LeanUnread> {
        let view = body.face(face).ok_or(LeanUnread::NoSurface)?;
        let surface = view.surface().map_err(|_| LeanUnread::NoSurface)?;
        let shape = Shape::of(surface).ok_or(LeanUnread::Kind(surface.kind()))?;
        // cover-reader: refuses — the face's cover bounds from above how long
        // and how tall it is, and a looser one leaves more undecided.
        let cover = face_cover(body, face, band).map_err(LeanUnread::Uncovered)?;
        let inside = Below::new(body, view, &shape, &cover, band);
        // The sine of the normal along the pull is between these.
        let most = greatest(body, view, &shape, self.pull, band);
        let lowest = -greatest(body, view, &shape, -self.pull, band);
        let least = lowest.max(-most).max(T::zero()).min(T::one());
        let one_way = lowest.structure_positive() || (-most).structure_positive();

        let behind = self.behind(least).max(T::zero());
        let above = match &shape {
            Shape::Sphere { radius, .. } => {
                let level = (T::one() - least.powi(2)).max(T::zero()).sqrt();
                let ahead = self.cos * level + self.sin * least;
                let side = *radius * behind.powi(2) / ((T::one() + ahead) * self.cos);
                if one_way { side } else { side + side }
            }
            _ => behind * inside.longest(&cover, self.pull) / self.cos,
        };
        if matches!(
            decide(LeastDraftRead::Held, Margin::of(above), band),
            Ok(Sign::Zero)
        ) {
            return Ok(Reading::Held);
        }

        let mut seen = Seen {
            asked: self,
            least: None,
            heights: None,
            below: T::zero(),
        };
        for spot in inside.boundary() {
            seen.point(spot);
        }
        for y in inside.sought(self.pull).chain(inside.sought(-self.pull)) {
            let Some((spot, clear)) = inside.site(y) else {
                continue;
            };
            seen.site(&inside, &spot, clear);
            for y in self.beside(&shape, &spot).into_iter().flatten() {
                if let Some((spot, clear)) = inside.site(y) {
                    seen.site(&inside, &spot, clear);
                }
            }
        }
        let short = WithinEnds {
            below: seen.below,
            above: above.max(seen.below),
        };
        let past = (short.below - band.escalate_width().at::<T>()).structure_positive();
        Ok(match (seen.least, seen.heights) {
            (Some((at, sine)), Some((lo, hi))) if past => {
                let tall = hi - lo;
                Reading::Short(ShortFace {
                    face,
                    at,
                    sine,
                    least: least.min(sine),
                    short,
                    tall: WithinEnds {
                        below: tall,
                        above: self.tallest(&shape, &cover).max(tall),
                    },
                })
            }
            _ => Reading::Open(short),
        })
    }

    /// **How tall the part that leans by less than was asked can be**: no
    /// taller than the face, and on a round surface no taller than where its
    /// normals can go.
    fn tallest(&self, shape: &Shape<T>, cover: &geom::cover::Cover<T>) -> T {
        let two = T::from_f64(2.0);
        let (lo, hi) = cover.range_along(cover.ball().0, self.pull);
        let whole = hi - lo;
        let round = match shape {
            Shape::Sphere { radius, .. } => two * *radius * self.sin,
            // A point is the middle of its tube and the tube's radius along
            // the normal from it.
            Shape::Ring {
                frame,
                major,
                minor,
            } => two * (*major * off_axis(frame.axis(), self.pull).norm() + *minor * self.sin),
            Shape::Ruled(ruled) if !ruled.cone => {
                let (lo, hi) = cover.range_along(ruled.base, ruled.axis);
                (hi - lo) * ruled.axis.dot(self.pull).abs() + two * ruled.radius * self.sin
            }
            Shape::Ruled(_) | Shape::Flat { .. } => whole,
        };
        whole.min(round)
    }

    /// **Points round the surface from `spot` where it leans the least and
    /// just less than was asked**, either way: where to look, each read for
    /// itself.
    fn beside(&self, shape: &Shape<T>, spot: &Spot<T>) -> [Option<Point3<T>>; 6] {
        let edge = self.sin * T::from_f64(0.999_999);
        let sines = [T::zero(), edge, -edge];
        let [a, b, c] = sines.map(|sine| match (shape, spot.ruling) {
            (Shape::Flat { .. }, _) => [None; 2],
            (Shape::Ruled(ruled), Some((_, off))) => {
                // Round the axis at one height, the sine is a constant and a
                // cosine of the way round.
                let from = spot.at - ruled.base;
                let foot = ruled.base + ruled.axis * from.dot(ruled.axis);
                let steady = spot.normal.dot(ruled.axis) * ruled.axis.dot(self.pull);
                let toward = off_axis(ruled.axis, self.pull);
                let round = direction(toward)
                    .zip(quotient(sine - steady, toward.norm() * ruled.cos))
                    .map(|(toward, cos)| {
                        let cos = cos.max(-T::one()).min(T::one());
                        let aside = ruled.axis.cross(toward)
                            * (T::one() - cos.powi(2)).max(T::zero()).sqrt();
                        [aside, -aside].map(|aside| foot + (toward * cos + aside) * off)
                    });
                round.map_or([None; 2], |round| round.map(Some))
            }
            (Shape::Sphere { .. } | Shape::Ring { .. } | Shape::Ruled(_), _) => {
                let radius = match shape {
                    Shape::Ring { minor, .. } => *minor,
                    _ => T::one() / spot.bends,
                };
                let turned = direction(off_axis(self.pull, spot.normal)).map(|level| {
                    let normal =
                        level * (T::one() - sine.powi(2)).max(T::zero()).sqrt() + self.pull * sine;
                    spot.at + (normal - spot.normal) * radius
                });
                [turned, None]
            }
        });
        [a[0], a[1], b[0], b[1], c[0], c[1]]
    }
}

/// What the points read of one face have shown.
struct Seen<'a, T: Real> {
    asked: &'a Asked<T>,
    /// The point that leans the least, and its lean's sine.
    least: Option<(Point3<T>, T)>,
    /// The lowest and the highest along the pull that is certain to be short.
    heights: Option<(T, T)>,
    /// How far the face is certain to fall behind.
    below: T,
}

impl<T: geom_brep::ScalarLanes> Seen<'_, T> {
    /// Reads a point of the face. Gives by how much it is short, as
    /// [`Asked::behind`], where it is.
    fn point(&mut self, spot: &Spot<T>) -> Option<T> {
        let lean = spot.normal.dot(self.asked.pull).abs();
        let behind = self.asked.behind(lean);
        if !behind.structure_positive() {
            return None;
        }
        if self
            .least
            .is_none_or(|(_, least)| (least - lean).structure_positive())
        {
            self.least = Some((spot.at, lean));
        }
        let height = (spot.at - Point3::origin()).dot(self.asked.pull);
        self.heights = Some(self.heights.map_or((height, height), |(lo, hi)| {
            (lo.min(height), hi.max(height))
        }));
        Some(behind)
    }

    /// Reads a point inside the face, and the steepest line through it.
    fn site(&mut self, inside: &Below<'_, T>, spot: &Spot<T>, clear: T) {
        let Some(behind) = self.point(spot) else {
            return;
        };
        for arms in inside.steepest_arms(spot, clear, self.asked.pull) {
            let runs = arms.map(|(long, bends)| {
                quotient(long * behind, behind + bends * long).map_or(T::zero(), |m| {
                    claimed(behind * m - T::from_f64(0.5) * bends * m.powi(2))
                })
            });
            self.below = self.below.max((runs[0] + runs[1]) / self.asked.cos);
        }
    }
}
