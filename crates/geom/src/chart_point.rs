//! **A point's chart coordinates**: the one reading of one carrier
//! against a point that answers `(u, v)` (D3, "One reading per
//! question"). [`ChartInverse::of`] is the kind-level description, one
//! exhaustive match from a [`Surface`] kind to its arm, refusing the
//! kinds with no closed inversion typed; [`ChartInverse::point`] is the
//! arm's method. [`Surface::chart_point`] composes the two for a caller
//! holding both operands.
//!
//! Every angle is read off the geometry as an [`Azimuth`] in its
//! [`Window`] (C4): the azimuth and a torus's tube angle in the angle
//! window, a sphere's latitude and a spindle sheet's tube angle in the
//! latitude's. So a point's coordinates are
//! named in the same windows as every placed pcurve image, and the band
//! the reading takes is the band its cut-side decisions are read at.
//!
//! Each arm is the closed-form inverse of [`Surface::eval`] composed
//! with the projection onto the surface: a point off the surface reads
//! the coordinates of its foot, a spheroid's and an elliptic
//! cylinder's excepted (below). With
//! `w = p − anchor` and `(x, y, h)` its components along `u_ref`,
//! `v_ref = axis × u_ref` and the axis (the plane's normal),
//! `ρ = |(x, y)|`:
//!
//! | arm | `u` | `v` |
//! |---|---|---|
//! | plane | `x` | `y` |
//! | cylinder | azimuth of `(x, y)` | `h` |
//! | elliptic cylinder | azimuth of `(x·b/a, y)` | `h` |
//! | cone | azimuth of `σ·(x, y)` | `h·cos α + σ·ρ·sin α` |
//! | sphere | azimuth of `(x, y)` | latitude of `(ρ, h)` |
//! | spheroid | azimuth of `(x, y)` | latitude of `(ρ, h·a/c)` |
//! | torus, spindle | azimuth of `(x, y)` | tube angle of `(ρ − R, h)` |
//!
//! The table is spelled once, in [`ChartChannels::read`], which decides
//! nothing: each angle leaves as the direction it is read off, and the
//! caller names it. [`ChartInverse::point`] names it in its window and
//! decides the cone's nappe on `h`; `geom_brep`'s projected image (C4)
//! names it on the branch its piece's sector decided at derivation
//! ([`Azimuth::about`]), its nappe fixed per image.
//!
//! A cone's `v` is the point's foot on the nearer generator of its
//! half-plane pair, `σ` the sign of `h`: on the mirror nappe (`σ = −1`)
//! the radial term runs against `radial(u)`, so the azimuth is read off
//! `−(x, y)`.
//!
//! **A spheroid and an elliptic cylinder read no foot.** A spheroid's arm undoes the stretch, the point
//! `(ρ, h·a/c)` read on the sphere of radius `a`. A stretch keeps
//! incidence and not distance, so a point ON the spheroid reads its own
//! coordinates, and one off it reads those of the point where the ray
//! from the centre meets the surface, which is farther from it than its
//! foot off the axis and the equator: for a point `δ` off the surface,
//! at most `(a/c + c/a)/2` times `δ` to first order, five times at a
//! stretch of ten. So a point within the band of the surface reads a
//! place on it, near the point, that need not be within the band of it.
//! Its azimuth is exact wherever it stands. The nearest point of a spheroid is
//! a root of a quartic, so it is no arm's here and [`Surface::foot`]
//! answers `None`. An elliptic cylinder's arm undoes its stretch likewise:
//! a point off it reads the ruling where the ray square from the axis
//! meets the wall, and not its foot's. A reader that takes the coordinates of a point it has
//! not shown to lie on the carrier, or their distance from it, asks a
//! question neither arm answers.
//!
//! **Where an angle names nothing.** A point within the band of the
//! axis (a sphere's pole, a cone's apex), or of a torus's tube circle,
//! lies within it of points of every angle, so its own says nothing of
//! where it stands, and a point within the
//! band of a cone's apex plane (`h` undecided) lies within it of both
//! its generators, whose azimuths are half a turn apart; the reading answers the
//! value [`Azimuth::principal`] reads there (`0` at the axis itself, and a
//! whole turn over an enclosure that reaches it) and says so
//! ([`ChartPoint::singular`]). A consumer that needs a unique preimage
//! refuses on that answer; one that only needs a preimage reads `uv`.

use geom_core::k_stats::decide;
use geom_core::predicate::Band;
use geom_core::{Decide, Margin, Point2, Point3, Real, Sign, UnitVec3, Vec3, is_finite_length};

use crate::Frame;
use crate::azimuth::{Azimuth, Window};
use crate::curves::Line;
use crate::surfaces::{Surface, SurfaceKind};

geom_core::decisions! {
    /// **Where a point's chart coordinates are singular**, as
    /// [`ChartInverse::point`] reads it.
    pub enum ChartPointRead {
        /// Which nappe of a cone the point lies on: the sign of its height
        /// above the apex.
        ConeNappe,
        /// Whether the point stands off the chart's axis.
        OnAxis,
        /// Whether the point stands off a torus's tube centre circle.
        OnTubeCircle,
    }
}

/// A surface kind with no closed-form chart inversion: a spline net,
/// or a fitted stand-in whose chart is one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoClosedInverse {
    /// The kind refused.
    pub kind: SurfaceKind,
}

impl core::fmt::Display for NoClosedInverse {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "a {} surface has no closed-form chart inversion, so a point has no chart \
             coordinates read off it",
            self.kind.word()
        )
    }
}

impl core::error::Error for NoClosedInverse {}

/// A point read into a surface's chart ([`ChartInverse::point`]).
#[derive(Clone, Copy, Debug)]
pub struct ChartPoint<T: Real> {
    /// The chart coordinates of the point's foot on the surface; on a
    /// spheroid, of the point its ray from the centre meets, the foot
    /// only for a point on the surface, and likewise on an elliptic
    /// cylinder (module docs).
    pub uv: Point2<T>,
    /// Whether the point's coordinates are not decided past the band:
    /// it lies within the band of the chart's axis, of a torus's tube
    /// circle, or of a cone's apex plane, where more than one `u` names
    /// a foot (module docs). On a sphere this is the band of its poles;
    /// on a cone, of its apex and, for a wide cone, the ring about it
    /// the apex plane's band cuts.
    pub singular: bool,
}

/// A surface's chart inversion: the kind-level description of
/// [`Surface::chart_point`] (module docs).
#[derive(Clone, Copy, Debug)]
pub struct ChartInverse<T: Real> {
    frame: Frame<T>,
    arm: ChartArm<T>,
}

/// The arm of a [`ChartInverse`]: its surface kind with that kind's
/// data past the frame. A consumer serving fewer kinds matches on this
/// answer rather than on the [`Surface`] again.
#[derive(Clone, Copy, Debug)]
pub enum ChartArm<T: Real> {
    /// A plane; `v` along `normal × u_ref`.
    Plane,
    /// A cylinder of the radius; `v` axial metres.
    Cylinder {
        /// The radius.
        radius: T,
    },
    /// An elliptic cylinder; `u` the eccentric anomaly of its section,
    /// `v` axial metres.
    EllipticCylinder {
        /// The section's semi-axis a, along `u_ref`.
        semi_u: T,
        /// Its semi-axis b, along `v_ref`.
        semi_v: T,
    },
    /// A cone; `v` slant metres from its held circle.
    Cone(crate::Cone<T>),
    /// A sphere of the radius; `v` latitude.
    Sphere {
        /// The radius.
        radius: T,
    },
    /// A spheroid; `v` the parametric latitude.
    Spheroid {
        /// The equatorial radius a.
        equatorial: T,
        /// The polar radius c.
        polar: T,
    },
    /// A torus; `v` the tube angle.
    Torus {
        /// The major radius R.
        major: T,
        /// The minor radius r.
        minor: T,
    },
    /// A spindle sheet; `v` the tube angle, closed on `[−v*, v*]` and read
    /// in [`Window::Sheet`].
    Spindle {
        /// The signed major radius R.
        major: T,
        /// The minor radius r.
        minor: T,
    },
}

impl<T: Real> ChartInverse<T> {
    /// The inversion of `surface`'s chart.
    ///
    /// # Errors
    ///
    /// [`NoClosedInverse`] for a spline net or a fitted stand-in.
    pub fn of(surface: &Surface<T>) -> Result<Self, NoClosedInverse> {
        let frame = surface.frame().ok_or(NoClosedInverse {
            kind: surface.kind(),
        })?;
        let arm = match *surface {
            Surface::Plane { .. } => ChartArm::Plane,
            Surface::Cylinder { radius, .. } => ChartArm::Cylinder {
                radius: radius.get(),
            },
            Surface::EllipticCylinder { section, .. } => ChartArm::EllipticCylinder {
                semi_u: section.semi_u(),
                semi_v: section.semi_v(),
            },
            Surface::Cone(cone) => ChartArm::Cone(cone),
            Surface::Sphere { radius, .. } => ChartArm::Sphere {
                radius: radius.get(),
            },
            Surface::Spheroid { radii, .. } => ChartArm::Spheroid {
                equatorial: radii.equatorial_radius(),
                polar: radii.polar_radius(),
            },
            Surface::Torus { ring, .. } => {
                let major_radius = ring.major_radius();
                let minor_radius = ring.minor_radius();
                ChartArm::Torus {
                    major: major_radius,
                    minor: minor_radius,
                }
            }
            Surface::Spindle { sheet, .. } => ChartArm::Spindle {
                major: sheet.major_radius(),
                minor: sheet.minor_radius(),
            },
            Surface::Nurbs(_) | Surface::Approx(_) => unreachable!("a net has no frame"),
        };
        Ok(Self { frame, arm })
    }

    /// The arm, with its kind's data.
    pub fn arm(&self) -> ChartArm<T> {
        self.arm
    }

    /// The surface's placement ([`Surface::frame`]).
    pub fn frame(&self) -> &Frame<T> {
        &self.frame
    }
}

/// Which angle a chart channel names (module docs' table): the
/// azimuth, a sphere's latitude, a torus's tube angle, or a spindle
/// sheet's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChartAngle {
    /// The azimuth of `(x, y)`, of `−(x, y)` on a cone's mirror nappe, or
    /// of `(x·b/a, y)` on an elliptic cylinder, its section's eccentric
    /// anomaly.
    Azimuth,
    /// A sphere's latitude, the angle of `(ρ, h)`, or a spheroid's
    /// parametric one, the angle of `(ρ, h·a/c)`.
    Latitude,
    /// A torus's tube angle, the angle of `(ρ − R, h)`.
    Tube,
    /// A spindle sheet's tube angle, the angle of `(ρ − R, h)` with `R`
    /// signed.
    SheetTube,
}

impl ChartAngle {
    /// The window a point reading names this angle in (C4): the
    /// latitude's for a sphere's or a spheroid's latitude, the sheet's
    /// for a spindle sheet's tube angle, the angle window for the rest.
    pub fn window(self) -> Window {
        match self {
            Self::Azimuth | Self::Tube => Window::Angle,
            Self::Latitude => Window::Latitude,
            Self::SheetTube => Window::Sheet,
        }
    }
}

/// **The chart's channels**: the one spelling of the module docs'
/// table, the arithmetic [`ChartInverse::point`] and `geom_brep`'s
/// projected image run on frame-local components `(x, y, h)`. Sites
/// that still spell a channel apart are filed under `work/pcert/`
/// (`a-cone-points-v-is-read-off-its-height-in-props-and-replace-face`,
/// `derive-class-spells-a-parallels-latitude-and-a-rims-slant-on-its-own`,
/// `the-winding-count-reads-chart-channels-by-its-own-atan2`,
/// `sphere-and-torus-levels-are-read-as-sin-cos-pairs-by-their-own-spelling`,
/// and the image's own box forms in
/// `the-projected-box-forms-spell-the-point-reading-apart`). It decides nothing: each
/// angle leaves as the direction it is read off ([`Azimuth`]), and the
/// caller names it. [`ChartInverse::point`] names it in its window
/// ([`Azimuth::principal_in`]); `geom_brep`'s projected image `ψ`
/// (C4) names it on the branch its piece's sector decided at derivation
/// ([`Azimuth::about`]), so the image evaluates at every scalar with no
/// band and stays one continuous branch across its piece.
///
/// The arm carries its scalars as the channels read them (a cone's
/// `sin α` and `cos α`, a torus's `R`), so a caller holding them copied
/// (the projected image stores its chart's) reads through the same
/// arithmetic, and the cone's nappe is the caller's: decided on `h` by
/// [`ChartInverse::point`], fixed per image by the projected image.
#[derive(Clone, Copy, Debug)]
pub enum ChartChannels<T: Real> {
    /// `u = x`, `v = y`.
    Plane,
    /// `u` the azimuth, `v = h`.
    Cylinder,
    /// `u` the azimuth of `(x·b/a, y)`, `v = h`.
    EllipticCylinder {
        /// `b/a`, which takes the wall to the circular cylinder of radius
        /// `b`. It scales `x` and not `y`, so beside the azimuth's cut the
        /// distance its side is decided on is the point's own.
        unstretch: T,
    },
    /// `u` the azimuth of `σ·(x, y)`, `v = h·cos α + (σ·ρ − r)·sin α`.
    Cone {
        /// The radius `r` at `h = 0`.
        radius: T,
        /// `sin α`.
        sin: T,
        /// `cos α`.
        cos: T,
        /// The mirror nappe, `σ = −1`; the opening one, `σ = 1`, when
        /// false.
        mirror: bool,
    },
    /// `u` the azimuth, `v` the latitude.
    Sphere,
    /// `u` the azimuth, `v` the parametric latitude.
    Spheroid {
        /// `a/c`, which takes a height on the spheroid to the height on
        /// the sphere of radius `a` it is stretched from.
        unstretch: T,
    },
    /// `u` the azimuth, `v` the tube angle.
    Torus {
        /// The major radius `R`.
        major: T,
    },
    /// `u` the azimuth, `v` the sheet's tube angle.
    Spindle {
        /// The signed major radius `R`.
        major: T,
    },
}

/// What [`ChartChannels::read`] answers: the coordinates, and `ρ` on
/// the arms with an azimuth (the radius the azimuth is read at).
#[derive(Clone, Copy, Debug)]
pub struct ChannelRead<T: Real> {
    /// The chart coordinates.
    pub uv: Point2<T>,
    /// `ρ = |(x, y)|`, `None` on the plane.
    pub rho: Option<T>,
}

impl<T: Real> ChartChannels<T> {
    /// The chart coordinates of the frame-local point `(x, y, h)`, each
    /// angle named by `name` off the direction it is read from, the
    /// azimuth first (type docs).
    pub fn read(
        self,
        (x, y, h): (T, T, T),
        mut name: impl FnMut(ChartAngle, Azimuth<T>) -> T,
    ) -> ChannelRead<T> {
        let radial = Azimuth::of(y, x);
        let rho = || radial.length();
        let (u, v, rho) = match self {
            Self::Plane => (x, y, None),
            Self::Cylinder => (name(ChartAngle::Azimuth, radial), h, Some(rho())),
            Self::EllipticCylinder { unstretch } => {
                let round = Azimuth::of(y, x * unstretch);
                (name(ChartAngle::Azimuth, round), h, Some(rho()))
            }
            Self::Cone {
                radius,
                sin,
                cos,
                mirror,
            } => {
                let rho = rho();
                // On the mirror nappe the radial term runs against
                // `radial(u)`, so the azimuth is read off `−(x, y)`.
                let (direction, sigma) = if mirror {
                    (Azimuth::of(T::zero() - y, T::zero() - x), -T::one())
                } else {
                    (radial, T::one())
                };
                (
                    name(ChartAngle::Azimuth, direction),
                    h * cos + (sigma * rho - radius) * sin,
                    Some(rho),
                )
            }
            Self::Sphere => {
                let rho = rho();
                let u = name(ChartAngle::Azimuth, radial);
                (
                    u,
                    name(ChartAngle::Latitude, Azimuth::of(h, rho)),
                    Some(rho),
                )
            }
            Self::Spheroid { unstretch } => {
                let rho = rho();
                let u = name(ChartAngle::Azimuth, radial);
                let v = name(ChartAngle::Latitude, Azimuth::of(h * unstretch, rho));
                (u, v, Some(rho))
            }
            Self::Torus { major } => {
                let rho = rho();
                let u = name(ChartAngle::Azimuth, radial);
                (
                    u,
                    name(ChartAngle::Tube, Azimuth::tube(h, rho, major)),
                    Some(rho),
                )
            }
            Self::Spindle { major } => {
                let rho = rho();
                let u = name(ChartAngle::Azimuth, radial);
                let v = name(ChartAngle::SheetTube, Azimuth::tube(h, rho, major));
                (u, v, Some(rho))
            }
        };
        ChannelRead {
            uv: Point2::new(u, v),
            rho,
        }
    }
}

impl<T: Decide> ChartInverse<T> {
    /// The chart coordinates of `p`, its angles read at `band` (module
    /// docs): [`ChartChannels::read`] on `p`'s frame-local components,
    /// each angle named in its window, the cone's nappe decided on `h`.
    pub fn point(&self, p: Point3<T>, band: Band) -> ChartPoint<T> {
        let (x, y, h) = self.frame.local(p);
        let off_as =
            |name, length: T| !matches!(decide(name, Margin::of(length), band), Ok(Sign::Positive));
        let (channels, nappe_decided) = self.channels(h, band);
        let mut tube = None;
        let read = channels.read((x, y, h), |angle, direction| {
            if matches!(angle, ChartAngle::Tube | ChartAngle::SheetTube) {
                tube = Some(direction);
            }
            direction.principal_in(angle.window(), band)
        });
        let on_axis = || {
            read.rho
                .is_some_and(|rho| off_as(ChartPointRead::OnAxis, rho))
        };
        let on_tube_circle =
            || tube.is_some_and(|tube| off_as(ChartPointRead::OnTubeCircle, tube.length()));
        let singular = !nappe_decided || on_axis() || on_tube_circle();
        ChartPoint {
            uv: read.uv,
            singular,
        }
    }

    /// **`p`'s second coordinate alone** ([`Self::point`]'s `v`), for a
    /// reader that uses no first one: `p`'s azimuth, which a point beside
    /// the axis or the chart's cut reads in band, is not read.
    pub fn second(&self, p: Point3<T>, band: Band) -> T {
        let local = self.frame.local(p);
        let (channels, _) = self.channels(local.2, band);
        let read = channels.read(local, |angle, direction| match angle {
            ChartAngle::Azimuth => T::zero(),
            ChartAngle::Latitude | ChartAngle::Tube | ChartAngle::SheetTube => {
                direction.principal_in(angle.window(), band)
            }
        });
        read.uv.y
    }

    /// The chart's channels at a point `h` above its frame's origin, and
    /// whether the point's nappe is decided, which off a cone it is.
    fn channels(&self, h: T, band: Band) -> (ChartChannels<T>, bool) {
        // The cone's nappe ([`crate::Cone::above_apex`]): the nearer of the two
        // generators in the point's half-plane pair, the `+radial` one on
        // the opening nappe, the mirror one on the other. Within the band
        // of the apex plane both pass within it, so neither is the
        // point's.
        let mut nappe_decided = true;
        let channels = match self.arm {
            ChartArm::Plane => ChartChannels::Plane,
            ChartArm::Cylinder { .. } => ChartChannels::Cylinder,
            ChartArm::EllipticCylinder { semi_u, semi_v } => ChartChannels::EllipticCylinder {
                unstretch: semi_v / semi_u,
            },
            ChartArm::Cone(cone) => {
                let (sin, cos) = cone.slope().sin_cos();
                let nappe = decide(
                    ChartPointRead::ConeNappe,
                    Margin::of(cone.above_apex(h)),
                    band,
                );
                nappe_decided = matches!(nappe, Ok(Sign::Positive | Sign::Negative));
                ChartChannels::Cone {
                    radius: cone.radius(),
                    sin,
                    cos,
                    mirror: matches!(nappe, Ok(Sign::Negative)),
                }
            }
            ChartArm::Sphere { .. } => ChartChannels::Sphere,
            ChartArm::Spheroid { equatorial, polar } => ChartChannels::Spheroid {
                unstretch: equatorial / polar,
            },
            ChartArm::Torus { major, .. } => ChartChannels::Torus { major },
            ChartArm::Spindle { major, .. } => ChartChannels::Spindle { major },
        };
        (channels, nappe_decided)
    }
}

impl<T: Decide> Surface<T> {
    /// **A point's chart coordinates** on this surface, its angles read
    /// at `band`: [`ChartInverse::of`] then [`ChartInverse::point`].
    ///
    /// # Errors
    ///
    /// [`NoClosedInverse`] for a spline net or a fitted stand-in.
    pub fn chart_point(&self, p: Point3<T>, band: Band) -> Result<ChartPoint<T>, NoClosedInverse> {
        ChartInverse::of(self).map(|inverse| inverse.point(p, band))
    }

    /// **A point's second chart coordinate alone** ([`ChartInverse::second`]).
    ///
    /// # Errors
    ///
    /// As [`Self::chart_point`]'s.
    pub fn chart_second(&self, p: Point3<T>, band: Band) -> Result<T, NoClosedInverse> {
        ChartInverse::of(self).map(|inverse| inverse.second(p, band))
    }

    /// **`p`'s foot on this surface, in closed form and on no chart**:
    /// the point of the surface nearest `p`, read off the surface's
    /// geometric fields alone. It reads no `u_ref` and no chart frame, so a
    /// surface charted on another frame, or about its flipped axis, has
    /// the same foot to the bit, with one exception: a `p` on a cone's apex
    /// plane, as near one nappe as the other, where the signed radius reads
    /// zero. There the foot is on the nappe that opens along the stored
    /// axis, and the flipped axis names the other.
    ///
    /// | kind | foot |
    /// |---|---|
    /// | plane | `p` less its offset along the normal ([`Line::square_foot`]) |
    /// | cylinder | the axis's foot `q` ([`Line::foot`]), then `radius` along `p − q`; a point on the wall by its expression is its own |
    /// | cone | on the generator in `p`'s half-plane, on the nappe of `p`'s side of the apex plane by the raw sign of [`crate::Cone::radius_at`], `b + g·((p − b)·g)` from where the generator passes the held point's plane, `b` |
    /// | sphere | `radius` along `p − center` |
    /// | torus | the tube circle's point `m` along `p − q`, then `minor_radius` along `p − m` |
    ///
    /// The cone's nappe is not decided: within the band of the apex plane
    /// a point is as near one nappe as the other, and a reader that pairs
    /// this foot with chart coordinates reads the chart's own point there,
    /// where the chart names the nappe ([`ChartPoint::singular`]).
    ///
    /// `None` where the direction a foot is read along may be the zero
    /// vector ([`Vec3::checked_direction`]): `p` at a sphere's centre, on
    /// a cylinder's, cone's or torus's axis, or on a torus's tube circle,
    /// where every point of a circle, or the whole sphere, is a foot
    /// alike. At `f64` that is the exact zero vector, so a `p` there only
    /// to rounding reads one of those feet; at the interval scalar it is a
    /// length whose enclosure holds zero. `None` too for a `p` so near a
    /// cylinder's axis, some 1e-154 of its radius, that the scale out to the
    /// wall is past the format.
    ///
    /// `None` also for a spheroid or an elliptic cylinder, whose foot is a
    /// quartic's root, for a
    /// spindle sheet, whose meridian circles overlap across the axis, and
    /// for a spline net or a fitted stand-in, none of
    /// which has a foot in closed form.
    #[must_use]
    pub fn foot(&self, p: Point3<T>) -> Option<Point3<T>> {
        let along = |w: Vec3<T>| w.checked_direction().ok().map(|(d, _)| d);
        // `p`'s foot on the axis and the radial offset out to `p`. The
        // offset is rejected from the axis twice: once off `p`, and once
        // more off the offset itself, whose rounding leaves a part along
        // the axis no longer than `p`'s last place. Beside the axis that
        // part is not small against the offset, and a radial read with
        // it would tilt a cone's generator, or lift a torus's tube
        // circle off its plane, by as much. Both rejections are
        // subtractive, not [`Vec3::reject_from`]'s triple product, which
        // amplifies an axis carrying width at the interval scalar
        // ([`Line::offset`]).
        let about = |origin: Point3<T>, axis: UnitVec3<T>| {
            let line = Line { origin, dir: axis };
            let (t, off) = line.param_and_offset(p);
            (line.at(t), off - off.project_onto(axis.get()))
        };
        match *self {
            Self::Plane { frame, .. } => {
                let (origin, normal) = (frame.origin(), frame.axis_unit());
                Some(
                    Line {
                        origin,
                        dir: normal,
                    }
                    .square_foot(p),
                )
            }
            Self::Cylinder { frame, radius, .. } => {
                // Not `radius` along the offset's direction, the same number:
                // this scale is 1 by its expression for a point on the wall,
                // whose offset squared is `radius²` ([`Surface::foot`]'s table).
                let (q, w) = about(frame.origin(), frame.axis_unit());
                let (_, rho) = w.checked_direction().ok()?;
                let scale = (radius.get() / rho).powi(2).sqrt();
                is_finite_length(scale).then(|| q + w * scale)
            }
            Self::Cone(cone) => {
                let (held, axis) = (cone.held_point(), cone.axis());
                along(about(held, cone.axis_unit()).1).map(|r| {
                    let (sin, cos) = cone.slope().sin_cos();
                    let rho = cone.radius_at(axis.dot(p - held));
                    // copysign-mint: asked — Surface::foot on a cone, the nappe of p's side of the
                    // apex plane by the sign bit of its signed radius; undecided within the apex
                    // plane's band, where QueryFoot takes the chart's foot instead, and no measured
                    // document reaches it
                    let g = axis * cos.copysign(rho) + r * sin;
                    // Where `p`'s generator passes the held point's plane.
                    // copysign-mint: asked — as above, the same nappe's sign on the held radius
                    let base = held + r * cone.radius().copysign(rho);
                    base + g * (p - base).dot(g)
                })
            }
            Self::Sphere { frame, radius, .. } => {
                let center = frame.origin();
                along(p - center).map(|d| center + d * radius.get())
            }
            Self::Torus { frame, ring, .. } => {
                let major_radius = ring.major_radius();
                let minor_radius = ring.minor_radius();
                let center = frame.origin();
                along(about(center, frame.axis_unit()).1).and_then(|r| {
                    let m = center + r * major_radius;
                    along(p - m).map(|d| m + d * minor_radius)
                })
            }
            Self::EllipticCylinder { .. }
            | Self::Spheroid { .. }
            | Self::Spindle { .. }
            | Self::Nurbs(_)
            | Self::Approx(_) => None,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::Vec3;

    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    /// A lemon, an apple, a wide apple (`v* > π − 1`) and one near the
    /// horn, as `(R, r)`.
    const SHEETS: [(f64, f64); 4] = [(-0.1, 0.9), (0.4, 1.0), (0.8, 1.0), (0.999, 1.0)];

    fn surfaces() -> Vec<Surface<f64>> {
        let axis = Vec3::new(0.0, 0.6, 0.8);
        let u_ref = Vec3::new(1.0, 0.0, 0.0);
        let o = Point3::new(0.2, -0.1, 0.3);
        vec![
            Surface::Plane {
                frame: crate::Frame::new(o, axis, u_ref),
            },
            Surface::Cylinder {
                frame: crate::Frame::new(o, axis, u_ref),
                radius: crate::Radius::fixture(0.7, geom_core::Tol::witness()),
            },
            Surface::Cone(crate::Cone::at_apex(
                crate::Frame::new(o, axis, u_ref),
                crate::ConeSlope::fixture_half_angle(0.4),
            )),
            Surface::Sphere {
                frame: crate::Frame::new(o, axis, u_ref),
                radius: crate::Radius::fixture(0.7, geom_core::Tol::witness()),
            },
            Surface::Torus {
                frame: crate::Frame::new(o, axis, u_ref),
                ring: crate::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
            },
        ]
    }

    /// The coordinates `chart_point` reads, compared modulo a turn in
    /// each periodic channel.
    fn same(surface: &Surface<f64>, a: Point2<f64>, b: Point2<f64>, tol: f64) -> bool {
        let tau = core::f64::consts::TAU;
        let wrap = |d: f64| d - tau * (d / tau).round();
        let (pu, pv) = match surface {
            Surface::Plane { .. } => (false, false),
            Surface::Torus { .. } => (true, true),
            _ => (true, false),
        };
        let du = if pu { wrap(a.x - b.x) } else { a.x - b.x };
        let dv = if pv { wrap(a.y - b.y) } else { a.y - b.y };
        du.abs() <= tol && dv.abs() <= tol
    }

    /// **Each arm inverts `eval`, and reads a point off the surface as
    /// its foot**: a point evaluated at `(u, v)` reads back `(u, v)`
    /// modulo a turn, and so does that point moved along the normal by
    /// `±δ`, on both nappes of a narrow and of a wide cone and at every
    /// angle round the window; the angles read lie in their windows.
    #[test]
    fn each_arm_reads_a_point_as_its_foot() {
        let mut all = surfaces();
        for alpha in [1.2, 1.4] {
            all.push(Surface::Cone(crate::Cone::at_apex(
                crate::Frame::new(
                    Point3::new(0.2, -0.1, 0.3),
                    Vec3::new(0.0, 0.6, 0.8),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                crate::ConeSlope::fixture_half_angle(alpha),
            )));
        }
        // A lemon (`v* ≈ 1.459`) and apples from `v* ≈ 1.982` to within
        // `0.045` of the horn: the sheet's foot is read by the signed
        // major radius. On a sheet the walk's `|v| ≤ 1.42` is stretched
        // onto `0.97·v*`, so an apple's samples run past `π/2` to near
        // its apexes, and a wide one's past `1 − π`.
        for (major_radius, minor_radius) in SHEETS {
            all.push(Surface::Spindle {
                frame: crate::Frame::new(
                    Point3::new(0.2, -0.1, 0.3),
                    Vec3::new(0.0, 0.6, 0.8),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                sheet: crate::SpindleSheet::fixture(
                    major_radius,
                    minor_radius,
                    geom_core::Tol::witness(),
                ),
            });
        }
        for surface in &all {
            let stretch = match *surface {
                Surface::Spindle { sheet, .. } => {
                    0.97 * crate::sheet_apex(sheet.major_radius(), sheet.minor_radius()).v / 1.4
                }
                _ => 1.0,
            };
            for i in 0..48 {
                let u = -3.1 + 0.13 * f64::from(i);
                let v = (-1.4 + 0.06 * f64::from(i)) * stretch;
                let on = surface.eval(u, v);
                let n = surface.normal(u, v);
                for d in [0.0, 1e-6, -1e-6, 1e-3] {
                    let p = on + n * d;
                    let read = surface.chart_point(p, band()).unwrap();
                    assert!(
                        same(surface, read.uv, Point2::new(u, v), 1e-9),
                        "{surface:?} at ({u}, {v}) moved {d} along the normal read {:?}",
                        read.uv
                    );
                    assert!(
                        !read.singular,
                        "{surface:?} at ({u}, {v}) is no singularity"
                    );
                    if !matches!(surface, Surface::Plane { .. }) {
                        assert!(
                            read.uv.x > -1.0 - 1e-12
                                && read.uv.x <= core::f64::consts::TAU - 1.0 + 1e-12,
                            "{surface:?} u {} outside the angle window",
                            read.uv.x
                        );
                    }
                }
            }
        }
    }

    /// An oblate, a prolate, and a prolate near enough a sphere that a
    /// swapped pair of radii still reads near the surface.
    fn spheroids() -> [Surface<f64>; 3] {
        [(1.3, 0.5), (0.4, 1.1), (0.7, 0.71)].map(|(a, c)| Surface::Spheroid {
            frame: crate::Frame::new(
                Point3::new(0.2, -0.1, 0.3),
                Vec3::new(0.0, 0.6, 0.8),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radii: crate::SpheroidRadii::fixture(a, c, geom_core::Tol::witness()),
        })
    }

    /// **A spheroid's arm inverts `eval`, at `f64` and at an enclosure**,
    /// to near its poles, and reads a pole singular; off the surface it
    /// reads the ray from the centre and no foot, so [`Surface::foot`]
    /// answers none.
    ///
    /// Mutants: the sphere's arm on a spheroid (`(ρ, h)` unstretched)
    /// reads another latitude at every `v` but the equator's; `c/a` for
    /// `a/c` likewise.
    #[test]
    fn a_spheroid_reads_its_own_points_and_no_foot() {
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        let iv = Interval::from_f64;
        for surface in &spheroids() {
            let boxed = surface.fixture_at(geom_core::lift::Embed);
            for i in 0..48 {
                let u = -3.1 + 0.13 * f64::from(i);
                let v = -1.55 + 3.1 * f64::from(i) / 47.0;
                let p = surface.eval(u, v);
                let read = surface.chart_point(p, band()).unwrap();
                assert!(
                    !read.singular && same(surface, read.uv, Point2::new(u, v), 1e-11),
                    "{surface:?} at ({u}, {v}) read {:?}",
                    read.uv
                );
                let at = boxed.chart_point(boxed.eval(iv(u), iv(v)), band()).unwrap();
                assert!(
                    at.uv.y.lo() <= v && v <= at.uv.y.hi() && at.uv.y.hi() - at.uv.y.lo() < 1e-9,
                    "{surface:?} at v = {v}: {:?}",
                    at.uv.y
                );
                assert!(surface.foot(p + surface.normal(u, v) * 0.1).is_none());
                // The ray's point, and not the foot: `center + 1.1·(p − center)`
                // reads `p`'s own coordinates.
                let center = surface.frame().unwrap().origin();
                let along = surface
                    .chart_point(center + (p - center) * 1.1, band())
                    .unwrap();
                assert!(same(surface, along.uv, Point2::new(u, v), 1e-11));
            }
            for v in [-core::f64::consts::FRAC_PI_2, core::f64::consts::FRAC_PI_2] {
                let pole = surface.chart_point(surface.eval(0.3, v), band()).unwrap();
                assert!(pole.singular && (pole.uv.y - v).abs() < 1e-12, "{pole:?}");
            }
        }
    }

    /// **An elliptic cylinder's arm inverts `eval`** at `f64` and at an
    /// enclosure, whichever semi-axis is the longer and nearly round, all
    /// round its turn, and reads its axis singular; off the wall it reads
    /// the ray square from the axis and no foot.
    ///
    /// Mutants: the cylinder's arm on it (the azimuth of `(x, y)`) reads
    /// another `u` everywhere but at the section's vertices; `a/b` for
    /// `b/a` likewise.
    #[test]
    fn an_elliptic_cylinder_reads_its_own_points_and_no_foot() {
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        let iv = Interval::from_f64;
        let frame = crate::Frame::new(
            Point3::new(0.2, -0.1, 0.3),
            Vec3::new(0.0, 0.6, 0.8),
            Vec3::new(1.0, 0.0, 0.0),
        );
        for (a, b) in [(1.3, 0.5), (0.4, 1.1), (0.7, 0.7 + 5e-9)] {
            let surface = Surface::EllipticCylinder {
                frame,
                section: crate::SectionAxes::fixture(a, b, geom_core::Tol::witness()),
            };
            let boxed = surface.fixture_at(geom_core::lift::Embed);
            for i in 0..48 {
                let u = -3.1 + 0.13 * f64::from(i);
                let v = -2.0 + 0.1 * f64::from(i);
                let p = surface.eval(u, v);
                let read = surface.chart_point(p, band()).unwrap();
                assert!(
                    !read.singular && same(&surface, read.uv, Point2::new(u, v), 1e-13),
                    "{surface:?} at ({u}, {v}) read {:?}",
                    read.uv
                );
                let at = boxed.chart_point(boxed.eval(iv(u), iv(v)), band()).unwrap();
                let turn = core::f64::consts::TAU;
                let u_at = u + turn * ((at.uv.x.lo() - u) / turn).round();
                assert!(
                    at.uv.x.lo() <= u_at + 1e-12
                        && u_at - 1e-12 <= at.uv.x.hi()
                        && at.uv.x.hi() - at.uv.x.lo() < 1e-9,
                    "{surface:?} at u = {u}: {:?}",
                    at.uv.x
                );
                assert!(surface.foot(p + surface.normal(u, v) * 0.1).is_none());
                let axis_point = frame.origin() + frame.axis() * v;
                let out = axis_point + (p - axis_point) * 1.1;
                let along = surface.chart_point(out, band()).unwrap();
                assert!(same(&surface, along.uv, Point2::new(u, v), 1e-13));
                assert!(surface.chart_point(axis_point, band()).unwrap().singular);
            }
        }
    }

    /// **Off a spheroid the arm's place is near and not nearest**: for a
    /// point `δ` off along the normal, on either side, it stands at least
    /// `δ` and at most `(a/c + c/a)/2·δ` away to first order, at the same
    /// azimuth; and at 10:1 some latitude reads over four times `δ`.
    ///
    /// Mutant: the arm read as a foot, which would stand `δ` away at
    /// every latitude.
    #[test]
    fn a_spheroids_place_for_a_point_off_it_is_not_its_nearest() {
        for (a, c) in [(1.0, 0.1), (0.1, 1.0)] {
            let surface: Surface<f64> = Surface::Spheroid {
                frame: crate::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radii: crate::SpheroidRadii::fixture(a, c, geom_core::Tol::witness()),
            };
            let most = f64::midpoint(a / c, c / a);
            let mut worst: f64 = 0.0;
            for i in 0..=60 {
                let v = 1.5 * (f64::from(i) / 30.0 - 1.0);
                for d in [1e-6, -1e-6] {
                    let p = surface.eval(0.7, v) + surface.normal(0.7, v) * d;
                    let uv = surface.chart_point(p, band()).unwrap().uv;
                    let ratio = surface.eval(uv.x, uv.y).distance(p) / d.abs();
                    assert!(
                        (1.0 - 1e-6..=most * (1.0 + 1e-3)).contains(&ratio),
                        "({a}, {c}) at {v}, {d} off: {ratio}"
                    );
                    assert!((uv.x - 0.7).abs() < 1e-9, "the azimuth at {v}: {}", uv.x);
                    worst = worst.max(ratio);
                }
            }
            assert!(worst > 4.0, "({a}, {c}): {worst}");
        }
    }

    /// Points within the band of where `surface`'s chart is singular:
    /// beside its axis, a cone's apex plane and a torus's tube circle, each
    /// `5e-10` or `5e-11` off it at a spread of places along it.
    fn beside_singularities(surface: &Surface<f64>) -> Vec<Point3<f64>> {
        let Some(axis) = surface.axis_line() else {
            return Vec::new();
        };
        let a = axis.dir.get().normalize();
        let (e1, e2) = a.orthonormal_basis();
        let mut out = Vec::new();
        for k in 0..12 {
            let phi = f64::from(k) * 0.53;
            let radial = e1 * phi.cos() + e2 * phi.sin();
            for off in [5e-10, -5e-11, 0.0] {
                // Beside the axis, at heights along it.
                if off != 0.0 {
                    out.push(axis.origin + a * (f64::from(k) * 0.3 - 1.6) + radial * off.abs());
                }
                match *surface {
                    // Beside the apex plane, out along it.
                    Surface::Cone(cone) => {
                        out.push(cone.apex() + radial * (0.4 + f64::from(k) * 0.2) + a * off);
                    }
                    // Beside the tube circle, along its plane and across it.
                    Surface::Torus { frame, ring, .. } if off != 0.0 => {
                        let major_radius = ring.major_radius();
                        let m = frame.origin() + radial * major_radius;
                        out.push(m + radial * off);
                        out.push(m + a * off);
                    }
                    _ => {}
                }
            }
        }
        out
    }

    /// **A point that a wall holds at every member of a box is its own
    /// foot**: a wall of radius `r` over `0.25 ± 2.5e-4`, and its point at
    /// `(r, 0, 0.1)`. Each coordinate of the foot less the point's is a
    /// proved zero. Red where the foot is `radius` along the direction out to
    /// the point: `r·r/√(r²)`, as wide over the box as its square.
    #[test]
    fn a_point_a_wall_holds_over_a_box_is_its_own_foot() {
        use geom_core::sym::with_session;
        use geom_core::{Interval, ParamSymbol, Sym, SymBudget};
        type Boxed = Sym<Interval>;
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let (lo, hi) = (0.24975, 0.25025);
        let (zeros, _) = with_session(budget, || {
            let r = Boxed::param_over(
                ParamSymbol::new(0xF007),
                Interval::from_bounds(lo, hi),
                lo,
                hi,
            );
            let k = Boxed::from_f64;
            let wall = Surface::Cylinder {
                frame: crate::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radius: crate::Radius::fixture(r, geom_core::Tol::witness()),
            };
            let p = Point3::new(r, k(0.0), k(0.1));
            let off = wall.foot(p).expect("a point off the axis has a foot") - p;
            [off.x, off.y, off.z].map(|x| x.sign_within(band()))
        });
        for read in zeros {
            assert!(
                read.as_ref()
                    .is_ok_and(|read| read.sign == Sign::Zero && read.margin.marked_proven()),
                "{read:?}"
            );
        }
    }

    /// **A wall's foot is no wider over a box than `radius` along the
    /// direction out to the point**, for points, radii and axes that move, from
    /// a millionth of the radius off the axis to a million of them; and at
    /// `f64` it stands off the axis by the radius, to rounding. Red where the
    /// foot is the point less its offset past the wall, which is wider over a
    /// box, and at `f64` keeps the point's own rounding far from the wall.
    #[test]
    fn a_walls_foot_is_no_wider_and_no_less_near_than_along_its_direction() {
        use geom_core::{Bounds as _, Interval};
        let around = |x: f64, w: f64| Interval::from_bounds(x - w, x + w);
        for k in [1e-6, 1e-3, 0.5, 1.0, 2.0, 1e3, 1e6] {
            for (moving, radius, turning) in [(1e-3, 0.0, 0.0), (0.0, 1e-3, 0.0), (0.0, 0.0, 1e-3)]
            {
                let r = around(0.7, 0.7 * radius);
                let (a, b) = (around(0.6, turning), around(0.8, turning));
                let origin = Point3::new(0.2, -0.1, 0.3).map(Interval::from_f64);
                let zero = Interval::from_f64(0.0);
                let axis = Vec3::new(zero, a, b);
                let u_ref = Vec3::new(Interval::from_f64(1.0), zero, zero);
                let out = Vec3::new(0.8, -0.48, 0.36) * (0.7 * k);
                let wide = 0.7 * k * moving;
                let p = origin + Vec3::new(out.x, out.y, out.z).map(|x| around(x, wide));
                let wall = Surface::Cylinder {
                    frame: crate::Frame::new(origin, axis, u_ref),
                    radius: crate::Radius::fixture(r, geom_core::Tol::witness()),
                };
                let foot = wall.foot(p).expect("a point off the axis has a foot");
                let line = Line {
                    origin,
                    dir: wall.frame().unwrap().axis_unit(),
                };
                let (t, off) = line.param_and_offset(p);
                let w = off - off.project_onto(line.dir.get());
                let along = line.at(t) + w.checked_direction().unwrap().0 * r;
                for (new, old) in [(foot.x, along.x), (foot.y, along.y), (foot.z, along.z)] {
                    let (new, old) = (new.ends().unwrap(), old.ends().unwrap());
                    let (new, old) = (new.hi() - new.lo(), old.hi() - old.lo());
                    assert!(
                        new <= old * (1.0 + 1e-6) + 1e-14,
                        "k {k:e}: {new:e} against {old:e}"
                    );
                }
            }
            let wall = &surfaces()[1];
            let axis = wall.frame().unwrap();
            let p = axis.origin() + Vec3::new(0.8, -0.48, 0.36) * (0.7 * k);
            let foot = wall.foot(p).unwrap();
            let rho = (foot - axis.origin()).reject_from(axis.axis()).norm();
            assert!(
                (rho - 0.7).abs() <= 1e-15 * k.max(k.recip()),
                "k {k:e}: {rho:e}"
            );
        }
    }

    /// **The foot is the chart's foot, on no chart.** Over a cloud of
    /// points round each analytic kind, and points within the band of
    /// where its chart is singular ([`beside_singularities`]):
    /// - the foot is no farther from `p` than the chart's round trip
    ///   `eval(chart_point(p))`;
    /// - where the chart reads `p` past its singularities, `p − foot`
    ///   lies along the surface's normal there (the oracle: the nearest
    ///   point is where the normal points at `p`) and the foot is the
    ///   round trip to rounding. Within the band of one, the chart names
    ///   a foot by convention (a cone's nappe, an azimuth beside an axis)
    ///   that the closed form need not share, and the foot's direction
    ///   is read off a difference no longer than the band, so only its
    ///   nearness is asked;
    /// - on each frame of [`crate::test_support::CHART_FRAMES`], the axis
    ///   flipped on one, the foot is the same to the bit.
    #[test]
    fn the_foot_is_the_charts_foot_on_no_chart() {
        for surface in surfaces() {
            let others: Vec<Surface<f64>> = crate::test_support::CHART_FRAMES[1..]
                .iter()
                .map(|&(t, flip)| crate::test_support::reframed(&surface, t, flip))
                .collect();
            let cloud = (0..500).map(|i| {
                let k = f64::from(i);
                Point3::new(
                    2.5 * (k * 0.731).sin(),
                    2.5 * (k * 1.917).sin(),
                    2.5 * (k * 0.389).cos(),
                )
            });
            for p in cloud.chain(beside_singularities(&surface)) {
                let foot = surface
                    .foot(p)
                    .expect("a point off the zero direction has a foot");
                let chart = surface.chart_point(p, band()).unwrap();
                let round_trip = surface.eval(chart.uv.x, chart.uv.y);
                if !chart.singular {
                    assert!((foot - round_trip).norm() < 1e-14, "{surface:?} at {p:?}");
                }
                assert!(
                    (p - foot).norm() <= (p - round_trip).norm() + 1e-14,
                    "{surface:?} at {p:?}: the foot is the nearer: {:e} vs {:e} singular {}",
                    (p - foot).norm(),
                    (p - round_trip).norm(),
                    chart.singular
                );
                if !chart.singular {
                    let n = surface.normal(chart.uv.x, chart.uv.y);
                    let off = p - foot;
                    assert!(
                        off.cross(n).norm() <= 1e-13 * (1.0 + off.norm()),
                        "{surface:?} at {p:?}: p lies off the foot along the normal"
                    );
                }
                // Exactly on a cone's apex plane the nappe is the stored
                // axis's, so the flipped frame names the other (`foot`'s
                // docs).
                let on_apex_plane = match surface {
                    Surface::Cone(cone) => cone.axis().dot(p - cone.apex()) == 0.0,
                    _ => false,
                };
                let frames = crate::test_support::CHART_FRAMES[1..].iter();
                for (other, &(_, flip)) in others.iter().zip(frames) {
                    if on_apex_plane && flip {
                        continue;
                    }
                    let again = other.foot(p).unwrap();
                    assert_eq!(
                        (again.x.to_bits(), again.y.to_bits(), again.z.to_bits()),
                        (foot.x.to_bits(), foot.y.to_bits(), foot.z.to_bits()),
                        "{surface:?} reframed as {other:?} at {p:?}"
                    );
                }
            }
        }
    }

    /// **Where the direction a foot is read along vanishes, there is no
    /// foot**: a sphere's centre, a point of a cylinder's, cone's or
    /// torus's axis, a point of a torus's tube circle; and a spindle sheet
    /// has none in closed form.
    #[test]
    fn a_point_every_point_of_a_circle_is_nearest_has_no_foot() {
        let (o, z, x) = (
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let surfaces = [
            Surface::Cylinder {
                frame: crate::Frame::new(o, z, x),
                radius: crate::Radius::fixture(0.7, geom_core::Tol::witness()),
            },
            Surface::Cone(crate::Cone::at_apex(
                crate::Frame::new(o, z, x),
                crate::ConeSlope::fixture_half_angle(0.4),
            )),
            Surface::Sphere {
                frame: crate::Frame::new(o, z, x),
                radius: crate::Radius::fixture(0.7, geom_core::Tol::witness()),
            },
            Surface::Torus {
                frame: crate::Frame::new(o, z, x),
                ring: crate::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
            },
        ];
        for s in &surfaces {
            assert!(s.foot(o).is_none(), "{s:?} at its centre");
            if !matches!(s, Surface::Sphere { .. }) {
                assert!(s.foot(o + z * 1.5).is_none(), "{s:?} on its axis");
            }
            assert!(
                s.foot(o + z * 1.5 + x * 1e-3).is_some(),
                "{s:?} off its axis"
            );
        }
        let torus = &surfaces[3];
        assert!(torus.foot(o + x * 2.0).is_none(), "on the tube circle");
        assert!(torus.foot(o + x * 2.0 + z * 1e-3).is_some());
        let sheet = Surface::Spindle {
            frame: crate::Frame::new(o, z, x),
            sheet: crate::SpindleSheet::fixture(0.4, 1.0, geom_core::Tol::witness()),
        };
        assert!(sheet.foot(o + z * 0.2 + x * 0.5).is_none());
        let plane = Surface::Plane {
            frame: crate::Frame::new(o, z, x),
        };
        assert!(plane.foot(o).is_some(), "a plane has a foot everywhere");
    }

    /// **At the interval scalar, a horn reads its cusp's `v` as `π`, and
    /// the points beside it on their own side.** The horn `R = r = 1`
    /// lifted to `Interval`: its cusp, the one point of the sheet on
    /// [`Window::Sheet`]'s cut, reads `π` (the read's tie); a point a
    /// micro-radian to a milliradian from it along the meridian, above
    /// or below, reads an enclosure narrower than `1e-9` about its own
    /// `±(π − δ)`, never a turn off or across the cut.
    #[test]
    fn a_horns_cusp_and_its_neighbours_read_their_own_side_at_interval() {
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        let iv = Interval::from_f64;
        let horn = Surface::Spindle {
            frame: crate::Frame::new(
                Point3::new(iv(0.0), iv(0.0), iv(0.0)),
                Vec3::new(iv(0.0), iv(0.0), iv(1.0)),
                Vec3::new(iv(1.0), iv(0.0), iv(0.0)),
            ),
            sheet: crate::SpindleSheet::fixture(iv(1.0), iv(1.0), geom_core::Tol::witness()),
        };
        let pi = core::f64::consts::PI;
        let cusp = horn
            .chart_point(Point3::new(iv(0.0), iv(0.0), iv(0.0)), band())
            .unwrap();
        assert!(
            cusp.uv.y.lo() >= pi - 1e-12 && cusp.uv.y.hi() <= pi + 1e-12,
            "the cusp reads {:?}",
            cusp.uv.y
        );
        for delta in [1e-6, 1e-4, 1e-3] {
            for v in [pi - delta, delta - pi] {
                let p = Point3::new(1.0 + v.cos(), 0.0, v.sin()).map(iv);
                let read = horn.chart_point(p, band()).unwrap().uv.y;
                assert!(
                    read.lo() >= v - 1e-9 && read.hi() <= v + 1e-9,
                    "v = {v}: read {read:?}"
                );
            }
        }
    }

    /// **At the interval scalar, a point whose direction's enclosure
    /// holds zero has no foot**, on every arm that reads one: on a skew
    /// axis lifted to `Interval`, a point on the axis is on it only to the
    /// axis's enclosure, so the radial offset straddles zero, and the foot
    /// is refused rather than read along a direction that is not one. So
    /// for the cylinder's, cone's and torus's axes and the torus's tube
    /// circle, and for an enclosure of a point that holds the cone's apex
    /// or the sphere's centre (each also an exact zero vector at its own
    /// point); a point a millimetre off each has a foot.
    #[test]
    fn an_enclosure_that_holds_the_zero_direction_has_no_foot() {
        use geom_core::Interval;
        let iv = Interval::from_f64;
        let axis = Vec3::new(1.0, 2.0, 3.0).normalize();
        let u_ref = axis.cross(Vec3::new(0.0, 0.0, 1.0)).normalize();
        let o = Point3::new(0.3, 0.1, 0.2);
        let (a, u) = (axis.map(iv), u_ref.map(iv));
        let lifted = |p: Point3<f64>| p.map(iv);
        // An enclosure of `p` a femtometre wide each way.
        let about_p = |p: Point3<f64>| p.map(|x| Interval::from_bounds(x - 1e-15, x + 1e-15));
        let off = u_ref.cross(axis) * 1e-3;
        let on_axis = o + axis * 1.5;
        let tube = o + u_ref * 2.0;
        let rows: [(Surface<Interval>, Point3<f64>, &str); 7] = [
            (
                Surface::Cylinder {
                    frame: crate::Frame::new(lifted(o), a, u),
                    radius: crate::Radius::fixture(iv(0.7), geom_core::Tol::witness()),
                },
                on_axis,
                "the cylinder's axis",
            ),
            (
                Surface::Cone(crate::Cone::at_apex(
                    crate::Frame::new(lifted(o), a, u),
                    crate::ConeSlope::fixture_half_angle(iv(0.4)),
                )),
                on_axis,
                "the cone's axis",
            ),
            (
                Surface::Cone(crate::Cone::at_apex(
                    crate::Frame::new(lifted(o), a, u),
                    crate::ConeSlope::fixture_half_angle(iv(0.4)),
                )),
                o,
                "the cone's apex",
            ),
            (
                Surface::Sphere {
                    frame: crate::Frame::new(lifted(o), a, u),
                    radius: crate::Radius::fixture(iv(0.7), geom_core::Tol::witness()),
                },
                o,
                "the sphere's centre",
            ),
            (
                Surface::Torus {
                    frame: crate::Frame::new(lifted(o), a, u),
                    ring: crate::RingTorus::fixture(iv(2.0), iv(0.5), geom_core::Tol::witness()),
                },
                on_axis,
                "the torus's axis",
            ),
            (
                Surface::Torus {
                    frame: crate::Frame::new(lifted(o), a, u),
                    ring: crate::RingTorus::fixture(iv(2.0), iv(0.5), geom_core::Tol::witness()),
                },
                tube,
                "the torus's tube circle",
            ),
            (
                Surface::Cylinder {
                    frame: crate::Frame::new(lifted(o), a, u),
                    radius: crate::Radius::fixture(iv(0.7), geom_core::Tol::witness()),
                },
                o + axis * -0.8,
                "the cylinder's axis, below its origin",
            ),
        ];
        // The apex and the centre are points, and a point there is the
        // exact zero vector; an enclosure holding one straddles it.
        let points = ["the cone's apex", "the sphere's centre"];
        for (surface, p, what) in rows {
            let at = if points.contains(&what) {
                about_p(p)
            } else {
                lifted(p)
            };
            assert!(surface.foot(at).is_none(), "on {what}");
            assert!(surface.foot(lifted(p + off)).is_some(), "off {what}");
        }
    }

    /// A sphere's poles and a cone's apex read as singular, and a point
    /// a hair off the axis past the band does not. On a wide cone a
    /// mirror-nappe point whose `h` lies in the band reads singular
    /// (both generators pass within the band of it, half a turn apart),
    /// and one past the band reads its own foot.
    #[test]
    fn poles_the_apex_and_a_wide_cones_apex_plane_are_singular() {
        let surfaces = surfaces();
        let (cone, sphere) = (&surfaces[2], &surfaces[3]);
        for (surface, p) in [
            (cone, cone.eval(0.3, 0.0)),
            (sphere, sphere.eval(0.3, core::f64::consts::FRAC_PI_2)),
            (sphere, sphere.eval(0.3, -core::f64::consts::FRAC_PI_2)),
        ] {
            assert!(
                surface.chart_point(p, band()).unwrap().singular,
                "{surface:?} at {p:?}"
            );
        }
        let near = sphere.eval(0.3, core::f64::consts::FRAC_PI_2 - 1e-6);
        assert!(!sphere.chart_point(near, band()).unwrap().singular);
        // A spindle sheet's two apexes, at the ends `±v*` of its window
        // (`cos v* = −R/r`), lie on its axis.
        for (major_radius, minor_radius) in SHEETS {
            let sheet = Surface::Spindle {
                frame: crate::Frame::new(
                    Point3::new(0.2, -0.1, 0.3),
                    Vec3::new(0.0, 0.6, 0.8),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                sheet: crate::SpindleSheet::fixture(
                    major_radius,
                    minor_radius,
                    geom_core::Tol::witness(),
                ),
            };
            let v_star = crate::sheet_apex(major_radius, minor_radius).v;
            for v in [v_star, -v_star] {
                let apex = sheet.eval(0.3, v);
                assert!(
                    sheet.chart_point(apex, band()).unwrap().singular,
                    "R = {major_radius}: the apex at v = {v} reads singular"
                );
            }
            let near = sheet.eval(0.3, v_star - 1e-3);
            assert!(
                !sheet.chart_point(near, band()).unwrap().singular,
                "R = {major_radius}: a point inside the window reads its foot"
            );
        }
        for alpha in [1.2, 1.4] {
            let wide = Surface::Cone(crate::Cone::at_apex(
                crate::Frame::new(
                    Point3::new(0.2, -0.1, 0.3),
                    Vec3::new(0.0, 0.6, 0.8),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                crate::ConeSlope::fixture_half_angle(alpha),
            ));
            let in_band = wide.chart_point(wide.eval(0.7, -2e-8), band()).unwrap();
            assert!(in_band.singular, "α {alpha}: an apex-plane point in band");
            let past = wide.eval(0.7, -1e-6);
            let read = wide.chart_point(past, band()).unwrap();
            assert!(!read.singular, "α {alpha}: past the band");
            assert!(
                (wide.eval(read.uv.x, read.uv.y) - past).norm() < 1e-15,
                "α {alpha}: {:?} is not the point's own preimage",
                read.uv
            );
        }
    }
}
