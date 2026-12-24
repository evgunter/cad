//! **The regularity sweep's rows**: the probe's pairs it proves
//! loop-free, which the guard clears with no whole reading, and the
//! poses it declines, which fall to C3's whole reading. Every row names
//! the mutant that turns it red; each runs at the run's ε (the suite
//! runs 1e-9, 1e-6 and 1e-12).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::ssi::boundary::BoundaryRead;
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
    Pinched(geom_core::Predicate),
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
        Want::Graze => *got == Got::Pinched(BoundaryRead::Crossing.erased()),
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

/// **A corner within ε of the plane is a `Corner` region on either side
/// of it** (C3, D4: within ε the corner's distance is zero, so its sign
/// is never read). The plane through the wall's corner moved `10⁻¹⁷` m
/// along `x` either way, far inside the band: the one cutting the corner
/// and the one clear of it are each a `Corner` region, in either operand
/// order. Red against the corner's sign read within ε, which answered
/// the clear one apart.
#[test]
fn a_corner_within_eps_of_the_plane_is_its_region_on_either_side() {
    let n = Vec3::new(1.0, 0.0, 1.0);
    let corner = Got::Reaching(ChartReach::corner(ChartCorner {
        u: ChartEnd::Low,
        v: ChartEnd::Low,
    }));
    for dx in [-1e-17, 1e-17] {
        let p = plane(pt(dx, 0.0, 0.0), n);
        for (order, got) in [
            ("plane first", got(&p, &flat())),
            ("wall first", got(&flat(), &p)),
        ] {
            assert_eq!(got, corner, "the plane moved {dx:e} m along x, {order}");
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
/// declines.** The dome's top within the band's zero of the
/// plane, above it, on it, or below it: the cells about the top are
/// neither regular nor past the band down to the floor, where the
/// Krawczyk operator isolates the top as `∇φ`'s one zero, its Hessian
/// definite and its height decided zero: a touch, decided Zero, and no
/// loop outside it. The dome scaled to `10⁻⁷` m deep, its top half an
/// escalation below the plane, is a critical point whose height is in
/// band, not decided, and the sweep declines there in band, at the point
/// the operator isolates. Red against the escalation lost (a floor cell
/// or the budget, which hand the pose to the whole reading), against a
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
        matches!(got, Sweep::Declined(Declined::InBand(..))),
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
/// `y ∈ [0.1, 0.9]`. Each holds many floor cells within the band of its
/// node; the node is decided from a cell well above the floor, one node
/// at the chart's centre.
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

/// The polynomial `Σ g(x)·h(y)` over `[0, 1]²`, each `g` and `h` its
/// coefficients from the constant up, as the Bézier patch of degrees
/// `nx` by `ny` (each at least its terms' degree).
fn polynomial(terms: &[(&[f64], &[f64])], nx: usize, ny: usize) -> Surface<f64> {
    polynomial_over((0.0, 1.0), terms, nx, ny)
}

/// [`polynomial`] over `[0, 1] × [y0, y0 + sy]`.
fn polynomial_over(
    (y0, sy): (f64, f64),
    terms: &[(&[f64], &[f64])],
    nx: usize,
    ny: usize,
) -> Surface<f64> {
    // `h(y0 + sy·t)`'s coefficients in `t`, by Horner's rule.
    let along = |h: &[f64]| {
        h.iter().rev().fold(vec![0.0], |acc, &c| {
            let mut out = times(&acc, &[y0, sy]);
            out[0] += c;
            out
        })
    };
    #[allow(clippy::cast_precision_loss)]
    let choose = |n: usize, k: usize| (0..k).fold(1.0, |a, i| a * (n - i) as f64 / (i + 1) as f64);
    // The Bernstein coefficients of `a` at degree `n`.
    let bernstein = |a: &[f64], n: usize| -> Vec<f64> {
        (0..=n)
            .map(|i| {
                a.iter()
                    .enumerate()
                    .take(i + 1)
                    .map(|(k, c)| choose(i, k) / choose(n, k) * c)
                    .sum()
            })
            .collect()
    };
    let knots = |n: usize| {
        let mut k = vec![0.0; n + 1];
        k.extend(vec![1.0; n + 1]);
        KnotVector::clamped(k, n).unwrap()
    };
    let rows: Vec<_> = terms
        .iter()
        .map(|(g, h)| (bernstein(g, nx), bernstein(&along(h), ny)))
        .collect();
    let mut control = Vec::new();
    for i in 0..=nx {
        for j in 0..=ny {
            let z = rows.iter().map(|(g, h)| g[i] * h[j]).sum();
            #[allow(clippy::cast_precision_loss)]
            control.push(pt(i as f64 / nx as f64, y0 + sy * j as f64 / ny as f64, z));
        }
    }
    let count = control.len();
    wall(NurbsSurface::new(knots(nx), knots(ny), control, vec![1.0; count]).unwrap())
}

/// The product of two polynomials' coefficients.
fn times(a: &[f64], b: &[f64]) -> Vec<f64> {
    let mut out = vec![0.0; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] += x * y;
        }
    }
    out
}

/// Whether `decided` is nodes at `want` alone, one each, in any order.
fn nodes_at(decided: &[super::Critical], want: &[(f64, f64)]) -> bool {
    decided.len() == want.len()
        && decided.iter().all(|c| c.kind == super::Kind::Node)
        && want.iter().all(|w| {
            decided
                .iter()
                .filter(|c| (c.at.0 - w.0).abs() < 1e-6 && (c.at.1 - w.1).abs() < 1e-6)
                .count()
                == 1
        })
}

/// **A node off the dyadic grid is decided.** The cross `k(x − a)(y − b)`
/// against `z = 0`, its node at `(a, b)`, at positions where no cell's
/// middle is the node, so the cell that first proves it holds it off
/// centre; and the two nodes `4(x − 0.4)(x − 0.6)(y − ½)`.
#[test]
fn a_node_off_the_dyadic_grid_is_decided() {
    for (k, a, b) in [
        (0.8, 0.4, 0.5),
        (0.8, 0.3, 0.4),
        (0.8, 1.0 / 3.0, 1.0 / 3.0),
        (0.8, 0.501, 0.499),
        (0.6, 0.3, 0.4),
        (0.6, 1.0 / 3.0, 1.0 / 3.0),
        (0.6, 0.75, 0.25),
        (0.4, 0.3, 0.4),
        (0.4, 1.0 / 3.0, 1.0 / 3.0),
    ] {
        let got = swept(
            &level(0.0),
            &polynomial(&[(&[-k * a, k], &[-b, 1.0])], 1, 1),
        );
        assert!(
            matches!(&got, Sweep::LoopFree(d) if nodes_at(d, &[(a, b)])),
            "{k}(x − {a})(y − {b}): one node at ({a}, {b}): {got:?}"
        );
    }
    let pair = polynomial(&[(&[4.0 * 0.24, -4.0, 4.0], &[-0.5, 1.0])], 2, 1);
    let got = swept(&level(0.0), &pair);
    assert!(
        matches!(&got, Sweep::LoopFree(d) if nodes_at(d, &[(0.4, 0.5), (0.6, 0.5)])),
        "4(x − 0.4)(x − 0.6)(y − ½): two nodes: {got:?}"
    );
}

/// **Two nodes with a loop between are both decided**, and the loop is
/// not cleared. `(x − ¼)² − c(y − ½)²(y − q)²` against `z = 0`, with
/// `c = 1/(q − ½)²`, over `[0, 1] × [0.45, 0.6]`: nodes at `(¼, ½)` and
/// `(¼, q)` (in the chart, `v = (y − 0.45)/0.15`), a lens-shaped loop
/// between them. Each is `Enclosing` with both nodes. Red against a
/// pass that lists one node or clears the loop; it is not red against
/// claiming by a region a cell merely meets (each proved region is small
/// against the nodes' separation): that mutant is
/// `a_cell_meeting_a_decided_region_is_not_claimed`'s.
#[test]
fn two_close_nodes_with_a_loop_between_are_both_decided() {
    for q in [0.52, 0.56] {
        let c = 1.0 / ((q - 0.5) * (q - 0.5));
        let y = times(
            &times(&[-0.5, 1.0], &[-0.5, 1.0]),
            &times(&[-q, 1.0], &[-q, 1.0]),
        );
        let y: Vec<f64> = y.iter().map(|t| -c * t).collect();
        let lens = polynomial_over(
            (0.45, 0.15),
            &[(&[0.0625, -0.5, 1.0], &[1.0]), (&[1.0], &y)],
            2,
            4,
        );
        let got = swept(&level(0.0), &lens);
        let chart = |y: f64| (y - 0.45) / 0.15;
        assert!(
            matches!(&got, Sweep::Enclosing { decided }
                if nodes_at(decided, &[(0.25, chart(0.5)), (0.25, chart(q))])),
            "q {q}: both nodes, the loop read whole: {got:?}"
        );
    }
}

/// **A cell that meets a decided point's region is not claimed by it.**
/// `4(x − ½)(x − ¾)(y − ½)` against `z = 0`: nodes at `(½, ½)` and
/// `(¾, ½)`. The first is decided while the walk is in the chart's left
/// half, its region across `x = ½`; the right half meets that region and
/// holds the second node. `LoopFree`, both nodes. Red
/// against a cell claimed by a region it meets (one node).
#[test]
fn a_cell_meeting_a_decided_region_is_not_claimed() {
    let got = swept(
        &level(0.0),
        &polynomial(&[(&[4.0 * 0.375, -5.0, 4.0], &[-0.5, 1.0])], 2, 1),
    );
    assert!(
        matches!(&got, Sweep::LoopFree(d) if nodes_at(d, &[(0.5, 0.5), (0.75, 0.5)])),
        "two nodes: {got:?}"
    );
}

/// **A point in band beside a decided node declines.**
/// `5(x − 0.3)(x − 0.5)(y − ½) + h(x − 0.5)/(0.3 − 0.5)` against `z = 0`,
/// `h` half the band's escalation width: a saddle at `(0.3, ½)` of height
/// `h`, within the band but not decided zero, and a node at `(0.5, ½)`,
/// decided. The sweep declines at the saddle in band (`InBand`, within
/// a thousandth of it), not `LoopFree` with the node alone.
#[test]
fn a_point_in_band_beside_a_decided_node_declines() {
    let h = 0.5 * band().escalate();
    let got = swept(
        &level(0.0),
        &polynomial(
            &[
                (&[5.0 * 0.15, -5.0 * 0.8, 5.0], &[-0.5, 1.0]),
                (&[-h * 0.5 / -0.2, h / -0.2], &[1.0]),
            ],
            2,
            1,
        ),
    );
    assert!(
        matches!(got, Sweep::Declined(Declined::InBand((u, v), _))
            if (u - 0.3).abs() < 1e-3 && (v - 0.5).abs() < 1e-3),
        "the saddle off zero declines: {got:?}"
    );
}

/// **A weak node is decided wherever it lies.** Against `z = 0`: the
/// crosses `k(x − 0.4)(y − ½)` for `k` down to `0.03`, and at other
/// points off the dyadic grid; the node pairs `(x − 0.4)(x − 0.6)(y − ½)`
/// and `(x − 0.45)(x − 0.55)(y − ½)`; and the flat saddle
/// `(x − 0.4)² − 0.02(y − 0.45)²`. A weak node's in-band disc holds of
/// the order of `300/|H|²` floor cells, so a node decided only from cells
/// at the floor would be decided, if at all, by the order they reach it;
/// read from a cell at its own width, each is one node at its point.
#[test]
fn a_weak_node_is_decided_wherever_it_lies() {
    let cross = |k: f64, a: f64, b: f64| polynomial(&[(&[-k * a, k], &[-b, 1.0])], 1, 1);
    let pair = |c: f64| polynomial(&[(&[c, -1.0, 1.0], &[-0.5, 1.0])], 2, 1);
    for (what, wall, want) in [
        (
            "0.1(x − 0.4)(y − ½)",
            cross(0.1, 0.4, 0.5),
            vec![(0.4, 0.5)],
        ),
        (
            "0.1(x − 0.3)(y − 0.4)",
            cross(0.1, 0.3, 0.4),
            vec![(0.3, 0.4)],
        ),
        (
            "0.1(x − ⅓)(y − ⅓)",
            cross(0.1, 1.0 / 3.0, 1.0 / 3.0),
            vec![(1.0 / 3.0, 1.0 / 3.0)],
        ),
        (
            "0.1(x − 0.501)(y − 0.499)",
            cross(0.1, 0.501, 0.499),
            vec![(0.501, 0.499)],
        ),
        (
            "0.05(x − 0.4)(y − ½)",
            cross(0.05, 0.4, 0.5),
            vec![(0.4, 0.5)],
        ),
        (
            "0.03(x − 0.4)(y − ½)",
            cross(0.03, 0.4, 0.5),
            vec![(0.4, 0.5)],
        ),
        (
            "(x − 0.4)(x − 0.6)(y − ½)",
            pair(0.24),
            vec![(0.4, 0.5), (0.6, 0.5)],
        ),
        (
            "(x − 0.45)(x − 0.55)(y − ½)",
            pair(0.2475),
            vec![(0.45, 0.5), (0.55, 0.5)],
        ),
        (
            "(x − 0.4)² − 0.02(y − 0.45)²",
            polynomial(
                &[
                    (&[0.16, -0.8, 1.0], &[1.0]),
                    (&[1.0], &[-0.02 * 0.2025, 0.02 * 0.9, -0.02]),
                ],
                2,
                2,
            ),
            vec![(0.4, 0.45)],
        ),
    ] {
        let got = swept(&level(0.0), &wall);
        assert!(
            matches!(&got, Sweep::LoopFree(d) if nodes_at(d, &want)),
            "{what}: nodes at {want:?}: {got:?}"
        );
    }
}

/// The cross `(x − a)(y − b)` over `[0, 1]²`, bilinear in `x` with a
/// knot of full multiplicity at `x = ½`: a crease the sweep cuts the
/// chart at, though the surface is smooth across it.
fn creased_cross(a: f64, b: f64) -> Surface<f64> {
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control: Vec<_> = [0.0, 0.5, 1.0]
        .into_iter()
        .flat_map(|x| [0.0, 1.0].map(|y| pt(x, y, (x - a) * (y - b))))
        .collect();
    let count = control.len();
    wall(NurbsSurface::new(ku, kv, control, vec![1.0; count]).unwrap())
}

/// **A decided point's region lies strictly inside its piece.** Against
/// `z = 0`: the cross `(x − 0.01)(y − ½)`, its node a hundredth from the
/// chart's side `x = 0`, and the cross `(x − 0.51)(y − ½)` on a wall
/// creased at `x = ½`, its node a hundredth from the crease. Each lists
/// its node, and its region stops short of the side or the crease, as a
/// region across a crease would claim cells of the next piece, where
/// `∇φ` is another function. Red against the region's square tried
/// without its piece's bounds (each region reaches a thirty-second of
/// the chart past the node, over the side or the crease).
#[test]
fn a_decided_points_region_lies_strictly_inside_its_piece() {
    let cross = polynomial(&[(&[-0.01, 1.0], &[-0.5, 1.0])], 1, 1);
    for (what, wall, at, edge) in [
        ("a hundredth from the side", cross, (0.01, 0.5), 0.0),
        (
            "a hundredth from the crease",
            creased_cross(0.51, 0.5),
            (0.51, 0.5),
            0.5,
        ),
    ] {
        let got = swept(&level(0.0), &wall);
        let Sweep::LoopFree(decided) = &got else {
            panic!("{what}: {got:?}");
        };
        assert!(nodes_at(decided, &[at]), "{what}: one node: {decided:?}");
        let r = decided[0].region;
        assert!(
            edge < r.u.0 && r.u.0 < at.0,
            "{what}: the region stops short of x = {edge}: {r:?}"
        );
    }
}

/// **A node within a floor cell of the chart's side declines.** The
/// cross `(x − 10⁻¹²)(y − ½)` against `z = 0`: a region lies strictly
/// inside its piece, so the node's is narrower than the floor cell that
/// holds the node, which no region then holds, and the sweep declines
/// `Floor` there. A cluster of floor cells decided as one point would
/// account them; the per-cell reading does not. The limit is filed as
/// `a-node-within-a-floor-cell-of-a-side-or-crease-declines`.
#[test]
fn a_node_within_a_floor_cell_of_a_side_declines() {
    let got = swept(
        &level(0.0),
        &polynomial(&[(&[-1e-12, 1.0], &[-0.5, 1.0])], 1, 1),
    );
    assert!(
        matches!(got, Sweep::Declined(Declined::Floor((u, v), _)) if u < 1e-3 && (v - 0.5).abs() < 1e-3),
        "{got:?}"
    );
}

/// **Two nodes skew to the grid are both listed.**
/// `(x − 0.4)(x − 0.45)(y − ½ − 0.4(x − 0.4))` against `z = 0`: nodes at
/// `(0.4, ½)` and `(0.45, 0.52)`, the line through them oblique to the
/// chart. `LoopFree`, both nodes.
#[test]
fn two_nodes_skew_to_the_grid_are_both_listed() {
    let wall = polynomial(
        &[
            (&[0.18, -0.85, 1.0], &[0.0, 1.0]),
            (&times(&[0.18, -0.85, 1.0], &[-0.34, -0.4]), &[1.0]),
        ],
        3,
        1,
    );
    let got = swept(&level(0.0), &wall);
    assert!(
        matches!(&got, Sweep::LoopFree(d) if nodes_at(d, &[(0.4, 0.5), (0.45, 0.52)])),
        "{got:?}"
    );
}

/// **A loop beside a node's region is never proved away.**
/// `100(x − 0.3)(y − 0.3)((x − 0.36)² + (y − 0.36)² − 0.05²)` against
/// `z = 0`: a node at `(0.3, 0.3)` and a circle of radius 0.05 about
/// `(0.36, 0.36)` beside it, inside the square a region of the cap's
/// width about the node would reach. The sweep never reads it
/// `LoopFree`.
#[test]
fn a_loop_beside_a_nodes_region_is_never_loop_free() {
    let x = |c: f64| [-c, 1.0];
    let ring = [0.36 * 0.36 * 2.0 - 0.05 * 0.05, -0.72, 1.0];
    let wall = polynomial(
        &[
            (
                &times(&x(0.3), &ring)
                    .iter()
                    .map(|t| 100.0 * t)
                    .collect::<Vec<_>>(),
                &x(0.3),
            ),
            (
                &x(0.3).map(|t| 100.0 * t),
                &times(&x(0.3), &[0.0, -0.72, 1.0]),
            ),
        ],
        3,
        3,
    );
    let got = swept(&level(0.0), &wall);
    assert!(!matches!(got, Sweep::LoopFree(_)), "{got:?}");
}

/// **A near-tangent wall with no critical point lists none.**
/// `(y − ½)² + 10⁻⁸(x − ½)` against `z = 0`: `∇φ = (10⁻⁸, 2(y − ½))` is
/// nowhere zero, though small along `y = ½`. No point is listed there.
#[test]
fn a_near_tangent_wall_with_no_critical_point_lists_none() {
    let wall = polynomial(
        &[(&[1.0], &[0.25, -1.0, 1.0]), (&[-0.5e-8, 1e-8], &[1.0])],
        1,
        2,
    );
    let got = swept(&level(0.0), &wall);
    assert!(
        !matches!(&got, Sweep::LoopFree(d) | Sweep::Enclosing { decided: d } if !d.is_empty()),
        "{got:?}"
    );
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
/// collapse), so the door does not read it: that pose is the side's own
/// approach within the band, which escalates.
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
        matches!(&got, Err(crate::intersect::SectionError::Escalated(_))),
        "a side half a band wide is no collapsed side, and stands within the band: {got:?}"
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
