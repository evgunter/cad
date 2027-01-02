//! **A shared row** (D2's structural selector, [`crate::SharedRow`]): the
//! pick of one along a carrier, and how its two surfaces meet along it.
//!
//! A structural selector owes no transversality margin: its curve is a row
//! of both charts by construction, picked without measuring. Its
//! certificate asks that the row lies on both walls, and of two analytic
//! walls nothing more (C2). How they meet, crossing or touching along the
//! whole row, is a reading of its own, for whoever needs it and for the row
//! of two spline walls ([`RowContact`]). It is never read off sampled feet:
//! it is the one reading of the faces' contact over the whole edge
//! ([`crate::contact`]), the identity of two analytic charts' gradients
//! along a line or conic row, or the angle two spline charts leave the
//! edge at along a row of both.
//!
//! An analytic row is read clear of its chart's singular points first
//! (`row_clear_of_singularities`): a cone's normal flips across its apex,
//! and a torus with `r ≥ R` has no smooth normal on its axis. The poles of a
//! sphere and of a spheroid are no exception: the normal is smooth there, and
//! runs along the axis.

use geom::{Curve3, Surface};
use geom_core::{Band, Decide, Lever, Margin, Sign};

use crate::certify::{CertifyError, NOT_A_SAMPLE, RowRefusal};
use crate::description::{HarmonicRow, WallRow, harmonic_row, wall_row};
use crate::keys::SurfaceKey;
use crate::pcurve_cache::{Pcurve, PcurveCache, PcurveCheck};

/// How a shared row's two surfaces meet along it ([`analytic_row_contact`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowContact {
    /// The surfaces cross along the whole row: their normals' sine is
    /// bounded away from zero over all of it.
    Crossing,
    /// The surfaces touch along the whole row: their normals agree, up
    /// to orientation, within the band over all of it.
    ///
    /// Which way the two leave the row is not read: a surface folded back
    /// over the other touches it as one that goes on across it does, and so
    /// does one that turns over along the row
    /// (`crate::contact::sides_along` reads it). The row's certificate takes
    /// either class and asks no side of it.
    Touching,
}

/// **The shared row of two analytic walls along `carrier`**, where it is
/// one: each wall's closed-form image of the carrier over `(t0, t1)`
/// ([`crate::pcurve_cache::chart_pcurve_over`]) is a row of that wall's
/// analytic chart (`certify::pair_rows`), clear of the chart's singular
/// points. `None` otherwise, a generator that ends at its cone's apex among
/// them: no row is certified there. A construction that knows its edge is a
/// row of both walls' charts (a blend's section, where two bands meet)
/// states it here. This is the pick; the shared row's certificate checks it
/// where the description is written, certifying each image, and its refusal
/// is that edge's finding. Neither asks how the two walls meet along the
/// row.
///
/// **Which edges are stated so.** Every edge that is such a row: the two
/// surfaces may meet in several curves, or in a strip where they part by less
/// than ε, as two planes do that barely lean apart, and the row says which
/// curve it is with no angle read.
pub fn analytic_shared_row<T: Decide>(
    pair: crate::SurfacePair,
    walls: [(SurfaceKey, &Surface<T>); 2],
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    band: Band,
) -> Option<crate::CurveSelector<T>> {
    let [(ka, wa), (kb, wb)] = walls;
    let [ia, ib] = analytic_row_images([wa, wb], carrier, (t0, t1), band)?;
    let row = crate::SharedRow::new(pair, (ka, ia), (kb, ib))?;
    Some(crate::CurveSelector::Structural(
        crate::Structural::SharedRow(row),
    ))
}

/// **`spec`'s shared row picked on the walls it names now**
/// ([`analytic_shared_row`]), for the door that writes an edge on a body: a
/// wall may have moved there, or be another record of itself. A row's images
/// are read in its walls' charts, so they follow the walls, as a chart image
/// that a door derives does; the carrier and the interval stay as they are.
///
/// Where the two walls are read to hold no such row now, an offset cap
/// cutting a cone off its axis or a wall that has become a spline, the edge
/// is the pair's curve through its middle. No finding is lost there: that
/// curve's certificate asks that it lies on both walls, as the row's does,
/// and also that they cross. A line in two planes is asked for by its middle
/// too, and the certificate draws its images itself. A description that is no shared row, and a row
/// of two spline walls, come back as they are.
#[must_use]
pub fn row_on_its_walls<T: Decide>(
    spec: crate::EdgeCurveSpec<T>,
    wall: impl Fn(SurfaceKey) -> Option<Surface<T>>,
    band: Band,
) -> crate::EdgeCurveSpec<T> {
    let crate::EdgeDescriptionSpec::Intersection {
        pair,
        selector: crate::CurveSelector::Structural(crate::Structural::SharedRow(_)),
    } = spec.description
    else {
        return spec;
    };
    let [ka, kb] = pair.keys();
    let (Some(wa), Some(wb)) = (wall(ka), wall(kb)) else {
        return spec;
    };
    let (t0, t1) = (spec.param_start, spec.param_end);
    if wa.spline_chart().is_some() && wb.spline_chart().is_some() {
        return spec;
    }
    let walls = [(ka, &wa), (kb, &wb)];
    let selector = (!crate::certify::line_of_planes(&spec.carrier, [&wa, &wb]))
        .then(|| analytic_shared_row(pair, walls, &spec.carrier, (t0, t1), band))
        .flatten()
        .unwrap_or_else(|| crate::CurveSelector::Witness(spec.carrier.mid_point(t0, t1)));
    crate::EdgeCurveSpec {
        description: crate::EdgeDescriptionSpec::Intersection { pair, selector },
        ..spec
    }
}

/// The two walls' images of `carrier` over `(t0, t1)` where each is a row
/// of its wall's analytic chart, clear of the chart's singular points:
/// [`analytic_shared_row`]'s pick for a reader that holds the two surfaces
/// and no key of theirs. Of a line in two planes they are its feet
/// (`pcurve_cache::line_on_plane`), and how far it stands off either is the
/// certificate's to read.
pub fn analytic_row_images<T: Decide>(
    [wa, wb]: [&Surface<T>; 2],
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    band: Band,
) -> Option<[Pcurve<T>; 2]> {
    if let (Some(a), Some(b)) = (
        crate::pcurve_cache::line_on_plane(carrier, wa),
        crate::pcurve_cache::line_on_plane(carrier, wb),
    ) {
        return Some([a, b]);
    }
    let image = |wall: &Surface<T>| {
        crate::pcurve_cache::chart_pcurve_over(carrier, t0, t1, wall, band).ok()
    };
    let (ia, ib) = (image(wa)?, image(wb)?);
    let rows = crate::certify::pair_rows([(wa, &ia), (wb, &ib)], (t0, t1), band);
    if rows != Some([WallRow::Analytic, WallRow::Analytic]) {
        return None;
    }
    for (wall, image) in [(wa, &ia), (wb, &ib)] {
        // The key names the wall in a refusal, and none is told here.
        row_clear_of_singularities(SurfaceKey::default(), wall, image, (t0, t1), band).ok()?;
    }
    Some([ia, ib])
}

/// **A row of `wall` keeps clear of its chart's singular points over
/// `(t0, t1)`**, where its normal is smooth. A cone's row
/// must not reach its apex: a parallel's slant from it
/// ([`geom::Cone::slant_from_apex`]) is decided nonzero, and a
/// generator's at both ends is decided nonzero and of one sign (it is
/// linear in `t`). A torus holds a ring ([`geom::RingTorus`],
/// `R > r > 0` decided where it was minted), whose chart has no singular
/// point, as planes, cylinders, round or elliptic, spheres and spheroids have
/// none on their normals.
///
/// # Errors
///
/// [`CertifyError::Row`] ([`RowRefusal::Singular`]) on `key` where the
/// row reaches one, [`CertifyError::Unimplemented`] for an image that is
/// no analytic row of `wall`, [`RowRefusal::ImageEscalated`]
/// ([`PcurveCheck::ChartClass`]) on `key` where the row's reading lands in
/// the band (`description::harmonic_row`), and [`CertifyError::Escalated`]
/// ([`crate::CertCheck::ImageSpan`]) where a singular-point decision does.
pub(crate) fn row_clear_of_singularities<T: Decide>(
    key: SurfaceKey,
    wall: &Surface<T>,
    image: &Pcurve<T>,
    (t0, t1): (T, T),
    band: Band,
) -> Result<(), CertifyError> {
    if wall_row(wall, image) != Ok(WallRow::Analytic) {
        return Err(CertifyError::Unimplemented);
    }
    let row = match harmonic_row(wall, image, (t0, t1), band) {
        Ok(Some(row)) => row,
        Ok(None) => return Err(CertifyError::Unimplemented),
        Err(cause) => {
            return Err(CertifyError::Row {
                surface: key,
                refusal: RowRefusal::ImageEscalated {
                    check: PcurveCheck::ChartClass,
                    cause,
                },
            });
        }
    };
    let singular = Err(CertifyError::Row {
        surface: key,
        refusal: RowRefusal::Singular,
    });
    let escalated = |cause| CertifyError::Escalated {
        check: crate::CertCheck::ImageSpan,
        sample: NOT_A_SAMPLE,
        cause,
    };
    let side = |name, x: T| crate::dihedral::decide_reported(name, Margin::of(x), band);
    match *wall {
        Surface::Cone(cone) => {
            let v = |t: T| -> Result<Sign, CertifyError> {
                let slant = cone.slant_from_apex(image.eval(t).y);
                Ok(side(crate::certify::SharedRowRead::Apex, slant)
                    .map_err(|e| escalated(e.erased()))?
                    .sign)
            };
            let start = v(t0)?;
            // A parallel holds `v`; a generator's `v` is linear in `t`, so
            // its two ends' signs are its whole span's.
            let end = if row == HarmonicRow::AlongU {
                start
            } else {
                v(t1)?
            };
            if start == Sign::Zero || start != end {
                singular
            } else {
                Ok(())
            }
        }
        _ => Ok(()),
    }
}

/// **The contact class of a shared row on two analytic charts**, each
/// wall with its certified row image ([`PcurveCache`], over the edge's
/// interval) of `carrier`, read at `extent`, the lever the edge
/// certificate reads it at (`edge_extent_inf` over the edge).
///
/// # Errors
///
/// As `row_clear_of_singularities` for either wall, then as
/// `row_contact`; [`CertifyError::Unimplemented`] where the row is no
/// line or conic, which no analytic chart's row is.
pub fn analytic_row_contact<T: Decide>(
    walls: [(SurfaceKey, &Surface<T>, &PcurveCache<T>); 2],
    carrier: &Curve3<T>,
    extent: Lever<T>,
    band: Band,
) -> Result<RowContact, CertifyError> {
    let span = walls[0].2.params();
    let [(ka, a, ca), (kb, b, cb)] = walls;
    row_clear_of_singularities(ka, a, ca.pcurve(), span, band)?;
    row_clear_of_singularities(kb, b, cb.pcurve(), span, band)?;
    row_contact([(a, ca), (b, cb)], carrier, span, extent, band)
        .unwrap_or(Err(CertifyError::Unimplemented))
}

/// **A shared row's contact class over the whole row**, its walls each
/// with its certified row image of `carrier` over `span`, by the one reader of an
/// edge's contact ([`crate::contact`]) at `extent`. `None` where no
/// identity of that reader reaches the row.
///
/// # Errors
///
/// [`CertifyError::ContactTurns`] where the walls cross over one stretch
/// of the row and touch, or cross the other way, over the next;
/// [`CertifyError::Escalated`] ([`crate::CertCheck::Transversality`])
/// where the reader decides neither over a stretch.
pub(crate) fn row_contact<T: Decide>(
    walls: [(&Surface<T>, &PcurveCache<T>); 2],
    carrier: &Curve3<T>,
    span: (T, T),
    extent: Lever<T>,
    band: Band,
) -> Option<Result<RowContact, CertifyError>> {
    use crate::contact::Contact;
    let arms = crate::contact::ContactArms {
        crossing: crate::contact::LazyArm::known(extent),
        touching: crate::ReachBounds::exact(extent),
    };
    let [(a, ia), (b, ib)] = walls;
    let read =
        crate::contact::contact_over([(a, Some(ia)), (b, Some(ib))], carrier, span, arms, band)?;
    Some(match read {
        Ok(Contact::Crossing(_) | Contact::Crossings { .. }) => Ok(RowContact::Crossing),
        Ok(Contact::Touching) => Ok(RowContact::Touching),
        Ok(Contact::Mixed { from, to, sign, .. }) => Err(CertifyError::ContactTurns {
            turn: crate::MixedStations::Turn { from, to, sign },
        }),
        Err(cause) => Err(CertifyError::Escalated {
            check: crate::CertCheck::Transversality,
            sample: NOT_A_SAMPLE,
            cause,
        }),
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use super::*;
    use crate::pcurve_cache::Channel;
    use geom_core::Vec3;

    fn band() -> Band {
        Band::linear(geom_core::Tol::witness()).unwrap()
    }

    /// **A row on a torus decides nothing of its ring**: the torus holds
    /// its ring ([`geom::RingTorus`]), whose chart has no singular point,
    /// so the row's reading classifies no margin of the ring half
    /// `R − r`, under any row. A watched margin is matched bit for bit
    /// (`geom_core::k_stats::margin_watch`): a re-decision spelled otherwise
    /// escapes it, and its name is caught by the ring's own rows.
    #[test]
    fn a_row_on_a_torus_decides_nothing_of_its_ring() {
        let (big, small) = (1.1, 0.3);
        let torus = Surface::Torus {
            frame: geom::Frame::new(
                geom_core::Point3::new(0.4, -0.7, 1.3),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(big, small, geom_core::Tol::witness()),
        };
        let image = Pcurve::Harmonic {
            u: Channel::Angle {
                phase: 0.1,
                winding: 1,
            },
            v: Channel::Angle {
                phase: 0.4,
                winding: 0,
            },
        };
        let watch = geom_core::k_stats::margin_watch::watch(&[big - small]);
        let row =
            row_clear_of_singularities(SurfaceKey::default(), &torus, &image, (0.2, 1.1), band());
        assert!(row.is_ok(), "{row:?}");
        assert_eq!(watch.finish(), [], "the ring half decided again");
    }

    /// **A cone's row is clear of its apex wherever the cone is held**: a
    /// ruling through the circle at its middle and that circle itself, on a
    /// stout wall and a slender one, from the apex and from the circle. A
    /// ruling that runs to the apex is refused from each.
    #[test]
    fn a_cones_row_is_clear_of_its_apex_wherever_the_cone_is_held() {
        for k in [0.4_f64, 1e-3, 1.2e-7] {
            let slope = geom::ConeSlope::fixture(k);
            let frame = |h: f64| {
                geom::Frame::new(
                    geom_core::Point3::new(0.0, 0.0, h),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                )
            };
            let unit = geom::Radius::fixture(1.0, geom_core::Tol::witness());
            let up = 1.0 / slope.sin();
            for (cone, foot) in [
                (geom::Cone::at_apex(frame(-1.0 / k), slope), up),
                (geom::Cone::at_circle(frame(0.0), unit, slope), 0.0),
            ] {
                let cone = Surface::Cone(cone);
                let angle = |phase, winding| Channel::Angle { phase, winding };
                let along = |l: f64| Channel::Free {
                    c: foot,
                    a: 0.0,
                    b: 0.0,
                    l,
                };
                let read = |u, v, span| {
                    let image = Pcurve::Harmonic { u, v };
                    row_clear_of_singularities(SurfaceKey::default(), &cone, &image, span, band())
                };
                let (ruling, rim) = ((angle(0.3, 0), along(1.0)), (angle(0.0, 1), along(0.0)));
                let clear = read(ruling.0, ruling.1, (-0.5, 0.5));
                assert!(clear.is_ok(), "k = {k:e}, a ruling: {clear:?}");
                let clear = read(rim.0, rim.1, (0.0, 1.0));
                assert!(clear.is_ok(), "k = {k:e}, a rim: {clear:?}");
                let through = read(ruling.0, ruling.1, (-1.5 * up, 0.5));
                assert!(
                    matches!(
                        through,
                        Err(CertifyError::Row {
                            refusal: RowRefusal::Singular,
                            ..
                        })
                    ),
                    "k = {k:e}, through the apex: {through:?}"
                );
            }
        }
    }

    /// The radii of a flat spheroid and of a long one: neither is a
    /// sphere's.
    const RADII: [(f64, f64); 2] = [(1.0, 0.3), (1.0, 3.0)];

    fn high<T: Decide>(z: f64) -> geom_core::Point3<T> {
        geom_core::Point3::new(T::zero(), T::zero(), T::from_f64(z))
    }

    fn turned<T: Decide>(at: f64, axis: Vec3<f64>, u_ref: Vec3<f64>) -> geom::Frame<T> {
        let of = |v: Vec3<f64>| Vec3::new(T::from_f64(v.x), T::from_f64(v.y), T::from_f64(v.z));
        geom::Frame::new(high(at), of(axis), of(u_ref))
    }

    fn upright<T: Decide>(at: f64) -> geom::Frame<T> {
        turned(at, Vec3::unit_z(), Vec3::unit_x())
    }

    fn radius<T: Decide>(r: f64) -> geom::Radius<T> {
        geom::Radius::fixture(T::from_f64(r), geom_core::Tol::witness())
    }

    fn spheroid<T: Decide>((a, c): (f64, f64)) -> Surface<T> {
        Surface::Spheroid {
            frame: upright(0.0),
            radii: geom::SpheroidRadii::fixture_at(a, c, geom_core::Tol::witness()),
        }
    }

    /// The contact along `carrier` over `(0.2, 2.9)`, read of the spheroid
    /// `walls[0]` first and second, once its image there holds `held` and is
    /// the carrier at every point asked, and both images certify.
    fn spheroids_contact<T: Decide>(
        what: &str,
        walls: [&Surface<T>; 2],
        carrier: &Curve3<T>,
        held: HarmonicRow,
    ) -> RowContact {
        let span = (T::from_f64(0.2), T::from_f64(2.9));
        let images = analytic_row_images(walls, carrier, span, band())
            .unwrap_or_else(|| panic!("{what}: a row of both walls"));
        let row = harmonic_row(walls[0], &images[0], span, band());
        assert_eq!(row, Ok(Some(held)), "{what}");
        let rounding = geom_core::test_support::default_k_band(1e-13);
        for (wall, image) in walls.iter().zip(&images) {
            for t in [0.2, 0.77, 1.31, 2.05, 2.9].map(T::from_f64) {
                let at = image.eval(t);
                let off = wall.eval(at.x, at.y).distance(carrier.eval(t));
                let read = off.sign_within(rounding).map(|read| read.sign);
                assert_eq!(read, Ok(geom_core::Sign::Zero), "{what}: {off:?}");
            }
        }
        let certified = [0, 1].map(|k| {
            let image = images[k].clone();
            PcurveCache::certify(image, span.0, span.1, carrier, walls[k], band())
                .unwrap_or_else(|e| panic!("{what}: {e:?}"))
        });
        let key = SurfaceKey::default();
        let extent = geom_core::test_support::fixture_lever(T::one());
        let [first, second] = [[0, 1], [1, 0]].map(|order| {
            let walls = order.map(|k| (key, walls[k], &certified[k]));
            analytic_row_contact(walls, carrier, extent, band())
                .unwrap_or_else(|e| panic!("{what}: {e:?}"))
        });
        assert_eq!(first, second, "{what}: in either order");
        first
    }

    fn parallels_are_rows<T: Decide>() {
        for (a, c) in RADII {
            let wall = spheroid::<T>((a, c));
            for v in [-0.9_f64, 0.0, 0.4, 1.2] {
                let (sin, cos) = v.sin_cos();
                let (rho, z) = (a * cos, c * sin);
                let carrier = Curve3::circle(
                    high(z),
                    Vec3::unit_z(),
                    geom_core::Size::fixture(T::from_f64(rho)),
                    Vec3::unit_x(),
                );
                let along = if v == 0.0 {
                    Surface::Cylinder {
                        frame: upright(0.0),
                        radius: radius(rho),
                    }
                } else {
                    let half = (a * sin.abs() / (c * cos)).atan();
                    Surface::Cone(geom::Cone::at_apex(
                        upright(c / sin),
                        geom::ConeSlope::fixture_half_angle(T::from_f64(half)),
                    ))
                };
                let foot = z - rho * (a * sin) / (c * cos);
                let sphere = |at: f64| Surface::Sphere {
                    frame: upright(at),
                    radius: radius(rho.hypot(z - at)),
                };
                let slant = Surface::Cone(geom::Cone::at_apex(
                    upright(z + rho),
                    geom::ConeSlope::fixture_half_angle(T::pi() * T::from_f64(0.25)),
                ));
                let mut cases = vec![
                    ("the wall along its tangent", along, RowContact::Touching),
                    ("the sphere inside", sphere(foot), RowContact::Touching),
                    ("a cone aslant", slant, RowContact::Crossing),
                ];
                if v != 0.0 {
                    let about = sphere(0.0);
                    cases.push(("the sphere about it", about, RowContact::Crossing));
                }
                for (name, other, want) in &cases {
                    let what = format!("({a}, {c}) at {v}, {name}");
                    let walls = [&wall, other];
                    let got = spheroids_contact(&what, walls, &carrier, HarmonicRow::AlongU);
                    assert_eq!(got, *want, "{what}");
                }
            }
        }
    }

    /// **A spheroid's parallel is a row, met by its own normal**: at each
    /// latitude it touches the cone, or at the equator the cylinder, along
    /// its meridian's tangent and the sphere about the foot of its normal on
    /// the axis, and crosses a cone of another slope and the sphere about its
    /// own centre.
    ///
    /// Mutant: the normal read as a sphere's, which takes each touch but the
    /// equator's for a crossing.
    #[test]
    fn a_spheroids_parallel_is_a_row_met_by_its_own_normal() {
        parallels_are_rows::<f64>();
    }

    /// [`a_spheroids_parallel_is_a_row_met_by_its_own_normal`] over a box of
    /// members.
    #[test]
    fn a_spheroids_parallel_is_a_row_met_by_its_own_normal_at_an_interval() {
        parallels_are_rows::<geom_core::Interval>();
    }

    /// **A spheroid's meridian is a row**, shared with the elliptic cylinder
    /// about it, which it touches along the ellipse from pole to near pole.
    /// The touch says nothing of the spheroid's radii: both normals lie in
    /// the meridian's plane, as a sphere's would.
    ///
    /// Mutant: the row's admission without a spheroid.
    #[test]
    fn a_spheroids_meridian_is_a_row() {
        fn each<T: Decide>() {
            for (a, c) in RADII {
                let wall = spheroid::<T>((a, c));
                let size = |r: f64| geom_core::Size::fixture(T::from_f64(r));
                for u in [0.0_f64, 0.7, 4.0] {
                    let out = Vec3::new(u.cos(), u.sin(), 0.0);
                    // `t` from the pole: over the span the ellipse stays on
                    // one side of the axis.
                    let across = Vec3::unit_z().cross(out);
                    let frame = turned::<T>(0.0, across, Vec3::unit_z());
                    let carrier = Curve3::Ellipse(geom::Ellipse::new(frame, size(c), size(a)));
                    let about = Surface::EllipticCylinder {
                        frame,
                        section: geom::SectionAxes::fixture_at(c, a, geom_core::Tol::witness()),
                    };
                    let what = format!("({a}, {c}) at {u}");
                    let walls = [&wall, &about];
                    let got = spheroids_contact(&what, walls, &carrier, HarmonicRow::AlongV);
                    assert_eq!(got, RowContact::Touching, "{what}");
                }
            }
        }
        each::<f64>();
        each::<geom_core::Interval>();
    }
}
