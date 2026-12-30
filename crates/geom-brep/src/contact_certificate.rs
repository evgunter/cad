//! **A contact certificate**: how two analytic surfaces meet along the
//! whole of an edge (C7, [`crate::contact`]), held with the support it was
//! read over.
//!
//! The reading asks only what [`ContactSupport`] states: the two surfaces
//! in the order asked, the carrier, its span, the band and the reach of the
//! faces. The body enters as the reach alone, which is a few numbers: how far
//! the faces go, the arm it is folded with, and, where the asker reads the
//! edge's class, how far the shorter face runs. So an edge whose two faces are
//! cut elsewhere keeps its reading where the numbers stay. The edge's own certificate holds it beside the locus
//! ([`crate::LocusCertificate`]), and every door that hands that certificate
//! on hands this too.
//!
//! **What it covers is decided here, never on a door's word**
//! ([`ContactCertificate::covers`]): every field of the support compared
//! with the asker's, each value by [`Real::same_value`]. An edge that was
//! moved, mirrored, scaled, split or put between other surfaces has another
//! support, and its contact is read again. A scalar whose values are never
//! the same (a dual, `Sym`, `Probe`) reads none.
//!
//! **Only a proof is held**: one crossing of one sign over the whole edge,
//! or a touch along all of it. A contact that turns, or that is left
//! undecided, is read at each ask. So is one whose reading asked a face's
//! cover ([`crate::reach::CoverWatch`]): how far a cover reaches is no part of the
//! support.
//!
//! **A read leaves what the reading left**: its decisions are replayed in
//! the reading's place, and in every test build the asker's own support is
//! read again beside it and must give the same answer and the same
//! decisions ([`locus_certificate::read_or_derive`]).

use std::sync::Arc;

use geom::{Curve3, Surface};
use geom_core::k_stats::{self, Replayable};
use geom_core::{Band, Decide, Indeterminate, Real};

use crate::contact::{Contact, Crossed};
use crate::locus_certificate::{self, Certified, Held};
use crate::reach::{CoverWatch, HeldReach, ReachBounds};

/// **All that the contact of two analytic surfaces along an edge is read
/// from.** The reader ([`crate::edge_wedge::analytic_contact`]) is handed
/// this and nothing else, so what it comes to read is a field here, and
/// [`ContactCertificate::covers`] does not compile until it compares it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ContactSupport<'a, 'r, T: Real> {
    /// The two surfaces in the order asked: a crossing's sign is read off
    /// their normals in that order.
    pub(crate) faces: [&'a Surface<T>; 2],
    pub(crate) carrier: &'a Curve3<T>,
    pub(crate) span: (T, T),
    pub(crate) reach: ReachBounds<'r, T>,
    pub(crate) band: Band,
}

/// What [`crate::contact`] reads of an edge: `None` where no identity means
/// reaches it.
pub(crate) type ContactRead<T> = Option<Result<Contact<T>, Indeterminate>>;

/// A contact proved along the whole edge: the two of [`Contact`]'s answers
/// that refuse no edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Met {
    Crossing(Crossed),
    Touching,
}

impl Met {
    /// What `read` proves, where it proves a class over the whole edge.
    fn of<T>(read: &ContactRead<T>) -> Option<Self> {
        match read {
            Some(Ok(Contact::Crossing(crossed))) => Some(Self::Crossing(*crossed)),
            Some(Ok(Contact::Touching)) => Some(Self::Touching),
            Some(Ok(Contact::Mixed { .. } | Contact::Crossings { .. }) | Err(_)) | None => None,
        }
    }

    fn contact<T>(self) -> Contact<T> {
        match self {
            Self::Crossing(crossed) => Contact::Crossing(crossed),
            Self::Touching => Contact::Touching,
        }
    }
}

/// **A contact read over one support** (module docs). Made only by reading
/// it ([`Self::read_or_derive`]). Cheap to clone: the reading is shared.
#[derive(Clone, Debug)]
pub(crate) struct ContactCertificate<T: Real>(Arc<Reading<T>>);

/// The support as it is held, what was read over it, and the decisions of
/// that reading, which a read replays.
#[derive(Debug)]
struct Reading<T: Real> {
    faces: [Surface<T>; 2],
    carrier: Curve3<T>,
    span: (T, T),
    reach: HeldReach<T>,
    band: Band,
    met: Met,
    recorded: Replayable,
}

#[cfg(any(test, feature = "test-support"))]
impl<T: Real> ContactCertificate<T> {
    /// Whether `other` holds the same reading, every field: the support by
    /// its stored numbers, the rest by equality.
    pub(crate) fn stored_numbers_equal<U: Real>(&self, other: &ContactCertificate<U>) -> bool {
        use geom_core::scalar_map::stored_numbers as n;
        let Reading {
            faces,
            carrier,
            span,
            reach,
            band,
            met,
            recorded,
        } = &*self.0;
        let theirs = &*other.0;
        n(faces) == n(&theirs.faces)
            && n(carrier) == n(&theirs.carrier)
            && n(span) == n(&theirs.span)
            && n(reach) == n(&theirs.reach)
            && *band == theirs.band
            && *met == theirs.met
            && *recorded == theirs.recorded
    }
}

impl<T: Decide> ContactCertificate<T> {
    /// **Whether this reading is `asked`'s own**: every number of the two
    /// supports alike, the surfaces in one order, at one band. Each support
    /// is taken apart whole, so a field added to either is compared or does
    /// not compile.
    fn covers(&self, asked: &ContactSupport<'_, '_, T>) -> bool {
        let Reading {
            faces: [plus, minus],
            carrier,
            span: (t0, t1),
            reach,
            band,
            met: _,
            recorded: _,
        } = &*self.0;
        let ContactSupport {
            faces: [asked_plus, asked_minus],
            carrier: asked_carrier,
            span: (asked_t0, asked_t1),
            reach: asked_reach,
            band: asked_band,
        } = asked;
        band == asked_band
            && t0.same_value(*asked_t0)
            && t1.same_value(*asked_t1)
            && reach.is(asked_reach)
            && carrier.same_numbers_by(asked_carrier, T::same_value)
            && plus.same_numbers_by(asked_plus, T::same_value)
            && minus.same_numbers_by(asked_minus, T::same_value)
    }

    /// **The contact over `asked`**, off the first of `kept` that covers it,
    /// or read ([`locus_certificate::read_or_derive`]); and the certificate of
    /// it for the edge to hold, where the reading is one (module docs).
    pub(crate) fn read_or_derive(
        kept: &[&Self],
        asked: ContactSupport<'_, '_, T>,
    ) -> (ContactRead<T>, Option<Self>) {
        let certified = locus_certificate::read_or_derive(
            Certified::Contact,
            kept.iter()
                .filter(|held| held.covers(&asked))
                .map(|&held| Held::own(held.clone(), &held.0.recorded)),
            || match Self::read(asked) {
                (_, Some(certificate)) => Ok(certificate),
                (read, None) => Err(read),
            },
            |held| {
                // Of what the asker is handed, and not of what is held.
                let [answer, again] =
                    [held.answer(), Self::read(asked).0].map(|a| format!("{a:?}"));
                (answer != again).then(|| format!("{answer} held, {again} read"))
            },
        );
        match certified {
            Ok(held) => (held.answer(), Some(held)),
            Err(read) => (read, None),
        }
    }

    /// What an asker is handed of this.
    fn answer(&self) -> ContactRead<T> {
        Some(Ok(self.0.met.contact()))
    }

    /// `asked` read, and the certificate of it where the reading is a proof
    /// over the support.
    fn read(asked: ContactSupport<'_, '_, T>) -> (ContactRead<T>, Option<Self>) {
        let watch = CoverWatch::of(asked.reach);
        let (read, recorded) = k_stats::run_replayable(|| {
            crate::edge_wedge::analytic_contact(ContactSupport {
                reach: watch.bounds(),
                ..asked
            })
        });
        let Some(met) = Met::of(&read).filter(|_| !watch.read()) else {
            return (read, None);
        };
        let ContactSupport {
            faces,
            carrier,
            span,
            reach,
            band,
        } = asked;
        let certificate = Self(Arc::new(Reading {
            faces: faces.map(Surface::clone),
            carrier: carrier.clone(),
            span,
            reach: HeldReach::of(reach),
            band,
            met,
            recorded,
        }));
        (read, Some(certificate))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod support_rows {
    use super::*;
    use crate::locus_certificate::counts;
    use crate::reach::ReadAbove;
    use geom::Frame;
    use geom_core::{Lever, Point3, Size, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn at_height(z: f64) -> Point3<f64> {
        Point3::new(0.0, 0.0, z)
    }

    /// The plane `z = z`, its seam along `u`.
    fn floor(z: f64, u: Vec3<f64>) -> Surface<f64> {
        let frame = Frame::new(at_height(z), Vec3::unit_z(), u);
        Surface::Plane { frame }
    }

    fn pipe(radius: f64) -> Surface<f64> {
        Surface::Cylinder {
            frame: Frame::new(at_height(0.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(radius, Tol::witness()),
        }
    }

    fn rim(radius: f64) -> Curve3<f64> {
        let size = Size::fixture(radius);
        Curve3::circle(at_height(0.0), Vec3::unit_z(), size, Vec3::unit_x())
    }

    /// The world's placement, and one that differs from it by a rounding in
    /// the second axis alone.
    fn differing_in_the_second_axis() -> [Frame<f64>; 2] {
        let mut map = geom_core::Affine3::identity();
        let at = |map: &geom_core::Affine3<f64>| {
            Frame::of_motion(&geom_core::test_support::stated(map).unwrap())
        };
        let world = at(&map);
        map.linear.c1.y += f64::EPSILON;
        [world, at(&map)]
    }

    fn lever(x: f64) -> Lever<f64> {
        geom_core::test_support::fixture_lever(x)
    }

    /// A cover that reaches so far, and how often it was asked.
    struct Far(f64, core::cell::Cell<u32>);

    impl ReadAbove<f64> for Far {
        fn above(&self) -> Option<Lever<f64>> {
            self.1.set(self.1.get() + 1);
            Some(lever(self.0))
        }
    }

    /// The support of `rim` between `plane` and `wall` over a radian of it.
    fn rim_of<'a>(
        plane: &'a Surface<f64>,
        wall: &'a Surface<f64>,
        rim: &'a Curve3<f64>,
    ) -> ContactSupport<'a, 'static, f64> {
        ContactSupport {
            faces: [plane, wall],
            carrier: rim,
            span: (0.0, 1.0),
            reach: ReachBounds::below_only(lever(0.5)),
            band: band(),
        }
    }

    /// Reads `support`, offered `kept`: whether the answer came off it, and
    /// the certificate handed back.
    fn read(
        kept: &[&ContactCertificate<f64>],
        support: ContactSupport<'_, '_, f64>,
    ) -> (bool, Option<ContactCertificate<f64>>) {
        let reads = || counts::of(Certified::Contact).0;
        let before = reads();
        let (_, certificate) = ContactCertificate::read_or_derive(kept, support);
        (reads() > before, certificate)
    }

    /// **A held contact is read for its own support and no other**: a rim
    /// of a pipe on a floor, and that edge with one field of the support
    /// changed, each field in turn, the least a number can change by.
    /// *Breaks if* `covers` leaves a field out: the edge changed there
    /// reads the other's contact.
    #[test]
    fn a_held_contact_covers_its_own_support_alone() {
        let (plane, wall, circle) = (floor(0.0, Vec3::unit_x()), pipe(1.0), rim(1.0));
        let own = rim_of(&plane, &wall, &circle);
        let (read_off, held) = read(&[], own);
        let held = held.unwrap();
        assert!(!read_off);
        let (read_off, again) = read(&[&held], own);
        assert!(read_off && Arc::ptr_eq(&held.0, &again.unwrap().0));

        let next = 1.0 + f64::EPSILON;
        let (raised, turned) = (floor(1e-300, Vec3::unit_x()), floor(0.0, Vec3::unit_y()));
        let (wide, wide_rim) = (pipe(next), rim(next));
        let cover = Far(0.5, core::cell::Cell::new(0));
        let least = ReachBounds::below_only(lever(0.5));
        let wider = Band::linear_at(Tol::witness(), 2.0 * Tol::witness().eps()).unwrap();
        let others = [
            (
                "the faces' order",
                ContactSupport {
                    faces: [&wall, &plane],
                    ..own
                },
            ),
            (
                "a plane's origin",
                ContactSupport {
                    faces: [&raised, &wall],
                    ..own
                },
            ),
            (
                "a plane's seam",
                ContactSupport {
                    faces: [&turned, &wall],
                    ..own
                },
            ),
            (
                "a wall's radius",
                ContactSupport {
                    faces: [&plane, &wide],
                    ..own
                },
            ),
            (
                "the carrier",
                ContactSupport {
                    carrier: &wide_rim,
                    ..own
                },
            ),
            (
                "the span's start",
                ContactSupport {
                    span: (1e-300, 1.0),
                    ..own
                },
            ),
            (
                "the span's end",
                ContactSupport {
                    span: (0.0, next),
                    ..own
                },
            ),
            (
                "the points' reach",
                ContactSupport {
                    reach: ReachBounds::below_only(lever(0.5 * next)),
                    ..own
                },
            ),
            (
                "an arm",
                ContactSupport {
                    reach: least.folded(lever(0.7)),
                    ..own
                },
            ),
            (
                "a reach known exactly",
                ContactSupport {
                    reach: ReachBounds::exact(lever(0.5)),
                    ..own
                },
            ),
            ("the band", ContactSupport { band: wider, ..own }),
        ];
        for (what, other) in others {
            assert!(!read(&[&held], other).0, "{what}");
        }
        let two_arms = [0.7, 0.8].map(|arm| ContactSupport {
            reach: least.folded(lever(arm)),
            ..own
        });
        let (_, armed) = read(&[], two_arms[0]);
        assert!(!read(&[&armed.unwrap()], two_arms[1]).0, "the arm's length");
        // A cover is no part of the support, and a contact that read none
        // says as much whichever bounds the reach.
        let covered = ContactSupport {
            reach: ReachBounds::lazy(lever(0.5), &cover),
            ..own
        };
        assert!(read(&[&held], covered).0, "the cover's reach");
    }

    /// A shorter face that runs so far from its edge.
    struct Runs(f64);

    impl crate::ReadRun<f64> for Runs {
        fn run(&self) -> Option<Lever<f64>> {
            Some(lever(self.0))
        }

        fn stand(&self) -> Option<crate::Stand<f64>> {
            Some(crate::Stand {
                between: self.0,
                apart: self.0,
            })
        }
    }

    /// **The shorter face's run is a number of the support**: two planes that
    /// part by 30 ε over a run of 1 cross along their edge, and by 3 ε over a
    /// tenth of it they are not read to, at one reach of the faces. A contact
    /// held with a run is read for that run alone, and neither it nor one held
    /// without covers the other. *Breaks if* `HeldReach` leaves the run out: the
    /// shorter face then reads the longer one's crossing.
    #[test]
    fn a_held_contact_is_read_for_its_own_run_alone() {
        let sine = 30.0 * Tol::witness().eps();
        let normal = Vec3::new(0.0, sine, (1.0 - sine * sine).sqrt());
        let leaning = Surface::Plane {
            frame: Frame::new(at_height(0.0), normal, Vec3::unit_x()),
        };
        let flat = floor(0.0, Vec3::unit_x());
        let line = Curve3::line(at_height(0.0), geom::stated_direction(Vec3::unit_x()));
        let runs = [1.0, 1.0 - f64::EPSILON, 0.1].map(Runs);
        let reach = ReachBounds::below_only(lever(3.0));
        let over = |reach| ContactSupport {
            reach,
            ..rim_of(&flat, &leaning, &line)
        };
        let [long, rounded, short] = runs.each_ref().map(|run| over(reach.with_run(run)));
        let alone = over(reach);
        let met = |kept: &[&_], asked| Met::of(&ContactCertificate::read_or_derive(kept, asked).0);
        let held = read(&[], long).1.unwrap();
        assert!(matches!(met(&[], long), Some(Met::Crossing(_))));
        assert!(read(&[&held], long).0, "its own run");
        assert!(!read(&[&held], rounded).0, "a run a rounding shorter");
        assert!(!read(&[&held], alone).0, "no run");
        assert!(!read(&[&read(&[], alone).1.unwrap()], long).0, "held alone");
        assert_eq!(met(&[&held], short), None, "3 ε is no crossing");
    }

    /// **How far the faces get from each other is no part of the support**, so
    /// a reading that asks it is not held.
    #[test]
    fn a_reading_that_asks_how_far_the_faces_get_is_watched() {
        let runs = Runs(1.0);
        let watch = CoverWatch::of(ReachBounds::exact(lever(3.0)).with_run(&runs));
        assert!(watch.bounds().run().is_some() && !watch.read());
        assert!(watch.bounds().stand().is_some() && watch.read());
    }

    /// **A frame's second axis is a number of the support**, in a surface and
    /// in a carrier, though their content comparisons leave it to the other
    /// two axes.
    #[test]
    fn a_second_axis_alone_tells_two_supports_apart() {
        let frames = differing_in_the_second_axis();
        let (plane, radius) = (
            floor(0.0, Vec3::unit_x()),
            geom::Radius::fixture(1.0, Tol::witness()),
        );
        let [wall, other_wall] = frames.map(|frame| Surface::Cylinder { frame, radius });
        let [rim, other_rim] =
            frames.map(|at| Curve3::Circle(geom::Circle::new(at, Size::fixture(1.0))));
        assert!(wall.shares_content_by(&other_wall, f64::same_value));
        let own = rim_of(&plane, &wall, &rim);
        let held = read(&[], own).1.unwrap();
        assert!(read(&[&held], own).0, "its own support");
        let walled = ContactSupport {
            faces: [&plane, &other_wall],
            ..own
        };
        assert!(!read(&[&held], walled).0, "the wall's second axis");
        let carried = ContactSupport {
            carrier: &other_rim,
            ..own
        };
        assert!(!read(&[&held], carried).0, "the carrier's second axis");
    }

    /// A closed cubic loop of eight points about the origin, on dyadic
    /// numbers.
    fn dyadic_loop() -> geom::PeriodicNurbs3<f64> {
        let at = |i: u32| {
            let a = f64::from(i) * core::f64::consts::FRAC_PI_4;
            let [x, y] = [a.cos(), a.sin()].map(|x| (x * 64.0).round() / 64.0 + 0.0);
            Point3::new(x, y, f64::from(i % 3) / 8.0)
        };
        let knots = (0..8).map(|i| f64::from(i) + 0.25 * f64::from(i % 2));
        geom::PeriodicNurbs3::new(3, knots.collect(), (0..8).map(at).collect(), 8.0).unwrap()
    }

    /// **Every kind of carrier is itself and not the one a rounding away**
    /// ([`Curve3::same_numbers_by`], which a release build reads a held
    /// contact on): each beside its least change, and where the content
    /// comparison sees none, that change is what it leaves out.
    #[test]
    fn a_carrier_is_told_from_its_least_change() {
        let next = 1.0 + f64::EPSILON;
        let frames = differing_in_the_second_axis();
        let ring = geom::RingTorus::fixture(3.0, 1.0, Tol::witness());
        let line = |y: f64| {
            let through = Point3::new(0.0, y, 0.0);
            Curve3::line(through, geom::stated_direction(Vec3::unit_x()))
        };
        let net = |y: f64| {
            let knots = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1);
            let points = vec![Point3::new(1.0, 0.0, 0.0), Point3::new(0.0, y, 0.0)];
            let net = geom::NurbsCurve3::new(knots.unwrap(), points, vec![1.0, 1.0]);
            Curve3::Nurbs(Arc::new(net.unwrap()))
        };
        // Out and back by a move that the cyclic data returns from to the
        // bit, and the openings, whose points are its combinations, do not.
        let by = Vec3::new(1024.0, 1024.0, 1024.0);
        let there = dyadic_loop();
        let back = there.map_points(|p| p + by).map_points(|p| p - by);
        let [there, back] = [there, back].map(|turn| Curve3::Periodic(Arc::new(turn)));
        assert!(
            (0..64)
                .map(|k| f64::from(k) / 8.0)
                .any(|t| format!("{:?}", there.eval(t)) != format!("{:?}", back.eval(t))),
            "the premise: the two are evaluated apart"
        );
        let circle = |at| Curve3::Circle(geom::Circle::new(at, Size::fixture(1.0)));
        let ellipse = |at| {
            let semi = [2.0, 1.0].map(Size::fixture);
            Curve3::Ellipse(geom::Ellipse::new(at, semi[0], semi[1]))
        };
        let spiric = |frame| Curve3::Spiric {
            frame,
            ring,
            offset: 0.5,
        };
        for (what, [a, b], content) in [
            ("a line's point", [line(1.0), line(next)], false),
            ("a spline's point", [net(1.0), net(next)], false),
            ("a circle's second axis", frames.map(circle), true),
            ("an ellipse's second axis", frames.map(ellipse), true),
            ("a spiric's second axis", frames.map(spiric), true),
            ("a loop's openings", [there, back], true),
        ] {
            assert!(a.same_numbers_by(&a, f64::same_value), "{what}: itself");
            assert!(!a.same_numbers_by(&b, f64::same_value), "{what}");
            assert_eq!(a.same_content_by(&b, f64::same_value), content, "{what}");
        }
    }

    /// **A kept contact whose record does not stand in the asker's scope is
    /// passed over, and the next that does is read**: a reading taken in a
    /// check is not a choice's.
    #[test]
    fn a_record_that_does_not_stand_here_is_passed_over() {
        let (plane, wall, circle) = (floor(0.0, Vec3::unit_x()), pipe(1.0), rim(1.0));
        let own = rim_of(&plane, &wall, &circle);
        let checked = k_stats::checking(|| read(&[], own)).1.unwrap();
        let chosen = read(&[], own).1.unwrap();
        assert!(!read(&[&checked], own).0, "a check's record in a choice");
        let (read_off, handed) = read(&[&checked, &chosen], own);
        assert!(read_off, "the next that stands is read");
        assert!(Arc::ptr_eq(&handed.unwrap().0, &chosen.0));
        assert!(
            k_stats::checking(|| read(&[&chosen], own).0),
            "a choice's record in a check"
        );
    }

    /// **What is not a proof over the support is not held**: a contact that
    /// is no crossing and no touch along the whole edge, one left undecided,
    /// and one that asked how far a cover reaches.
    #[test]
    fn only_a_proof_that_read_no_cover_is_held() {
        let (plane, wall, circle) = (floor(0.0, Vec3::unit_x()), pipe(1.0), rim(1.0));
        let cover = Far(2.0, core::cell::Cell::new(0));
        let support = |faces, reach| ContactSupport {
            faces,
            carrier: &circle,
            span: (0.0, 1.0),
            reach,
            band: band(),
        };
        let below = ReachBounds::below_only(lever(0.5));
        // A plane against itself, wherever it stands, is no edge.
        let kinds = |s: ContactSupport<'_, '_, f64>| {
            let (read, certificate) = ContactCertificate::read_or_derive(&[], s);
            (Met::of(&read), certificate.is_some())
        };
        assert!(kinds(support([&plane, &wall], below)).1);
        let ball = Surface::Sphere {
            frame: Frame::new(at_height(0.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        };
        let lazy = ReachBounds::lazy(lever(0.5), &cover);
        let (met, held) = kinds(support([&ball, &wall], lazy));
        assert_eq!(met, Some(Met::Touching));
        assert_eq!(held, cover.1.get() == 0, "held where no cover was asked");
        assert!(cover.1.get() > 0, "the premise: a touch asks the cover");
        let (met, held) = kinds(support([&ball, &wall], below));
        assert!(!held, "no cover bounds it, and it was asked: {met:?}");
        // Sines in the band's undecided part, and planes that turn.
        let eps = Tol::witness().eps();
        let lean = |k: f64| {
            let sine = k * eps / 0.5;
            let normal = Vec3::new(0.0, sine, (1.0 - sine * sine).sqrt());
            let frame = Frame::new(at_height(0.0), normal, Vec3::unit_x());
            Surface::Plane { frame }
        };
        let line = Curve3::line(at_height(0.0), geom::stated_direction(Vec3::unit_x()));
        let mut undecided = 0;
        for (k, leaning) in [1.5, 2.0, 3.0, 5.0, 8.0].map(|k| (k, lean(k))).iter() {
            let edge = ContactSupport {
                carrier: &line,
                ..support([&plane, leaning], below)
            };
            let (met, held) = kinds(edge);
            undecided += usize::from(met.is_none());
            assert!(!(held && met.is_none()), "{k}");
        }
        assert!(undecided > 0, "the premise: a lean in the band");
    }
}
