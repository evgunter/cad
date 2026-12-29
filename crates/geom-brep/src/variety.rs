//! **An analytic piece against a carrier's variety**: the one statement
//! of the polynomial-identity certificate a boolean's coincidence readings
//! rest on.
//!
//! **The argument.** Along a piece whose parameterisation is real-analytic
//! on a connected parameter set, an analytic carrier's implicit equation
//! is a real-analytic function of the piece's parameters. Zero over any
//! open set of the piece makes it zero over the whole piece, so the piece
//! then lies on the carrier's whole real variety. One point of the piece
//! decided off that variety therefore certifies the piece lies on the
//! carrier along no part of it. The pieces read here, in two forms:
//! - **a polynomial or trigonometric piece**, where the equation along it
//!   is itself a polynomial (or a trigonometric one): a line, a conic, one
//!   Bézier piece of a spline. Across a piece's boundary the polynomial
//!   changes, so each piece is read on its own, and one read off says
//!   nothing of another;
//! - **a spiric oval**, an irreducible quartic whose parameterisation is
//!   real-analytic in its parameter over the whole oval, so the whole
//!   oval is one piece.
//!
//! Readers cite this statement rather than restating it.
//!
//! The decided residual ([`crate::implicit::search_residual`]) is read as
//! "off the variety", so the certificate holds only for a carrier whose
//! residual vanishes on its whole real variety ([`Variety::of`]): a
//! plane, a cylinder, round or elliptic, a sphere, a cone (whose surface is half of
//! the double cone that the quadratic vanishes on, and whose residual here is
//! the double cone's: a piece on one half that runs on through the apex onto
//! the other is on it whole) and a ring torus (`R > r`, its ring as the torus holds it). A
//! spindle's residual
//! vanishes on one of its torus's two sheets while the quartic vanishes on
//! both: a piece on the read sheet over an open set and running on into
//! the other reads off there, so the spindle is out, as are a spline sheet and
//! an approximation, whose residuals are no variety's.
//!
//! The certificate reads the OFF side only. Where every point reads on,
//! the points say nothing of the piece between them ([`Piece::Sampled`]);
//! a reader that certifies a piece ON bounds it between its samples itself.
//! The sample schedule is the caller's: which points of a piece it reads,
//! and how many.

use geom::Surface;
use geom_core::{Band, Decide, Margin, Point3};

use geom_core::ladder::read_identity;

/// What a piece's points read against a carrier ([`Variety::read_piece`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Piece {
    /// A point decided off the variety: the piece lies on the carrier
    /// along no part of it (module docs).
    Off,
    /// Every point decided on: nothing is certified between them.
    Sampled,
}

/// **A carrier the certificate holds for** (module docs): made only by
/// [`Self::of`], which decides the carrier-kind gate, so a piece is read
/// against a variety only once that gate has passed.
#[derive(Clone, Copy, Debug)]
pub struct Variety<'s, T: geom_core::Real> {
    carrier: &'s Surface<T>,
}

impl<'s, T: Decide> Variety<'s, T> {
    /// **`carrier` among the kinds that hold a whole line, a cylinder,
    /// round or elliptic, or a cone** ([`Variety::quadric`] restricted to its ruled members): a
    /// reader that certifies a line on the carrier by three of its points
    /// asks this one, and `None` answers every other kind.
    #[must_use]
    pub fn ruled(carrier: &'s Surface<T>) -> Option<Self> {
        match carrier {
            Surface::Cylinder { .. } | Surface::EllipticCylinder { .. } | Surface::Cone(_) => {
                Self::quadric(carrier)
            }
            Surface::Plane { .. }
            | Surface::Sphere { .. }
            | Surface::Spheroid { .. }
            | Surface::Torus { .. }
            | Surface::Spindle { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_) => None,
        }
    }

    /// **`carrier`, where its decided residual vanishes on its whole real
    /// variety** (module docs), for a kind that is a quadric: a plane, a
    /// cylinder, round or elliptic, a sphere, a cone. `None` for every other kind, a torus
    /// included: a torus is a member by its ring, [`Variety::of`]'s,
    /// and a spheroid, a quadric too, has no reader yet. The
    /// one list of the quadric carriers the certificate holds for,
    /// matched exhaustively so a new kind decides here.
    #[must_use]
    pub fn quadric(carrier: &'s Surface<T>) -> Option<Self> {
        match *carrier {
            Surface::Plane { .. }
            | Surface::Cylinder { .. }
            | Surface::EllipticCylinder { .. }
            | Surface::Sphere { .. }
            | Surface::Cone(_) => Some(Self { carrier }),
            Surface::Spheroid { .. }
            | Surface::Torus { .. }
            | Surface::Spindle { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_) => None,
        }
    }

    /// **`carrier`, where its decided residual vanishes on its whole real
    /// variety** (module docs): a [`Variety::quadric`], or a torus, whose
    /// ring ([`geom::RingTorus`]) was decided where it was minted.
    /// `None` for every other kind.
    #[must_use]
    pub fn of(carrier: &'s Surface<T>) -> Option<Self> {
        match carrier {
            Surface::Torus { .. } => Some(Self { carrier }),
            _ => Self::quadric(carrier),
        }
    }

    /// **A piece's `points` read against the variety** (module docs):
    /// [`Piece::Off`] where one point's residual decides off under `site`,
    /// whatever the others read; [`Piece::Sampled`] where every one decides
    /// on.
    ///
    /// # Errors
    ///
    /// The first undecided reading, where no point decides off and one
    /// does not decide.
    pub fn read_piece<N: geom_core::decision::Names>(
        &self,
        points: &[Point3<T>],
        site: N,
        band: Band,
    ) -> Result<Piece, N::Escalation> {
        let residuals = points.iter().map(|&q| {
            (
                site,
                Margin::of(crate::implicit::implicit_residual(self.carrier, q)),
            )
        });
        read_identity(residuals, band)
            .holds()
            .map(|on| if on { Piece::Sampled } else { Piece::Off })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod rows {
    use geom::Surface;
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::{Piece, Variety};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn torus(major_radius: f64, minor_radius: f64) -> Surface<f64> {
        Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(major_radius, minor_radius, geom_core::Tol::witness()),
        }
    }

    /// **The gate holds the carriers whose residual is their whole
    /// variety, and no other**: the five quadrics and a ring torus pass; a
    /// spindle sheet does not, and [`Variety::quadric`], which reads no
    /// ring, never admits a torus. Red where a kind slips in or out of the
    /// list.
    #[test]
    fn the_gate_admits_the_whole_variety_kinds_only() {
        let o = Point3::origin();
        let (x, z) = (Vec3::unit_x(), Vec3::unit_z());
        let admitted = [
            Surface::Plane {
                frame: geom::Frame::new(o, z, x),
            },
            Surface::Cylinder {
                frame: geom::Frame::new(o, z, x),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            Surface::EllipticCylinder {
                frame: geom::Frame::new(o, z, x),
                section: geom::SectionAxes::fixture(1.0, 0.5, geom_core::Tol::witness()),
            },
            Surface::Sphere {
                frame: geom::Frame::new(o, z, x),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(o, z, x),
                geom::ConeSlope::fixture_half_angle(0.5),
            )),
            torus(2.0, 1.0),
        ];
        for s in &admitted {
            assert!(Variety::of(s).is_some(), "{s:?}");
        }
        let sheet = Surface::Spindle {
            frame: geom::Frame::new(o, z, x),
            sheet: geom::SpindleSheet::fixture(0.5, 1.0, geom_core::Tol::witness()),
        };
        assert!(Variety::of(&sheet).is_none(), "{sheet:?}");
        assert!(Variety::quadric(&torus(2.0, 1.0)).is_none());
    }

    /// **A ruling through a cone's apex is on its variety whole**: the
    /// quadratic vanishes on both halves of the double cone. Red where the
    /// distance to the half is read, which stands a point behind the apex off
    /// while the ruling lies on the cone over a stretch.
    #[test]
    fn a_ruling_through_a_cones_apex_is_no_piece_off_it() {
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
        ));
        let on = [1.0, 0.3, -0.4, -1.0].map(|s| Point3::new(s, 0.0, s));
        let site = geom_core::test_support::StandIn::Reading;
        assert_eq!(
            Variety::of(&cone).unwrap().read_piece(&on, site, band()),
            Ok(Piece::Sampled)
        );
    }

    /// **One point off reads the piece off, whatever the others read; all
    /// on reads only the samples**: a point on the cylinder beside one off
    /// it is `Off`, and points all on it are `Sampled`, never `Off`.
    #[test]
    fn one_point_off_reads_the_piece_off() {
        let cyl = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let variety = Variety::of(&cyl).unwrap();
        let (on, off) = (Point3::new(1.0, 0.0, 0.5), Point3::new(2.0, 0.0, 0.5));
        assert_eq!(
            variety.read_piece(
                &[on, off],
                geom_core::test_support::StandIn::Reading,
                band()
            ),
            Ok(Piece::Off)
        );
        assert_eq!(
            variety.read_piece(
                &[on, Point3::new(0.0, 1.0, -3.0)],
                geom_core::test_support::StandIn::Reading,
                band()
            ),
            Ok(Piece::Sampled)
        );
    }
}
