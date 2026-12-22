//! **A spline wall against a cone: the classification's rows**
//! (module docs of [`super`]). The cone is the double cone: a section of
//! carriers lists its components on both nappes, and at the apex `∇f`
//! vanishes, so a wall through it has a critical point of `φ` there
//! whatever its tilt. Each pose's answer is known by construction (a wall
//! given as a height over a plane of the cone's frame, against the conic
//! that plane cuts), and
//! [`a_classification_agrees_with_the_sampled_form`] holds the verdict on
//! drawn poses to the signs of `φ` sampled over the wall.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/pair_section/spline_implicit.rs",
    "crates/geom-brep/src/pair_section/spline_implicit/",
    "crates/geom-brep/src/ssi.rs",
    "crates/geom-brep/src/ssi/",
    "crates/geom-brep/src/implicit.rs",
];

use geom::Surface;
use geom_core::{Point3, Vec3};

use super::rows::{certified_empty, patch, pt, read, section, side};
use crate::ComponentShape;
use crate::intersect::SectionError;
use crate::pair_section::{Components, SectionComponent};
use crate::ssi::{ChartAxis, ChartEnd};

/// The rows' half-angle.
const ALPHA: f64 = 0.5;

/// The cone of half-angle `half` about `axis`, its apex at `apex`.
fn cone_at(apex: Point3<f64>, axis: Vec3<f64>, half: f64) -> Surface<f64> {
    let seam = if axis.x.abs() < 0.9 * axis.norm() {
        Vec3::unit_x()
    } else {
        Vec3::unit_y()
    };
    Surface::Cone {
        frame: geom::Frame::new(apex, axis, seam),
        half_angle: geom::HalfAngle::fixture(half),
    }
}

/// The rows' cone: half-angle [`ALPHA`] about `z`, its apex the origin.
fn cone() -> Surface<f64> {
    cone_at(pt(0.0, 0.0, 0.0), Vec3::unit_z(), ALPHA)
}

/// **The wall `o + s·e + t·f + h(s, t)·(e × f)`** over `s ∈ span[0]`,
/// `t ∈ span[1]`, `h = a·s² + b·t² + c·s·t`, `h = [a, b, c]`: its
/// biquadratic, `s` along `u` and `t` along `v`.
fn over(
    o: Point3<f64>,
    (e, f): (Vec3<f64>, Vec3<f64>),
    span: [(f64, f64); 2],
    [a, b, c]: [f64; 3],
) -> Surface<f64> {
    let n = e.cross(f);
    // The Bernstein coefficients of the parameter and of its square.
    let line = |(l, r): (f64, f64)| [l, 0.5 * (l + r), r];
    let square = |(l, r): (f64, f64)| [l * l, l * r, r * r];
    let (s, t, s2, t2) = (
        line(span[0]),
        line(span[1]),
        square(span[0]),
        square(span[1]),
    );
    patch(2, 2, &|i, j| {
        let h = a * s2[i] + b * t2[j] + c * s[i] * t[j];
        (o + e * s[i] + f * t[j] + n * h, 1.0)
    })
}

/// The point of the rows' cone a metre up its ruling in the `xz` plane,
/// with the ruling's direction and the parallel's, their cross product
/// the cone's outward normal.
fn flank() -> (Point3<f64>, (Vec3<f64>, Vec3<f64>)) {
    let (sin, cos) = ALPHA.sin_cos();
    let along = Vec3::new(sin, 0.0, cos);
    (pt(sin, 0.0, cos), (along, -Vec3::unit_y()))
}

/// `[−h, h]²`.
fn square(h: f64) -> [(f64, f64); 2] {
    [(-h, h); 2]
}

/// The components of a reading that counts them.
fn counted(got: &Result<Components<f64>, SectionError>) -> &[SectionComponent<f64>] {
    match got {
        Ok(Components::Counted(c)) => c,
        other => panic!("a counted section: {other:?}"),
    }
}

/// Whether a reading refused typed, by a cause a tangency or an
/// unreadable stretch gives.
fn refused(got: &Result<Components<f64>, SectionError>) -> bool {
    matches!(
        got,
        Err(SectionError::Escalated(_)
            | SectionError::Pinched { .. }
            | SectionError::Unaccounted { .. })
    )
}

/// The cone's patch over a 60° sector between the heights `z`, `off`
/// metres outside it: the exact rational patch.
fn sector((z0, z1): (f64, f64), off: f64) -> Surface<f64> {
    let half = std::f64::consts::FRAC_PI_6;
    let ring = [(0.0, 1.0), (half, half.cos()), (2.0 * half, 1.0)];
    let (sin, cos) = ALPHA.sin_cos();
    patch(2, 1, &|i, j| {
        let (theta, w) = ring[i];
        let z = if j == 0 { z0 } else { z1 };
        let rho = (z * sin / cos + off * cos) / w;
        (pt(rho * theta.cos(), rho * theta.sin(), z - off * sin), w)
    })
}

/// **An exact patch of the cone lies on it, on either nappe; one a
/// thousandth of a metre off is apart; one reaching the apex is read by the band.**
/// The patch between heights 1 and 2, and its mirror through the apex, is
/// a coincidence in either order. The patch off it by a millimetre reads
/// the certified empty. The patch from the apex up has a side collapsed
/// onto the apex, a point of the cone. It lies on the cone too, and where
/// the band holds the hull's rounding there it reads so: at the apex the
/// ceiling in metres is `√|f|`, about `10⁻⁸` for a rounding of `10⁻¹⁶`,
/// inside the band at `ε = 10⁻⁶`. At a finer band that ceiling holds the
/// hull off a coincidence, and the door refuses the side by name.
/// Red against a cone composite whose axial term is dropped or added.
#[test]
fn an_exact_cone_patch_lies_on_its_cone() {
    let k = cone();
    for z in [(1.0, 2.0), (-1.0, -2.0)] {
        let on = sector(z, 0.0);
        for (a, b) in [(&on, &k), (&k, &on)] {
            let got = read(a, b);
            assert!(
                matches!(got, Err(SectionError::CoincidentSurfaces)),
                "the cone's patch over {z:?} on its cone reads {got:?}"
            );
        }
    }
    let got = read(&sector((1.0, 2.0), 1e-3), &k);
    assert!(certified_empty(&got), "a patch 1 mm off reads {got:?}");
    let got = read(&sector((0.0, 1.0), 0.0), &k);
    let named = if super::rows::band().zero() >= 1e-7 {
        matches!(got, Err(SectionError::CoincidentSurfaces))
    } else {
        matches!(&got, Err(SectionError::Unaccounted { cause })
            if cause.contains("v = low side collapses to a point"))
    };
    assert!(named, "the patch from the apex up reads {got:?}");
}

/// The one loop of `wall` against the rows' cone, its witness on the
/// cone within its pad, on the nappe whose heights have `z`'s sign.
fn one_loop(what: &str, wall: &Surface<f64>, z: f64) {
    let k = cone();
    let got = read(wall, &k);
    let [ring] = counted(&got) else {
        panic!("{what}: one component: {got:?}");
    };
    assert_eq!(ring.shape, ComponentShape::Loop, "{what}: {ring:?}");
    let q = ring.witness.expect("the loop's witness");
    let off = crate::implicit_residual(&k, q).abs();
    assert!(
        off <= ring.pad + super::rows::band().zero() && q.z * z > 0.0,
        "{what}: the witness {q:?} stands {off:e} m off the cone, its pad {:e}",
        ring.pad
    );
}

/// **A bowed wall across the axis meets the cone in one loop, on the
/// nappe it crosses.** The wall `z = ±1 + (s² + t²)/10` over a square two
/// metres across: the same section from the opening nappe and from the
/// mirror nappe, which a cone face does not hold. Red against the form
/// read as one nappe's elevation (the mirror's loop reads as no
/// component).
#[test]
fn a_wall_across_the_axis_meets_either_nappe_in_a_loop() {
    let xy = (Vec3::unit_x(), Vec3::unit_y());
    for z in [1.0, -1.0] {
        let wall = over(pt(0.0, 0.0, z), xy, square(1.0), [0.1, 0.1, 0.0]);
        one_loop(&format!("the wall at {z} m"), &wall, z);
    }
}

/// **A wall just off the apex across the axis meets the cone in a loop
/// as small as its offset.** The bowed wall `10⁻⁴` above the apex and
/// `10⁻⁴` below it: a loop about `5·10⁻⁵` across, on the opening nappe
/// and on the mirror's, its critical point beside the apex decided past
/// the band and the loop listed. Red against the form
/// read as one nappe's, and against its Hessian read as zero.
#[test]
fn a_wall_just_off_the_apex_meets_the_cone_in_a_small_loop() {
    let xy = (Vec3::unit_x(), Vec3::unit_y());
    for z in [1e-4, -1e-4] {
        let wall = over(
            pt(0.0, 0.0, z),
            xy,
            [(-1.0, 1.0), (-0.9, 1.1)],
            [0.1, 0.1, 0.0],
        );
        one_loop(&format!("the wall {z:e} m from the apex"), &wall, z);
    }
}

/// **A wall beside the axis is loop-free, ending on the sides its
/// hyperbola crosses.** The wall `x = 0.3 + s²/20 + t²/50` over
/// `y ∈ [−1, 0.2]`, `z ∈ [0.8, 2]` meets one branch in one arc, from its
/// low `z` side to its low `y` side; the wall `x = 10⁻⁴ + s²/10 + t²/10`
/// over `y ∈ [−1, 1]`, `z ∈ [−0.9, 1.1]` meets both nappes, an arc on
/// each, both ends of the first on the low `z` side and of the second on
/// the high. Neither order moves the answer. Red against a cone composite
/// whose axial term is dropped or added.
#[test]
fn a_wall_beside_the_axis_reaches_the_sides_it_crosses() {
    let k = cone();
    let yz = (Vec3::unit_y(), Vec3::unit_z());
    let (u, v) = (|end| side(ChartAxis::U, end), |end| side(ChartAxis::V, end));
    for (what, wall, ends) in [
        (
            "one branch",
            over(
                pt(0.3, 0.0, 0.0),
                yz,
                [(-1.0, 0.2), (0.8, 2.0)],
                [0.05, 0.02, 0.0],
            ),
            u(ChartEnd::Low).or(v(ChartEnd::Low)),
        ),
        (
            "both nappes",
            over(
                pt(1e-4, 0.0, 0.0),
                yz,
                [(-1.0, 1.0), (-0.9, 1.1)],
                [0.1, 0.1, 0.0],
            ),
            v(ChartEnd::Low).or(v(ChartEnd::High)),
        ),
    ] {
        for (a, b, on_wall) in [(&wall, &k, 0), (&k, &wall, 1)] {
            let got = read(a, b);
            let Ok(Components::Reaching(reached)) = &got else {
                panic!("{what} reads {got:?}");
            };
            assert_eq!(reached.rims()[on_wall], ends, "{what}: the wall's ends");
            assert!(!reached.rims()[1 - on_wall].any(), "{what}: the cone's");
        }
    }
}

/// **A wall resting on the cone's flank is one touch, and one resting on
/// the apex is one touch at the apex.** The wall `h = s² + t²` outside
/// the tangent plane a metre up a ruling; and the flat wall and the bowed
/// one square to the axis through the apex, which meet the double cone
/// there alone. Each lists one point, a tangency decided Zero. Red
/// against the cone's gradient with its axial term's sign flipped, its
/// Hessian read as zero, and a ceiling without its `√|f|`, which leaves
/// the touch at the apex undecided.
#[test]
fn a_wall_resting_on_the_cone_is_one_touch() {
    let xy = (Vec3::unit_x(), Vec3::unit_y());
    let (p, frame) = flank();
    let apex = pt(0.0, 0.0, 0.0);
    let off_centre = [(-1.0, 1.0), (-0.9, 1.1)];
    for (what, wall, at) in [
        ("the flank", over(p, frame, square(0.3), [1.0, 1.0, 0.0]), p),
        ("a flat wall", over(apex, xy, off_centre, [0.0; 3]), apex),
        (
            "a bowed wall",
            over(apex, xy, off_centre, [0.1, 0.1, 0.0]),
            apex,
        ),
    ] {
        let got = section(&wall, &cone());
        let Ok(s) = &got else {
            panic!("{what} reads {got:?}");
        };
        let Components::Counted(c) = s.components() else {
            panic!("{what}: a counted touch: {:?}", s.components());
        };
        assert!(
            matches!(c.as_slice(), [q] if q.shape == ComponentShape::Point
                && q.witness.is_some_and(|w| w.distance(at) <= 1e-6)),
            "{what}: one touch: {c:?}"
        );
        assert!(
            s.tangency()
                .is_some_and(|z| z.decision.name() == "spline_critical_value"),
            "{what}: a tangency decided Zero: {:?}",
            s.tangency()
        );
    }
}

/// **A wall holding a ruling of the cone and tangent along it refuses.**
/// The tangent plane as a flat wall, away from the apex and through it:
/// the surfaces touch along the whole ruling, which the boundary pass
/// meets as a graze of the wall's sides. Red against a cone
/// composite whose axial term is dropped.
#[test]
fn a_wall_tangent_along_a_ruling_refuses() {
    let (p, frame) = flank();
    for (what, along) in [("off the apex", (-0.3, 0.3)), ("through it", (-1.5, 0.3))] {
        let wall = over(p, frame, [along, (-0.3, 0.3)], [0.0; 3]);
        let got = read(&wall, &cone());
        assert!(
            matches!(got, Err(SectionError::Pinched { .. })),
            "the tangent plane {what} reads {got:?}"
        );
    }
}

/// **A saddle resting on the cone's flank lists its node and arcs.** The
/// saddle `h = s·t` over a metre square on the tangent plane ten metres
/// up a ruling: `φ`'s Hessian there is the saddle's less the cone's
/// curvature across the ruling, indefinite, so the point is a node
/// decided Zero, listed where the wall rests on the cone, with four arcs
/// ending at it, each naming one of its four rays. The wall stands
/// `s·t + κt²/2` off the cone there, `κ = 1/(10·tan α)` the cone's
/// curvature across the ruling, so one line is the ruling and the other
/// leans off the parallel by `κ/2`. Red against the cone's Hessian read
/// as zero, or with its radial term's sign flipped, which straightens or
/// reverses that lean.
#[test]
fn a_saddle_on_the_flank_lists_its_node_and_arcs() {
    let (p, frame) = flank();
    let at = pt(10.0 * p.x, 0.0, 10.0 * p.z);
    let saddle = over(at, frame, square(0.5), [0.0, 0.0, 1.0]);
    let got = section(&saddle, &cone());
    let Ok(s) = &got else {
        panic!("the saddle reads {got:?}");
    };
    let [node] = s.nodes() else {
        panic!("one node: {:?}", s.nodes());
    };
    assert!(node.point.distance(at) <= 1e-6, "{:?}", node.point);
    let (ruling, across) = frame;
    let lean = (across - ruling * (0.5 / (10.0 * ALPHA.tan()))).normalize();
    for want in [ruling, lean] {
        assert!(
            node.lines.iter().any(|l| l.cross(want).norm() <= 1e-6),
            "no line of the node along {want:?}: {:?}",
            node.lines
        );
    }
    let Components::Counted(c) = s.components() else {
        panic!("a counted section: {:?}", s.components());
    };
    let mut rays: Vec<usize> = c
        .iter()
        .filter_map(|c| match c.shape {
            ComponentShape::Open { ends } => ends.nodes.end.or(ends.nodes.start),
            _ => None,
        })
        .map(|e| crate::SectionNode::<f64>::ray_index(e.line, e.sense))
        .collect();
    rays.sort_unstable();
    assert_eq!(rays, [0, 1, 2, 3], "{c:?}");
    assert_eq!(c.len(), 4, "{c:?}");
}

/// **A wall through the apex along two rulings refuses typed.** The flat
/// wall through the axis and the bowed one touching it at the apex: `φ`'s
/// critical point there is a node, whose arcs end where the cone has no
/// tangent plane, and no reading of the lane carries an arc to it. Red
/// against either answered as a section with the crossing unlisted.
#[test]
fn a_wall_through_the_apex_along_two_rulings_refuses() {
    let yz = (Vec3::unit_y(), Vec3::unit_z());
    for (what, h) in [("flat", [0.0; 3]), ("bowed", [0.1, 0.1, 0.0])] {
        let wall = over(pt(0.0, 0.0, 0.0), yz, [(-1.0, 1.0), (-0.9, 1.1)], h);
        let got = read(&wall, &cone());
        println!("a {what} wall through the apex reads {got:?}");
        assert_eq!(counted(&got).len(), 4, "a {what} wall through the apex");
    }
}

/// **A wall within the band of the apex but not through it answers a
/// section true to the band, or refuses.** The bowed walls across the axis
/// and beside it, `d` from the apex, `d` from a tenth of `ε` to a
/// thousand `ε`, on either side. Across the axis the section is a loop
/// about `d` wide: it may be listed as that loop or as one touch within
/// the band of the apex, never as nothing. Beside the axis it is two arcs
/// about `d` from crossing: it may be listed as the two, or within the
/// band as four meeting at one node, or read loop-free on the two sides
/// they run to, never as fewer.
/// Red against a sweep that reads the critical point beside the apex as
/// decided past the band whatever its value.
#[test]
fn a_wall_within_the_band_of_the_apex_is_never_misread() {
    let eps = super::rows::band().zero();
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let h = [0.1, 0.1, 0.0];
    let span = [(-1.0, 1.0), (-0.9, 1.1)];
    for d in [0.1, 0.9, 3.0, 30.0, 1000.0].map(|k| k * eps) {
        for d in [d, -d] {
            let got = read(&over(pt(0.0, 0.0, d), (x, y), span, h), &cone());
            println!("across the axis, {d:e} m: {got:?}");
            if !refused(&got) {
                let [one] = counted(&got) else {
                    panic!("across the axis, {d:e} m: one component: {got:?}");
                };
                let at = one.witness.expect("its witness") - pt(0.0, 0.0, 0.0);
                match one.shape {
                    ComponentShape::Loop => {
                        assert!(at.norm() <= 2.0 * d.abs() + one.pad, "{got:?}")
                    }
                    ComponentShape::Point => assert!(
                        d.abs() <= 10.0 * eps && at.norm() <= 10.0 * eps + one.pad,
                        "a touch {d:e} m from the apex: {got:?}"
                    ),
                    _ => panic!("across the axis, {d:e} m: {got:?}"),
                }
            }
            let got = read(&over(pt(d, 0.0, 0.0), (y, z), span, h), &cone());
            println!("beside the axis, {d:e} m: {got:?}");
            let across = side(ChartAxis::V, ChartEnd::Low).or(side(ChartAxis::V, ChartEnd::High));
            match &got {
                // Loop-free and uncounted, on the two sides both branches
                // run to.
                Ok(Components::Reaching(reached)) => {
                    assert_eq!(reached.rims()[0], across, "beside the axis, {d:e} m");
                }
                got if refused(got) => {}
                got => {
                    let nodes =
                        |c: &SectionComponent<f64>| c.shape.nodes().iter().flatten().count();
                    let at_nodes: Vec<usize> = counted(got).iter().map(nodes).collect();
                    assert!(
                        at_nodes == [0; 2] || (d.abs() <= 10.0 * eps && at_nodes == [1; 4]),
                        "beside the axis, {d:e} m: {got:?}"
                    );
                }
            }
        }
    }
}

/// **A wall within the band of the apex but not through it answers a
/// section true to the band, or refuses.** The bowed walls across the axis
/// and beside it, `d` from the apex, `d` from a tenth of `ε` to a
/// thousand `ε`, on either side. Across the axis the section is a loop
/// about `d` wide: it may be listed as that loop or as one touch within
/// the band of the apex, never as nothing. Beside the axis it is two arcs
/// about `d` from crossing: it may be listed as the two, or within the
/// band as four meeting at one node, or read loop-free on the two sides
/// they run to, never as fewer.
#[test]
fn a_wall_within_the_band_of_the_apex_is_never_misread() {
    let eps = super::rows::band().zero();
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let h = [0.1, 0.1, 0.0];
    let span = [(-1.0, 1.0), (-0.9, 1.1)];
    for d in [0.1, 0.9, 3.0, 1000.0].map(|k| k * eps) {
        for d in [d, -d] {
            let got = read(&over(pt(0.0, 0.0, d), (x, y), span, h), &cone());
            println!("across the axis, {d:e} m: {got:?}");
            if !refused(&got) {
                let [one] = counted(&got) else {
                    panic!("across the axis, {d:e} m: one component: {got:?}");
                };
                let at = one.witness.expect("its witness") - pt(0.0, 0.0, 0.0);
                match one.shape {
                    ComponentShape::Loop => {
                        assert!(at.norm() <= 2.0 * d.abs() + one.pad, "{got:?}")
                    }
                    ComponentShape::Point => assert!(
                        d.abs() <= 10.0 * eps && at.norm() <= 10.0 * eps + one.pad,
                        "a touch {d:e} m from the apex: {got:?}"
                    ),
                    _ => panic!("across the axis, {d:e} m: {got:?}"),
                }
            }
            let got = read(&over(pt(d, 0.0, 0.0), (y, z), span, h), &cone());
            println!("beside the axis, {d:e} m: {got:?}");
            let across = side(ChartAxis::V, ChartEnd::Low).or(side(ChartAxis::V, ChartEnd::High));
            match &got {
                // Loop-free and uncounted, on the two sides both branches
                // run to.
                Ok(Components::Reaching(reached)) => {
                    assert_eq!(reached.rims()[0], across, "beside the axis, {d:e} m");
                }
                got if refused(got) => {}
                got => {
                    let nodes =
                        |c: &SectionComponent<f64>| c.shape.nodes().iter().flatten().count();
                    let at_nodes: Vec<usize> = counted(got).iter().map(nodes).collect();
                    assert!(
                        at_nodes == [0; 2] || (d.abs() <= 10.0 * eps && at_nodes == [1; 4]),
                        "beside the axis, {d:e} m: {got:?}"
                    );
                }
            }
        }
    }
}

/// `n + 1` stations of `[0, 1]` evenly apart, with as many more graded
/// toward `at` from either side, the nearest `10⁻⁶` from it.
fn stations(n: usize, at: f64) -> Vec<f64> {
    #[allow(clippy::cast_precision_loss)]
    let share = |k: usize| k as f64 / n as f64;
    let mut out: Vec<f64> = (0..=n)
        .flat_map(|k| {
            let d = 10f64.powf(-6.0 * share(k));
            [share(k), at - d, at + d]
        })
        .filter(|x| (0.0..=1.0).contains(x))
        .collect();
    out.sort_by(f64::total_cmp);
    out.dedup();
    out
}

/// The wall's regions by the sign of a form sampled over it.
struct Regions {
    /// How many reach the chart's boundary.
    outer: usize,
    /// How many do not.
    inner: usize,
    /// The sides of the chart the sign changes along.
    crossed: crate::pair_section::ChartReach,
}

/// The regions of `f`'s sign over the grid of the chart whose lines are
/// the [`stations`] of `n` toward `at`, joined along those lines. Grading
/// toward `at`, the chart's nearest point to the apex, keeps the cells
/// small where the regions of one nappe, or the ground between the two,
/// narrow to a neck as thin as the wall's distance from the apex.
fn sampled(f: &dyn Fn(f64, f64) -> f64, n: usize, at: (f64, f64)) -> Regions {
    let (us, vs) = (stations(n, at.0), stations(n, at.1));
    let (nu, nv) = (us.len(), vs.len());
    let inside: Vec<bool> = us
        .iter()
        .flat_map(|&u| vs.iter().map(move |&v| f(u, v) < 0.0))
        .collect();
    let mut seen = vec![false; nu * nv];
    let (mut outer, mut inner) = (0, 0);
    for start in 0..nu * nv {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        let (mut open, mut reaches) = (vec![start], false);
        while let Some(k) = open.pop() {
            let (i, j) = (k / nv, k % nv);
            reaches |= i == 0 || i == nu - 1 || j == 0 || j == nv - 1;
            let beside = [
                (i > 0).then(|| k - nv),
                (i < nu - 1).then(|| k + nv),
                (j > 0).then(|| k - 1),
                (j < nv - 1).then(|| k + 1),
            ];
            for next in beside.into_iter().flatten() {
                if !seen[next] && inside[next] == inside[k] {
                    seen[next] = true;
                    open.push(next);
                }
            }
        }
        if reaches {
            outer += 1;
        } else {
            inner += 1;
        }
    }
    let changes = |len: usize, at: &dyn Fn(usize) -> usize| {
        (1..len).any(|k| inside[at(k - 1)] != inside[at(k)])
    };
    let crossed = [
        (changes(nv, &|k| k), side(ChartAxis::U, ChartEnd::Low)),
        (
            changes(nv, &|k| (nu - 1) * nv + k),
            side(ChartAxis::U, ChartEnd::High),
        ),
        (changes(nu, &|k| k * nv), side(ChartAxis::V, ChartEnd::Low)),
        (
            changes(nu, &|k| k * nv + nv - 1),
            side(ChartAxis::V, ChartEnd::High),
        ),
    ]
    .into_iter()
    .filter(|(crossed, _)| *crossed)
    .fold(crate::pair_section::ChartReach::default(), |r, (_, s)| {
        r.or(s)
    });
    Regions {
        outer,
        inner,
        crossed,
    }
}

/// A drawn unit vector.
fn direction(rng: &mut test_utils::fuzz::Rng) -> Vec3<f64> {
    let z = rng.range(-1.0, 1.0);
    let a = rng.range(0.0, std::f64::consts::TAU);
    let r = (1.0 - z * z).sqrt();
    Vec3::new(r * a.cos(), r * a.sin(), z)
}

/// **A classification agrees with the form sampled over the wall.**
/// Drawn cones (half-angles 0.15 to 1.3 about any axis) against drawn
/// biquadratic walls 0.1 to 2 m across, a point of each at `10⁻²` to 1 m
/// from the apex and every fifth's at `10⁻⁴` to `10⁻²`, so a wall
/// crosses either nappe, both, neither, or passes close by the apex.
/// `φ`'s sign sampled over the wall splits it into regions:
///
/// - a listed section with no node has no more regions than its loops
///   and arcs bound, one more than their count, so a section with no
///   component has one; and each witness lies on the cone within its
///   pad;
/// - a loop-free verdict ([`Components::Reaching`]) has no region off
///   the wall's boundary, and names every side the sign changes along;
///
/// and a refusal is a typed tangency, escalation or unread stretch. A
/// region with a neck thinner than a grid's cell reads as two there, so a
/// count fails only where each of three grids, the finest nine times the
/// first, reads it. A component the grids are too coarse to see fails
/// nothing: the listing is checked for what it omits. Red against the
/// cone's form read as one nappe's.
#[test]
fn a_classification_agrees_with_the_sampled_form() {
    let mut rng = test_utils::fuzz::start("cone-wall-classification");
    let (mut decided, mut cases) = (0, 0);
    for case in 0..test_utils::fuzz::scaled(10) {
        let half = rng.range(0.15, 1.3);
        let apex = pt(
            rng.range(-3.0, 3.0),
            rng.range(-3.0, 3.0),
            rng.range(-3.0, 3.0),
        );
        let axis = direction(&mut rng);
        let k = cone_at(apex, axis, half);
        let e = direction(&mut rng);
        let f = e.cross(direction(&mut rng)).normalize();
        let size = rng.log_uniform(0.1, 2.0);
        let (near, far) = if case % 5 == 4 {
            (1e-4, 1e-2)
        } else {
            (1e-2, 1.0)
        };
        let o = apex + direction(&mut rng) * rng.log_uniform(near, far);
        let mut spans = || {
            let l = -size * rng.range(0.1, 0.9);
            (l, l + size)
        };
        let span = [spans(), spans()];
        let bend = 0.5 / size;
        let h = [
            rng.range(-bend, bend),
            rng.range(-bend, bend),
            rng.range(-bend, bend),
        ];
        let w = over(o, (e, f), span, h);
        let Surface::Nurbs(net) = &w else {
            unreachable!("a wall is a spline")
        };
        let (sin2, cos2) = (half.sin().powi(2), half.cos().powi(2));
        let phi = |u: f64, v: f64| {
            let d = net.eval(u, v) - apex;
            let z = d.dot(axis);
            cos2 * (d.dot(d) - z * z) - sin2 * z * z
        };
        let got = read(&w, &k);
        let what = format!(
            "case {case} (replay {}): apex {apex:?}, axis {axis:?}, half-angle {half}, wall \
             {o:?} + {e:?} × {span:?} × {f:?}, h {h:?}, reads {got:?}",
            test_utils::fuzz::replay()
        );
        cases += 1;
        // The chart's nearest point to the apex, the wall's own plane's.
        let foot =
            |d: Vec3<f64>, (l, r): (f64, f64)| (((apex - o).dot(d) - l) / (r - l)).clamp(0.0, 1.0);
        let foot = (foot(e, span[0]), foot(f, span[1]));
        let first = sampled(&phi, 40, foot);
        let too_many = |over: &dyn Fn(&Regions) -> bool| {
            over(&first) && [120, 360].iter().all(|&n| over(&sampled(&phi, n, foot)))
        };
        match &got {
            Ok(Components::Counted(c)) => {
                decided += 1;
                let bounding = c
                    .iter()
                    .filter(|c| c.shape != ComponentShape::Point)
                    .count();
                assert!(
                    c.iter().any(|c| c.shape.nodes() != [None, None])
                        || !too_many(&|r| r.outer + r.inner > bounding + 1),
                    "{} regions beside {bounding} components: {what}",
                    first.outer + first.inner
                );
                for q in c.iter().filter_map(|c| c.witness.map(|q| (q, c.pad))) {
                    let off = crate::implicit_residual(&k, q.0).abs();
                    assert!(
                        off <= q.1 + super::rows::band().zero(),
                        "a witness {off:e} m off the cone: {what}"
                    );
                }
            }
            Ok(Components::Reaching(reached)) => {
                decided += 1;
                let named = reached.rims()[0];
                assert!(
                    !too_many(&|r| r.inner > 0),
                    "a region off the boundary: {what}"
                );
                let crossed = first.crossed;
                assert_eq!(
                    named.or(crossed),
                    named,
                    "sides {crossed:?} crossed: {what}"
                );
            }
            Ok(Components::Marched) => panic!("a listing is not the march's: {what}"),
            Err(_) => assert!(refused(&got), "no typed refusal: {what}"),
        }
    }
    println!("{decided} of {cases} poses decided");
    assert!(
        2 * decided > cases,
        "only {decided} of {cases} poses decided"
    );
}
