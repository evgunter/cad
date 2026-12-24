//! Outerness as an **interpretation act** (M7-2 Leg B), with its rule
//! stated and its ambiguity refused.
//!
//! # Why there is anything to infer
//!
//! The kernel's own writer marks a face's outer bound
//! `FACE_OUTER_BOUND` and its rings `FACE_BOUND`, so import reads the
//! answer. FreeCAD 1.1.2 never writes `FACE_OUTER_BOUND` at all (0
//! occurrences in the 13 measured files): a face's rings are
//! syntactically indistinguishable, and which one is outer is
//! **geometry**, not syntax. That measurement is this lane's whole
//! reason to exist, so it is re-read from the committed corpus on every
//! test run rather than kept as a dated observation (issue #667's Q6):
//! `tests/freecad.rs`'s `the_committed_freecad_corpus_still_says_what_chart_and_units_quote`
//! reads the committed corpus and goes red if the count moves or the
//! marker appears.
//!
//! # The rule
//!
//! - A face with a **single** bound: that bound is outer *by
//!   definition* — there is nothing for it to be inside of. (Stated,
//!   because it is a definition and not a measurement.)
//! - A face with several bounds: each ring is mapped into the face
//!   surface's own (u, v) chart by the kernel's chart reading
//!   ([`uv_of`], `geom::Surface::chart_point` at the file's band),
//!   sampled into a chart polygon. The **outer** ring is the
//!   one whose polygon contains every other ring's; the signed
//!   (shoelace) area supplies the independent orientation signal, and
//!   the outer ring's sign must OPPOSE every inner ring's — a genuine
//!   hole reverses. Both signals must agree.
//!
//! # What refuses (D7: ambiguity is typed, never a guess)
//!
//! - **Seam dependence**: a ring on a periodic chart whose samples
//!   wrap (a hole encircling the axis, or a ring straddling the seam)
//!   has a chart image that depends on where the seam was cut. No
//!   containment answer read there is a fact about the surface, so it
//!   refuses.
//! - **Undecidability at the file's band**: a test point whose distance
//!   from a candidate polygon's boundary, carried out of the chart into
//!   metres by the local metric (`|∂S/∂u|`, `|∂S/∂v|`), does not read
//!   apart at the file's band.
//! - **No unique answer**: zero, or more than one, ring containing all
//!   the others.
//!
//! Where `FACE_OUTER_BOUND` IS present (the kernel's own dialect) it is
//! honored AND cross-checked against this inference; disagreement is a
//! typed error, not a preference (`entities`' face reader).

use geom::Surface;
use geom_core::predicate::Band;

use crate::interpret::Reading;
use crate::interpret::{FileBand, Read};
use geom_core::{Point2, Point3};

/// Why an outerness inference could not answer (module docs). Carries
/// no entity ids — the caller names the face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum OuternessRefusal {
    /// A ring point does not invert into the face surface's chart (off
    /// the surface, or at a chart singularity where the inverse is not
    /// a function).
    NotOnChart,
    /// A ring's chart image is seam-dependent (module docs).
    SeamDependent,
    /// A containment test read in the file's band: the probe's distance
    /// from the candidate's boundary, in metres.
    UndecidableAtEps(f64),
    /// A containment test read Zero: one bound touches another at the
    /// file's band, the probe's distance from the candidate's boundary in
    /// metres.
    RingsTouch(f64),
    /// No ring, or more than one, contains all the others.
    NoUniqueOuter,
    /// Containment and orientation disagree: a ring contained in
    /// another turns the same way it does.
    OrientationContradicts,
    /// The chart is one the closed-form inverse does not cover: a
    /// NURBS face, which has no `uv_of` arm (M7-3 item 6 — the named
    /// frontier past the imported single-bound loft class; a
    /// multi-ring NURBS face refuses earlier still, at the
    /// curved-face ring gate in `entities::face`, so this refusal is
    /// the stage-1 banked backstop, not the common path).
    UnsupportedChart,
}

impl OuternessRefusal {
    /// **The import door's error for this refusal at face `id`**: a
    /// containment distance that does not read apart is an interpretation
    /// refusal at the file band `file` (touching where it reads Zero, in
    /// band where it does not decide; either way only the levers that
    /// read the rings apart are offered, since this act needs them
    /// apart), and every other refusal a typed topology defect.
    pub(crate) fn refused(self, id: u64, file: FileBand) -> crate::StepImportError {
        let what = match self {
            Self::RingsTouch(gap) => {
                return file.refused(id, file.touching(Reading::RingContainment, gap));
            }
            Self::UndecidableAtEps(gap) => {
                return file.refused(id, file.apart_in_band(Reading::RingContainment, gap));
            }
            Self::NotOnChart => {
                "a face bound whose ring does not lie on the face's own surface chart \
                 — outerness cannot be inferred from a ring that is not there"
            }
            Self::SeamDependent => {
                "a face bound whose chart image depends on where the periodic seam was \
                 cut (a ring wrapping the surface's period): the containment answer \
                 would be an artifact of the seam, not a fact about the surface"
            }
            Self::NoUniqueOuter => {
                "a face with no single bound containing all the others — the STEP \
                 outer/inner reading has no unique answer here"
            }
            Self::OrientationContradicts => {
                "a face whose bound containment and bound orientation disagree (a \
                 contained ring turning the same way as its container): the two \
                 independent signals for outerness contradict"
            }
            Self::UnsupportedChart => {
                "a face on a surface whose chart has no closed-form inverse, so \
                 outerness cannot be inferred (state FACE_OUTER_BOUND instead)"
            }
        };
        crate::StepImportError::Topology { id, what }
    }
}

/// The chart preimage of `p` on `surface`: geom's reading
/// ([`Surface::chart_point`]) at the file's band ([`crate::interpret::file_band`]), kept
/// only where it names one point. `None` for a chart with no closed
/// form (NURBS), a point whose preimage is not a point (a pole or the
/// apex, where every azimuth maps to one place, decided at the band),
/// or no band.
pub(crate) fn uv_of(
    surface: &Surface<f64>,
    p: Point3<f64>,
    band: Option<Band>,
) -> Option<Point2<f64>> {
    let read = surface.chart_point(p, band?).ok()?;
    (!read.singular && read.uv.x.is_finite() && read.uv.y.is_finite()).then_some(read.uv)
}

/// Whether the chart wraps in u / v — where a wrapping ring image is
/// seam-dependent (module docs).
fn periodic(surface: &Surface<f64>) -> (bool, bool) {
    match surface {
        Surface::Plane { .. } => (false, false),
        Surface::Cylinder { .. }
        | Surface::Cone { .. }
        | Surface::Sphere { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Spheroid { .. }
        | Surface::Spindle { .. } => (true, false),
        Surface::Torus { .. } => (true, true),
        // The conservative answer for a chart this module cannot
        // invert: assume both directions wrap, as the spline arm does.
        Surface::Nurbs(_) | Surface::Approx(_) => (true, true),
    }
}

/// A lower bound on the chart's local metric over `samples`:
/// `min(|∂S/∂u|, |∂S/∂v|)`, the factor that carries a tolerance in
/// meters into one in chart parameters.
fn metric_floor(surface: &Surface<f64>, samples: &[Point2<f64>]) -> f64 {
    samples.iter().fold(f64::INFINITY, |acc, uv| {
        // One jet per sample, two fields off it — the two partials are
        // wanted at the same `(u, v)`, and asking twice would evaluate
        // a NURBS chart's whole jet twice to keep one field of each.
        let j = surface.jet(uv.x, uv.y);
        acc.min(j.du.norm()).min(j.dv.norm())
    })
}

/// One bound's chart polygon, with its signed area.
struct Ring {
    /// The chart samples, in traversal order (u unwrapped continuously
    /// for a periodic chart).
    poly: Vec<Point2<f64>>,
    /// The shoelace signed area (chart units²).
    area: f64,
}

/// Which of `rings` is the outer bound (module docs' rule). `rings`
/// holds each bound's 3-D samples in traversal order, read into the
/// chart at the file's band, where each containment is decided.
///
/// # Errors
///
/// [`OuternessRefusal`] — every ambiguity D7 forbids guessing through.
pub(crate) fn infer_outer(
    surface: &Surface<f64>,
    rings: &[Vec<Point3<f64>>],
    file: FileBand,
) -> Result<usize, OuternessRefusal> {
    let band = Some(file.band());
    // Outerness is inferred in the chart, and neither spline kind has
    // the closed-form inverse this needs.
    if !geom_brep::is_analytic(surface) {
        return Err(OuternessRefusal::UnsupportedChart);
    }
    let (per_u, per_v) = periodic(surface);
    let mut charted = Vec::with_capacity(rings.len());
    let mut floor = f64::INFINITY;
    for ring in rings {
        let mut poly: Vec<Point2<f64>> = Vec::with_capacity(ring.len());
        for &p in ring {
            let mut uv = uv_of(surface, p, band).ok_or(OuternessRefusal::NotOnChart)?;
            // Unwrap continuously from the previous sample; a jump past
            // half a period means the ring's image genuinely crosses
            // the seam, which is what makes the answer seam-dependent.
            if let Some(prev) = poly.last().copied() {
                if per_u {
                    uv.x = unwrap(prev.x, uv.x)?;
                }
                if per_v {
                    uv.y = unwrap(prev.y, uv.y)?;
                }
            }
            poly.push(uv);
        }
        // A closed ring must come back to where it started: a net
        // winding in either periodic direction is a ring that encircles
        // the axis, whose chart image is a seam artifact.
        if let (Some(first), Some(last)) = (poly.first().copied(), poly.last().copied()) {
            let closing = (last.x - first.x, last.y - first.y);
            if (per_u && closing.0.abs() > core::f64::consts::PI)
                || (per_v && closing.1.abs() > core::f64::consts::PI)
            {
                return Err(OuternessRefusal::SeamDependent);
            }
        }
        floor = floor.min(metric_floor(surface, &poly));
        let area = signed_area(&poly);
        charted.push(Ring { poly, area });
    }
    if !(floor.is_finite() && floor > 0.0) {
        return Err(OuternessRefusal::NotOnChart);
    }

    let mut outer = None;
    for (i, candidate) in charted.iter().enumerate() {
        let mut contains_all = true;
        for (j, other) in charted.iter().enumerate() {
            if i == j {
                continue;
            }
            let probe = other
                .poly
                .first()
                .copied()
                .ok_or(OuternessRefusal::NotOnChart)?;
            // The probe's chart distance from the candidate's boundary,
            // carried into metres by the chart's least local metric: a
            // ring that reads Zero touches the other, and one in band
            // leaves containment undecided.
            let gap = boundary_distance(&candidate.poly, probe) * floor;
            match file.read(Reading::RingContainment, gap) {
                Read::Apart => {}
                Read::Zero => return Err(OuternessRefusal::RingsTouch(gap)),
                Read::InBand => return Err(OuternessRefusal::UndecidableAtEps(gap)),
            }
            if !contains(&candidate.poly, probe) {
                contains_all = false;
                break;
            }
            // The independent orientation signal: a hole reverses.
            if candidate.area == 0.0
                || other.area == 0.0
                || candidate.area.is_sign_positive() == other.area.is_sign_positive()
            {
                return Err(OuternessRefusal::OrientationContradicts);
            }
        }
        if contains_all {
            if outer.is_some() {
                return Err(OuternessRefusal::NoUniqueOuter);
            }
            outer = Some(i);
        }
    }
    outer.ok_or(OuternessRefusal::NoUniqueOuter)
}

/// `next` moved into the branch continuous with `prev`, or the seam
/// refusal when the lifted step still exceeds a quarter turn (the sampling is
/// then too coarse to tell a wrap from a jump — an honest refusal, not
/// a guessed branch).
fn unwrap(prev: f64, next: f64) -> Result<f64, OuternessRefusal> {
    let lifted = geom_core::period::Period::<f64>::angle().near(next, prev);
    if (lifted - prev).abs() > core::f64::consts::FRAC_PI_2 {
        return Err(OuternessRefusal::SeamDependent);
    }
    Ok(lifted)
}

/// The shoelace signed area of a closed chart polygon.
fn signed_area(poly: &[Point2<f64>]) -> f64 {
    let mut acc = 0.0;
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        acc += a.x * b.y - b.x * a.y;
    }
    acc / 2.0
}

/// Crossing-number containment of `p` in the closed chart polygon.
fn contains(poly: &[Point2<f64>], p: Point2<f64>) -> bool {
    let mut inside = false;
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        if (a.y > p.y) != (b.y > p.y) {
            let t = (p.y - a.y) / (b.y - a.y);
            if p.x < a.x + t * (b.x - a.x) {
                inside = !inside;
            }
        }
    }
    inside
}

/// The distance from `p` to the closed polygon's boundary (chart
/// units) — what the interpretation budget is spent against.
fn boundary_distance(poly: &[Point2<f64>], p: Point2<f64>) -> f64 {
    let mut best = f64::INFINITY;
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        let ab = b - a;
        // An edge of no length is its one point: `Line2` needs a
        // nonzero direction.
        let gap = if ab.norm_squared() > 0.0 {
            geom_core::Line2 { origin: a, dir: ab }.distance_within(p, (0.0, 1.0))
        } else {
            (p - a).norm()
        };
        best = best.min(gap);
    }
    best
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::{infer_outer, uv_of};
    use crate::interpret::file_band;

    use geom::Surface;
    use geom_core::{Point3, Tol, Vec3};

    fn plane() -> Surface<f64> {
        Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        }
    }

    /// The closed-form inverse is the inverse: `eval ∘ uv_of = id` on
    /// every analytic kind the subset carries.
    #[test]
    fn the_chart_inverse_inverts_the_kernels_own_eval() {
        let surfaces = [
            plane(),
            Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(1.0, 2.0, 3.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
            },
            Surface::Cone {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 1.0),
                    Vec3::new(0.0, 0.0, -1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                half_angle: geom::HalfAngle::fixture(core::f64::consts::FRAC_PI_4),
            },
            Surface::Sphere {
                frame: geom::Frame::new(
                    Point3::new(-1.0, 0.0, 0.5),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
            },
            Surface::Torus {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                ring: geom::RingTorus::fixture(1.0, 0.25, geom_core::Tol::witness()),
            },
        ];
        for s in &surfaces {
            for &(u, v) in &[(0.3, 0.7), (-1.1, 0.2), (2.5, -0.4)] {
                let p = s.eval(u, v);
                let uv = uv_of(s, p, file_band(1e-9, Tol::witness())).expect("a chart preimage");
                let back = s.eval(uv.x, uv.y);
                assert!(
                    (back - p).norm() < 1e-12,
                    "{s:?} at ({u}, {v}): round trip {back:?} vs {p:?}"
                );
            }
        }
    }

    /// A square with a square hole: containment picks the outer ring,
    /// and the orientation signal agrees with it.
    #[test]
    fn a_ring_inside_a_ring_infers_the_container_as_outer() {
        let outer: Vec<Point3<f64>> = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)]
            .iter()
            .map(|&(x, y)| Point3::new(x, y, 0.0))
            .collect();
        let hole: Vec<Point3<f64>> = [(1.0, 1.0), (1.0, 2.0), (2.0, 2.0), (2.0, 1.0)]
            .iter()
            .map(|&(x, y)| Point3::new(x, y, 0.0))
            .collect();
        assert_eq!(
            infer_outer(
                &plane(),
                &[outer.clone(), hole.clone()],
                crate::interpret::FileBand::new(1e-9, Tol::witness()).unwrap()
            ),
            Ok(0)
        );
        assert_eq!(
            infer_outer(
                &plane(),
                &[hole, outer],
                crate::interpret::FileBand::new(1e-9, Tol::witness()).unwrap()
            ),
            Ok(1)
        );
    }

    /// Two disjoint rings have no container: refused, not guessed.
    #[test]
    fn disjoint_rings_refuse() {
        let a: Vec<Point3<f64>> = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
            .iter()
            .map(|&(x, y)| Point3::new(x, y, 0.0))
            .collect();
        let b: Vec<Point3<f64>> = a.iter().map(|p| Point3::new(p.x + 5.0, p.y, 0.0)).collect();
        assert_eq!(
            infer_outer(
                &plane(),
                &[a, b],
                crate::interpret::FileBand::new(1e-9, Tol::witness()).unwrap()
            ),
            Err(super::OuternessRefusal::NoUniqueOuter)
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod review_outerness {
    use super::{OuternessRefusal, infer_outer};
    use geom::Surface;
    use geom_core::{Point3, Tol, Vec3};

    fn cyl() -> Surface<f64> {
        Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        }
    }
    fn ring_on_cyl(u0: f64, u1: f64, z0: f64, z1: f64, n: usize) -> Vec<Point3<f64>> {
        // Rectangle in (u,z), traversed CCW, sampled n per side.
        let mut out = Vec::new();
        let f = |u: f64, z: f64| Point3::new(u.cos(), u.sin(), z);
        for i in 0..n {
            let t = i as f64 / n as f64;
            out.push(f(u0 + (u1 - u0) * t, z0));
        }
        for i in 0..n {
            let t = i as f64 / n as f64;
            out.push(f(u1, z0 + (z1 - z0) * t));
        }
        for i in 0..n {
            let t = i as f64 / n as f64;
            out.push(f(u1 - (u1 - u0) * t, z1));
        }
        for i in 0..n {
            let t = i as f64 / n as f64;
            out.push(f(u0, z1 - (z1 - z0) * t));
        }
        out
    }
    fn lat_ring(sphere_r: f64, lat: f64, n: usize, ccw: bool) -> Vec<Point3<f64>> {
        (0..n)
            .map(|i| {
                let u = 2.0 * core::f64::consts::PI * (i as f64) / (n as f64);
                let u = if ccw { u } else { -u };
                Point3::new(
                    sphere_r * lat.cos() * u.cos(),
                    sphere_r * lat.cos() * u.sin(),
                    sphere_r * lat.sin(),
                )
            })
            .collect()
    }

    /// **A ring in band is offered only what reads it apart** (item 3 of
    /// the third review): containment passes only apart, and the ε_in an
    /// ambiguity would offer to read the two as one reads them touching,
    /// which refuses too. So the ending names no `ε_in ≥`, and re-reading
    /// at the gap does touch.
    #[test]
    fn a_ring_in_band_is_offered_only_what_reads_it_apart() {
        use crate::interpret::FileBand;
        let file = FileBand::new(1e-9, Tol::witness()).unwrap();
        let rings = [
            ring_on_cyl(0.0, 2.0, 0.0, 1.0, 8),
            ring_on_cyl(3.0 * file.band().zero(), 1.0, 0.3, 0.6, 8),
        ];
        let got = infer_outer(&cyl(), &rings, file);
        let Err(refusal @ OuternessRefusal::UndecidableAtEps(gap)) = got else {
            panic!("a ring three band-zeros off reads in band: {got:?}");
        };
        let text = refusal.refused(7, file).render();
        assert!(text.contains("must stand apart"), "{text}");
        assert!(
            !text.contains('≥'),
            "nothing that reads the two as one: {text}"
        );
        assert!(
            text.contains("import with ε_in below") || text.contains("tighten the tolerance"),
            "a lever that reads them apart: {text}"
        );
        let at = FileBand::new(gap * 1.01, Tol::witness()).unwrap();
        let reread = infer_outer(&cyl(), &rings, at);
        assert!(
            matches!(reread, Err(OuternessRefusal::RingsTouch(_))),
            "at the ε_in an ambiguity would offer, the rings touch: {reread:?}"
        );
    }

    #[test]
    fn review_six_refusals_fire() {
        // 1. UnsupportedChart is nurbs-only: skipped (no nurbs ctor here);
        //    entities.rs routes nurbs faces elsewhere.
        // 2. SeamDependent: a ring encircling the cylinder axis.
        let wrap: Vec<Point3<f64>> = (0..64)
            .map(|i| {
                let u = 2.0 * core::f64::consts::PI * (i as f64) / 64.0;
                Point3::new(u.cos(), u.sin(), 0.0)
            })
            .collect();
        let inner = ring_on_cyl(0.5, 1.0, 0.2, 0.4, 8);
        assert_eq!(
            infer_outer(
                &cyl(),
                &[wrap, inner.clone()],
                crate::interpret::FileBand::new(1e-10, Tol::witness()).unwrap()
            ),
            Err(OuternessRefusal::SeamDependent),
            "wrap ring"
        );
        // 3. A ring whose first sample lies on the candidate's boundary
        //    (gap 0) or within its band's zero touches it; one in the band
        //    leaves containment undecided.
        let file = crate::interpret::FileBand::new(1e-10, Tol::witness()).unwrap();
        let zero = file.band().zero();
        let outer = ring_on_cyl(0.0, 2.0, 0.0, 1.0, 8);
        for (u0, want) in [(0.0, "touch"), (1e-12, "touch"), (3.0 * zero, "band")] {
            let got = infer_outer(
                &cyl(),
                &[outer.clone(), ring_on_cyl(u0, 1.0, 0.3, 0.6, 8)],
                file,
            );
            let read = match got {
                Err(OuternessRefusal::RingsTouch(gap)) if gap <= zero => "touch",
                Err(OuternessRefusal::UndecidableAtEps(gap)) if gap > zero && gap < 10.0 * zero => {
                    "band"
                }
                _ => "other",
            };
            assert_eq!(read, want, "a ring {u0:e} off the outer bound: {got:?}");
        }
        // 4. OrientationContradicts: inner ring wound the SAME way.
        let mut inner_same = ring_on_cyl(0.5, 1.0, 0.2, 0.4, 8);
        let outer2 = ring_on_cyl(0.0, 2.0, 0.0, 1.0, 8);
        // same CCW winding as outer => contradiction
        assert_eq!(
            infer_outer(
                &cyl(),
                &[outer2.clone(), inner_same.clone()],
                crate::interpret::FileBand::new(1e-10, Tol::witness()).unwrap()
            ),
            Err(OuternessRefusal::OrientationContradicts),
            "same-wound inner"
        );
        // and reversed is accepted with outer index 0:
        inner_same.reverse();
        assert_eq!(
            infer_outer(
                &cyl(),
                &[outer2, inner_same],
                crate::interpret::FileBand::new(1e-10, Tol::witness()).unwrap()
            ),
            Ok(0)
        );
        // 5. NoUniqueOuter: disjoint rings.
        let a = ring_on_cyl(0.0, 0.5, 0.0, 0.5, 8);
        let b = ring_on_cyl(1.0, 1.5, 0.0, 0.5, 8);
        assert_eq!(
            infer_outer(
                &cyl(),
                &[a, b],
                crate::interpret::FileBand::new(1e-10, Tol::witness()).unwrap()
            ),
            Err(OuternessRefusal::NoUniqueOuter),
            "disjoint"
        );
        // 6. NotOnChart: a ring sample AT the sphere pole.
        let sph = Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let mut polar = lat_ring(1.0, 1.2, 16, true);
        polar[3] = Point3::new(0.0, 0.0, 1.0); // the pole
        let low = lat_ring(1.0, -0.5, 16, false);
        assert_eq!(
            infer_outer(
                &sph,
                &[polar, low.clone()],
                crate::interpret::FileBand::new(1e-10, Tol::witness()).unwrap()
            ),
            Err(OuternessRefusal::NotOnChart),
            "pole sample"
        );
        // 7. A ring ENCLOSING the pole (full latitude circle) wraps u:
        //    SeamDependent, refused not guessed.
        let cap = lat_ring(1.0, 1.4, 64, true);
        assert_eq!(
            infer_outer(
                &sph,
                &[cap, low],
                crate::interpret::FileBand::new(1e-10, Tol::witness()).unwrap()
            ),
            Err(OuternessRefusal::SeamDependent),
            "pole-enclosing ring"
        );
    }
}
