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
//! and a torus with `r ≥ R` has no smooth normal on its axis. A sphere's
//! poles are no exception: its normal is `(p − c)/R` there too.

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
/// **Which edges are stated so.** Between two walls that are not both
/// planes, every edge that is such a row: the two surfaces may meet in
/// several curves, or in a strip where they part by less than ε, and the row
/// says which curve it is with no angle read. Two planes that cross do so in
/// one line, which the pair names, so their edge is the pair's
/// `Intersection`, and is stated as the row where the angle does not tell
/// that they cross. [`geom::Surface::are_planes`] tells the two apart.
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
/// and also that they cross. A description that is no shared row, and a row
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
    let selector = analytic_shared_row(pair, [(ka, &wa), (kb, &wb)], &spec.carrier, (t0, t1), band)
        .unwrap_or_else(|| crate::CurveSelector::Witness(spec.carrier.mid_point(t0, t1)));
    crate::EdgeCurveSpec {
        description: crate::EdgeDescriptionSpec::Intersection { pair, selector },
        ..spec
    }
}

/// The two walls' images of `carrier` over `(t0, t1)` where each is a row
/// of its wall's analytic chart, clear of the chart's singular points:
/// [`analytic_shared_row`]'s pick for a reader that holds the two surfaces
/// and no key of theirs.
pub fn analytic_row_images<T: Decide>(
    [wa, wb]: [&Surface<T>; 2],
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    band: Band,
) -> Option<[Pcurve<T>; 2]> {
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
/// point, as planes, cylinders, round or elliptic, and spheres have none on their normals.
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
}
