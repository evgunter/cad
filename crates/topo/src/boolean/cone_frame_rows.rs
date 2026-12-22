//! **The plane×cone germ frame** ([`pair_section_frame_at`]'s cone arm),
//! one row per outcome of the C5 table it reads
//! ([`geom_brep::plane_cone_section`]). The planes are the cone sector
//! spec's poses: B4's axis-normal slab faces and C1's tilted plane cut
//! ellipses or circles, X1's plane through the apex the generator pair,
//! and C2–C4's and B1's faces the open conics, whose NURBS arcs the
//! Boolean has no crossing layer for.
//!
//! The widening cone is REACH's frustum's carrier: the radius runs
//! `0.5 → 1` over `y ∈ [0, 1]`, so the apex is `(0, −1, 0)`, the axis
//! `+y` and `tan α = 1/2`. The full cone's radius runs `1 → 0` over the
//! same span: apex `(0, 1, 0)`, axis `−y`, `α = π/4`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::BooleanError;
use super::join::{
    FrameError, FrameExtent, frame_extent, frame_reading, frame_refusal, one_loop,
    pair_section_frame_at,
};
use crate::entity::FaceKey;
use geom_brep::OpenConic;
use geom_core::{Band, Point3, Tol, Vec3};

type Frame = Result<Option<geom::Line<f64>>, FrameError>;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn widening() -> geom::Surface<f64> {
    geom::Surface::Cone {
        frame: geom::Frame::new(
            Point3::new(0.0, -1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        half_angle: geom::HalfAngle::fixture(0.5_f64.atan()),
    }
}

fn full() -> geom::Surface<f64> {
    geom::Surface::Cone {
        frame: geom::Frame::new(
            Point3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        half_angle: geom::HalfAngle::fixture(core::f64::consts::FRAC_PI_4),
    }
}

fn plane(origin: [f64; 3], normal: Vec3<f64>) -> geom::Surface<f64> {
    let normal = normal.normalize();
    geom::Surface::Plane {
        frame: geom::Frame::new(Point3::new(origin[0], origin[1], origin[2]), normal, normal),
    }
}

/// A point on the widening wall, `y = 0.5` at azimuth 0: where the frame
/// reads a frustum face's boundary centre.
fn on_wall() -> Point3<f64> {
    Point3::new(0.75, 0.5, 0.0)
}

/// The widening frustum face's reach from [`on_wall`]: the far side of
/// its top rim.
fn wall_reach() -> f64 {
    (on_wall() - Point3::new(-1.0, 1.0, 0.0)).norm()
}

/// A cone face's reach as a length measured from `at`.
fn measured(at: Point3<f64>, lever: f64) -> geom_brep::Reach<f64> {
    geom_brep::Reach::fixture(at, lever)
}

/// The frame both ways round, levered at the frustum face's reach
/// ([`FrameExtent::Cone`]). The two readings must agree; the row reads
/// the first.
fn frame(p: &geom::Surface<f64>, cone: &geom::Surface<f64>, at: Point3<f64>) -> Frame {
    let read = |a, b| {
        one_loop(pair_section_frame_at(
            a,
            b,
            FrameExtent::Cone(measured(at, wall_reach())),
            band(),
        ))
    };
    let (first, other) = (read(p, cone), read(cone, p));
    assert_eq!(
        shape(&first),
        shape(&other),
        "the frame's member orders disagree on the outcome's shape"
    );
    first
}

/// An outcome's shape, for comparing readings: the frame's tuple, or the
/// refusal's variant and the predicate or conic it names.
fn shape(frame: &Frame) -> String {
    match frame {
        Ok(Some(axis)) => format!("frame {:?} {:?}", axis.origin, axis.dir),
        Ok(None) => "straight".into(),
        Err(FrameError::Escalated { diag: d, .. }) => format!("escalated {:?}", d.predicate),
        Err(FrameError::Desync(what)) => format!("desync {what}"),
        Err(FrameError::OpenConic { conic }) => format!("open conic {conic:?}"),
        Err(FrameError::NoArm) => "no arm".into(),
    }
}

/// The Dandelin construction for a plane `(q, n)` cutting the cone
/// `(A, â, α)` off its apex, as `PlaneConeSection::TiltedEllipse`'s docs
/// state it: centre `A − δ·n + (c·δ·s/K)·û`, with `c = â·n`,
/// `s = ‖â × n‖`, `δ = (A − q)·n`, `û = (â × n)/s × n` and
/// `K = (cos α·|c| − sin α·s)·(cos α·|c| + sin α·s)`.
fn dandelin_centre(cone: &geom::Surface<f64>, q: Point3<f64>, n: Vec3<f64>) -> Point3<f64> {
    let &geom::Surface::Cone {
        frame: carrier_frame,
        half_angle,
        ..
    } = cone
    else {
        panic!("a cone")
    };
    let (apex, axis) = (carrier_frame.origin(), carrier_frame.axis());
    let (axis, n) = (axis.normalize(), n.normalize());
    let (sin_a, cos_a) = half_angle.sin_cos();
    let (c, s_vec) = (axis.dot(n), axis.cross(n));
    let s = s_vec.norm();
    let k = (cos_a * c.abs() - sin_a * s) * (cos_a * c.abs() + sin_a * s);
    let delta = (apex - q).dot(n);
    let u_major = (s_vec / s).cross(n);
    apex - n * delta + u_major * (c * delta * s / k)
}

fn assert_conic_frame(got: &Frame, centre: Point3<f64>, normal: Vec3<f64>, what: &str) {
    let Ok(Some(geom::Line { origin: c, dir: a })) = got else {
        panic!("{what}: the conic's frame, got {}", shape(got));
    };
    assert!(
        (*c - centre).norm() < 1e-12,
        "{what}: the frame's centre {c:?} is the conic's {centre:?}"
    );
    assert!(
        a.get().normalize().cross(normal.normalize()).norm() < 1e-12,
        "{what}: the frame's axis {a:?} is the cutting plane's normal {normal:?}"
    );
}

/// **An ellipse or a circle is the conic's own frame.** B4's slab faces
/// `y = 0.3` and `y = 0.6` cut the widening cone in circles about the
/// axis, of radius `0.5 + 0.5·y`; C1's plane, tilted 10° off
/// axis-normal through `(0, 0.5, 0)`, in the ellipse whose centre is the
/// Dandelin construction's.
#[test]
fn an_ellipse_or_a_circle_is_the_conics_own_frame() {
    let cone = widening();
    for y in [0.3, 0.6] {
        let y_hat = Vec3::new(0.0, 1.0, 0.0);
        let got = frame(&plane([0.0, y, 0.0], y_hat), &cone, on_wall());
        assert_conic_frame(&got, Point3::new(0.0, y, 0.0), y_hat, "B4's slab face");
    }
    let tilt = 10_f64.to_radians();
    let n = Vec3::new(tilt.sin(), tilt.cos(), 0.0);
    let q = Point3::new(0.0, 0.5, 0.0);
    let got = frame(&plane([q.x, q.y, q.z], n), &cone, on_wall());
    assert_conic_frame(&got, dandelin_centre(&cone, q, n), n, "C1's tilted plane");
}

/// **A plane through the apex that dips into the cone is two
/// generators, proved straight.** X1's plane `x = 0` contains the full
/// cone's axis: `Ok(None)`, the straight-chord facing test.
#[test]
fn a_plane_through_the_apex_cuts_two_generators_and_is_straight() {
    let got = frame(
        &plane([0.0, 0.0, 0.0], Vec3::new(1.0, 0.0, 0.0)),
        &full(),
        Point3::new(0.5, 0.5, 0.0),
    );
    assert!(
        matches!(got, Ok(None)),
        "X1: the generator pair, got {}",
        shape(&got)
    );
}

/// **A parabola or a hyperbola refuses at the frame, naming the conic.**
/// C2's plane `x = 0.3` and B1's faces `z = 0.2` and `x = 0.6` run along
/// the axis; C4's runs 20° off it; each meets both nappes, a hyperbola.
/// C3's plane is parallel to a generator, a parabola. The plane along the
/// axis is read once more with its stored origin level with the apex,
/// where a lever read off that origin would be zero. The table serves
/// each as [`geom_brep::PlaneConeSection::OpenConic`], whose arcs the
/// Boolean has no crossing layer for: each refusal is
/// [`FrameError::OpenConic`] naming the table's conic, and the
/// Boolean's refusal is [`BooleanError::GermSectionOpenConic`]:
/// neither the missing-arm `NoArm` nor a desync.
#[test]
fn a_parabola_or_a_hyperbola_refuses_at_the_frame_naming_the_conic() {
    let cone = widening();
    let alpha = 0.5_f64.atan();
    let c4 = 20_f64.to_radians();
    let hyperbola = (OpenConic::Hyperbola, "a hyperbola", "a parabola");
    let parabola = (OpenConic::Parabola, "a parabola", "a hyperbola");
    let poses = [
        ("C2", [0.3, 0.5, 0.0], Vec3::new(1.0, 0.0, 0.0), hyperbola),
        (
            "C2, origin level with the apex",
            [0.3, -1.0, 0.0],
            Vec3::new(1.0, 0.0, 0.0),
            hyperbola,
        ),
        (
            "B1's z face",
            [0.0, 0.5, 0.2],
            Vec3::new(0.0, 0.0, 1.0),
            hyperbola,
        ),
        (
            "B1's x face",
            [0.6, 0.5, 0.0],
            Vec3::new(1.0, 0.0, 0.0),
            hyperbola,
        ),
        (
            "C4",
            [0.3, 0.5, 0.0],
            Vec3::new(c4.cos(), -c4.sin(), 0.0),
            hyperbola,
        ),
        (
            "C3",
            [0.5, 0.5, 0.0],
            Vec3::new(alpha.cos(), -alpha.sin(), 0.0),
            parabola,
        ),
    ];
    for (label, origin, n, (conic, named, other)) in poses {
        let p = plane(origin, n);
        let got = frame(&p, &cone, on_wall());
        let Err(FrameError::OpenConic { conic: got_conic }) = &got else {
            panic!("{label}: {named} refuses at the frame, got {}", shape(&got));
        };
        assert_eq!(*got_conic, conic, "{label}: the conic the refusal names");
        let refused = frame_refusal(
            got.err().unwrap(),
            (FaceKey::default(), &p),
            (FaceKey::default(), &cone),
        );
        assert!(
            matches!(
                refused,
                BooleanError::GermSectionOpenConic {
                    a_kind: geom::SurfaceKind::Plane,
                    b_kind: geom::SurfaceKind::Cone,
                    ..
                }
            ),
            "{label}: the Boolean's refusal names the conic, got {refused:?}"
        );
        let text = refused.render(geom_brep::recourse::Reading::Build);
        assert!(
            text.contains(named) && !text.contains(other),
            "{label}: the refusal's text names {named} and not {other}: {text}"
        );
    }
}

/// **A plane touching the cone at its apex is not a locus.** A plane
/// through the apex along a generator (`ApexTangentLine`) and the
/// axis-normal plane through it (`ApexPoint`) are touching
/// configurations the reduction should not have paired: the desync the
/// sphere arm's tangent point is.
#[test]
fn a_plane_touching_the_apex_is_the_desync() {
    let cone = widening();
    let alpha = 0.5_f64.atan();
    for (label, n) in [
        (
            "along a generator",
            Vec3::new(alpha.cos(), -alpha.sin(), 0.0),
        ),
        ("axis-normal", Vec3::new(0.0, 1.0, 0.0)),
    ] {
        let got = frame(&plane([0.0, -1.0, 0.0], n), &cone, on_wall());
        assert!(
            matches!(got, Err(FrameError::Desync(what)) if what.contains("not a locus")),
            "{label}: the touching desync, got {}",
            shape(&got)
        );
    }
}

/// **A plane within the band of a generator's direction escalates.**
/// C3's plane turned by `θ` about `z` has the conic-type margin
/// `D = −sin θ`, levered at the extent: an ellipse for `θ > 0`. Turned
/// so the levered margin sits between the band's thresholds, the frame
/// escalates `pn_conic_type` under each extent the dispatch reads; it is
/// never snapped to the ellipse, which it serves once the margin clears
/// the band.
#[test]
fn a_near_parabola_escalates_and_is_never_snapped_to_an_ellipse() {
    let cone = widening();
    let alpha = 0.5_f64.atan();
    let b = band();
    let at = on_wall();
    let lever = wall_reach();
    let turned = |margin: f64| {
        let theta = (margin / lever).asin();
        plane(
            [0.5, 0.5, 0.0],
            Vec3::new((alpha + theta).cos(), -(alpha + theta).sin(), 0.0),
        )
    };
    let read = |p: &geom::Surface<f64>| {
        one_loop(pair_section_frame_at(
            p,
            &cone,
            FrameExtent::Cone(measured(at, lever)),
            b,
        ))
    };
    let sliver = (b.zero() * b.escalate()).sqrt();
    let got = read(&turned(sliver));
    assert!(
        matches!(&got, Err(FrameError::Escalated { diag: d, .. }) if d.predicate == Some("pn_conic_type")),
        "in band, the conic type escalates, got {}",
        shape(&got)
    );
    let got = read(&turned(4.0 * b.escalate()));
    assert!(
        matches!(got, Ok(Some(_))),
        "past the band, the ellipse's frame, got {}",
        shape(&got)
    );
}

/// A cone `100 m` long to the frustum it bounds: apex `(0, −100, 0)`,
/// axis `+y`, `tan α = 1/100`, so its wall runs radius `1 → 1.01` over
/// `y ∈ [0, 1]`.
fn far_cone() -> geom::Surface<f64> {
    geom::Surface::Cone {
        frame: geom::Frame::new(
            Point3::new(0.0, -100.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        half_angle: geom::HalfAngle::fixture(0.01_f64.atan()),
    }
}

/// A face of [`far_cone`] whose outer loop is the generator `(1, 0, 0)`
/// to `(1.01, 1, 0)`: it reaches half that generator from its centre,
/// a hundred metres short of the apex.
fn far_generator_wall() -> (crate::Body<f64>, FaceKey) {
    let mut body = crate::Body::<f64>::new();
    let seed = body
        .mvfs(Point3::new(1.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
        .unwrap();
    body.set_face_surface(
        seed.face,
        crate::construction::FaceSurface::New {
            surface: far_cone(),
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    body.mev_line(
        crate::construction::MevSite::Lone {
            r#loop: seed.r#loop,
        },
        Point3::new(1.01, 1.0, 0.0),
        Tol::witness(),
    )
    .unwrap();
    (body, seed.face)
}

/// **A frustum far from its apex is levered at its own reach.** The plane
/// through `(0.5, 0.5, 0)` parallel to [`far_cone`]'s generator, turned
/// so the conic-type margin levered at the face's reach (half the
/// generator, about `0.5`) sits in the band, reads through the
/// production extent ([`frame_extent`]) in both member orders and
/// escalates `pn_conic_type`. Levered at the reading point's distance
/// from the apex (about `100.5`), or at ten times the reach, the same
/// margin clears the band and the frame serves an ellipse the face's
/// own extent cannot decide.
#[test]
fn a_frustum_far_from_its_apex_is_levered_at_its_own_reach() {
    let (body, face) = far_generator_wall();
    let cone = far_cone();
    let alpha = 0.01_f64.atan();
    let b = band();
    let cover = || crate::cover::face_cover(&body, face, b);
    let reading = |a: &geom::Surface<f64>, c: &geom::Surface<f64>| {
        let at = frame_reading(a, cover, cover).unwrap();
        let extent = frame_extent((a, &body, face), (c, &body, face), at, b).unwrap();
        (at, extent)
    };
    let probe = plane([0.5, 0.5, 0.0], Vec3::new(1.0, 0.0, 0.0));
    let (at, extent) = reading(&probe, &cone);
    let FrameExtent::Cone(geom_brep::Reach::Face { across, .. }) = extent else {
        panic!("a plane×cone pair is levered at the cone face's reach, got {extent:?}");
    };
    let reach = across.length();
    let half = (Point3::new(1.01, 1.0, 0.0) - Point3::new(1.0, 0.0, 0.0)).norm() / 2.0;
    assert!(
        (reach - half).abs() < 1e-12,
        "the face's reach from its centre {at:?} is half its generator, {half}: got {reach}"
    );
    let turned = |margin: f64| {
        let theta = (margin / reach).asin();
        plane(
            [0.5, 0.5, 0.0],
            Vec3::new((alpha + theta).cos(), -(alpha + theta).sin(), 0.0),
        )
    };
    let sliver = (b.zero() * b.escalate()).sqrt();
    for (margin, want) in [(sliver, "pn_conic_type"), (4.0 * b.escalate(), "served")] {
        let p = turned(margin);
        for (label, a, c) in [("plane, cone", &p, &cone), ("cone, plane", &cone, &p)] {
            let (_, extent) = reading(a, c);
            let got = one_loop(pair_section_frame_at(a, c, extent, b));
            let verdict = match &got {
                Ok(Some(_)) => "served",
                Err(FrameError::Escalated { diag: d, .. }) => d.predicate.unwrap_or("unnamed"),
                _ => "another outcome",
            };
            assert_eq!(
                verdict,
                want,
                "{label}, margin {margin:e} at the reach: got {}",
                shape(&got)
            );
        }
    }
}

/// **The pose decides circle against ellipse once.** A plane tilted
/// off axis-normal by `θ`, the tilt margin levered at the extent four
/// band-widths clear: the table's classifier reads a tilted ellipse,
/// whose semi-axes differ by `O(θ²)`, far inside the band, and the frame
/// is that ellipse's own (its centre, the cutting plane's normal). A
/// tilt in the band reads the same: the pose's row (`pn_axis_normal`,
/// `pc_rim_alignment`) is a lane choice, so in band takes the ellipse.
/// The cone is the widening frustum, levered at the face's reach; the
/// cylinder is a unit wall, its section the value's across a region of
/// its radius about the reading point.
#[test]
fn a_near_circular_tilt_is_the_ellipses_frame_in_band_too() {
    let b = band();
    let tilted = |margin: f64, lever: f64| {
        let theta = (margin / lever).asin();
        Vec3::new(theta.sin(), theta.cos(), 0.0)
    };
    let clear = 4.0 * b.escalate();
    let in_band = (b.zero() + b.escalate()) / 2.0;
    let cone = widening();
    let q = Point3::new(0.0, 0.5, 0.0);
    for (label, margin) in [("the cone", clear), ("the cone in band", in_band)] {
        let n = tilted(margin, wall_reach());
        let got = frame(&plane([q.x, q.y, q.z], n), &cone, on_wall());
        assert_conic_frame(&got, dandelin_centre(&cone, q, n), n, label);
    }
    let wall = geom::Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let region = geom_brep::ExtentBall::fixture(Point3::new(1.0, 0.5, 0.0), 1.0);
    for margin in [clear, in_band] {
        let n = tilted(margin, 1.0);
        let p = plane([q.x, q.y, q.z], n);
        for (label, x, y) in [("plane, wall", &p, &wall), ("wall, plane", &wall, &p)] {
            let label = format!("{label}, tilt margin {margin:e}");
            let read = geom_brep::pair_section(x, y, Some(region), None::<geom_core::NoLane>, b);
            let got = match read {
                Ok(geom_brep::SectionRead::Built(section)) => match section.counted() {
                    Some([c]) => match &c.carrier {
                        geom_brep::ClassCarrier::Closed(e @ geom::Curve3::Ellipse(_)) => {
                            Ok(e.frame().map(|f| f.axis_line()))
                        }
                        other => panic!("{label}: the loop's carrier is {other:?}"),
                    },
                    other => panic!("{label}: the section lists {other:?}"),
                },
                other => panic!("{label}: {other:?}"),
            };
            assert_conic_frame(&got, q, n, &label);
        }
    }
}

/// **A frame handed another pair's extent is a desync.** Only a cone
/// face's reach levers a plane×cone frame, and a cone face's reach levers
/// no cylinder pair: each mismatch refuses loudly rather than levering at
/// a measure of the wrong face.
#[test]
fn a_frame_handed_another_pairs_extent_is_a_desync() {
    let b = band();
    let cone = widening();
    let p = plane([0.0, 0.3, 0.0], Vec3::new(0.0, 1.0, 0.0));
    let got = one_loop(pair_section_frame_at(&p, &cone, FrameExtent::Radii, b));
    assert!(
        matches!(got, Err(FrameError::Desync(_))),
        "plane×cone under its radii: got {}",
        shape(&got)
    );
    let wall = geom::Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let other = geom::Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ),
        radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
    };
    for (label, a, c) in [("plane, wall", &p, &wall), ("wall, wall", &wall, &other)] {
        let got = one_loop(pair_section_frame_at(
            a,
            c,
            FrameExtent::Cone(measured(Point3::new(1.0, 0.3, 0.0), 1.0)),
            b,
        ));
        assert!(
            matches!(got, Err(FrameError::Desync(_))),
            "{label} under a cone face's reach: got {}",
            shape(&got)
        );
    }
}

/// **Two declared-equal walls whose axes meet at a sliver of an angle
/// are the bisector ellipses' two loops.** Unit walls about `y` and
/// about `y` turned by `φ` about `z` through the origin, `φ` four
/// band-widths clear of parallel at their radius: the table reads the
/// axes as meeting and constructs the bisector ellipses, the one across
/// both axes with semi-axes `1/cos(φ/2)` and `1`, an `O(φ²)` difference
/// far inside the band. Both loops turn about the axes' meeting point,
/// each about its own bisector plane's normal. At a `φ` in the band the
/// pose's own row escalates (`cc_axes_parallel`). Read on the section
/// value's pose across a region of the walls' radius
/// (`geom_brep::CylinderCylinderPose::bisector_planes`).
#[test]
#[allow(clippy::expect_used)]
fn declared_equal_walls_meeting_at_a_sliver_are_the_bisector_loops() {
    let b = band();
    let wall = |phi: f64| geom::Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(-phi.sin(), phi.cos(), 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let phi = (4.0 * b.escalate()).asin();
    let (a, c) = (wall(0.0), wall(phi));
    // `â₁ ± â₂` in closed form: `a₁ − a₂` would read its `y` off
    // `1 − cos φ`, to `u/φ²`.
    let (sh, ch) = (phi / 2.0).sin_cos();
    let (across, along) = (Vec3::new(-sh, ch, 0.0), Vec3::new(ch, sh, 0.0));
    // The operation's region for two such walls two long about the
    // origin: the ball about their boxes' overlap, `[−1, 1]³`, radius
    // `√3`, which levers the tilt by `√3` (four band-widths at the radius
    // read about seven across it, still definite; the in-band tilt below
    // reads `0.95·escalate`, still in band).
    let region = geom_brep::Reach::Ball(geom_brep::ExtentBall::of_box(
        Point3::new(-1.0, -1.0, -1.0),
        Point3::new(1.0, 1.0, 1.0),
    ));
    let pose = |x: &geom::Surface<f64>, y: &geom::Surface<f64>| {
        geom_brep::CylinderCylinderPose::decide(x, y, &region, b).expect("two cylinders")
    };
    for (label, x, y) in [("a, b", &a, &c), ("b, a", &c, &a)] {
        let (center, normals) = pose(x, y)
            .unwrap_or_else(|e| panic!("{label}: a decided pose, got {e:?}"))
            .bisector_planes()
            .unwrap_or_else(|| panic!("{label}: the bisector pose"));
        assert!(
            (center - Point3::origin()).norm() < 1e-15,
            "{label}: centre {center:?}"
        );
        assert!(
            normals.iter().any(|m| m.cross(across).norm() < 1e-12)
                && normals.iter().any(|m| m.cross(along).norm() < 1e-12),
            "{label}: the bisector planes' normals, got {normals:?}"
        );
    }
    let c = wall(((b.zero() + b.escalate()) / 2.0).asin());
    for (label, x, y) in [("a, b", &a, &c), ("b, a", &c, &a)] {
        let got = pose(x, y);
        assert!(
            matches!(&got, Err(geom_brep::SectionError::Escalated(d)) if d.predicate == Some("cc_axes_parallel")),
            "{label} in band: got {:?}",
            got.map(|p| p.stance())
        );
    }
}

/// **The frame's cone face window holds the face.** [`frame_extent`] on
/// patches `u ∈ [0, u1] × z ∈ [z0, z1]` of the cone of half-angle `1/2`
/// about `z` from the origin (`boxes::tests::cone_wall`), read from a
/// corner in both member orders: its [`FrameExtent::Cone`] window is
/// `[z0, z1]` to rounding at every span, since each patch's loop closes
/// in the chart and leaves the apex out. A window that misses any of the face lets the frame
/// serve a line pair over points nearer the apex than it reads.
#[test]
fn the_frames_cone_window_holds_its_face() {
    let b = band();
    let cone = geom::Surface::Cone {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        half_angle: geom::HalfAngle::fixture(0.5),
    };
    let p = plane([0.0, 0.0, 0.6], Vec3::new(1.0, 0.0, 0.0));
    for (u1, (z0, z1)) in [(1.0, (0.5, 1.0)), (1.0, (0.01, 2.0)), (5.0, (0.25, 0.75))] {
        let (body, face) = crate::boxes::tests::cone_wall(0.5, 0.0, u1, z0, z1);
        let at = body.vertex_points().next().map(|(_, q)| q).unwrap();
        for (label, a, c) in [("plane, cone", &p, &cone), ("cone, plane", &cone, &p)] {
            let label = format!("u ∈ [0, {u1}], z ∈ [{z0}, {z1}], {label}");
            let extent = frame_extent((a, &body, face), (c, &body, face), at, b).unwrap();
            let FrameExtent::Cone(reach) = extent else {
                panic!("{label}: a plane×cone pair reads the cone face, got {extent:?}");
            };
            let (lo, hi) = reach.range_along(Point3::origin(), Vec3::new(0.0, 0.0, 1.0));
            assert!(
                lo <= z0 + 1e-12 && hi >= z1 - 1e-12,
                "{label}: the window [{lo}, {hi}] misses some of the face"
            );
            assert!(
                lo >= z0 - 1e-12 && hi <= z1 + 1e-12,
                "{label}: the window [{lo}, {hi}] reaches past the face"
            );
        }
    }
}

/// **A germ on the apex line pair rides the line its site lies on, or
/// at the apex the line it runs along** ([`super::join::line_of`]): the
/// widening cone against the plane `x = 0` through its apex, whose
/// section ([`super::join::pk_section`]) is the lines along
/// `(0, 2, ±1)`, in the order the table returns them. A site on either
/// nappe, and a direction either way along a line, names that line;
/// flipping the plane's normal swaps the order.
#[test]
fn a_germ_on_the_apex_line_pair_rides_its_own_line() {
    use super::join::{PkSection, line_of, pk_section};
    use geom_brep::SectionPick;
    let cone = widening();
    let apex = Point3::new(0.0, -1.0, 0.0);
    let reach = measured(on_wall(), wall_reach());
    let lines = |normal: Vec3<f64>| match pk_section(
        &plane([0.0, -1.0, 0.0], normal),
        &cone,
        &reach,
        band(),
    ) {
        Ok(PkSection::Lines(lines)) => lines,
        _ => panic!("normal {normal:?}: the plane through the apex cuts the line pair"),
    };
    let (plus, minus) = (
        lines(Vec3::new(1.0, 0.0, 0.0)),
        lines(Vec3::new(-1.0, 0.0, 0.0)),
    );
    let unit = |d: Vec3<f64>| d / d.norm();
    for k in 0..2 {
        let d = unit(plus.dirs[k].get());
        assert!(
            (d.x.abs() < 1e-12) && ((d.y / d.z).abs() - 2.0).abs() < 1e-12,
            "line {k}: along (0, 2, ±1), not {d:?}"
        );
        assert!(
            unit(minus.dirs[1 - k].get()).cross(d).norm() < 1e-12,
            "line {k}: the flipped normal reads it as line {}",
            1 - k
        );
    }
    let read = |site, dir| line_of(&plus, (site, dir), band());
    for k in 0..2 {
        let d = unit(plus.dirs[k].get());
        for (what, site, dir) in [
            ("a site up the line", apex + d * 0.4, -d),
            ("a site on the far nappe", apex - d * 0.3, d),
            ("at the apex, along it", apex, d),
            ("at the apex, back down it", apex, -d),
        ] {
            assert_eq!(
                read(site, dir).unwrap(),
                SectionPick::Line(k),
                "line {k}: {what}"
            );
        }
    }
    assert!(
        matches!(
            read(apex + Vec3::new(0.0, 0.5, 0.0), Vec3::new(0.0, 1.0, 0.0)),
            Err(BooleanError::JoinDesync { .. })
        ),
        "a site on neither line is a desync"
    );
    assert!(
        matches!(
            read(apex, Vec3::new(0.0, 1.0, 0.0)),
            Err(BooleanError::JoinDesync { .. })
        ),
        "a germ at the apex along neither line is a desync"
    );
}

/// **A plane×cone section that is no line pair is one loop**: the
/// axis-normal plane's circle and the tilted plane's ellipse.
#[test]
fn a_plane_off_the_apex_reads_one_loop() {
    use super::join::{PkSection, pk_section};
    let reach = measured(on_wall(), wall_reach());
    for (what, normal) in [
        ("the axis-normal circle", Vec3::new(0.0, 1.0, 0.0)),
        ("the tilted ellipse", Vec3::new(0.2, 1.0, 0.0)),
    ] {
        let p = plane([0.0, 0.5, 0.0], normal);
        assert!(
            matches!(
                pk_section(&p, &widening(), &reach, band()),
                Ok(PkSection::Loop(..))
            ),
            "{what} is one loop"
        );
    }
}

/// The cone wall about `z` with its apex at the origin (its lamina twin,
/// which the fixture leaves pending, put on the cone
/// too, so the body moves) and the brick whose face `x = 0` holds the
/// apex: its section the lines along `(0, ±1, 1)`.
fn apex_pair() -> (crate::body::Body<f64>, crate::body::Body<f64>) {
    let tol = Tol::witness();
    let (mut wall, face) =
        crate::boxes::tests::cone_wall(core::f64::consts::FRAC_PI_4, 0.3, 2.8, 0.1, 2.0);
    let carrier = wall.proven_face(face).surface().unwrap().clone();
    let twin = wall.faces().map(|(k, _)| k).find(|&k| k != face).unwrap();
    wall.lifting_rechart_refusals_for_tests(|b| {
        b.set_face_surfaces_describing(
            vec![crate::construction::Rechart::new(
                carrier,
                twin,
                geom_brep::FaceSense::ALONG,
            )],
            &[],
            tol,
        )
    })
    .unwrap();
    let brick: crate::body::Body<f64> =
        crate::test_support_fixtures::brick((0.0, 1.0), (-3.0, 3.0), (-3.0, 3.0), tol);
    (wall, brick)
}

/// The cone face of `cone_body` and the face of `plane_body` on the
/// plane through the origin square to `x`.
fn apex_pair_faces(
    cone_body: &crate::body::Body<f64>,
    plane_body: &crate::body::Body<f64>,
    x: Vec3<f64>,
) -> (FaceKey, FaceKey) {
    let face_of = |body: &crate::body::Body<f64>, keep: &dyn Fn(&geom::Surface<f64>) -> bool| {
        body.faces()
            .map(|(k, _)| k)
            .find(|&k| keep(body.proven_face(k).surface().unwrap()))
            .unwrap()
    };
    let cone = face_of(cone_body, &|s| matches!(s, geom::Surface::Cone { .. }));
    let plane = face_of(plane_body, &|s| {
        matches!(s, geom::Surface::Plane { frame, .. }
            if frame.axis().cross(x).norm() < 1e-9 && (frame.origin() - Point3::origin()).dot(x).abs() < 1e-9)
    });
    (cone, plane)
}

/// **Every germ of a plane×cone pair through the apex names its line by
/// the pair's one reading** ([`super::join::germ_branch`]): a cone wall
/// about `z` with its apex at the origin against a brick whose face
/// `x = 0` holds the apex, its section the lines along `(0, ±1, 1)`.
/// The glue door holds the pair's line pair; sites on one line, on
/// either nappe, and germs at the apex running along it name one index,
/// the other line the other. So it reads with the operands swapped,
/// with the cone's axis reversed, and with both bodies turned.
#[test]
fn germs_through_a_cone_apex_name_their_lines_by_one_reading() {
    use super::Locus;
    use super::join::PkSection;
    use crate::body::Body;
    use geom_brep::SectionPick;
    use geom_core::{Affine3, RigidMotion};
    let tol = Tol::witness();
    let turned = |body: &Body<f64>, m: &RigidMotion<f64>| crate::transform_rigid(body, m).unwrap();
    let identity = geom_core::test_support::rigid(&Affine3::identity(), tol);
    let flip = geom_core::test_support::rigid(
        &Affine3::rotation_about_axis(
            Point3::origin(),
            Vec3::new(1.0, 0.0, 0.0),
            core::f64::consts::PI,
        ),
        tol,
    );
    let turn = geom_core::test_support::rigid(
        &Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.3, -0.5, 0.8).normalize(), 0.9),
        tol,
    );
    let (wall, brick) = apex_pair();
    for (pose, axis_flip, frame) in [
        ("as built", &identity, &identity),
        ("axis reversed", &flip, &identity),
        ("turned", &identity, &turn),
        ("axis reversed, turned", &flip, &turn),
    ] {
        let cone_body = turned(&turned(&wall, axis_flip), frame);
        let plane_body = turned(&brick, frame);
        let x = frame.transform_vec(Vec3::new(1.0, 0.0, 0.0));
        let (cone, plane) = apex_pair_faces(&cone_body, &plane_body, x);
        let at = |p: Point3<f64>| frame.transform_point(p);
        let along = |v: Vec3<f64>| frame.transform_vec(v);
        let (l0, l1) = (Vec3::new(0.0, 1.0, 1.0), Vec3::new(0.0, -1.0, 1.0));
        for swapped in [false, true] {
            let what = format!("{pose}, swapped {swapped}");
            let ((a, fa), (b, fb)) = if swapped {
                ((&plane_body, plane), (&cone_body, cone))
            } else {
                ((&cone_body, cone), (&plane_body, plane))
            };
            let (table, _) = super::glue::section_door(a, b, &super::Glue::none(), None, band())
                .expect("the glue door reads the pair");
            assert!(
                matches!(
                    table.plane_cone((a, fa), (b, fb)),
                    Some(Ok(PkSection::Lines(_)))
                ),
                "{what}: the glue door holds the pair's line pair"
            );
            let read = |site: Point3<f64>, dir: Vec3<f64>| {
                super::join::germ_branch(
                    &table,
                    (a, fa),
                    (b, fb),
                    (Locus::InFace(fa), Locus::InFace(fb)),
                    (at(site), along(dir)),
                    band(),
                )
                .unwrap()
            };
            let first = read(Point3::origin() + l0 * 0.6, -l0);
            let SectionPick::Line(k) = first else {
                panic!("{what}: a germ on the line pair rides a line, not {first:?}");
            };
            for (germ, site, dir, want) in [
                ("up its line, outward", l0 * 1.5, l0, k),
                ("on its far nappe", l0 * -0.4, l0, k),
                ("at the apex, along it", Vec3::zero(), l0, k),
                ("at the apex, back down it", Vec3::zero(), -l0, k),
                ("on the other line", l1 * 0.8, -l1, 1 - k),
                ("at the apex, along the other", Vec3::zero(), l1, 1 - k),
            ] {
                assert_eq!(
                    read(Point3::origin() + site, dir),
                    SectionPick::Line(want),
                    "{what}: {germ}"
                );
            }
        }
    }
}

/// **The mint takes the pair's held reading, not a reading of its own**
/// ([`super::join::germ_branch`]): on the cone apex pair, a table holding
/// the line pair with its lines swapped names each germ the other
/// index; one holding a loop mints no line, and a pierce germ at the apex
/// whose branch names no line is refused as the disagreement it is
/// (`vtxfac::apex_germ_on_a_line`). Each reading here differs from what
/// the faces would read for themselves, so a mint that read the pair
/// again would fail the row.
#[test]
fn the_mint_takes_the_pairs_held_reading() {
    use super::Locus;
    use super::join::PkSection;
    use super::section_table::{ApexLines, SectionTable};
    use geom_brep::SectionPick;
    let (wall, brick) = apex_pair();
    let (cone, plane) = apex_pair_faces(&wall, &brick, Vec3::new(1.0, 0.0, 0.0));
    let (a, b) = ((&wall, cone), (&brick, plane));
    let loci = (Locus::InFace(cone), Locus::InFace(plane));
    let (door, _) = super::glue::section_door(a.0, b.0, &super::Glue::none(), None, band())
        .expect("the glue door reads the pair");
    let Some(Ok(PkSection::Lines(lines))) = door.plane_cone(a, b).cloned() else {
        panic!("the glue door holds the line pair");
    };
    let mint = |table: &SectionTable<f64>, d: Vec3<f64>| {
        super::join::germ_branch(table, a, b, loci, (Point3::origin() + d * 0.6, -d), band())
    };
    let swapped = SectionTable::holding_plane_cone(
        a,
        b,
        Ok(PkSection::Lines(ApexLines {
            dirs: [lines.dirs[1], lines.dirs[0]],
            ..lines
        })),
    );
    for k in 0..2 {
        let d = lines.dirs[k];
        assert_eq!(
            mint(&door, d.get()).unwrap(),
            SectionPick::Line(k),
            "line {k}: the door's reading"
        );
        assert_eq!(
            mint(&swapped, d.get()).unwrap(),
            SectionPick::Line(1 - k),
            "line {k}: a held reading with its lines swapped"
        );
    }
    let looped = SectionTable::holding_plane_cone(
        a,
        b,
        Ok(PkSection::Loop(geom::Line {
            origin: Point3::new(0.0, 0.0, 1.0),
            dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
        })),
    );
    let at_apex = super::join::germ_branch(
        &looped,
        a,
        b,
        loci,
        (Point3::origin(), lines.dirs[0].get()),
        band(),
    )
    .unwrap();
    assert_eq!(at_apex, SectionPick::Only, "a held loop mints no line");
    assert!(
        matches!(
            super::vtxfac::apex_germ_on_a_line(loci, at_apex),
            Err(BooleanError::JoinDesync { .. })
        ),
        "a pierce germ along a ruling the held reading reads as a loop is a desync"
    );
}

/// **A plane×cone surface pair's reach is read from inside its faces.**
/// The glue door's reach ([`super::join::surface_pair_reach`]) of
/// [`far_generator_wall`], its face its own window, is measured from a
/// point of the face's region: its farthest distance from there is no
/// more than the generator it holds, about 1 m, and no less than half
/// it, where the apex a hundred metres off, or a carrier's stored
/// origin, would read about a hundred.
#[test]
fn a_cone_surface_pairs_reach_is_read_from_inside_its_faces() {
    let (body, face) = far_generator_wall();
    let reach =
        super::join::surface_pair_reach((&body, &body), &[(face, face)], &far_cone(), band())
            .unwrap();
    // A face reach's lever is its measure from its own `at`, whatever
    // pivot it is asked from.
    let across = reach.lever_from(Point3::new(1.0, 0.0, 0.0)).length();
    assert!(
        (0.5..=1.01).contains(&across),
        "the surface pair's reach reads its faces from inside them, got {across}"
    );
}
