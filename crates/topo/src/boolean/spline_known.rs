//! **What the boolean hands a spline pair's reading as known**: the rows
//! and corners two spline faces share, read off their edges.
//!
//! - **A shared row** is an edge of either face whose image on its own
//!   wall ([`crate::pcurves::pcurve_of`]) is an iso row on a side of its
//!   chart ([`geom_brep::is_side_row`]), and which runs along a side of
//!   the other wall too, over the whole of it or part. Each face's edges
//!   are asked: a side two solids share may be an edge of either, or part
//!   of it one's and part the other's, as where a wall was cut across. An
//!   edge that both have is one row. Where an edge runs along the other
//!   wall's side for a stretch only, and past its end, as where one round
//!   loft stands turned on another, neither edge is the shared run: an
//!   edge that shows no row as a whole is cut at the ends of the other
//!   face's edges that stand on it, and each run is asked as an edge is.
//!   An arc or a line may run along part of a side
//!   ([`crate::pcurves::side_image_of`]).
//!   The other wall's image is the topology's where it has one: across
//!   the edge stands a face that the operation settled one carrier with
//!   the other face, so the edge's image there is a row of that carrier.
//!   Where it has none, or that image does not certify on the other
//!   wall's own chart, the side pick shows it, stated on the same carrier
//!   parameter ([`crate::pcurves::side_image_of`]). Each image is
//!   certified on its own wall ([`geom_brep::certify_side_row`]), so
//!   the two trace one curve, each on its own wall; a picked row's refusal
//!   is the boolean's finding ([`BooleanError::KnownRowUncertified`]),
//!   never a row left out. The reading admits only a row on a side of each
//!   chart ([`geom_brep::ssi::PairRow`]).
//! - **A shared corner** is a vertex of `F` at a corner of its wall's
//!   rectangle (a joint of its loop's lift whose chart point is exactly
//!   two domain ends: where a row held at one meets a column held at
//!   another, [`crate::pcurves::Lift::joint_point`]) and one of `G` at a
//!   corner of its own, their gap not
//!   decided past the band (`SplineKnownRead::SharedCorner`). The reading of a corner holds whether or not the
//!   corner is a point of the section, so the pairing only chooses which
//!   corners are read.
//!
//! - **A corner on a side** ([`PairStand`]) is a vertex of one face at a
//!   corner of its wall's rectangle that the operation decided inside an
//!   edge of the other's ([`super::Mints::landed`]), that edge's image a
//!   side of its wall's, as a boss's corner stands on part of a wall's
//!   rim. Where on the side is that image, read at the vertex. It is
//!   handed in only where the vertex, its wall's corner and the side's
//!   point are proved one point to within the band's zero
//!   (`SplineKnownRead::StandsOn`); what is left between the walls there
//!   is the reading's to charge.
//!
//! A row or corner not handed in is the boundary pass's to read, where
//! the section running along a side or through a corner refuses.

use geom::Surface;
use geom_brep::KnownPair;
use geom_brep::ssi::{BoundaryChart, ChartAxis, ChartSide, PairStand};
use geom_core::k_stats::{Magnitude, decide_magnitude, proved};
use geom_core::{Band, Decide, Margin, Point3};

use super::Operand;
use crate::BooleanError;
use crate::body::Body;
use crate::entity::{FaceKey, HalfEdgeKey};
use crate::live::BoundaryMember;
use crate::props::AtRestPolicy;

geom_core::decisions! {
    /// What two spline faces share.
    pub enum SplineKnownRead {
        /// Two corners are one point.
        SharedCorner,
        /// Two edges along one side are one row.
        SharedRow,
        /// An end of one face's edge is a point of the other's.
        StretchEnd,
        /// That point is inside the edge.
        StretchInside,
        /// A vertex on an edge is on both walls there.
        StandsOn,
    }
}

/// **What the operation decided of its two bodies**, that a spline pair's
/// rows and corners are read off.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct SplineSettled<'r> {
    /// The face pairs settled one carrier, `(A face, B face)`.
    pub(super) coincident: &'r [(FaceKey, FaceKey)],
    /// The vertices of one decided inside an edge of the other.
    pub(super) landed: &'r [super::Landed],
}

/// **The rows and corners `F` of `a` and `G` of `b` share** (module
/// docs), in the order `[F, G]`. `settled` is what the operation
/// already decided of the two bodies. Empty unless both faces lie on spline
/// walls.
///
/// # Errors
///
/// [`BooleanError::KnownRowUncertified`] where a picked row's image does
/// not certify on its wall.
pub(crate) fn shared<T: Decide + AtRestPolicy>(
    (a, f, sf): (&Body<T>, FaceKey, &Surface<T>),
    (b, g, sg): (&Body<T>, FaceKey, &Surface<T>),
    settled: SplineSettled<'_>,
    band: Band,
) -> Result<KnownPair<T>, BooleanError> {
    let mut known = KnownPair::default();
    let (Some(na), Some(nb)) = (sf.spline_chart(), sg.spline_chart()) else {
        return Ok(known);
    };
    let one_carrier = |x: Operand, across: FaceKey| {
        settled.coincident.contains(&match x {
            Operand::A => (across, g),
            Operand::B => (f, across),
        })
    };
    // Each found row's side of `G`'s chart, with its curve's ends.
    let mut found: Vec<(ChartSide, [Point3<T>; 2])> = Vec::new();
    let (rows_f, rows_g) = (images(a, f, band), images(b, g, band));
    let mut from = |x: Operand, (body, face, own): (&Body<T>, FaceKey, &Surface<T>), other| {
        let (mine, theirs) = match x {
            Operand::A => (&rows_f, (b, rows_g.as_slice())),
            Operand::B => (&rows_g, (a, rows_f.as_slice())),
        };
        for (he, image) in mine {
            let he = *he;
            let Ok((carrier, t0, t1)) = crate::pcurves::half_edge_carrier(body, he) else {
                continue;
            };
            let mut asked = |span: (T, T)| {
                let ends = [carrier.eval(span.0), carrier.eval(span.1)];
                // A run both faces have is one row, found from `F`'s.
                if x == Operand::B
                    && geom_brep::side_row(own, image.pcurve()).is_some_and(|side| {
                        found
                            .iter()
                            .any(|row| row.0 == side && one_run(ends, row.1, band))
                    })
                {
                    return Ok(true);
                }
                let Some([on_own, on_other]) = shared_row(
                    (body, he),
                    (&carrier, span),
                    (own, image),
                    other,
                    |n| one_carrier(x, n),
                    band,
                )
                .map_err(|error| BooleanError::KnownRowUncertified {
                    face,
                    half_edge: he,
                    error,
                })?
                else {
                    return Ok(false);
                };
                let images = match x {
                    Operand::A => [on_own, on_other],
                    Operand::B => [on_other, on_own],
                };
                if let Some(side) = geom_brep::side_row(sg, images[1].pcurve()) {
                    found.push((side, ends));
                }
                known.rows.push(geom_brep::KnownRow { images });
                Ok::<bool, BooleanError>(true)
            };
            if asked((t0, t1))? {
                continue;
            }
            let ends = theirs.1.iter().filter_map(|&(he, _)| {
                let (c, s0, s1) = crate::pcurves::half_edge_carrier(theirs.0, he).ok()?;
                Some([c.eval(s0), c.eval(s1)])
            });
            for span in stretches((&carrier, (t0, t1)), ends.flatten(), band) {
                asked(span)?;
            }
        }
        Ok::<(), BooleanError>(())
    };
    from(Operand::A, (a, f, sf), sg)?;
    from(Operand::B, (b, g, sg), sf)?;
    let (corners_f, corners_g) = (corners(a, f, na), corners(b, g, nb));
    for &(cf, pf) in &corners_f {
        for &(cg, pg) in &corners_g {
            // One point, as two vertices of one body meet (`vertices_meet`,
            // whose decision this is): their gap decided Zero. A gap in
            // the band is read too, since a corner's reading holds
            // whether or not the corner lies on the section.
            let apart = matches!(
                decide_magnitude(SplineKnownRead::SharedCorner, Margin::norm3(pf - pg), band),
                Ok(Magnitude::Positive)
            );
            if !apart {
                let pair = geom_brep::ssi::PairCorner([cf, cg]);
                if !known.corners.contains(&pair) {
                    known.corners.push(pair);
                }
            }
        }
    }
    for landed in settled.landed {
        // The corner's wall, and the edge's.
        let (of, (body_of, corners), (body, images, wall, theirs)) = match landed.edge_of {
            Operand::B => (BoundaryChart::First, (a, &corners_f), (b, &rows_g, sg, nb)),
            Operand::A => (BoundaryChart::Second, (b, &corners_g), (a, &rows_f, sf, na)),
        };
        let Ok(vertex) = crate::readback::vertex_point(body_of, landed.vertex) else {
            continue;
        };
        let one = |p, q| within(SplineKnownRead::StandsOn, p, q, band);
        for &(corner, point) in corners.iter().filter(|c| one(vertex, c.1)) {
            for (he, image) in images {
                if crate::live::proven(&body.half_edges, *he, crate::entity::EntityId::HalfEdge)
                    .edge
                    != landed.edge
                {
                    continue;
                }
                let (Some(side), Ok((carrier, t0, t1))) = (
                    geom_brep::side_row(wall, image.pcurve()),
                    crate::pcurves::half_edge_carrier(body, *he),
                ) else {
                    continue;
                };
                let Some(t) = carrier.param_near(point, geom::mid_param(t0, t1)) else {
                    continue;
                };
                let q = image.pcurve().eval(t);
                // The side's own point is the corner too, or the corner is not
                // handed in and the walk meets it.
                if !one(theirs.eval(q.x, q.y), point) {
                    continue;
                }
                known.stands.push(PairStand {
                    of,
                    corner,
                    side,
                    at: match side.fixed {
                        ChartAxis::U => q.y,
                        ChartAxis::V => q.x,
                    },
                });
            }
        }
    }
    Ok(known)
}

/// **`carrier`'s span cut at each of `ends` that stands on it**, the ends
/// of the other face's edges. Two edges that overlap along one side share
/// the run between an end of each, which is one of these; the other runs
/// are along no edge of both. Empty where nothing cuts it.
///
/// An end not proved to stand there cuts nothing: the run it would end is
/// not handed in, and the pair's reading, which meets the walls along the
/// side there, refuses.
///
/// How far inside the edge an end stands is `(hi − lo)` × the carrier's speed
/// at the end: exact on a line and a circle, and an estimate on a spline.
/// Nothing rests on it but the choice of where to cut, since each run is
/// certified on both walls before it is handed in.
fn stretches<T: Decide>(
    (carrier, (t0, t1)): (&geom::Curve3<T>, (T, T)),
    ends: impl IntoIterator<Item = Point3<T>>,
    band: Band,
) -> Vec<(T, T)> {
    let mut runs = vec![(t0, t1)];
    for p in ends {
        let Some(t) = carrier.param_near(p, geom::mid_param(t0, t1)) else {
            continue;
        };
        if !within(SplineKnownRead::StretchEnd, p, carrier.eval(t), band) {
            continue;
        }
        let speed = carrier.deriv(t).norm();
        let past = |lo: T, hi: T| {
            proved(
                SplineKnownRead::StretchInside,
                Margin::of((hi - lo) * speed - band.escalate_width().at::<T>()),
                "the end cuts nothing",
            )
        };
        if let Some(k) = runs.iter().position(|&(lo, hi)| past(lo, t) && past(t, hi)) {
            let (lo, hi) = runs[k];
            runs[k] = (lo, t);
            runs.push((t, hi));
        }
    }
    if runs.len() == 1 { Vec::new() } else { runs }
}

/// Whether `p` and `q` are proved one point to within the band's zero.
fn within<T: Decide>(read: SplineKnownRead, p: Point3<T>, q: Point3<T>, band: Band) -> bool {
    proved(
        read,
        Margin::of(band.zero_width().at::<T>() - (p - q).norm()),
        "nothing is left out: the run is asked for itself, or the pair's reading refuses there",
    )
}

/// Whether two edges along one side of a chart are one run of it: their
/// ends meet, either way round. Ends not proved to meet leave them two rows,
/// each read for itself.
fn one_run<T: Decide>(p: [Point3<T>; 2], q: [Point3<T>; 2], band: Band) -> bool {
    let meet = |p, q| within(SplineKnownRead::SharedRow, p, q, band);
    (meet(p[0], q[0]) && meet(p[1], q[1])) || (meet(p[0], q[1]) && meet(p[1], q[0]))
}

/// **`he`'s edge, `carrier` over `span`, as a row of its own wall and of `other`'s**, each image
/// certified on its wall: `None` where its `image` is no row on a side of
/// `own`'s chart, or nothing shows it along a side of `other`'s. `settled`
/// says whether a face of `he`'s body lies on `other`'s carrier.
///
/// # Errors
///
/// The certificate's refusal of a picked row on either wall.
fn shared_row<T: Decide + AtRestPolicy>(
    (body, he): (&Body<T>, HalfEdgeKey),
    (carrier, (t0, t1)): (&geom::Curve3<T>, (T, T)),
    (own, image): (&Surface<T>, &geom_brep::ChartImage<T>),
    other: &Surface<T>,
    settled: impl Fn(FaceKey) -> bool,
    band: Band,
) -> Result<Option<[geom_brep::PcurveCache<T>; 2]>, geom_brep::PcurveCertifyError> {
    if !geom_brep::is_side_row(own, image.pcurve()) {
        return Ok(None);
    }
    let certify = |wall: &Surface<T>, image: &geom_brep::ChartImage<T>| {
        geom_brep::certify_side_row(wall, image, (carrier, (t0, t1)), band)
    };
    // The edge's image on the face across it, offered on `other`'s chart:
    // the two charts of one carrier may differ, and the certificate says.
    let across = body
        .mate(he)
        .filter(|&mate| body.face_of_half_edge(mate).is_some_and(&settled))
        .and_then(|mate| crate::pcurves::picked_pcurve_of(body, mate, band).ok())
        .filter(|image| geom_brep::is_side_row(other, image.pcurve()))
        .and_then(|image| {
            let (pcurve, t0, t1) = (image.into_pcurve(), t0, t1);
            certify(other, &geom_brep::ChartImage::Image { pcurve, t0, t1 }).ok()
        });
    let on_other = match across {
        Some(cache) => cache,
        None => match crate::pcurves::side_image_of(carrier, (t0, t1), other, band) {
            Some(pcurve) => certify(other, &geom_brep::ChartImage::Image { pcurve, t0, t1 })?,
            None => return Ok(None),
        },
    };
    Ok(Some([certify(own, image)?, on_other]))
}

/// Each half-edge of `face` whose image on its wall is an iso row, with
/// that image as the pick reads it ([`crate::pcurves::picked_pcurve_of`]:
/// a picked arc rim unchecked, so [`shared`] is where its certificate
/// runs). A half-edge whose derivation refuses carries no picked row:
/// what refuses there is a lane the pick sent it to (the general image,
/// a tangency's) or an edge with no carrier, never a picked row's
/// certificate, so it is no known row, as a `General` image would be.
fn images<T: Decide + AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Vec<(HalfEdgeKey, geom_brep::ChartImage<T>)> {
    let view = body.proven_face(face);
    view.boundary()
        .filter_map(|member| match member {
            BoundaryMember::Edge { he, .. } => Some(he),
            BoundaryMember::Isolated { .. } => None,
        })
        .filter_map(|he| {
            let image = crate::pcurves::picked_pcurve_of(body, he, band).ok()?;
            matches!(
                image.pcurve(),
                geom_brep::Pcurve::IsoLine { .. } | geom_brep::Pcurve::IsoArc { .. }
            )
            .then_some((he, image))
        })
        .collect()
}

/// The corners of `net`'s rectangle a joint of `face`'s boundary stands
/// at exactly, each with the wall's point there: each end of each iso
/// image of each loop, as the loop's lift reads it
/// ([`crate::pcurves::Lift::joint_point`], [`crate::pcurves::Lift::exit_point`]).
/// Where a row meets a column that point is the meet of their held
/// values, so a corner is found wherever both lines are held at domain
/// ends, however the images' maps read their own ends; an end between
/// two images on one line is the image's value there, a corner only
/// where it is one exactly.
///
/// **A loop with no lift to read hands in no corner**
/// ([`crate::pcurves::Lift::read`] refuses: a member stores no image, or
/// no element on the joint into it). A finished body has none: tier 3
/// refuses a curved face that stores no rows (`PcurveMintError::Unminted`),
/// and the boolean takes finished bodies. Such a loop is a face a caller
/// reads mid-operation or off an unfinished body, and its corners are
/// left out, not derived: a corner handed in only widens what the pair's
/// reading may read, so leaving one out can refuse a section through it
/// (the boundary pass's `geom_brep::PairTangency::Boundary`, as
/// `sweep`'s `a_sheath_grafted_on_its_blade` shows with every corner left
/// out) and can accept nothing. The rows above are read from derived
/// images and do not need the lift.
fn corners<T: Decide + AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    net: &geom::NurbsSurface<T>,
) -> Vec<(geom_brep::ssi::ChartCorner, Point3<T>)> {
    use geom_brep::ssi::ChartCorner;
    use geom_core::period::domain_end as end;
    let (du, dv) = (net.knot_values_u().domain(), net.knot_values_v().domain());
    let mut out: Vec<(ChartCorner, Point3<T>)> = Vec::new();
    for (r#loop, _) in body.proven_face(face).cycles() {
        // No lift to read: no corner from this loop (the doc above).
        let Ok(lift) = crate::pcurves::Lift::read(body, r#loop) else {
            continue;
        };
        for (i, row) in lift.rows().iter().enumerate() {
            if row.coordinate_line().is_none() {
                continue;
            }
            for p in [lift.joint_point(i), lift.exit_point(i)] {
                let (Some(u), Some(v)) = (end(p.x, du), end(p.y, dv)) else {
                    continue;
                };
                let corner = ChartCorner { u, v };
                if out.iter().all(|(c, _)| *c != corner) {
                    out.push((corner, net.eval(p.x, p.y)));
                }
            }
        }
    }
    out
}
/// The known row's certificate refusing, on the bent ring of
/// `tests/a_circle_no_row_holds_ends_alike_in_every_form.rs`: a picked
/// row whose image does not certify on either wall is the boolean's
/// finding, never a row left out.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod known_row_rows {
    use std::sync::Arc;

    use geom::{NurbsSurface, Surface};
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point3, Tol};

    use crate::test_support::{CylFrame, CylKey, cyl_wall_sheet_keyed};
    use crate::{Body, BooleanError, FaceKey};

    const TURN: f64 = 1.2;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The fixture's ring: the unit cylinder over `TURN` in two rational
    /// sub-arcs, its `v = 0` row's second middle control point pushed off.
    fn ring(push: f64) -> NurbsSurface<f64> {
        ring_from(0.0, push)
    }

    /// [`ring`] from the azimuth `from`.
    fn ring_from(from: f64, push: f64) -> NurbsSurface<f64> {
        ring_over(from, push, (0.0, 1.0))
    }

    /// [`ring_from`] over these heights.
    fn ring_over(from: f64, push: f64, (z0, z1): (f64, f64)) -> NurbsSurface<f64> {
        let m = 2;
        let h = TURN / 2.0;
        let mut ku = vec![0.0; 3];
        ku.extend([0.5; 2]);
        ku.extend([1.0; 3]);
        let (mut control, mut weights) = (Vec::new(), Vec::new());
        for j in 0..=2 * m {
            let theta = from + f64::from(j) * h / 2.0;
            let (reach, w) = if j % 2 == 1 {
                (1.0 / (h / 2.0).cos(), (h / 2.0).cos())
            } else {
                (1.0, 1.0)
            };
            for (z, bend) in [(z0, push), (z1, 0.0)] {
                let r = reach * if j == 3 { 1.0 + bend } else { 1.0 };
                control.push(Point3::new(r * theta.cos(), r * theta.sin(), z));
                weights.push(w);
            }
        }
        NurbsSurface::new(
            KnotVector::clamped(ku, 2).unwrap(),
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            control,
            weights,
        )
        .unwrap()
    }

    /// The cylinder sheet with its wall swapped for [`ring`]`(push)`: an
    /// unminted body, its rims described as before.
    fn sheet(push: f64) -> (Body<f64>, FaceKey, Surface<f64>) {
        sheet_at::<f64>(push)
    }

    /// [`sheet`]`(0.0)` turned by `from` about the axis.
    fn turned_sheet(from: f64) -> (Body<f64>, FaceKey, Surface<f64>) {
        let mut body = Body::<f64>::new();
        let (wall, cyl) = cyl_wall_sheet_keyed(
            &mut body,
            CylFrame::canonical(1.0),
            CylKey::Bare,
            (from, from + TURN),
            (0.0, 1.0),
            Tol::witness(),
        );
        let net = Surface::Nurbs(Arc::new(ring_from(from, 0.0)));
        let body = body.with_surface_moved_for_tests(cyl, net.clone()).unwrap();
        (body, wall, net)
    }

    /// [`sheet`] at `T`.
    fn sheet_at<T: geom_core::Decide + crate::AtRestPolicy>(
        push: f64,
    ) -> (Body<T>, FaceKey, Surface<T>) {
        let mut body = Body::<T>::new();
        let (wall, cyl) = cyl_wall_sheet_keyed(
            &mut body,
            CylFrame::canonical(1.0),
            CylKey::Bare,
            (0.0, TURN),
            (0.0, 1.0),
            Tol::witness(),
        );
        let net = Surface::Nurbs(Arc::new(ring(push).fixture_at(T::from_f64)));
        let body = body.with_surface_moved_for_tests(cyl, net.clone()).unwrap();
        (body, wall, net)
    }

    fn in_band_push() -> f64 {
        let b = band();
        0.5 * (b.zero() + b.escalate()) * (1.0 + (TURN / 4.0).cos())
    }

    /// The control: two true rings share their rows.
    #[test]
    fn two_true_rings_share_their_rims() {
        let (a, f, sf) = sheet(0.0);
        let (b, g, sg) = sheet(0.0);
        let known = super::shared(
            (&a, f, &sf),
            (&b, g, &sg),
            super::SplineSettled::default(),
            band(),
        )
        .expect("shared rows");
        assert!(
            known.rows.len() >= 2,
            "both rims are shared: {} rows",
            known.rows.len()
        );
    }

    /// `G`'s wall bent in band under a rim of `F`: the side pick shows the
    /// row on `G`, its certificate refuses, and the boolean refuses.
    #[test]
    fn a_row_picked_on_g_whose_certificate_refuses_is_the_booleans_finding() {
        let (a, f, sf) = sheet(0.0);
        let (b, g, sg) = sheet(in_band_push());
        let got = super::shared(
            (&a, f, &sf),
            (&b, g, &sg),
            super::SplineSettled::default(),
            band(),
        );
        assert!(
            matches!(got, Err(BooleanError::KnownRowUncertified { face, .. }) if face == f),
            "{:?}",
            got.map(|k| k.rows.len())
        );
    }

    /// `F`'s own wall bent in band under its rim: the pick shows the rim
    /// on `F`'s row (unchecked, `picked_pcurve_of`) and on `G`'s, `G`'s
    /// image certifies, and `F`'s own certificate refuses: the boolean's
    /// finding, naming `F`'s rim.
    #[test]
    fn a_row_picked_on_f_whose_certificate_refuses_is_the_booleans_finding() {
        let (a, f, sf) = sheet(in_band_push());
        let (b, g, sg) = sheet(0.0);
        let got = super::shared(
            (&a, f, &sf),
            (&b, g, &sg),
            super::SplineSettled::default(),
            band(),
        );
        assert!(
            matches!(got, Err(BooleanError::KnownRowUncertified { face, .. }) if face == f),
            "F's bent rim is left out with no finding: {:?}",
            got.map(|k| k.rows.len())
        );
    }

    /// The unit circle a sheet's rim runs on.
    fn rim() -> geom::Curve3<f64> {
        let (body, ..) = sheet(0.0);
        body.half_edges()
            .filter_map(|(he, _)| crate::pcurves::half_edge_carrier(&body, he).ok())
            .map(|(carrier, ..)| carrier)
            .find(|c| matches!(c, geom::Curve3::Circle(_)))
            .expect("a rim is an arc")
    }

    /// **An edge is cut only at an end decided on it and inside it**: an end
    /// within ε of the edge's own, or in the band past it, ends no run, and
    /// two ends within ε of each other end one between them.
    #[test]
    fn an_edge_is_cut_at_the_ends_that_stand_inside_it() {
        let circle = rim();
        let at = |t: f64| circle.eval(t);
        let (zero, past) = (band().zero(), 2.0 * band().escalate());
        let span = (0.0, std::f64::consts::FRAC_PI_2);
        let cuts = |ends: &[Point3<f64>]| {
            let mut runs = super::stretches((&circle, span), ends.iter().copied(), band());
            runs.sort_by(|p, q| p.0.total_cmp(&q.0));
            runs
        };
        for t in [
            0.0,
            0.5 * zero,
            2.0 * zero,
            span.1 - 0.5 * zero,
            span.1 - 2.0 * zero,
        ] {
            assert!(cuts(&[at(t)]).is_empty(), "{t:e} of the span");
        }
        for t in [past, 0.7, span.1 - past] {
            let runs = cuts(&[at(t)]);
            assert_eq!(runs.len(), 2, "{t:e}: {runs:?}");
            assert!((runs[0].1 - t).abs() <= zero && runs[0].1 == runs[1].0);
        }
        for t in [-0.7, 2.0, 3.0] {
            assert!(cuts(&[at(t)]).is_empty(), "{t} is past the edge");
        }
        assert_eq!(cuts(&[at(0.7), at(0.7 + 0.5 * zero)]).len(), 2, "one cut");
        assert_eq!(cuts(&[at(1.1), at(0.4)]).len(), 3, "two cuts");
        let p = at(0.7);
        assert!(cuts(&[Point3::new(p.x, p.y, p.z + past)]).is_empty());
    }

    /// **A stretch is a row of the wall it runs along alone**: two rings
    /// that overlap along part of their rims share that part, and the rest
    /// of each rim, an arc of the same circle, is handed over for neither.
    #[test]
    fn rings_that_overlap_share_the_stretch_alone() {
        let (a, f, sf) = sheet(0.0);
        for from in [0.25, 0.7, -0.45] {
            let (b, g, sg) = turned_sheet(from);
            let known = super::shared(
                (&a, f, &sf),
                (&b, g, &sg),
                super::SplineSettled::default(),
                band(),
            )
            .expect("shared");
            assert_eq!(known.rows.len(), 2, "from {from}: one stretch of each rim");
            for row in &known.rows {
                let (t0, t1) = row.images[0].params();
                assert!(
                    ((t1 - t0) - (TURN - from.abs())).abs() < 1e-6,
                    "from {from}: {t0} to {t1}"
                );
            }
        }
    }

    /// A sheet over the heights `face` whose wall is the ring over `wall`.
    fn sheet_over(face: (f64, f64), wall: (f64, f64)) -> (Body<f64>, FaceKey, Surface<f64>) {
        sheet_from(0.0, face, wall)
    }

    /// [`sheet_over`] from the azimuth `from`.
    fn sheet_from(
        from: f64,
        face: (f64, f64),
        wall: (f64, f64),
    ) -> (Body<f64>, FaceKey, Surface<f64>) {
        let mut body = Body::<f64>::new();
        let (key, cyl) = cyl_wall_sheet_keyed(
            &mut body,
            CylFrame::canonical(1.0),
            CylKey::Bare,
            (from, from + TURN),
            face,
            Tol::witness(),
        );
        let net = Surface::Nurbs(Arc::new(ring_over(from, 0.0, wall)));
        let mut body = body.with_surface_moved_for_tests(cyl, net.clone()).unwrap();
        // The rows a finished body stores, which a wall's corners are read off.
        crate::mint_pcurves_of(&mut body, &[key], Tol::witness()).expect("the wall's rows");
        (body, key, net)
    }

    /// **Both faces' edges are asked**: one face stops short of its wall's
    /// side, where the other's rim runs, so the row is an edge of the other
    /// alone, and it is found whichever of the two is `F`.
    #[test]
    fn a_row_that_is_an_edge_of_one_face_alone_is_found_from_either() {
        let (a, f, sf) = sheet_over((0.0, 0.5), (0.0, 1.0));
        let (b, g, sg) = sheet_over((1.0, 2.0), (1.0, 2.0));
        let ab = super::shared(
            (&a, f, &sf),
            (&b, g, &sg),
            super::SplineSettled::default(),
            band(),
        )
        .expect("shared");
        let ba = super::shared(
            (&b, g, &sg),
            (&a, f, &sf),
            super::SplineSettled::default(),
            band(),
        )
        .expect("shared");
        assert_eq!((ab.rows.len(), ba.rows.len()), (1, 1), "the rim at z = 1");
    }

    /// How many corners are handed in on `F`'s sides, for `G`'s vertex at
    /// the azimuth 0.25 and the height `foot`, said to have landed on each
    /// of `F`'s edges in turn, in either order of the pair.
    fn stands(
        (a, f, sf): &(Body<f64>, FaceKey, Surface<f64>),
        (b, g, sg): &(Body<f64>, FaceKey, Surface<f64>),
        foot: f64,
    ) -> Vec<usize> {
        let at = Point3::new(0.25_f64.cos(), 0.25_f64.sin(), foot);
        let (vertex, _) = b
            .vertex_points()
            .find(|(_, p)| p.distance(at) < 1e-4)
            .expect("the sheet's corner");
        assert!(
            super::corners(b, *g, sg.spline_chart().expect("a spline wall"))
                .iter()
                .any(|(_, p)| p.distance(at) < 1e-4),
            "the vertex is at a corner of its wall"
        );
        let mut edges: Vec<_> = a.half_edges().map(|(_, he)| he.edge).collect();
        edges.sort_unstable();
        edges.dedup();
        let mut handed = Vec::new();
        for edge in edges {
            let landed = |edge_of| {
                [crate::boolean::Landed {
                    edge_of,
                    vertex,
                    edge,
                }]
            };
            let read = |x, y, landed: &[crate::boolean::Landed]| {
                let settled = super::SplineSettled {
                    coincident: &[],
                    landed,
                };
                super::shared(x, y, settled, band())
                    .expect("reads")
                    .stands
                    .len()
            };
            let ab = read((a, *f, sf), (b, *g, sg), &landed(super::Operand::A));
            let ba = read((b, *g, sg), (a, *f, sf), &landed(super::Operand::B));
            assert_eq!(ab, ba, "either order");
            handed.push(ab);
        }
        handed
    }

    /// **A corner is handed in on the one side it is proved to stand on**:
    /// on the rim it stands on to within the band's zero, and on no other
    /// edge it is said to have landed on. Off the rim in the band or past
    /// it, or on an edge that is no side of its wall, it is handed in
    /// nowhere.
    #[test]
    fn a_corner_is_handed_in_on_the_side_it_is_proved_on_alone() {
        let low = sheet_over((0.0, 1.0), (0.0, 1.0));
        let (zero, past) = (band().zero(), band().escalate());
        for (off, handed) in [
            (0.0, 1),
            (0.5 * zero, 1),
            (-0.5 * zero, 1),
            (2.0 * zero, 0),
            (-2.0 * zero, 0),
            (3.0 * past, 0),
        ] {
            let high = sheet_from(0.25, (1.0 + off, 2.0), (1.0 + off, 2.0));
            let got = stands(&low, &high, 1.0 + off);
            assert_eq!(got.iter().sum::<usize>(), handed, "{off:e} off: {got:?}");
        }
        let short = sheet_over((0.0, 0.5), (0.0, 1.0));
        let high = sheet_from(0.25, (0.5, 1.5), (0.5, 1.5));
        let got = stands(&short, &high, 0.5);
        assert_eq!(got.iter().sum::<usize>(), 0, "no side: {got:?}");
    }

    /// **It is the vertex that landed, on both walls**: a wall's corner on
    /// the side is not handed in for a vertex off it, whether the vertex
    /// stands past the band's zero from its own wall's corner or is another
    /// of the face's.
    #[test]
    fn a_corner_is_handed_in_for_the_vertex_that_stands_at_it_alone() {
        let low = sheet_over((0.0, 1.0), (0.0, 1.0));
        let zero = band().zero();
        for (off, handed) in [(0.5 * zero, 1), (2.0 * zero, 0), (-2.0 * zero, 0)] {
            let foot = 1.0 + off;
            let (body, face, _) = sheet_from(0.25, (foot, 2.0), (foot, 2.0));
            let on = Surface::Nurbs(Arc::new(ring_over(0.25, 0.0, (1.0, 2.0))));
            let key = body.get_face(face).unwrap().surface;
            let body = body.with_surface_moved_for_tests(key, on.clone()).unwrap();
            let got = stands(&low, &(body, face, on), foot);
            assert_eq!(got.iter().sum::<usize>(), handed, "{off:e} off: {got:?}");
        }
        let high = sheet_from(0.25, (1.0, 2.0), (1.0, 2.0));
        let got = stands(&low, &high, 2.0);
        assert_eq!(got.iter().sum::<usize>(), 0, "the vertex above: {got:?}");
    }

    /// **A line's image on part of a side is certified or it is no row**,
    /// whichever way the line runs: on a side run at an even speed it is
    /// offered and certifies, and on one run unevenly it is not offered, or
    /// its certificate refuses.
    #[test]
    fn a_line_on_part_of_a_side_run_unevenly_gives_no_row() {
        let wall = |middle: f64| {
            let net = |v: f64| [0.0, middle, 1.0].map(|x| Point3::new(x, v, 0.3 * v * x));
            let control = (0..3).flat_map(|j| [net(0.0)[j], net(1.0)[j]]).collect();
            Surface::Nurbs(Arc::new(
                NurbsSurface::new(
                    KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                    KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
                    control,
                    vec![1.0; 6],
                )
                .unwrap(),
            ))
        };
        for (from, to) in [(0.2, 0.6), (0.6, 0.2), (0.0, 0.6), (0.6, 0.0)] {
            let dir = geom_core::Vec3::new(f64::signum(to - from), 0.0, 0.0);
            let line = geom::Curve3::line(
                Point3::new(from, 0.0, 0.0),
                geom_core::UnitVec3::chord(dir).0,
            );
            let span = (0.0, f64::abs(to - from));
            let row = |middle: f64| {
                let wall = wall(middle);
                let pcurve = crate::pcurves::side_image_of(&line, span, &wall, band())?;
                let (t0, t1) = span;
                let image = geom_brep::ChartImage::Image { pcurve, t0, t1 };
                geom_brep::certify_side_row(&wall, &image, (&line, span), band()).ok()
            };
            assert!(row(0.5).is_some(), "{from} to {to}: an even side");
            for middle in [0.3, 0.45, 0.5 + 1e-4] {
                assert!(row(middle).is_none(), "{from} to {to}: middle {middle}");
            }
        }
    }

    /// The refusal's standing is its payload's: a certificate that read
    /// the rim in band ranks by its margin, which a tighter tolerance may
    /// decide, not a limit no tolerance moves.
    #[test]
    fn an_in_band_known_row_refusal_is_not_a_limit_no_tolerance_moves() {
        let (a, f, sf) = sheet(0.0);
        let (b, g, sg) = sheet(in_band_push());
        let Err(e) = super::shared(
            (&a, f, &sf),
            (&b, g, &sg),
            super::SplineSettled::default(),
            band(),
        ) else {
            panic!("refuses")
        };
        assert!(
            matches!(
                e.refusal(),
                Ok(geom_core::ladder::Refusal::Margin(_) | geom_core::ladder::Refusal::InBand)
            ),
            "an in-band reading stands in band: {:?}: {e}",
            e.refusal()
        );
    }

    /// Bent past the band, the certificate reads the rim off `G`'s wall:
    /// a definite miss, whose class is not the in-band one.
    #[test]
    fn a_known_row_read_off_its_wall_is_no_margin_a_tolerance_decides() {
        let (a, f, sf) = sheet(0.0);
        let (b, g, sg) = sheet(1e-3);
        let Err(e) = super::shared(
            (&a, f, &sf),
            (&b, g, &sg),
            super::SplineSettled::default(),
            band(),
        ) else {
            panic!("refuses")
        };
        assert!(
            !matches!(
                e.refusal(),
                Ok(geom_core::ladder::Refusal::Margin(_) | geom_core::ladder::Refusal::InBand)
            ),
            "a definite miss stands apart from a reading in band: {:?}: {e}",
            e.refusal()
        );
    }

    /// A dual on the same pair answers as its base: the row door runs its
    /// checks on the value channel and holds no record
    /// (`PcurveCache::through_the_door`), so the picked row's refusal is
    /// the base's finding, and site 1's derive refuses the bent rim.
    #[test]
    fn a_dual_reaches_the_known_rows_certificate() {
        use geom_core::Dual64;
        let (a, f, sf) = sheet_at::<Dual64>(0.0);
        let (b, g, sg) = sheet_at::<Dual64>(in_band_push());
        let got = super::shared(
            (&a, f, &sf),
            (&b, g, &sg),
            super::SplineSettled::default(),
            band(),
        );
        assert!(
            matches!(got, Err(BooleanError::KnownRowUncertified { .. })),
            "the dual answers as its base: {:?}",
            got.map(|k| k.rows.len())
        );
        // Site 1 at a dual: the bent rim's own derive.
        let (a, f, _) = sheet_at::<Dual64>(in_band_push());
        let refusing = a
            .half_edges()
            .map(|(k, _)| k)
            .filter(|&h| a.face_of_half_edge(h) == Some(f))
            .filter(|&h| crate::pcurves::pcurve_of(&a, h, band()).is_err())
            .count();
        assert_eq!(refusing, 1, "the bent rim's derive refuses at the dual");
    }
}
