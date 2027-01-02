//! **A face's corner at a point, and what it holds**: its two bounds as
//! the edges that leave the point ([`Corner`]), read against a third edge
//! by the one corner reading ([`geom_brep::claim::corner`]). Tier 3's
//! pinch corners, the split's cone corners, the census's cones, the cut's
//! fate, the overlap's corners and the parting's passes all read it.

use geom_brep::claim::corner::{Bound, Holds, corner_holds};
use geom_brep::claim::edge::{EdgeRun, EdgeSideRefusal, FaceAt};
use geom_brep::curve_pair::SpanEnd;
use geom_core::ladder::{Aborts, Answering, Climb, Refusal, Rung, climb};
use geom_core::{Band, Decide, Point3, Real, UnitVec3, Vec3};

use crate::body::Body;
use crate::entity::{FaceKey, HalfEdgeKey};

/// **`he`'s edge as it leaves `he`'s start**, on the carrier a reader of
/// its course takes ([`crate::straight_edge::carrier_read`]); `None` where a
/// key does not resolve or the edge's carrier is not certified.
pub(crate) fn edge_run<T: Real>(body: &Body<T>, he: HalfEdgeKey) -> Option<EdgeRun<T>> {
    let key = body.get_half_edge(he)?.edge;
    let view = body.edge(key)?;
    let (carrier, params) = crate::straight_edge::carrier_read(body, key, view.certified()?);
    Some(EdgeRun {
        carrier,
        params,
        from: if view.record().he_plus == he {
            SpanEnd::Start
        } else {
            SpanEnd::Stop
        },
    })
}

/// **`face` at a point of it whose normal there is `normal`**, as its
/// corners are read; `None` where its surface does not resolve.
pub(crate) fn face_at<T: Real>(
    body: &Body<T>,
    face: FaceKey,
    normal: Vec3<T>,
) -> Option<FaceAt<'_, T>> {
    let surface = body.face(face)?.surface().ok()?;
    Some(FaceAt { surface, normal })
}

/// **One corner of a face at a point**: swept counterclockwise about the
/// face's outward normal from its first bound to its second, each an edge
/// as it leaves the point.
#[derive(Clone, Debug)]
pub(crate) struct Corner<T: Real> {
    /// The bound the face lies left of.
    pub(crate) from: EdgeRun<T>,
    /// The bound the face lies right of.
    pub(crate) to: EdgeRun<T>,
}

impl<T: Decide> Corner<T> {
    /// **The straight corner at a point inside an edge**, at the
    /// carrier's parameter `t` in `params`: the half-turn on the left of
    /// the half-edge that walks the edge `t₀ → t₁` where `forward`, and
    /// of its mate otherwise. Its bounds are the edge's own two halves.
    pub(crate) fn straight(carrier: &geom::Curve3<T>, t: T, params: (T, T), forward: bool) -> Self {
        let [ahead, behind] = EdgeRun::halves(carrier, t, params);
        let along = Self {
            from: ahead,
            to: behind,
        };
        if forward { along } else { along.reversed() }
    }

    /// The same corner read about the opposite normal.
    pub(crate) fn reversed(self) -> Self {
        Self {
            from: self.to,
            to: self.from,
        }
    }
}

impl<T: geom_brep::ScalarLanes> Corner<T> {
    /// Where `edge`, leaving the corner's point, lies against it, in
    /// the `face` it is a corner of ([`corner_holds`]).
    ///
    /// # Errors
    ///
    /// The reading's refusal.
    pub(crate) fn holds(
        &self,
        edge: &EdgeRun<T>,
        face: FaceAt<'_, T>,
        band: Band,
    ) -> Result<Holds, EdgeSideRefusal> {
        corner_holds(edge, [&self.from, &self.to], face, band)
    }

    /// [`Self::holds`] of a direction `d` with no edge behind it, out of
    /// `at`. A direction has no extent of its own, so it is read over what
    /// the verdict is used over (`crates/geom-core/README.md`, "*A direction
    /// drawn between two such edges*"): the corner, as far as its longer
    /// bound runs. It is not the segment between the bounds' far points,
    /// which is for a direction drawn between those two: this one is drawn
    /// between two edges of something else, a sector's or a contact line's,
    /// and in a needle's corner the segment stops short of where the needle
    /// is wide enough to read.
    ///
    /// # Errors
    ///
    /// The reading's refusal.
    pub(crate) fn holds_direction(
        &self,
        (at, d): (Point3<T>, UnitVec3<T>),
        face: FaceAt<'_, T>,
        band: Band,
    ) -> Result<Holds, EdgeSideRefusal> {
        let length = self.from.length().max(self.to.length());
        self.holds(&EdgeRun::along(at, d, length), face, band)
    }

    /// **Whether two corners at one point share an open part**, in one
    /// `face`: a bound of one is inside the other, or the two share a
    /// first bound or a second, seen along the face's normal, so a bound
    /// that stands over the other's counts. The ends of a shared part are
    /// bounds of one inside or on the other, so two corners that share one
    /// do one of these.
    ///
    /// # Errors
    ///
    /// The refusal that ranks first, where no reading answers that they
    /// share one. A corner whose own two bounds run together is a whole
    /// turn or nothing, and is unread
    /// ([`geom_brep::claim::edge::Unread::OneBound`]).
    pub(crate) fn meets(
        &self,
        other: &Self,
        face: FaceAt<'_, T>,
        band: Band,
    ) -> Result<bool, EdgeSideRefusal> {
        let reads = [
            (&other.from, Bound::First, self),
            (&other.to, Bound::Second, self),
            (&self.from, Bound::First, other),
            (&self.to, Bound::Second, other),
        ];
        // any-climb: pin — two_corners_that_share_a_part_meet_past_a_bound_in_band
        match climb(Answering::Any, reads, |(edge, own, corner)| {
            let shares = corner
                .holds(edge, face, band)
                .and_then(|holds| match holds {
                    Holds::In => Ok(true),
                    Holds::Along(bound) | Holds::Over(bound) | Holds::Level(bound, _) => {
                        Ok(bound == own)
                    }
                    Holds::Out => Ok(false),
                    Holds::OneBound => Err(geom_brep::claim::edge::Unread::OneBound.into()),
                });
            Rung::holds(shares, true, refusal)
        }) {
            Climb::Answered { answer, .. } => answer,
            Climb::Passed => Ok(false),
            Climb::Undecided(why) => Err(why),
        }
    }
}

/// What a corner's refusal is to a search over corners: a number in the
/// band by its margin, and what was not read a limit.
///
/// # Errors
///
/// None: no refusal of a corner stops a search.
pub(crate) fn refusal(why: &EdgeSideRefusal) -> Result<Refusal, Aborts> {
    Ok(match why {
        EdgeSideRefusal::InBand(diag) => Refusal::Margin(*diag),
        EdgeSideRefusal::Unread(_) => Refusal::Limit,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use geom_brep::claim::corner::{Bound, Holds};
    use geom_brep::claim::edge::{EdgeRun, EdgeSideRefusal, FaceAt, Unread};
    use geom_brep::curve_pair::SpanEnd;
    use geom_core::{Band, Point3, UnitVec3, Vec3};

    use super::Corner;

    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    /// The plane every corner here lies in.
    fn plane() -> geom::Surface<f64> {
        geom::Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        }
    }

    fn up(surface: &geom::Surface<f64>) -> FaceAt<'_, f64> {
        FaceAt {
            surface,
            normal: Vec3::unit_z(),
        }
    }

    /// The straight run out of `at`, `angle` off `+x`, `length` long.
    fn out(at: Point3<f64>, angle: f64, length: f64) -> EdgeRun<f64> {
        let dir = Vec3::new(angle.cos(), angle.sin(), 0.0);
        EdgeRun::along(at, UnitVec3::squared(dir), length)
    }

    fn corner(from: f64, to: f64, length: f64) -> Corner<f64> {
        let at = Point3::origin();
        Corner {
            from: out(at, from, length),
            to: out(at, to, length),
        }
    }

    /// **An edge leaving a point in band of the corner's own is read
    /// where it stands**: a line `1.25e-8` above `+x` at its reach, 1, is
    /// in the quarter corner from one point, and from a point `5e-9` lower
    /// ends `0.75e-8` above it, in band.
    #[test]
    fn an_edge_from_a_point_beside_the_corners_is_read_where_it_stands() {
        let quarter = corner(0.0, 1.5, 1.0);
        let read = |drop: f64| {
            let edge = out(Point3::new(0.0, -drop, 0.0), 1.25e-8, 1.0);
            quarter.holds(&edge, up(&plane()), band())
        };
        assert_eq!(read(0.0), Ok(Holds::In));
        assert!(matches!(read(5e-9), Err(EdgeSideRefusal::InBand(_))));
    }

    /// **A direction is read as far as a bound runs, and no farther**: one
    /// `1e-4` off a bound is inside the corner where the bound is a metre
    /// long, and along it where the bound is a micrometre.
    #[test]
    fn a_direction_is_read_over_the_whole_of_each_bound() {
        let read = |first: f64| {
            let c = Corner {
                from: out(Point3::origin(), 0.0, first),
                to: out(Point3::origin(), 1.5, 1.0),
            };
            let d = Vec3::new(1.0, 1e-4, 0.0);
            c.holds_direction(
                (Point3::origin(), UnitVec3::squared(d)),
                up(&plane()),
                band(),
            )
        };
        assert_eq!(read(1.0), Ok(Holds::In));
        assert_eq!(read(1e-6), Ok(Holds::Along(Bound::First)));
    }

    /// **The half-turn at a point inside an edge** is on the left of the
    /// half-edge that walks it, whichever way that runs, with each half
    /// read to its own end: a direction `6e-9` above the edge at a metre
    /// is in band of a half that long and along one a tenth as long.
    #[test]
    fn a_straight_corner_is_left_of_its_half_edge() {
        let line = geom::Curve3::line(Point3::origin(), UnitVec3::exact_x());
        let at = Point3::new(0.1, 0.0, 0.0);
        let read = |forward, d: Vec3<f64>| {
            Corner::straight(&line, 0.1, (0.0, 1.1), forward).holds_direction(
                (at, UnitVec3::squared(d)),
                up(&plane()),
                band(),
            )
        };
        for up in [1.0, -1.0] {
            let expected = |forward| {
                if forward == (up > 0.0) {
                    Holds::In
                } else {
                    Holds::Out
                }
            };
            for forward in [true, false] {
                assert_eq!(read(forward, Vec3::unit_y() * up), Ok(expected(forward)));
            }
        }
        let flat = |x: f64| read(true, Vec3::new(x, 6e-9, 0.0));
        assert!(matches!(flat(1.0), Err(EdgeSideRefusal::InBand(_))));
        assert_eq!(flat(-1.0), Ok(Holds::Along(Bound::Second)));
    }

    /// **Two corners of faces that touch and part share a part where one
    /// stands over the other**: a ball resting on a plane, whose corner's
    /// edges rise from it over the plane's, and not where they rise over the
    /// two bounds the other way round.
    #[test]
    fn a_corner_that_stands_over_another_meets_it() {
        let z = Vec3::unit_z();
        let rising = |angle: f64| {
            let dir = Vec3::new(angle.cos(), angle.sin(), 0.0);
            EdgeRun {
                carrier: geom::Curve3::circle(
                    Point3::origin() + z,
                    dir.cross(z),
                    geom_core::Size::fixture(1.0),
                    -z,
                ),
                params: (0.0, 0.5),
                from: SpanEnd::Start,
            }
        };
        let above = |from: f64, to: f64| Corner {
            from: rising(from),
            to: rising(to),
        };
        let flat = corner(0.0, 1.5, 1.0);
        for (other, shares) in [(above(0.0, 1.5), true), (above(1.5, 0.0), false)] {
            assert_eq!(flat.meets(&other, up(&plane()), band()), Ok(shares));
            assert_eq!(other.meets(&flat, up(&plane()), band()), Ok(shares));
        }
    }

    /// Corners meet where a bound of one is inside the other or they share
    /// a bound of one rank, and not back to back; a bound in band answers
    /// nothing where another shows a shared part, and refuses otherwise; a
    /// corner of one ray is unread.
    #[test]
    fn two_corners_that_share_a_part_meet_past_a_bound_in_band() {
        let meets = |x: Corner<f64>, y: Corner<f64>| {
            let there = x.meets(&y, up(&plane()), band());
            let back = y.meets(&x, up(&plane()), band());
            assert_eq!(there.is_ok(), back.is_ok());
            if there.is_ok() {
                assert_eq!(there, back);
            }
            there
        };
        let x = || corner(0.0, 1.0, 1.0);
        assert_eq!(meets(x(), corner(0.5, 2.0, 1.0)), Ok(true), "overlapping");
        assert_eq!(
            meets(x(), corner(0.2, 0.8, 1.0)),
            Ok(true),
            "one in the other"
        );
        assert_eq!(meets(x(), x()), Ok(true), "the same corner");
        assert_eq!(
            meets(x(), corner(0.0, 2.0, 1.0)),
            Ok(true),
            "one first bound"
        );
        assert_eq!(meets(x(), corner(1.0, 2.0, 1.0)), Ok(false), "back to back");
        assert_eq!(
            meets(x(), corner(1.0, 0.0, 1.0)),
            Ok(false),
            "the rest of the turn"
        );
        assert_eq!(meets(x(), corner(2.0, 3.0, 1.0)), Ok(false), "apart");
        assert_eq!(
            meets(x(), corner(5e-9, 2.0, 1.0)),
            Ok(true),
            "past a bound in band"
        );
        assert!(matches!(
            meets(x(), corner(1.0 + 5e-9, 2.0, 1.0)),
            Err(EdgeSideRefusal::InBand(_))
        ));
        assert_eq!(
            meets(x(), corner(2.0, 2.0, 1.0)),
            Err(EdgeSideRefusal::Unread(Unread::OneBound))
        );
    }
}
