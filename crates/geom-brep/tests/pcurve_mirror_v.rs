//! **`Pcurve::mirror_v` and `Pcurve::shift_branch` at the door, over
//! every image kind the enum has.** The five variants are each linear
//! in their chart-space coefficients, so an affine map of the chart is
//! a coefficient-wise map of the image (`Pcurve::map_affine`); these
//! rows measure that claim variant by variant rather than on the one
//! kind a body fixture happens to mint — a plane face carries harmonic
//! images and nothing else, and a mutant answering wrongly on every
//! other arm leaves every body-level suite green.
//!
//! Authored across the unit's review lane (the kinds table, the
//! `map_points` equivalence, the `EdgeCurve`-door re-certification) and
//! its fix pass (the shift row). A reviewer's rows are ordinary rows.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp
)]

use std::sync::Arc;

use geom::{Curve3, NurbsCurve2, Surface};
use geom_brep::{
    CertifyError, EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec, FocalImage, Pcurve, Period,
    SpiricImage, SurfaceKey, SurfacePair, WallTorus,
};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point2, Point3, Tol, Vec2, Vec3};
use slotmap::SlotMap;

fn kv(knots: Vec<f64>, degree: usize) -> KnotVector {
    KnotVector::clamped(knots, degree).unwrap()
}

fn nurbs(weights: Vec<f64>) -> Arc<NurbsCurve2<f64>> {
    Arc::new(
        NurbsCurve2::new(
            kv(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2),
            vec![
                Point2::new(0.10, 0.20),
                Point2::new(0.40, -0.70),
                Point2::new(0.70, 1.00),
            ],
            weights,
        )
        .unwrap(),
    )
}

/// One image of every kind, with a non-zero `v` channel in each and
/// the interval its rows sample: `(name, image, t0, t1)`. The
/// `General` net is genuinely rational, so the `(−a)/b = −(a/b)` limb
/// of the NURBS arm is exercised and not only the polynomial one.
///
/// **Hand-written, and checked against the enum.** This list was
/// hand-short by one for the whole life of `Pcurve::Spiric`'s first
/// landing, which is exactly how a wrong `mirror_v` arm reached a
/// green gate; `every_variant_appears_in_the_kinds_census` below is
/// the row that makes the compiler say so from now on. A spiric
/// carries TWO entries because its two chart images answer this door
/// differently — the cap reflects exactly, the wall has no reflection
/// at all.
fn kinds() -> Vec<(&'static str, Pcurve<f64>, f64, f64)> {
    vec![
        (
            "Harmonic",
            Pcurve::free_harmonic(
                Point2::new(0.3, 0.4),
                Vec2::new(1.0, 0.25),
                Vec2::new(-0.5, 1.0),
                Vec2::new(0.125, -0.375),
            ),
            0.2,
            1.4,
        ),
        (
            "IsoLine",
            Pcurve::IsoLine {
                line: geom_brep::ChartLine::row(0.2),
                at0: 0.1,
                rate: 0.6,
            },
            0.0,
            1.0,
        ),
        (
            "IsoArc",
            Pcurve::IsoArc {
                line: geom_brep::ChartLine::column(0.2),
                g0: -0.3,
                gd: 1.7,
                t0: 0.25,
                angle: 1.5,
                breaks: kv(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1),
                ends: Box::default(),
            },
            0.25,
            1.75,
        ),
        ("Fitted", fit(), 0.0, 1.0),
        (
            "General",
            Pcurve::General(nurbs(vec![1.0, 0.5, 2.0])),
            0.0,
            1.0,
        ),
        (
            "Spiric/Cap",
            Pcurve::Spiric {
                major: 0.09375,
                minor: 0.0703125,
                offset: 0.0078125,
                image: SpiricImage::Cap {
                    p0: Point2::new(-0.09201, -0.02778),
                    pm: Vec2::new(1.0, 0.0),
                    pa: Vec2::new(0.0, -0.0703125),
                },
            },
            -0.4,
            0.9,
        ),
        (
            "Spiric/Wall",
            Pcurve::Spiric {
                major: 0.09375,
                minor: 0.0703125,
                offset: 0.0078125,
                image: SpiricImage::Wall {
                    u0: core::f64::consts::FRAC_PI_2,
                    v0: 0.0,
                    sense: -1.0,
                    torus: WallTorus::Own,
                },
            },
            -0.4,
            0.9,
        ),
        (
            "Spiric/Wall on the mirror torus",
            Pcurve::Spiric {
                major: 0.09375,
                minor: 0.0703125,
                offset: 0.0078125,
                image: SpiricImage::Wall {
                    u0: -core::f64::consts::FRAC_PI_2,
                    v0: 0.0,
                    sense: -1.0,
                    torus: WallTorus::Mirror,
                },
            },
            -0.4,
            0.9,
        ),
        (
            "FocalSection",
            Pcurve::FocalSection(FocalImage {
                u0: 0.7,
                t0: 0.375,
                second: geom_brep::Channel::Free {
                    c: 2.5,
                    a: -0.75,
                    b: 0.125,
                    l: -1.0,
                },
                beta: 0.3,
                sense: -1.0,
            }),
            -0.4,
            0.9,
        ),
        ("Projected", projected_on_plane(), 0.0, 1.0),
    ]
}

/// A fit, made as every fit is, by the fitted lane's door
/// (`PcurveCache::admit_fit`): the polynomial net `nurbs([1, 1,
/// 1])` admitted on the flat bilinear patch `S(u, v) = (u, v, 0)` over
/// `[0, 2] × [−2, 2]`, its carrier the net itself lifted to `z = 0`.
fn fit() -> Pcurve<f64> {
    let net = nurbs(vec![1.0, 1.0, 1.0]);
    let flat = Surface::Nurbs(Arc::new(
        geom::NurbsSurface::new(
            kv(vec![0.0, 0.0, 2.0, 2.0], 1),
            kv(vec![-2.0, -2.0, 2.0, 2.0], 1),
            vec![
                Point3::new(0.0, -2.0, 0.0),
                Point3::new(0.0, 2.0, 0.0),
                Point3::new(2.0, -2.0, 0.0),
                Point3::new(2.0, 2.0, 0.0),
            ],
            vec![1.0; 4],
        )
        .unwrap(),
    ));
    let carrier = Curve3::Nurbs(Arc::new(
        geom::NurbsCurve3::new(
            net.knot_values().clone(),
            net.control()
                .iter()
                .map(|q| Point3::new(q.x, q.y, 0.0))
                .collect(),
            net.weights().to_vec(),
        )
        .unwrap(),
    ));
    let fit = geom_brep::PcurveCache::admit_fit(
        Arc::unwrap_or_clone(net),
        0.0,
        1.0,
        &carrier,
        &flat,
        Band::new(1e-9, 1e-8).unwrap(),
        geom_brep::FittedLane::<f64>::certified(),
    )
    .expect("the net is admitted on the flat patch it lies on")
    .pcurve()
    .clone();
    assert!(matches!(fit, Pcurve::Fitted(_)), "a fit: {fit:?}");
    fit
}

/// A spline's projected image on a plane chart: its mapped net.
fn projected_on_plane() -> Pcurve<f64> {
    let carrier = Curve3::Nurbs(Arc::new(
        geom::NurbsCurve3::new(
            kv(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2),
            vec![
                Point3::new(0.1, -0.2, 0.0),
                Point3::new(0.7, 0.9, 0.0),
                Point3::new(1.3, 0.2, 0.0),
            ],
            vec![1.0, 0.6, 1.0],
        )
        .unwrap(),
    ));
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.05, 0.1, 0.0), Vec3::unit_z(), Vec3::unit_x()),
    };
    geom_brep::chart_pcurve(&carrier, &plane, Band::linear(Tol::witness()).unwrap()).unwrap()
}

/// Which kinds have a reflected locus at all: every one but a spiric
/// WALL image, whose two channels ride one `sense`
/// (`Pcurve::mirror_v`'s docs carry the derivation), and a fit, which
/// nothing maps (DL5.3): the door answers `None` for both.
fn reflects(p: &Pcurve<f64>) -> bool {
    !matches!(
        p,
        Pcurve::Spiric {
            image: SpiricImage::Wall { .. },
            ..
        } | Pcurve::Fitted(_)
    )
}

/// **The census is the enum's, not a hand-written list's.** One entry
/// per `Pcurve` variant at minimum, and the match below is exhaustive,
/// so a new variant is a compile error in this file — which is what
/// the hand-written `kinds()` above could not be on its own.
#[test]
fn every_variant_appears_in_the_kinds_census() {
    let mut seen = [false; 8];
    for (_, p, _, _) in kinds() {
        let slot = match p {
            Pcurve::Harmonic { .. } => 0,
            Pcurve::Fitted(_) => 1,
            Pcurve::General(_) => 2,
            Pcurve::IsoLine { .. } => 3,
            Pcurve::IsoArc { .. } => 4,
            Pcurve::Spiric { .. } => 5,
            Pcurve::FocalSection(_) => 6,
            Pcurve::Projected(_) => 7,
        };
        seen[slot] = true;
    }
    assert!(
        seen.iter().all(|b| *b),
        "the kinds() census is short a variant: {seen:?}"
    );
}

fn schedule(t0: f64, t1: f64) -> impl Iterator<Item = f64> {
    (0..9u32).map(move |i| t0 + (t1 - t0) * f64::from(i) / 8.0)
}

/// The mirrored image is the mirrored locus at the nine schedule
/// samples, bit for bit, in every kind — `u` untouched, `v` the exact
/// negation — the variant is kept, and `mirror_v ∘ mirror_v` is the
/// identity on the image's `Debug`.
#[test]
fn mirror_v_is_the_exact_reflection_and_a_bitwise_involution_in_every_kind() {
    for (name, p, t0, t1) in kinds() {
        let Some(m) = p.mirror_v() else {
            assert!(
                !reflects(&p),
                "{name}: the door refused an image that has a reflection"
            );
            continue;
        };
        assert!(
            reflects(&p),
            "{name}: the door answered for an image with no reflected locus"
        );
        assert_eq!(
            core::mem::discriminant(&m),
            core::mem::discriminant(&p),
            "{name}: the variant moved"
        );
        for (i, t) in schedule(t0, t1).enumerate() {
            let (a, b) = (p.eval(t), m.eval(t));
            assert_eq!(
                a.x.to_bits(),
                b.x.to_bits(),
                "{name}: u moved at sample {i}"
            );
            assert_eq!(
                (-a.y).to_bits(),
                b.y.to_bits(),
                "{name}: v is not the exact negation at sample {i} ({} vs {})",
                a.y,
                b.y
            );
        }
        assert_eq!(
            format!(
                "{:?}",
                m.mirror_v().expect("the reflection of a reflection")
            ),
            format!("{p:?}"),
            "{name}: involution"
        );
    }
}

/// **The one image with no reflection says so.** A spiric WALL image
/// rides one `sense` on both channels, so the chart reflection
/// `(u, v) ↦ (u, −v)` — `u` fixed, `v` negated — is unrepresentable,
/// and the door answers `None` rather than an image whose `v` channel
/// is wrong by the whole span. On EITHER torus: re-tagging the image
/// to the other torus would fit the reflected locus's signs and hold
/// on neither, so the mirror wall refuses exactly as the own one does.
///
/// The number this row exists for: the arm that silently kept `sense`
/// returned `v = −v0 + sense·t` where the reflection is
/// `−v0 − sense·t`, so `|v + v′|` reached the span's whole width while
/// `mirror_v ∘ mirror_v` still held — an involution-only row is blind
/// to it, which is why this row measures the locus.
#[test]
fn a_spiric_wall_image_has_no_reflection_and_the_door_says_so() {
    let mut walls = 0;
    let mut caps = 0;
    for (name, p, t0, t1) in kinds() {
        let Pcurve::Spiric { ref image, .. } = p else {
            continue;
        };
        match image {
            SpiricImage::Wall { .. } => {
                walls += 1;
                assert!(p.mirror_v().is_none(), "{name}: a wall has no reflection");
            }
            SpiricImage::Cap { .. } => {
                caps += 1;
                let m = p.mirror_v().expect("a cap image reflects");
                for (i, t) in schedule(t0, t1).enumerate() {
                    let (a, b) = (p.eval(t), m.eval(t));
                    assert_eq!(a.x.to_bits(), b.x.to_bits(), "{name}: u moved at {i}");
                    assert_eq!(
                        (-a.y).to_bits(),
                        b.y.to_bits(),
                        "{name}: v is not the exact negation at {i}"
                    );
                }
            }
        }
    }
    assert_eq!(
        (walls, caps),
        (2, 1),
        "both spiric images, and the wall on both tori, were exercised"
    );
}

/// The NURBS arms go through `NurbsCurve2::map_points`, and that door
/// produces the bits a re-validated rebuild through `NurbsCurve2::new`
/// with the original knots and weights produces: the two constructors
/// agree on a pointwise map of a validated net, which is what lets the
/// mirror be infallible.
#[test]
fn the_nurbs_arms_are_map_points_and_agree_with_a_re_validated_rebuild() {
    let mut seen = 0;
    for (name, p, _, _) in kinds() {
        // A fit maps nowhere (DL5.3); the stated net is the NURBS arm
        // `map_points` serves.
        let Pcurve::General(img) = &p else {
            continue;
        };
        seen += 1;
        let via_new = NurbsCurve2::new(
            img.knots_f64_interim().clone(),
            img.control()
                .iter()
                .map(|q| Point2::new(q.x, -q.y))
                .collect(),
            img.weights().to_vec(),
        )
        .unwrap_or_else(|e| panic!("{name}: the rebuild refused {e:?}"));
        let via_door = img.map_points(|q| Point2::new(q.x, -q.y));
        assert_eq!(
            format!("{via_new:?}"),
            format!("{via_door:?}"),
            "{name}: map_points differs from the re-validated rebuild"
        );
        let Some(Pcurve::General(m)) = p.mirror_v() else {
            panic!("{name}: the variant moved")
        };
        assert_eq!(format!("{:?}", *m), format!("{via_door:?}"), "{name}");
    }
    assert_eq!(seen, 1, "the stated NURBS kind was exercised");
}

/// `shift_branch` through the same door, in every kind: the first
/// channel of the locus moves by `k·period` at every schedule sample
/// (to rounding — a translated sum is not the sum translated bit for
/// bit), the second channel is untouched bit for bit, and the variant
/// is kept. The harmonic arm's rows in `pcurve_cache` and `sweep`'s
/// `m5_pr6_pcurves` pin its coefficients; this row is the other four.
#[test]
fn shift_branch_translates_u_and_leaves_v_bit_identical_in_every_kind() {
    let (k, period) = (2, Period::new(core::f64::consts::TAU));
    for (name, p, t0, t1) in kinds() {
        let Some(s) = p.shift_branch(k, period) else {
            assert!(
                matches!(p, Pcurve::Fitted(_)),
                "{name}: only a fit refuses the shift"
            );
            continue;
        };
        assert!(
            !matches!(p, Pcurve::Fitted(_)),
            "{name}: nothing maps a fit (DL5.3)"
        );
        assert_eq!(
            core::mem::discriminant(&s),
            core::mem::discriminant(&p),
            "{name}: the variant moved"
        );
        for (i, t) in schedule(t0, t1).enumerate() {
            let (a, b) = (p.eval(t), s.eval(t));
            assert!(
                (b.x - a.x - period.times(k)).abs() <= 1e-12,
                "{name}: u moved by {} at sample {i}, not {}",
                b.x - a.x,
                period.times(k)
            );
            assert_eq!(
                a.y.to_bits(),
                b.y.to_bits(),
                "{name}: v moved at sample {i}"
            );
        }
    }
}

/// A plane-chart case for the `EdgeCurve`-door row: `(name, image,
/// carrier, t0, t1)`.
type PlaneCase = (&'static str, Pcurve<f64>, Curve3<f64>, f64, f64);

fn plane(normal: Vec3<f64>) -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), normal, Vec3::unit_x()),
    }
}

/// A chart image on the plane `z = 0`, certified as an `EdgeCurve`
/// against `normal`'s plane through one keyed arena.
fn chart_edge(
    key: SurfaceKey,
    image: Pcurve<f64>,
    carrier: Curve3<f64>,
    t0: f64,
    t1: f64,
    n: Vec3<f64>,
) -> Result<EdgeCurve<f64>, CertifyError> {
    let band = Band::linear(Tol::witness()).unwrap();
    let (start, end) = (carrier.eval(t0), carrier.eval(t1));
    EdgeCurve::certify(
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart_image(key, image),
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: t0,
            param_end: t1,
        },
        start,
        end,
        |_| Ok(plane(n)),
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
        band,
        geom_brep::NurbsLane::certified(),
    )
}

/// At the `EdgeCurve` door: a chart image on a plane whose normal is
/// then negated (what `Body::revert` does). The image as stored
/// refuses as the stated image's miss on the reverted plane (each image
/// here has a non-zero `v` channel to get wrong); the
/// mirrored image certifies there with the certificate it carried
/// across, to the rounding of a bound over the span; the door is an
/// involution. Three of
/// the kinds a plane can carry — a harmonic circle, an iso line, a
/// general NURBS line — each with a non-zero `v` channel.
#[test]
fn mirrored_chart_images_recertify_on_the_reverted_plane_with_the_same_certificate() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut arena: SlotMap<SurfaceKey, Surface<f64>> = SlotMap::with_key();
    let key = arena.insert(plane(Vec3::unit_z()));
    let circle = Curve3::circle(
        Point3::new(0.3, 0.4, 0.0),
        Vec3::unit_z(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    );
    let cases: Vec<PlaneCase> = vec![
        (
            "Harmonic",
            // A conic's plane image is its heights along the chart's
            // axes, minted from the circle.
            geom_brep::chart_pcurve(&circle, &plane(Vec3::unit_z()), band)
                .expect("a circle's plane image"),
            circle.clone(),
            0.2,
            1.4,
        ),
        (
            "IsoLine",
            Pcurve::IsoLine {
                line: geom_brep::ChartLine::row(0.2),
                at0: 0.1,
                rate: 1.0,
            },
            Curve3::line(
                Point3::new(0.1, 0.2, 0.0),
                geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
            ),
            0.0,
            1.0,
        ),
        (
            "General",
            Pcurve::General(Arc::new(
                NurbsCurve2::new(
                    kv(vec![0.0, 0.0, 1.0, 1.0], 1),
                    vec![Point2::new(0.1, 0.2), Point2::new(0.7, 1.0)],
                    vec![1.0, 1.0],
                )
                .unwrap(),
            )),
            Curve3::line(
                Point3::new(0.1, 0.2, 0.0),
                geom::stated_direction(Vec3::new(0.6, 0.8, 0.0)),
            ),
            0.0,
            1.0,
        ),
    ];
    for (name, image, carrier, t0, t1) in cases {
        let fwd = chart_edge(key, image, carrier.clone(), t0, t1, Vec3::unit_z())
            .unwrap_or_else(|e| panic!("{name}: forward certification refused {e:?}"));
        let limb = fwd.certificate().limb_sup;
        // Each image states its carrier exactly, so what its bound over the
        // span leaves is rounding; a circle's is its own coefficients, and
        // leaves none.
        if name == "Harmonic" {
            assert_eq!(limb, 0.0, "{name}: an exact image's bound");
        } else {
            assert!(
                limb > 0.0 && limb <= 1e-13,
                "{name}: the image's envelope is recorded: {limb:e}"
            );
        }
        let (start, end) = (carrier.eval(t0), carrier.eval(t1));
        let rev = plane(-Vec3::unit_z());
        let stale = fwd.recertify(
            start,
            end,
            |_| Ok(rev.clone()),
            geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band,
            geom_brep::NurbsLane::certified(),
        );
        assert!(
            matches!(stale, Err(CertifyError::StatedImageMissed { .. })),
            "{name}: the stored image on the reverted plane: {stale:?}"
        );
        let mirrored = fwd
            .with_charts_v_mirrored(|_| true)
            .unwrap_or_else(|| panic!("{name}: a plane-chart image reflects"));
        let fresh = mirrored
            .recertify(
                start,
                end,
                |_| Ok(rev.clone()),
                geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                band,
                geom_brep::NurbsLane::certified(),
            )
            .unwrap_or_else(|e| panic!("{name}: mirrored refused on the reverted plane {e:?}"));
        // A sampled residual is the run's own number; a bound over the
        // span (a stated iso line or curve in UV on a plane) bounds the same
        // miss, its rounding read through the mirrored patch.
        let carried = mirrored.certificate();
        assert_eq!(fresh.samples, carried.samples, "{name}: one schedule");
        assert!(
            (fresh.limb_sup > 0.0) == (limb > 0.0) && (fresh.limb_sup - limb).abs() <= 1e-13,
            "{name}: the reverted plane's bound {:e} against {limb:e}",
            fresh.limb_sup
        );
        assert!(
            fresh.max_residual <= band.zero()
                && (fresh.max_residual - carried.max_residual).abs() <= 1e-13,
            "{name}: the travelling certificate is the fresh run's to rounding: \
             {fresh:?} against {carried:?}"
        );
        assert_eq!(
            format!(
                "{:?}",
                mirrored
                    .with_charts_v_mirrored(|_| true)
                    .expect("door involution")
            ),
            format!("{fwd:?}"),
            "{name}: door involution"
        );
    }
}

/// A description with no chart image is invariant under the door: the
/// intrinsic arms state nothing in chart coordinates, so the curve
/// comes back `Debug`-identical.
#[test]
fn a_description_without_a_chart_image_is_invariant_under_the_door() {
    let band = Band::linear(Tol::witness()).unwrap();
    let carrier = Curve3::line(
        Point3::new(0.1, 0.2, 0.0),
        geom::stated_direction(Vec3::new(0.6, 0.8, 0.0)),
    );
    let mut arena: SlotMap<SurfaceKey, Surface<f64>> = SlotMap::with_key();
    let a = arena.insert(plane(Vec3::unit_z()));
    let b = arena.insert(Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.1, 0.2, 0.0),
            Vec3::new(0.8, -0.6, 0.0),
            Vec3::unit_z(),
        ),
    });
    let (start, end) = (carrier.eval(0.0), carrier.eval(1.0));
    let edge = EdgeCurve::certify(
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(a, b),
                selector: geom_brep::CurveSelector::Witness(carrier.eval(0.5)),
            },
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: 0.0,
            param_end: 1.0,
        },
        start,
        end,
        |k| arena.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale),
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
        band,
        geom_brep::NurbsLane::certified(),
    )
    .expect("the line is the two planes' intersection");
    assert_eq!(
        format!(
            "{:?}",
            edge.with_charts_v_mirrored(|_| true)
                .expect("an intrinsic description has no chart image to refuse")
        ),
        format!("{edge:?}")
    );
}
