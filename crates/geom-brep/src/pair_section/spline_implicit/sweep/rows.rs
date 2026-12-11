//! **The regularity sweep's rows**: the probe's pairs it proves
//! loop-free, which the guard clears with no whole reading, and the
//! poses it declines, which fall to C3's whole reading. Every row names
//! the mutant that turns it red; each runs at the run's ε (the suite
//! runs 1e-9, 1e-6 and 1e-12).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, Vec3};

use super::{Declined, Sweep};
use crate::pair_section::{ChartReach, Components, SectionRead, SsiLane, pair_section};
use crate::ssi::{ChartAxis, ChartCorner, ChartEnd, ChartSide};

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the run's tolerance forms a band")
}

fn pt(x: f64, y: f64, z: f64) -> Point3<f64> {
    Point3::new(x, y, z)
}

/// The plane through `origin` square to `normal`.
fn plane(origin: Point3<f64>, normal: Vec3<f64>) -> Surface<f64> {
    let n = normal * (1.0 / normal.norm());
    let pick = if n.x.abs() < 0.9 {
        Vec3::unit_x()
    } else {
        Vec3::unit_y()
    };
    let u = pick - n * pick.dot(n);
    Surface::Plane {
        frame: geom::Frame::new(origin, n, u * (1.0 / u.norm())),
    }
}

fn level(h: f64) -> Surface<f64> {
    plane(pt(0.5, 0.5, h), Vec3::unit_z())
}

fn wall(n: NurbsSurface<f64>) -> Surface<f64> {
    Surface::Nurbs(std::sync::Arc::new(n))
}

/// A wall over `[0, 1]²`, of degree one less than its rows in `u` and
/// ruled in `v` from the `bottom` row (`v = 0`) to the `top`.
fn ruled(bottom: &[Point3<f64>], top: &[Point3<f64>]) -> Surface<f64> {
    let p = bottom.len() - 1;
    let mut ku = vec![0.0; p + 1];
    ku.extend(vec![1.0; p + 1]);
    let ku = KnotVector::clamped(ku, p).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control: Vec<_> = bottom.iter().zip(top).flat_map(|(b, t)| [*b, *t]).collect();
    let count = control.len();
    wall(NurbsSurface::new(ku, kv, control, vec![1.0; count]).unwrap())
}

/// The planar wall in `y = 0` whose bottom side is the quadratic with
/// heights `z` at its three controls, its top side at `z = 1`.
fn bowed(z: [f64; 3]) -> Surface<f64> {
    ruled(
        &[pt(0.0, 0.0, z[0]), pt(0.5, 0.0, z[1]), pt(1.0, 0.0, z[2])],
        &[pt(0.0, 0.0, 1.0), pt(0.5, 0.0, 1.0), pt(1.0, 0.0, 1.0)],
    )
}

/// The S-shaped wall of the probe, `s` metres across about `o`: a cubic
/// side inflected twice, ruled upward; `twisted` mirrors its top row's
/// S and tilts its rows.
fn inflected(o: Point3<f64>, s: f64, twisted: bool) -> Surface<f64> {
    let at = |x: f64, y: f64, z: f64| pt(o.x + s * x, o.y + s * y, o.z + s * z);
    let (lift, flip) = if twisted { (0.1, -1.0) } else { (0.0, 1.0) };
    ruled(
        &[
            at(0.0, 0.0, 0.0),
            at(0.33, 0.6, lift),
            at(0.66, -0.6, -lift),
            at(1.0, 0.0, 0.0),
        ],
        &[
            at(0.0, 0.0, 1.0),
            at(0.33, 0.6 * flip, 1.0 - lift),
            at(0.66, -0.6 * flip, 1.0 + lift),
            at(1.0, 0.0, 1.0),
        ],
    )
}

/// A biquadratic over `[0, 1]²` whose height is `z(i, j)` at control
/// point `(i, j)`.
fn net(z: &dyn Fn(usize, usize) -> f64) -> Surface<f64> {
    net_over((0.0, 1.0), z)
}

/// A biquadratic over `[0, 1] × [y0, y0 + sy]`, its height `z(i, j)` at
/// control point `(i, j)`.
fn net_over((y0, sy): (f64, f64), z: &dyn Fn(usize, usize) -> f64) -> Surface<f64> {
    let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control = (0..9)
        .map(|n| {
            let (i, j) = (n / 3, n % 3);
            #[allow(clippy::cast_precision_loss)]
            pt(0.5 * i as f64, y0 + 0.5 * sy * j as f64, z(i, j))
        })
        .collect();
    wall(NurbsSurface::new(k.clone(), k, control, vec![1.0; 9]).unwrap())
}

/// The dome `z = −(x − ½)² − (y − ½)²`, its top `z = 0` at the centre.
fn dome() -> Surface<f64> {
    let g = [-0.25, 0.25, -0.25];
    net(&|i, j| g[i] + g[j])
}

/// A dome over `[0, 1]²` whose top stands off the rectangle's middle,
/// near `(0.3, 0.3)`: its height `z(x) + z(y)` with `z` the quadratic
/// through `(0, −0.2)`, `(½, 0.2)`, `(1, −0.6)`.
fn skewed_dome() -> Surface<f64> {
    let g = [-0.2, 0.2, -0.6];
    net(&|i, j| g[i] + g[j])
}

/// The sweep of the pair's wall against its plane.
fn swept(p: &Surface<f64>, w: &Surface<f64>) -> Sweep {
    super::swept(p, w, band())
}

/// What a pair's classification answers, read coarsely.
#[derive(Clone, Debug, PartialEq)]
enum Got {
    /// `Reaching`, with the wall's sides.
    Reaching(ChartReach),
    /// No component.
    Apart,
    /// Refused by name.
    Pinched(&'static str),
    /// The wall decided on the plane.
    Coincident,
    /// The hull's height in band.
    Escalated,
    /// The lane cannot read the pose at this ε.
    Unreadable,
    /// Anything else.
    Other(String),
}

/// The pair's classification through the march door, read coarsely, the
/// wall's sides in either order.
fn got(p: &Surface<f64>, w: &Surface<f64>) -> Got {
    use crate::intersect::SectionError;
    match pair_section(p, w, None, Some(SsiLane::marched()), band()) {
        Ok(SectionRead::Built(s)) => match s.components() {
            Components::Reaching(reached) => {
                let [a, b] = reached.rims();
                Got::Reaching(a.or(b))
            }
            Components::Counted(c) if c.is_empty() => Got::Apart,
            other => Got::Other(format!("{other:?}")),
        },
        Err(SectionError::Pinched { predicate }) => Got::Pinched(predicate),
        Err(SectionError::CoincidentSurfaces) => Got::Coincident,
        Err(SectionError::Escalated(_)) => Got::Escalated,
        Err(SectionError::Unaccounted { cause })
            if cause.contains("can settle a state no finer") =>
        {
            Got::Unreadable
        }
        other => Got::Other(format!("{other:?}")),
    }
}

fn side(fixed: ChartAxis, end: ChartEnd) -> ChartReach {
    ChartReach::side(ChartSide { fixed, end })
}

/// What a probe pair's classification is, in the stages' order.
#[derive(Clone, Debug)]
enum Want {
    /// Proved loop-free by the sweep.
    Reaching,
    /// No component.
    Apart,
    /// A side grazing the plane, refused by the boundary pass by name.
    Graze,
    /// A side lying in the plane, the wall rising off it to the height
    /// `s` at its far side: on the plane where `s` is within the zero
    /// band, in band where it is short of the escalation, and otherwise
    /// a `Side` region the sweep proves loop-free.
    Rising(f64),
    /// A plane through the wall's `(u, v)`-low corner alone, the wall
    /// leaving it inward to one side of the plane: a `Corner` region
    /// there.
    Corner,
    /// A wall 1 km out: refused where the lane cannot settle a state well
    /// inside the band there ([`lane_unreadable_at_1_km`]), and otherwise
    /// as the inner answer.
    Far(Box<Want>),
}

/// The probe's synthetic pairs, named, with what each must answer.
fn probe_pairs() -> Vec<(String, Surface<f64>, Surface<f64>, Want)> {
    let eps = band().zero();
    let mut pairs: Vec<(String, Surface<f64>, Surface<f64>, Want)> = vec![
        (
            "exterior graze".into(),
            level(0.0),
            bowed([0.1, -0.1, 0.1]),
            Want::Graze,
        ),
        (
            "interior graze".into(),
            level(0.0),
            bowed([-0.1, 0.1, -0.1]),
            Want::Graze,
        ),
    ];
    for d in [100.0 * eps, -100.0 * eps, 1e-3] {
        for (what, z) in [
            ("exterior", [0.1, -0.1, 0.1]),
            ("interior", [-0.1, 0.1, -0.1]),
        ] {
            // Below the exterior wall's lowest point the plane meets
            // nothing.
            let want = if what == "exterior" && d < 0.0 {
                Want::Apart
            } else {
                Want::Reaching
            };
            pairs.push((
                format!("{what} near-graze at {d:e}"),
                level(d),
                bowed(z),
                want,
            ));
        }
    }
    // The probe's angles, its 10⁻⁶ and 10⁻⁸ rad moved to 5·10⁻⁷ and
    // 3·10⁻⁸: a 1 m wall rising 10⁻⁶ m sits on the zero band at ε 1e-6,
    // and one rising 10⁻⁸ m on the escalation at ε 1e-9 (ten bands), so
    // neither decides one way at those ε. Besides them, a wall rising a
    // tenth of the zero band (on the plane at every ε) and one rising
    // between the band's two thresholds (in band at every ε).
    let b = band();
    let within = (0.1 * b.zero()).asin();
    let between = (b.zero() * b.escalate()).sqrt().asin();
    for th in [
        std::f64::consts::FRAC_PI_2,
        0.3,
        1e-3,
        5e-7,
        3e-8,
        within,
        between,
    ] {
        let (s, c) = th.sin_cos();
        pairs.push((
            format!("a side in the plane, the wall at {th:e} rad"),
            level(0.0),
            ruled(
                &[pt(0.0, 0.0, 0.0), pt(1.0, 0.0, 0.0)],
                &[pt(0.0, c, s), pt(1.0, c, s)],
            ),
            Want::Rising(s),
        ));
    }
    pairs.push((
        "a bowed side lying in the plane".into(),
        level(0.0),
        ruled(
            &[pt(0.0, 0.0, 0.0), pt(0.5, 0.3, 0.0), pt(1.0, 0.0, 0.0)],
            &[pt(0.0, 0.0, 1.0), pt(0.5, 0.3, 1.0), pt(1.0, 0.0, 1.0)],
        ),
        Want::Reaching,
    ));
    // A plane through one corner only, the wall leaving it inward to one
    // side of it: the locus is coincident with the corner, a `Corner`
    // region, which the plane read at its pivot reads too.
    for (what, n, want) in [
        (
            "a plane touching one corner",
            Vec3::new(1.0, 0.0, 1.0),
            Want::Corner,
        ),
        ("the diagonal", Vec3::new(1.0, 0.0, -1.0), Want::Reaching),
        (
            "a plane near a side",
            Vec3::new(1.0, 0.0, 1e-3),
            Want::Reaching,
        ),
    ] {
        pairs.push((what.into(), plane(pt(0.0, 0.0, 0.0), n), flat(), want));
    }
    let far = pt(1000.0, 1000.0, 1000.0);
    let at = |x: f64, y: f64, z: f64| pt(far.x + 50.0 * x, far.y + 50.0 * y, far.z + 50.0 * z);
    for (what, w, n) in [
        (
            "the S wall at 1 km",
            inflected(far, 50.0, false),
            Vec3::unit_z(),
        ),
        (
            "the S wall at 1 km, the plane tilted",
            inflected(far, 50.0, false),
            Vec3::new(0.3, 0.0, 1.0),
        ),
        (
            "the twisted wall at 1 km",
            inflected(far, 50.0, true),
            Vec3::unit_z(),
        ),
        (
            "the S wall at the origin, the plane tilted",
            inflected(Point3::origin(), 1.0, false),
            Vec3::new(0.3, 0.0, 1.0),
        ),
    ] {
        let (o, want) = if what.contains("origin") {
            (pt(0.5, 0.0, 0.5), Want::Reaching)
        } else {
            (at(0.5, 0.0, 0.5), Want::Far(Box::new(Want::Reaching)))
        };
        pairs.push((what.into(), plane(o, n), w, want));
    }
    pairs.push((
        "the exterior graze at 1 km".into(),
        plane(at(0.5, 0.0, 0.0), Vec3::unit_z()),
        ruled(
            &[at(0.0, 0.0, 0.1), at(0.5, 0.0, -0.1), at(1.0, 0.0, 0.1)],
            &[at(0.0, 0.0, 1.0), at(0.5, 0.0, 1.0), at(1.0, 0.0, 1.0)],
        ),
        Want::Far(Box::new(Want::Graze)),
    ));
    pairs
}

/// **Whether the lane cannot read a wall 1 km out at the run's band**:
/// its coordinates there are `1.8·10⁻¹²` m apart, not well inside a band
/// of `10⁻¹²` m (ε 1e-12, refused) and well inside one of `10⁻⁹` m or
/// more.
fn lane_unreadable_at_1_km() -> bool {
    band().zero() < 1e-11
}

/// Whether `got` is what `want` asks, at the run's band.
fn answers(got: &Got, want: &Want) -> bool {
    let b = band();
    match want {
        Want::Reaching => matches!(got, Got::Reaching(r) if r.any()),
        Want::Apart => *got == Got::Apart,
        Want::Corner => {
            *got == Got::Reaching(ChartReach::corner(ChartCorner {
                u: ChartEnd::Low,
                v: ChartEnd::Low,
            }))
        }
        Want::Graze => *got == Got::Pinched("ssi_boundary_crossing"),
        Want::Rising(s) if *s <= b.zero() => *got == Got::Coincident,
        Want::Rising(s) if *s < b.escalate() => *got == Got::Escalated,
        Want::Rising(_) => {
            matches!(got, Got::Reaching(r) if *r == side(ChartAxis::V, ChartEnd::Low))
        }
        Want::Far(_) if lane_unreadable_at_1_km() => *got == Got::Unreadable,
        Want::Far(inner) => answers(got, inner),
    }
}

/// **The probe's pairs, classified in C5's order.** The hull decides a
/// wall within the zero band of the plane coincident and one short of
/// the escalation in band; the boundary pass refuses a graze of a side
/// by name, as the whole reading does; the sweep proves the rest
/// loop-free with no whole reading, in either operand order. So the
/// probe's exact grazes, which it found W5 clearing where the whole
/// reading refused, refuse here too: the pass runs before the sweep. A
/// side lying in the plane is a `Side` region on that side alone. A wall
/// 1 km out is refused where the lane cannot settle a state well inside
/// the band (at ε 1e-12), and otherwise answers as at the origin; its
/// near twin at the origin always does. The near-graze 100ε above the
/// exterior wall's lowest point reaches the bottom side alone.
///
/// Red against the sweep removed (each pose is read whole: a list), the
/// boundary pass run only behind the sweep (the grazes clear), the
/// hull's coincidence dropped and its escalation dropped (a wall rising
/// a tenth of the band, or between its thresholds, reads otherwise).
#[test]
fn the_probes_pairs_are_classified_in_c5s_order() {
    for (what, p, w, want) in probe_pairs() {
        for (order, got) in [("plane first", got(&p, &w)), ("wall first", got(&w, &p))] {
            assert!(
                answers(&got, &want),
                "{what}, {order}: {got:?}, wanted {want:?}"
            );
        }
    }
    let eps = band().zero();
    assert_eq!(
        got(&level(100.0 * eps), &bowed([0.1, -0.1, 0.1])),
        Got::Reaching(side(ChartAxis::V, ChartEnd::Low)),
        "the near-graze's short arc ends on the bottom side alone"
    );
}

/// The unit wall `y = 0`, `x, z ∈ [0, 1]`.
fn flat() -> Surface<f64> {
    ruled(
        &[pt(0.0, 0.0, 0.0), pt(1.0, 0.0, 0.0)],
        &[pt(0.0, 0.0, 1.0), pt(1.0, 0.0, 1.0)],
    )
}

/// **A corner touch reads one verdict wherever the plane's origin is
/// stored.** The plane `x + z = 0` through the wall's corner, stored at
/// four origins on it: the plane read at its pivot stands a rounding off
/// the stored one, to the clear side of the corner from some origins and
/// onto it from others, and the corner reads the stored plane alike.
/// Red against the corner's exact empty answer read on the plane at its
/// pivot.
#[test]
fn a_corner_touch_reads_alike_wherever_the_planes_origin_is_stored() {
    let n = Vec3::new(1.0, 0.0, 1.0);
    let seen: Vec<String> = [
        pt(0.0, 0.0, 0.0),
        pt(0.25, 0.0, -0.25),
        pt(0.0, 0.7, 0.0),
        pt(3.0, 2.0, -3.0),
    ]
    .into_iter()
    .map(|o| format!("{:?}", got(&plane(o, n), &flat())))
    .collect();
    assert!(
        seen.windows(2).all(|w| w[0] == w[1]),
        "the verdict moved with the stored origin: {seen:?}"
    );
}

/// **The corner's exact empty answer is the stored plane's.** The same
/// plane moved `10⁻¹⁷` m along `x` either way, far inside the band: the
/// one clear of the corner meets the wall nowhere, and the one cutting
/// it is a `Corner` region. The plane read at its pivot stands off both
/// by more than they stand off each other. Red against the corner's sign
/// read on the plane at its pivot (both read alike), and against the
/// stored plane's clear corner read as a region.
#[test]
fn the_corners_exact_empty_answer_is_the_stored_planes() {
    let n = Vec3::new(1.0, 0.0, 1.0);
    let corner = Got::Reaching(ChartReach::corner(ChartCorner {
        u: ChartEnd::Low,
        v: ChartEnd::Low,
    }));
    for (dx, want) in [(-1e-17, Got::Apart), (1e-17, corner)] {
        let p = plane(pt(dx, 0.0, 0.0), n);
        for (order, got) in [
            ("plane first", got(&p, &flat())),
            ("wall first", got(&flat(), &p)),
        ] {
            assert_eq!(got, want, "the plane moved {dx:e} m along x, {order}");
        }
    }
}

/// **A side lying in an oblique plane reads its `Side` region wherever
/// the plane's origin is stored.** The plane of normal `(0, 0.6, 0.8)`
/// holds the wall's bottom row, the wall rising off it at 0.3 rad, and
/// its origin is stored `far` along `u_ref`. The plane read at its pivot
/// stands a rounding off the stored one, which put the row on the clear
/// side of it at most offsets. Red against the side's sign read on the
/// plane at its pivot (`Counted([])` from 10 m out). At a band the shift
/// outgrows (ε 1e-12, from about 1e4 m out) the side's cover is read on
/// the plane at its pivot and the pose reads otherwise, so there the
/// offsets stop at 1e3 m
/// (`work/sectarms/a-wall-row-in-an-oblique-plane-reads-empty-by-where-the-planes-origin-is-stored.md`).
#[test]
fn a_side_in_an_oblique_plane_reads_alike_wherever_the_planes_origin_is_stored() {
    let (n, u) = (Vec3::new(0.0, 0.6, 0.8), Vec3::new(0.0, 0.8, -0.6));
    let (s, c) = 0.3_f64.sin_cos();
    let top = |x: f64| pt(x, 0.0, 0.0) + u * c + n * s;
    let w = ruled(
        &[pt(0.0, 0.0, 0.0), pt(1.0, 0.0, 0.0)],
        &[top(0.0), top(1.0)],
    );
    let offsets: &[f64] = if band().zero() < 1e-11 {
        &[0.0, 1.0, 10.0, 100.0, 1e3]
    } else {
        &[0.0, 1.0, 10.0, 100.0, 1e3, 1e5, 1e7]
    };
    for &far in offsets {
        let p = Surface::Plane {
            frame: geom::Frame::new(Point3::origin() + u * far, n, u),
        };
        assert_eq!(
            got(&p, &w),
            Got::Reaching(side(ChartAxis::V, ChartEnd::Low)),
            "the origin stored {far:e} m along the plane"
        );
    }
}

/// **A loop inside the rectangle is never proved away.** The dome cut at
/// `z = −0.1` meets the plane in a circle about its top. The top's cells
/// are excluded above the plane, but no chain of cells above it joins
/// them to the rectangle's sides, so the sweep declines there, and the
/// pair is read whole: one loop.
///
/// Red against the join to the boundary dropped (a cell excluded is read
/// as harmless however it is enclosed: the sweep proves the loop away),
/// and against the sweep forced to clear.
#[test]
fn a_loop_about_an_excluded_top_declines() {
    assert!(
        matches!(
            swept(&level(-0.1), &dome()),
            Sweep::Declined(Declined::Enclosed(_))
        ),
        "{:?}",
        swept(&level(-0.1), &dome())
    );
    let got = match pair_section(
        &level(-0.1),
        &dome(),
        None,
        Some(SsiLane::marched()),
        band(),
    ) {
        Ok(SectionRead::Built(s)) => s.components().clone(),
        other => panic!("the dome is read whole: {other:?}"),
    };
    assert!(
        matches!(&got, Components::Counted(c) if c.len() == 1
            && c[0].shape == crate::pair_section::ComponentShape::Loop),
        "read whole, one loop: {got:?}"
    );
}

/// **The gradient is bounded over the whole cell, not read at a point.**
/// The skewed dome cut at `z = −0.2` meets the plane in a loop about its
/// top near `(0.3, 0.3)`; the gradient at the rectangle's middle is not
/// zero. Red against the gradient read at a cell's middle rather than
/// bounded over it (the one span cell reads regular and the loop is
/// proved away).
#[test]
fn the_gradient_is_bounded_over_the_cell() {
    assert!(
        matches!(swept(&level(-0.2), &skewed_dome()), Sweep::Declined(_)),
        "{:?}",
        swept(&level(-0.2), &skewed_dome())
    );
}

/// **A critical point decided zero is a touch; one only in band
/// declines at the floor.** The dome's top within the band's zero of the
/// plane, above it, on it, or below it: the cells about the top are
/// neither regular nor past the band down to the floor, where the
/// Krawczyk operator isolates the top as `∇φ`'s one zero, its Hessian
/// definite and its height decided zero: a touch, decided Zero, and no
/// loop outside it. The dome scaled to `10⁻⁷` m deep, its top half an
/// escalation below the plane, is a critical point whose height is in
/// band, not decided, and the sweep declines there. Red against a
/// declined cell read as regular, against the exclusion read past zero
/// rather than past the band (the shallow top's cells read below the
/// plane, joined to the sides, and the in-band touch is proved away),
/// against the critical height read off its sign rather than decided
/// zero (the shallow top would read a touch), and against the Hessian's
/// sign read the other way (a node).
#[test]
fn a_critical_point_decided_zero_is_a_touch() {
    for (what, h) in [
        ("above", 0.5 * band().zero()),
        ("through", 0.0),
        ("below", -0.5 * band().zero()),
    ] {
        let got = swept(&level(h), &dome());
        let Sweep::LoopFree(decided) = &got else {
            panic!("{what}, h {h:e}: {got:?}");
        };
        assert!(
            matches!(decided.as_slice(), [c] if c.kind == super::Kind::Touch
                && (c.at.0 - 0.5).abs() < 1e-6 && (c.at.1 - 0.5).abs() < 1e-6),
            "{what}, h {h:e}: one touch at the top: {decided:?}"
        );
    }
    let g = [-0.25e-7, 0.25e-7, -0.25e-7];
    let shallow = net(&|i, j| g[i] + g[j]);
    let got = swept(&level(0.5 * band().escalate()), &shallow);
    assert!(
        matches!(got, Sweep::Declined(Declined::Floor(_) | Declined::Budget)),
        "above the shallow dome: {got:?}"
    );
}

/// **A saddle at the zero level is a node.** The saddle
/// `z = (x − ½)² − (y − ½)²` against the plane `z = 0`: its centre is
/// `∇φ`'s one zero there, its Hessian indefinite, its height zero, so the
/// section's two lines cross at a node decided Zero. Red against the
/// Hessian's sign read the other way (a touch).
#[test]
fn a_saddle_at_the_zero_level_is_a_node() {
    let g = [0.25, -0.25, 0.25];
    let saddle = net(&|i, j| g[i] - g[j]);
    let got = swept(&level(0.0), &saddle);
    let Sweep::LoopFree(decided) = &got else {
        panic!("{got:?}");
    };
    assert!(
        matches!(decided.as_slice(), [c] if c.kind == super::Kind::Node),
        "one node at the centre: {decided:?}"
    );
}

/// **A unit-scale saddle's node is decided.** Against `z = 0`, over
/// `[0, 1]²`: the cross saddle `(x − ½)(y − ½)`, the oblique saddle
/// `(x − ½)² − 2(y − ½)²`, and the saddle `(x − ½)² − (y − ½)²` over
/// `y ∈ [0.1, 0.9]`. Each holds more floor cells within the band of its
/// node than the sweep's cap, all in one cluster, decided as one node at
/// the chart's centre. Red against the cap read per floor cell rather
/// than per cell outside a decided point's region (each declines
/// `Budget`).
#[test]
fn a_unit_scale_saddles_node_is_decided() {
    let a = [-0.5, 0.0, 0.5];
    let g = [0.25, -0.25, 0.25];
    for (what, wall) in [
        ("the cross", net(&|i, j| a[i] * a[j])),
        ("the oblique", net(&|i, j| g[i] - 2.0 * g[j])),
        (
            "the stretched chart",
            net_over((0.1, 0.8), &|i, j| g[i] - 0.64 * g[j]),
        ),
    ] {
        let got = swept(&level(0.0), &wall);
        let Sweep::LoopFree(decided) = &got else {
            panic!("{what}: {got:?}");
        };
        assert!(
            matches!(decided.as_slice(), [c] if c.kind == super::Kind::Node
                && (c.at.0 - 0.5).abs() < 1e-6 && (c.at.1 - 0.5).abs() < 1e-6),
            "{what}: one node at the centre: {decided:?}"
        );
    }
}

/// A pyramid of four bilinear patches over `[0, 1]²`, creased along
/// `x = ½` and `y = ½`, its apex `z = 1` at the centre and its rim at
/// `z = 0`.
fn pyramid() -> Surface<f64> {
    let k = KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
    let control = (0..9)
        .map(|n| {
            let (i, j) = (n / 3, n % 3);
            #[allow(clippy::cast_precision_loss)]
            pt(
                0.5 * i as f64,
                0.5 * j as f64,
                if n == 4 { 1.0 } else { 0.0 },
            )
        })
        .collect();
    wall(NurbsSurface::new(k.clone(), k, control, vec![1.0; 9]).unwrap())
}

/// **A loop about the crossing of two creases declines.** The pyramid
/// cut at `z = ½` meets the plane in a loop about its apex, which lies
/// where its two creases cross: each patch's gradient is off zero near
/// the apex, from its own side, and `φ` peaks there. The crease pass
/// reads the crossing as a point, excluded above the plane and joined to
/// no side, so the sweep declines. Red against the crease pass skipped
/// (every cell regular or joined below the plane: the loop is proved
/// away).
#[test]
fn a_loop_about_a_crease_crossing_declines() {
    let got = swept(&level(0.5), &pyramid());
    assert!(
        matches!(got, Sweep::Declined(Declined::Enclosed(_))),
        "{got:?}"
    );
}

/// **The reach is the sides the boundary pass ends the section on.** The
/// ramp `z = x` cut at `z = 0.4`: the line `x = 0.4` runs from the side
/// `v = 0` to `v = 1`, the pass's two crossings; the sides `u = 0` and
/// `u = 1` stand 0.4 and 0.6 off the plane. Red against every side read
/// as reached (the guard would ask a side the section never meets to
/// bound).
#[test]
fn the_reach_is_the_sides_the_pass_ends_the_section_on() {
    let ramp = net(&|i, _| 0.5 * f64::from(u8::try_from(i).unwrap()));
    assert_eq!(
        got(&level(0.4), &ramp),
        Got::Reaching(side(ChartAxis::V, ChartEnd::Low).or(side(ChartAxis::V, ChartEnd::High)))
    );
}

/// **The door refuses a collapsed side the band cannot clear.** A planar
/// wall whose side `v = 0` is one stored point, the origin, against the
/// plane `x = c` placed three tenths of a band short of the escalation
/// from it: the side is not decided clear of the plane, so the door
/// refuses it, named. A side whose two row points stand half a zero band
/// apart is a regular side (DESIGN `[extensibility]`: no band decides a
/// collapse), so the door does not read it.
#[test]
fn a_collapsed_side_the_band_cannot_clear_refuses() {
    let b = band();
    let z = b.zero();
    let c = 0.3 * b.escalate() - b.escalate();
    let section = |first: f64| {
        let wall = ruled(
            &[pt(first, 0.0, 0.0), pt(0.0, 0.0, 0.0)],
            &[pt(1.0, 1.0, 0.0), pt(1.0, -1.0, 0.0)],
        );
        pair_section(
            &plane(pt(c, 0.0, 0.0), Vec3::unit_x()),
            &wall,
            None,
            Some(SsiLane::marched()),
            b,
        )
    };
    let got = section(0.0);
    assert!(
        matches!(&got, Err(crate::intersect::SectionError::Unaccounted { cause })
            if cause.contains("collapses to a point")),
        "the door refuses the side: {got:?}"
    );
    let got = section(0.5 * z);
    assert!(
        got.is_ok(),
        "a side half a band wide is no collapsed side: {got:?}"
    );
}

/// **A plane stored far along itself reads the touch its pivot pads.**
/// The dome against the plane of normal `(0.1, 0.06, 1)` placed 1.5 ε
/// above its tangent point `(0.55, 0.53, −0.0034)`, at ε 1e-9, its origin
/// stored 1e7 m along the plane. The plane is read at its pivot, the foot
/// nearest the wall found in `f64`, which stands off the stored plane by
/// the foot's certified height, about 7e-10 m there; the reading's band
/// is padded by that shift, so the touch reads as the point it is
/// (measured: `Counted`, one `Point`). Red against the band read
/// unpadded, where the same pose reads `Unaccounted`. (At 1 ε above, or
/// with the origin stored 1e5 or 1e6 m along, the stored origin's own
/// rounding moves the plane nearer than the shift does, and both read the
/// touch; with it stored at the foot, 1 ε and 1.5 ε above read
/// `Unaccounted`:
/// `work/sectarms/a-plane-at-the-bands-edge-reads-by-where-its-origin-is-stored.md`.)
#[test]
fn a_plane_stored_far_along_itself_reads_the_touch_its_pivot_pads() {
    let b = Band::new(1.0e-9, 1.0e-8).unwrap();
    let n = Vec3::new(0.1, 0.06, 1.0);
    let n = n * (1.0 / n.norm());
    let above = pt(0.55, 0.53, -0.0034) + n * (1.5 * b.zero());
    let Surface::Plane {
        frame: carrier_frame,
        ..
    } = plane(above, n)
    else {
        unreachable!("a plane")
    };
    let (normal, u_ref) = (carrier_frame.axis(), carrier_frame.u_ref());
    let stored = Surface::Plane {
        frame: geom::Frame::new(above + u_ref * 1.0e7, normal, u_ref),
    };
    let got = match pair_section(&stored, &dome(), None, Some(SsiLane::marched()), b) {
        Ok(SectionRead::Built(s)) => s.components().clone(),
        other => panic!("stored 1e7 m along: {other:?}"),
    };
    assert!(
        matches!(&got, Components::Counted(c) if c.len() == 1
            && c[0].shape == crate::pair_section::ComponentShape::Point),
        "stored 1e7 m along: one touch, got {got:?}"
    );
}
