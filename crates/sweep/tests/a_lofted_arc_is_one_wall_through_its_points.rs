//! **A loft's wall interpolates its sections' points, and an arc is one
//! wall of it** (`crates/sweep/README.md`, "What a loft's wall is"). Each
//! body here is held to that definition computed from the outlines alone:
//! a line and a circle's arc in closed form, the Lagrange basis over the
//! loft's own section parameters, and a Gauss rule. Nothing of the
//! kernel's nets enters it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, TAU};

use geom_core::{Arc2, Point2, Tol};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop, Segment};
use sweep::test_support::{brick, finished, stacked_at};
use sweep::{Lofted, Section, loft_body};

type P2 = (f64, f64);

/// One segment of a section's outline.
#[derive(Clone, Copy)]
enum Side {
    /// From, to.
    Line(P2, P2),
    /// Centre, radius, start angle, sweep.
    Arc(P2, f64, f64, f64),
}

impl Side {
    /// The arc from `a` to `b` through `sweep`, counterclockwise.
    fn bulged(a: P2, b: P2, sweep: f64) -> Self {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let chord = dx.hypot(dy);
        let r = chord / (2.0 * (sweep / 2.0).sin());
        let rise = r * (sweep / 2.0).cos();
        let c = (
            f64::midpoint(a.0, b.0) - dy / chord * rise,
            f64::midpoint(a.1, b.1) + dx / chord * rise,
        );
        Self::Arc(c, r, (a.1 - c.1).atan2(a.0 - c.0), sweep)
    }

    /// The point at `u` and its derivative: a line's affine map, and the
    /// parameter an arc's standard rational quadratics run at, in equal
    /// pieces of at most 17/16 of a quarter turn.
    fn at(self, u: f64) -> (P2, P2) {
        match self {
            Self::Line(a, b) => {
                let d = (b.0 - a.0, b.1 - a.1);
                ((a.0 + u * d.0, a.1 + u * d.1), d)
            }
            Self::Arc(c, r, start, sweep) => {
                let m = (sweep.abs() / (FRAC_PI_2 * 1.0625)).ceil().max(1.0);
                let k = (u * m).floor().clamp(0.0, m - 1.0);
                let (h, x) = (sweep / m, 2.0 * (u * m - k) - 1.0);
                let q = (h / 4.0).tan();
                let t = start + (k + 0.5) * h + 2.0 * (x * q).atan();
                let rate = 4.0 * q * m / (1.0 + (x * q).powi(2));
                (
                    (c.0 + r * t.cos(), c.1 + r * t.sin()),
                    (-r * rate * t.sin(), r * rate * t.cos()),
                )
            }
        }
    }
}

/// A loft of coaxial sections at heights `zs`, one loop each, skinned at
/// the greatest degree, where the interpolation's basis is Lagrange's.
struct Case {
    what: &'static str,
    sections: Vec<Section>,
    zs: Vec<f64>,
    outlines: Vec<Vec<Side>>,
    /// The degree around each segment that the rule gives.
    degrees: Vec<usize>,
}

/// The square of half-side `r` whose +x side is an arc of `degrees`, a line
/// at 0.
fn square_with_arc(r: f64, degrees: f64) -> (Section, Vec<Side>) {
    let q = [(-r, -r), (r, -r), (r, r), (-r, r)];
    let sweep = degrees.to_radians();
    let sides = (0..4)
        .map(|i| match (q[i], q[(i + 1) % 4]) {
            (a, b) if i == 1 && degrees != 0.0 => Side::bulged(a, b, sweep),
            (a, b) => Side::Line(a, b),
        })
        .collect();
    let bulge = |i| if i == 1 { (sweep / 4.0).tan() } else { 0.0 };
    let chain = (0..4)
        .map(|i| (Point2::new(q[i].0, q[i].1), bulge(i)))
        .collect();
    (vec![bulge_loop(chain)], sides)
}

fn with_arcs(what: &'static str, sweeps: &[f64], degree: usize) -> Case {
    let (sections, outlines) = sweeps.iter().map(|&d| square_with_arc(1.0, d)).unzip();
    #[allow(clippy::cast_precision_loss)]
    let zs = (0..sweeps.len()).map(|i| i as f64).collect();
    Case {
        what,
        sections,
        zs,
        outlines,
        degrees: vec![1, degree, 1, 1],
    }
}

/// Unit discs cut by an upright chord, each keeping an arc of `sweeps`
/// degrees.
fn dees(what: &'static str, sweeps: &[f64], degree: usize) -> Case {
    let (sections, outlines) = sweeps
        .iter()
        .map(|&d| {
            let half = d.to_radians() / 2.0;
            let (a, b) = ((half.cos(), -half.sin()), (half.cos(), half.sin()));
            let chain = vec![
                (Point2::new(a.0, a.1), (half / 2.0).tan()),
                (Point2::new(b.0, b.1), 0.0),
            ];
            let arc = Side::Arc((0.0, 0.0), 1.0, -half, 2.0 * half);
            (vec![bulge_loop(chain)], vec![arc, Side::Line(b, a)])
        })
        .unzip();
    #[allow(clippy::cast_precision_loss)]
    let zs = (0..sweeps.len()).map(|i| i as f64).collect();
    Case {
        what,
        sections,
        zs,
        outlines,
        degrees: vec![degree, 1],
    }
}

/// Circles of radii 1, 1.3 and 0.9, each drawn as `arcs` equal arcs.
fn circles(what: &'static str, arcs: u32, degree: usize) -> Case {
    let turn = TAU / f64::from(arcs);
    let (sections, outlines) = [1.0, 1.3, 0.9]
        .iter()
        .map(|&r| {
            let sides = (0..arcs)
                .map(|i| Side::Arc((0.0, 0.0), r, 1.0 + f64::from(i) * turn, turn))
                .collect::<Vec<_>>();
            let table = (0..arcs).map(|i| {
                let t = 1.0 + f64::from(i) * turn;
                let arc = Arc2 {
                    centre: Point2::new(0.0, 0.0),
                    radius: r,
                    sweep: turn,
                };
                (Point2::new(r * t.cos(), r * t.sin()), Segment::Arc(arc))
            });
            let lp = <ProfileLoop<f64> as RawLoop<f64>>::new(table.collect::<Vec<_>>());
            (vec![lp], sides)
        })
        .unzip();
    Case {
        what,
        sections,
        zs: vec![0.0, 1.0, 2.0],
        outlines,
        degrees: vec![degree; arcs as usize],
    }
}

fn cases() -> Vec<Case> {
    vec![
        // The tracker row's fixture: three angles, one of them in two pieces.
        with_arcs("60, 170, 110 degrees", &[60.0, 170.0, 110.0], 7),
        with_arcs("60 and 170 degrees", &[60.0, 170.0], 5),
        // A narrow arc beside one of four pieces.
        dees("discs cut to 80 and 300 degrees", &[80.0, 300.0], 5),
        // Four sections of two angles.
        with_arcs("60, 170, 170, 60 degrees", &[60.0, 170.0, 170.0, 60.0], 5),
        // A straight side beside arcs, first and between.
        with_arcs("a line, 170, 110 degrees", &[0.0, 170.0, 110.0], 6),
        with_arcs("60 degrees, a line, 60 degrees", &[60.0, 0.0, 60.0], 3),
        // One weight and one piece: no raise.
        with_arcs("60 degrees throughout", &[60.0, 60.0, 60.0], 2),
        circles("a circle of three arcs", 3, 3),
        circles("a circle of two arcs", 2, 3),
        circles("a circle of one arc", 1, 3),
    ]
}

fn build(c: &Case) -> Lofted<f64> {
    let tol = Tol::witness();
    loft_body::<f64>(
        &c.sections,
        &stacked_at(&c.zs),
        &sweep::LoftMatch::InOrder,
        c.zs.len() - 1,
        tol,
    )
    .unwrap_or_else(|e| panic!("{}: the loft builds: {e:?}", c.what))
}

/// `L_k(v)` and its derivative over the nodes `vs`.
fn lagrange(vs: &[f64], k: usize, v: f64) -> (f64, f64) {
    let others = || (0..vs.len()).filter(move |&j| j != k);
    let factor = |j: usize| (v - vs[j]) / (vs[k] - vs[j]);
    let value = others().map(factor).product();
    let slope = others()
        .map(|i| others().filter(|&j| j != i).map(factor).product::<f64>() / (vs[k] - vs[i]))
        .sum();
    (value, slope)
}

/// The definition's point and its two partials on segment `j`.
fn defined(c: &Case, vs: &[f64], j: usize, u: f64, v: f64) -> [[f64; 3]; 3] {
    let mut out = [[0.0; 3]; 3];
    for (k, &z) in c.zs.iter().enumerate() {
        let ((x, y), (dx, dy)) = c.outlines[k][j].at(u);
        let (l, dl) = lagrange(vs, k, v);
        for (row, (w, p)) in
            out.iter_mut()
                .zip([(l, [x, y, z]), (l, [dx, dy, 0.0]), (dl, [x, y, z])])
        {
            for (o, p) in row.iter_mut().zip(p) {
                *o += w * p;
            }
        }
    }
    out
}

/// Eight Gauss points on `[0, 1]`.
fn gauss() -> [(f64, f64); 8] {
    let half = [
        (0.183_434_642_495_649_8, 0.362_683_783_378_362),
        (0.525_532_409_916_329, 0.313_706_645_877_887_3),
        (0.796_666_477_413_626_7, 0.222_381_034_453_374_5),
        (0.960_289_856_497_536_3, 0.101_228_536_290_376_3),
    ];
    core::array::from_fn(|i| {
        let (x, w) = half[i / 2];
        let side = if i % 2 == 0 { 0.5 } else { -0.5 };
        (0.5 + side * x, 0.5 * w)
    })
}

/// The most that [`defined_volume`] is off by its own roundings (m³): it sums
/// some ten thousand terms, and a whole wall's volume is read closer.
const OWN: f64 = 1e-11;

/// **The definition's volume**, from the outlines: the area `½∮(x dy − y
/// dx)` at each height, over the height. `u` is cut at twelfths and finer,
/// so no piece of any arc's writing is split by a panel.
fn defined_volume(c: &Case, vs: &[f64], v_range: (f64, f64)) -> f64 {
    const ACROSS: u32 = 48;
    const ALONG: u32 = 6;
    let mut volume = 0.0;
    for j in 0..c.outlines[0].len() {
        for iu in 0..ACROSS {
            for iv in 0..ALONG {
                for (gu, wu) in gauss() {
                    for (gv, wv) in gauss() {
                        let u = (f64::from(iu) + gu) / f64::from(ACROSS);
                        let t = (f64::from(iv) + gv) / f64::from(ALONG);
                        let v = v_range.0 + (v_range.1 - v_range.0) * t;
                        let [p, du, dv] = defined(c, vs, j, u, v);
                        volume += wu * wv / f64::from(ACROSS * ALONG)
                            * (v_range.1 - v_range.0)
                            * 0.5
                            * (p[0] * du[1] - p[1] * du[0])
                            * dv[2];
                    }
                }
            }
        }
    }
    volume
}

fn volume(body: &topo::AtRestBody<f64>) -> (f64, f64) {
    let tol = Tol::witness();
    let m = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .expect("the body is measured")
        .enclosure;
    (m.volume, m.volume_pad)
}

/// **Every segment is one wall, at the rule's degree, and every point of it
/// is the definition's**, at each case and at 33 × 17 places a wall. The
/// slack is rounding's, and not ε's: the wall is exact. A circle of one arc
/// is that wall in two halves, each read on its own part of the segment.
#[test]
fn every_wall_is_the_interpolant_of_its_sections_points() {
    for c in cases() {
        let l = build(&c);
        for (j, subs) in l.side_faces[0].iter().enumerate() {
            let halves = if c.degrees.len() == 1 { 2 } else { 1 };
            assert_eq!(subs.len(), halves, "{}: segment {j}'s walls", c.what);
            for (q, slabs) in (0u8..).zip(subs) {
                let wall = match l.body.face_surface(slabs[0].unwrap()) {
                    Ok(geom::Surface::Nurbs(n)) => n,
                    other => panic!("{}: a wall is a spline: {other:?}", c.what),
                };
                let knots = wall.knot_values_u();
                assert_eq!(knots.degree(), c.degrees[j], "{}: segment {j}", c.what);
                assert_eq!(
                    knots.structure().crease_runs().count(),
                    0,
                    "{}: segment {j} has no joint in its knots",
                    c.what
                );
                for iu in 0..=32 {
                    for iv in 0..=16 {
                        let (u, v) = (f64::from(iu) / 32.0, f64::from(iv) / 16.0);
                        let got = wall.eval(u, v);
                        #[allow(clippy::cast_precision_loss)]
                        let along = (f64::from(q) + u) / halves as f64;
                        let [want, ..] = defined(&c, &l.section_params, j, along, v);
                        let off = (got.x - want[0])
                            .hypot(got.y - want[1])
                            .hypot(got.z - want[2]);
                        assert!(
                            off <= 2e-14,
                            "{}: segment {j} at ({u}, {v}) is {off:e} from its definition",
                            c.what
                        );
                    }
                }
            }
        }
        let joints = usize::from(c.degrees.len() == 1);
        assert!(
            l.joint_edges[0].iter().all(|at| at.len() == joints),
            "{}: no seam inside a segment, but where a circle of one arc is cut",
            c.what
        );
    }
}

/// **A last bit in one bulge does not change the body.** Four sections of
/// three angles are at the limit of degree, and four angles pass it. Where
/// the fourth is the first but for its last bits, the wall is still one, of
/// the same degree, and the body has the definition's volume. Red where equal
/// angles are told bit for bit alone: the arc is then two walls or another
/// surface, and the first body measures 14.7034 for 14.6800.
#[test]
fn a_last_bit_in_one_bulge_does_not_change_the_body() {
    for (sweeps, degree) in [
        ([60.0, 170.0, 110.0, 60.0], 7),
        ([90.0, 30.0, 60.0, 90.0], 6),
        ([30.0, 50.0, 40.0, 30.0], 6),
    ] {
        for bits in [0, 1, 4] {
            let mut case = with_arcs("three angles and a rounding", &sweeps, degree);
            let bulge = (0..bits).fold((sweeps[3].to_radians() / 4.0).tan(), |b, _| b.next_up());
            case.sections[3] = vec![bulge_loop(vec![
                (Point2::new(-1.0, -1.0), 0.0),
                (Point2::new(1.0, -1.0), bulge),
                (Point2::new(1.0, 1.0), 0.0),
                (Point2::new(-1.0, 1.0), 0.0),
            ])];
            let l = build(&case);
            assert_eq!(
                l.side_faces[0][1].len(),
                1,
                "{sweeps:?}, {bits} bits: one wall"
            );
            let face = l.side_faces[0][1][0][0].unwrap();
            let Ok(geom::Surface::Nurbs(wall)) = l.body.face_surface(face) else {
                panic!("a wall is a spline")
            };
            assert_eq!(
                wall.knot_values_u().degree(),
                degree,
                "{sweeps:?}, {bits} bits"
            );
            let want = defined_volume(&case, &l.section_params, (0.0, 1.0));
            let (got, pad) = volume(&l.body);
            let most = 1e-4 + 1e4 * Tol::witness().eps();
            assert!(
                (got - want).abs() <= pad + OWN && pad < most,
                "{sweeps:?}, {bits} bits: {got} ± {pad} against {want}"
            );
        }
    }
}

/// **Each body's volume is the definition's**, within its own certified
/// half-width, and it finishes: `loft_body` hands back a body at rest.
#[test]
fn every_body_has_the_volume_of_its_definition() {
    for c in cases() {
        let l = build(&c);
        let want = defined_volume(&c, &l.section_params, (0.0, 1.0));
        let (got, pad) = volume(&l.body);
        assert!(
            (got - want).abs() <= pad + OWN * want && pad <= 1e-2 * want,
            "{}: volume {got} ± {pad}, defined {want}",
            c.what
        );
    }
}

/// **Past the limit of degree a loft keeps the wall that interpolates
/// weighted control points**, so a loft that built before the exact wall
/// still builds: four narrow arcs of four angles would need degree 8. It is
/// one wall of degree 2, and off the definition between its sections.
#[test]
fn a_loft_past_the_limit_still_builds() {
    let c = with_arcs("30, 50, 40, 60 degrees", &[30.0, 50.0, 40.0, 60.0], 2);
    let l = build(&c);
    let wall = match l.body.face_surface(l.side_faces[0][1][0][0].unwrap()) {
        Ok(geom::Surface::Nurbs(n)) => n,
        other => panic!("a wall is a spline: {other:?}"),
    };
    assert_eq!(wall.knot_values_u().degree(), 2);
    let off = |v: f64| {
        let got = wall.eval(0.25, v);
        let [want, ..] = defined(&c, &l.section_params, 1, 0.25, v);
        (got.x - want[0]).hypot(got.y - want[1])
    };
    for &v in &l.section_params {
        assert!(off(v) < 1e-14, "it holds each section");
    }
    let between = f64::midpoint(l.section_params[0], l.section_params[1]);
    let apart = off(between);
    assert!(apart > 1e-6, "another surface between them, by {apart:e}");
}

/// **At v-degree 1 each slab is written from its own two sections**: a
/// slab between two sections of one narrow angle is a quadratic, whatever
/// the third section holds, and the body's volume is the slabs' own.
#[test]
fn each_slab_is_written_from_its_own_sections() {
    let tol = Tol::witness();
    let c = with_arcs("60, 60, 170 degrees", &[60.0, 60.0, 170.0], 2);
    let l = loft_body::<f64>(
        &c.sections,
        &stacked_at(&c.zs),
        &sweep::LoftMatch::InOrder,
        1,
        tol,
    )
    .expect("the slabs build");
    let degrees: Vec<usize> = l.side_faces[0][1][0]
        .iter()
        .map(|f| match l.body.face_surface(f.unwrap()) {
            Ok(geom::Surface::Nurbs(n)) => n.knot_values_u().degree(),
            other => panic!("a wall is a spline: {other:?}"),
        })
        .collect();
    assert_eq!(degrees, vec![2, 5]);
    let want: f64 = (0..2)
        .map(|s| {
            let slab = Case {
                what: "a slab",
                sections: c.sections[s..s + 2].to_vec(),
                zs: c.zs[s..s + 2].to_vec(),
                outlines: c.outlines[s..s + 2].to_vec(),
                degrees: vec![],
            };
            defined_volume(&slab, &[0.0, 1.0], (0.0, 1.0))
        })
        .sum();
    let (got, pad) = volume(&l.body);
    assert!(
        (got - want).abs() <= pad + OWN * want,
        "{got} ± {pad}, {want}"
    );
}

/// What the definition's body has inside the notch `x ≥ x0`, `y` in `y`,
/// `z` from `z0` to its top: at each `(y, z)` the walls' greatest `x` there,
/// found on the definition's own sections.
fn defined_notch(c: &Case, vs: &[f64], (x0, y, z0): (f64, (f64, f64), f64)) -> f64 {
    let height = |v: f64| defined(c, vs, 0, 0.0, v)[0][2];
    let v0 = bisected((0.0, 1.0), |v| height(v) - z0);
    let reach = |y: f64, v: f64| {
        let at = |j: usize, u: f64| defined(c, vs, j, u, v)[0];
        let mut out = f64::NEG_INFINITY;
        for j in 0..c.outlines[0].len() {
            for i in 0..64 {
                let (a, b) = (f64::from(i) / 64.0, f64::from(i + 1) / 64.0);
                let off = |u: f64| at(j, u)[1] - y;
                if (off(a) < 0.0) != (off(b) < 0.0) {
                    out = out.max(at(j, bisected((a, b), off))[0]);
                }
            }
        }
        out
    };
    let mut volume = 0.0;
    for i in 0..4 {
        for (gy, wy) in gauss() {
            for (gv, wv) in gauss() {
                let at_y = y.0 + (y.1 - y.0) * (f64::from(i) + gy) / 4.0;
                let v = v0 + (1.0 - v0) * gv;
                let rise = defined(c, vs, 0, 0.0, v)[2][2];
                volume += wy * wv * (y.1 - y.0) / 4.0 * (1.0 - v0) * rise * (reach(at_y, v) - x0);
            }
        }
    }
    volume
}

/// The zero of `f` between the ends, which it changes sign over.
fn bisected((mut a, mut b): (f64, f64), f: impl Fn(f64) -> f64) -> f64 {
    let low = f(a) < 0.0;
    for _ in 0..60 {
        let m = f64::midpoint(a, b);
        if (f(m) < 0.0) == low {
            a = m;
        } else {
            b = m;
        }
    }
    f64::midpoint(a, b)
}

/// The body a case gives, and it notched across its top rim: both measured,
/// meshed closed, and held to the definition.
fn notched(c: &Case) {
    let tol = Tol::witness();
    let l = build(c);
    let whole = defined_volume(c, &l.section_params, (0.0, 1.0));
    let y = (-0.21, 0.17);
    let top = c.zs[c.zs.len() - 1];
    let tool = finished(
        "the notch",
        brick::<f64>((0.5, 3.0), y, (top - 0.4, top + 0.5), tol),
        tol,
    );
    let cut = topo::boolean::subtract(&l.body, &tool, tol)
        .unwrap_or_else(|e| panic!("{}: the notch cuts: {e:?}", c.what));
    let cut = &cut.body().expect("a body is left").body;
    let left = whole - defined_notch(c, &l.section_params, (0.5, y, top - 0.4));
    for (what, body, want) in [("whole", &l.body, whole), ("notched", cut, left)] {
        let (got, pad) = volume(body);
        assert!(
            (got - want).abs() <= pad + 1e-9 * want && pad <= 1e-2 * want,
            "{}, {what}: volume {got} ± {pad}, defined {want}",
            c.what
        );
        let mesh = mesh::tessellate(body, 5e-3, tol)
            .unwrap_or_else(|e| panic!("{}, {what}: meshes: {e:?}", c.what));
        mesh::validate::check_mesh(&mesh)
            .unwrap_or_else(|e| panic!("{}, {what}: a closed mesh: {e:?}", c.what));
        let v = mesh::validate::signed_volume(&mesh);
        assert!(
            (v - want).abs() <= 2e-3 * want,
            "{}, {what}: the mesh holds {v}, defined {want}",
            c.what
        );
    }
}

/// **A cut across a wide wall's rim leaves what the definition leaves**: the
/// tracker row's three angles, at the limit of degree.
#[test]
fn a_loft_of_three_angles_is_cut_across_its_rim() {
    notched(&with_arcs("60, 170, 110 degrees", &[60.0, 170.0, 110.0], 7));
}

/// A circle of one arc, whose one wall closes on itself.
#[test]
fn a_loft_of_one_arc_circles_is_cut_across_its_rim() {
    notched(&circles("a circle of one arc", 1, 3));
}

/// A line's rim on a wall that is an arc in the other sections.
#[test]
fn a_loft_ending_on_a_line_beside_arcs_is_cut_across_its_rim() {
    notched(&with_arcs(
        "110, 170 degrees, a line",
        &[110.0, 170.0, 0.0],
        6,
    ));
}
