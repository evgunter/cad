//! **Two shared arcs of a sphere read as one run through their vertex**
//! ([`shared_run`]): two circles of [`unit_sphere`] tangent at a point
//! `P` of the meridian `u = 0`, an arc of each, one arriving at `P` and
//! one leaving it, both on the shared cell. Each image is its projected
//! row, which the sphere reads by its enclosures, as a section spline's
//! is.

use super::*;

fn eps() -> f64 {
    geom_core::Tol::witness().eps()
}

/// Two arcs meeting at vertex 1, `P` at latitude `at`: circles of the
/// planes through `P` holding the tangent there, `normals` the planes'
/// normals as angles in the meridian plane (the normal of a level circle
/// is `π/2`).
#[derive(Clone, Copy, Debug)]
struct Arcs {
    at: f64,
    normals: [f64; 2],
    /// How far each arc runs from `P`, in its circle's parameter: the first
    /// leaving `P` toward `u > 0` where positive, the second arriving from
    /// `u < 0` where negative.
    spans: [f64; 2],
    /// The angle the second circle's tangent at `P` is turned by.
    turned: f64,
    plus: bool,
}

/// A straight angle at latitude 0.6, off the poles.
const RUN: Arcs = Arcs {
    at: 0.6,
    normals: [1.1, 2.0],
    spans: [1.0, -1.0],
    turned: 0.0,
    plus: true,
};

impl Arcs {
    fn p(&self) -> Vec3<f64> {
        Vec3::new(self.at.cos(), 0.0, self.at.sin())
    }

    /// The `i`th plane's unit normal, turned toward higher latitude.
    fn normal(&self, i: usize) -> Vec3<f64> {
        let (s, c) = self.normals[i].sin_cos();
        let n = Vec3::new(c, 0.0, s);
        if i == 0 {
            return n;
        }
        let (p, (s, c)) = (self.p(), self.turned.sin_cos());
        n * c + p.cross(n) * s + p * (p.dot(n) * (1.0 - c))
    }

    fn boundary(&self) -> Boundary {
        let s = unit_sphere();
        let p = self.p();
        let up = |w: Vec3<f64>| w.map(iv0);
        let arc = |i: usize| {
            let n = self.normal(i);
            let c = n * n.dot(p);
            let r = (p - c).norm();
            let carrier = Curve3::circle(
                Point3::origin() + up(c),
                up(n),
                geom_core::Size::fixture(iv0(r)),
                up((p - c) * (1.0 / r)),
            );
            let t = self.spans[i];
            let span = if t > 0.0 { (0.0, t) } else { (t, 0.0) };
            let row = geom_brep::chart_pcurve_over(&carrier, iv0(span.0), iv0(span.1), &s, band());
            let far = carrier.eval(iv0(t));
            let v = 2 + i as u64;
            let ends = if t > 0.0 { [1, v] } else { [v, 1] };
            let rim = Rim {
                stated: None,
                key: edge(10 + i as u64),
                arc: Some((carrier, (iv0(span.0), iv0(span.1)))),
                ends: ends.map(vertex),
                uses: vec![Use {
                    // The loop runs on from the second arc into the first.
                    plus: self.plus,
                    image: None,
                    iso: None,
                    curve: row.ok().and_then(|row| ChartCurve::of(row, span, false)),
                }],
                ..Rim::bare()
            };
            (rim, (vertex(v), far))
        };
        let ((e, a), (o, b)) = (arc(0), arc(1));
        Boundary {
            closes: false,
            unmet: None,
            loops: [None; 2],
            corners: Vec::new(),
            sense: geom_brep::FaceSense::ALONG,
            edges: vec![e, o],
            vertices: BTreeMap::from([(vertex(1), Point3::origin() + up(p)), a, b]),
            extent: None,
            outer: None,
            facts: None,
        }
        .with_runs()
        .with_vertex_runs(&[vertex(1)])
    }

    /// The square cell of half-width `h` about `P`, its middle moved by
    /// `by`.
    fn cell(&self, h: f64, by: (f64, f64)) -> ((f64, f64), (f64, f64)) {
        let v = self.at + by.1;
        ((by.0 - h, by.0 + h), (v - h, v + h))
    }

    fn read(&self, cell: ((f64, f64), (f64, f64))) -> Result<SeamRead, String> {
        let (s, b, local) = (unit_sphere(), self.boundary(), both_arcs());
        seam_read(&about_the_seam(&s, &b, &local, 1, cell))
    }
}

/// **The run is read, the face on the side the loop names**: the zero is
/// the first arc run on along the second, wholly on the shared cell (no
/// `past`), the face above it where the loop runs with the arcs and below
/// it where it runs against them. Red if the sphere reads no run
/// (`Structural`), or if the face's side is not the loop's.
#[test]
fn two_shared_arcs_of_a_sphere_are_one_run_on_the_loops_side() {
    for (plus, side) in [(true, Side::YLo), (false, Side::YHi)] {
        let got = Arcs { plus, ..RUN }.read(RUN.cell(0.02, (0.0, 0.0)));
        let got = got.unwrap_or_else(|e| panic!("plus {plus}: presented: {e}"));
        assert_eq!(
            (got.side, got.run, got.past),
            (side, Some(edge(11)), None),
            "plus {plus}"
        );
    }
}

/// [`RUN`]'s face against a partner on the same two arcs in a cell shifted
/// off it, the partner's loop running as `plus` says, both presented.
fn against(plus: bool) -> Outcome {
    let (s, local) = (unit_sphere(), both_arcs());
    let near = Near {
        edges: vec![(0, 0), (1, 1)],
        vertices: vec![vertex(1)],
    };
    let (face, partner) = (RUN.boundary(), Arcs { plus, ..RUN }.boundary());
    let a = about_the_seam(&s, &face, &local, 1, RUN.cell(0.02, (0.0, 0.0)));
    let b = about_the_seam(&s, &partner, &local, 2, RUN.cell(0.02, (0.01, 0.01)));
    for (piece, what) in [(&a, "the face"), (&b, "the partner")] {
        assert!(seam_read(piece).is_ok(), "{what}: {:?}", seam_read(piece));
    }
    certify_pair(&a, &b, &near, band())
}

/// **A partner on the run's other side is parted at the corner**: the
/// sphere continued across the two shared arcs.
#[test]
fn a_partner_across_a_spheres_two_shared_arcs_is_parted() {
    let got = against(!RUN.plus);
    assert!(
        matches!(got, Outcome::Certified { corner: true }),
        "{got:?}"
    );
}

/// **A partner on the run's own side is not**: it overlaps the face. Two
/// faces that cross transversally along both arcs cannot cross again at the
/// vertex, so an overlap is the negative there is at the corner itself.
#[test]
fn a_partner_on_a_spheres_side_of_two_shared_arcs_is_not_parted() {
    let got = against(RUN.plus);
    assert!(!matches!(got, Outcome::Certified { .. }), "{got:?}");
}

/// **What is no run is not read as one.** Each differs from [`RUN`] in the
/// one thing named, and is unread at any depth but where said:
/// - *a decided angle*: the second circle turned at `P` by a
///   thousand times ε: no corner reading;
/// - *a cusp*: the second arc leaves `P` the way the first does. Its lean
///   is zero, as a straight angle's is, and its advance along the columns
///   tells it. Red if [`curve_onward`] does not ask the advance;
/// - *either arc past a turn*: a circle about the pole, over seven
///   radians. Red if [`reaches_under_a_turn`] is not asked of that arc.
#[test]
fn a_spheres_two_shared_arcs_that_are_no_run_are_not_read() {
    let s = unit_sphere();
    let cell = RUN.cell(0.02, (0.0, 0.0));
    let unread = |a: Arcs, what: &str| {
        assert!(
            seam_corner(&s, &a.boundary()).is_none(),
            "{what}: no reading"
        );
        let got = a.read(cell);
        assert!(
            got.as_ref().is_err_and(|e| e.contains("Structural")),
            "{what}: {got:?}"
        );
    };
    unread(
        Arcs {
            turned: 1e3 * eps(),
            ..RUN
        },
        "a decided angle",
    );
    for i in [0, 1] {
        let mut long = RUN;
        // About the pole: the plane's normal near the axis.
        long.normals[i] = 1.5;
        long.spans[i] *= 5.0;
        assert!(
            seam_corner(&s, &long.boundary()).is_some(),
            "arc {i} over five radians: read"
        );
        long.spans[i] *= 1.4;
        unread(long, "an arc over seven radians");
    }
    let cusp = Arcs {
        spans: [1.0, 1.0],
        ..RUN
    };
    assert!(
        matches!(seam_corner(&s, &cusp.boundary()), Some(Reading::Curve)),
        "the lean does not tell a cusp"
    );
    let got = cusp.read(cell);
    assert!(got.is_err(), "the run turns back at the vertex: {got:?}");
}

/// **Two arcs each under a turn, past one together, are read only where
/// their other ends are held off**: both circles about the pole, each arc
/// over four radians, so the two overlap in azimuth from 2.3 radians out.
/// About `P` the run is read. A cell reaching the overlap on one side holds
/// a copy of the arc that comes round there, and is not. Toward `u < 0` it
/// is the read arc's: red if [`graph_read`] does not ask [`apart`] of that
/// arc's own runs. Toward `u > 0` it is the other arc's, whose far end in
/// reach refuses it too.
#[test]
fn a_spheres_run_past_a_turn_together_is_read_only_off_its_other_runs() {
    let round = Arcs {
        normals: [1.5, 1.45],
        spans: [4.0, -4.0],
        ..RUN
    };
    let read = |u: (f64, f64)| round.read((u, round.cell(0.001, (0.0, 0.0)).1));
    let near = read((-0.02, 0.02));
    assert!(near.is_ok(), "about the vertex: {near:?}");
    for (u, what) in [
        ((-0.02, 2.6), "the other arc's copy"),
        ((-2.6, 0.02), "the read arc's copy"),
    ] {
        let got = read(u);
        assert!(
            got.as_ref().is_err_and(|e| e.contains("Local")),
            "{what}: {got:?}"
        );
    }
}

/// **A run a turn long is not read as one**: on [`cylinder`], two arcs of
/// the helix `v = 3u`, four radians either side of vertex 1, each under a
/// turn, each image a spline row. A cell the run crosses within a turn is
/// read. One that the run takes more than a turn of `u` to cross is not:
/// its rectangle would hold points of the face twice. The helix is steep, so
/// neither far end is in the rectangle's reach to refuse it. Red if [`graph_read`]'s `clear` does not
/// refuse a rectangle a turn wide.
#[test]
fn a_run_a_turn_long_in_the_cell_is_not_read() {
    let s = cylinder();
    // The arc from chart point `p` to `q`, over `[0, 1]`.
    let arc = |n: u64, ends: [u64; 2], [p, q]: [(f64, f64); 2]| {
        let m = (0.5 * (p.0 + q.0), 0.5 * (p.1 + q.1));
        let (row, _) = general_net(&[p, m, q], (0.0, 1.0));
        let mut rim = harmonic_rim(
            n,
            ends,
            harmonic([0.0; 2], 1.0, (0.0, 0.0, 0.0)),
            (0.0, 1.0),
        );
        rim.uses[0].curve = ChartCurve::of(row, (0.0, 1.0), false);
        rim
    };
    let b = Boundary {
        closes: false,
        unmet: None,
        loops: [None; 2],
        corners: Vec::new(),
        sense: geom_brep::FaceSense::ALONG,
        edges: vec![
            arc(10, [1, 2], [(0.0, 0.0), (4.0, 12.0)]),
            arc(11, [3, 1], [(-4.0, -12.0), (0.0, 0.0)]),
        ],
        vertices: BTreeMap::from([
            (vertex(1), on_cyl(0.0, 0.0)),
            (vertex(2), on_cyl(4.0, 12.0)),
            (vertex(3), on_cyl(-4.0, -12.0)),
        ]),
        extent: None,
        outer: None,
        facts: None,
    }
    .with_runs()
    .with_vertex_runs(&[vertex(1)]);
    let local = both_arcs();
    let read = |cell| seam_read(&about_the_seam(&s, &b, &local, 1, cell));
    let short = read(((-0.02, 0.02), (-0.02, 0.02)));
    assert!(short.is_ok(), "within a turn: {short:?}");
    let long = read(((-2.5, 2.5), (-11.6, 11.6)));
    assert!(
        long.as_ref().is_err_and(|e| e.contains("Local")),
        "over a turn: {long:?}"
    );
}

/// **A run is not read on a rectangle that reaches a pole**
/// ([`chart_regular`]): `P` five thousandths off the pole. The cell up to
/// the pole is `Local`, one off it is read. Red if [`graph_read`] does not
/// ask it of the run's rectangle. A circle through the pole itself has no
/// bounded azimuth, so its corner is read by nothing.
#[test]
fn a_spheres_run_is_not_read_on_a_rectangle_reaching_a_pole() {
    use core::f64::consts::FRAC_PI_2;
    let near = Arcs {
        at: FRAC_PI_2 - 0.005,
        normals: [0.3, 0.1],
        spans: [0.5, -0.5],
        ..RUN
    };
    let off = near.read(((-0.02, 0.02), (near.at - 0.001, near.at + 0.001)));
    assert!(off.is_ok(), "off the pole: {off:?}");
    let on = near.read(((-0.02, 0.02), (near.at - 0.001, FRAC_PI_2)));
    assert!(
        on.as_ref().is_err_and(|e| e.contains("Local")),
        "up to the pole: {on:?}"
    );
    // The plane through `P` and the pole holding the tangent at `P`; the
    // pole stands half a turn round the circle from `P`.
    let mut through = RUN;
    through.normals[1] = core::f64::consts::FRAC_PI_4 + 0.3;
    through.spans[1] = -4.0;
    assert!(
        seam_corner(&unit_sphere(), &through.boundary()).is_none(),
        "through the pole"
    );
}

/// **The region presented is the face's part of the cell**: over random
/// straight angles and cells about their vertices, every sampled point of
/// the cell is in the rectangle, and is on the face's side of the
/// presented run exactly where it is on the face. The face is read in
/// space, off the two circles' planes, and the run off its two rows, so
/// neither is the other's reading.
#[test]
fn a_spheres_run_presents_the_faces_part_of_the_cell() {
    const CASES: usize = 4;
    const POINTS: usize = 8;
    let mut rng = test_utils::fuzz::start("a_spheres_run");
    let (s, local) = (unit_sphere(), both_arcs());
    let (mut presented, mut inside, mut outside) = (0, 0, 0);
    let cases = test_utils::fuzz::scaled(CASES);
    for case in 0..cases {
        let mut to = |a: f64, b: f64| rng.range(a, b);
        let level = to(-1.0, 1.0);
        let a = Arcs {
            at: level,
            normals: [
                level + core::f64::consts::FRAC_PI_2 + to(-0.9, 0.9),
                level + core::f64::consts::FRAC_PI_2 + to(-0.9, 0.9),
            ],
            spans: [0.5, -0.5],
            plus: case % 2 == 0,
            ..RUN
        };
        let h = to(0.002, 0.03);
        let cell = a.cell(h, (to(-0.9, 0.9) * h, to(-0.9, 0.9) * h));
        let b = a.boundary();
        let piece = about_the_seam(&s, &b, &local, 1, cell);
        let Ok(Presentation::Of(p)) = present_chart(&piece, &[0, 1], &[vertex(1)], band()) else {
            continue;
        };
        let Zero::Curve(side, c) = &p.zero else {
            panic!("{a:?}: the zero is the run");
        };
        presented += 1;
        let next = c.next.as_ref().expect("the second arc's image");
        // The run's height at `u`, by bisection on the row it lies on.
        let height = |u: f64| {
            let (row, far) = if u > 0.0 {
                (c.form.chart(), 0.5)
            } else {
                (next.form.chart(), -0.5)
            };
            let (mut near, mut out) = (0.0, far);
            for _ in 0..30 {
                let m = 0.5 * (near + out);
                if mid(row.at(iv0(m))[0]).abs() < u.abs() {
                    near = m;
                } else {
                    out = m;
                }
            }
            mid(row.at(iv0(near))[1])
        };
        for _ in 0..POINTS {
            let (u, v) = (to(cell.0.0, cell.0.1), to(cell.1.0, cell.1.1));
            let q = Vec3::new(v.cos() * u.cos(), v.cos() * u.sin(), v.sin());
            let n = a.normal(usize::from(u <= 0.0));
            let off = n.dot(q - a.p());
            if off.abs() < 1e-7 {
                continue;
            }
            let on_face = (off > 0.0) == a.plus;
            let above = v > height(u);
            assert!(
                p.x.0 <= u && u <= p.x.1 && p.y.0 <= v && v <= p.y.1,
                "{a:?} {cell:?}: ({u}, {v}) is off R"
            );
            assert_eq!(
                above == (*side == Side::YLo),
                on_face,
                "{a:?} {cell:?}: ({u}, {v}); {}",
                test_utils::fuzz::replay()
            );
            if on_face {
                inside += 1;
            } else {
                outside += 1;
            }
        }
    }
    assert!(
        presented * 4 >= cases * 3 && inside > 0 && outside > 0,
        "{presented} of {cases} presented, {inside} on the face, {outside} off it"
    );
}

/// **Where the lifted carriers are brackets** the run is read while the
/// brackets are fine and refused, never misread, where they are coarse:
/// the vertex's column reading then decides no advance or no bounded
/// reach.
#[test]
fn a_spheres_run_off_brackets_is_read_only_where_they_are_fine() {
    let s = unit_sphere();
    let local = both_arcs();
    let read = |pad: f64| {
        let mut b = RUN.boundary();
        for (i, r) in b.edges.iter_mut().enumerate() {
            let (n, p) = (RUN.normal(i), RUN.p());
            let c = n * n.dot(p);
            let wide = |x: f64| Interval::from_bounds(x - pad, x + pad);
            let r0 = (p - c).norm();
            let carrier = Curve3::circle(
                Point3::origin() + c.map(wide),
                n.map(iv0),
                geom_core::Size::fixture(wide(r0)),
                ((p - c) * (1.0 / r0)).map(iv0),
            );
            let (_, (t0, t1)) = r.arc.clone().expect("an arc");
            r.uses[0].curve = geom_brep::chart_pcurve_over(&carrier, t0, t1, &s, band())
                .ok()
                .and_then(|row| ChartCurve::of(row, (t0.lo(), t1.hi()), false));
            r.arc = Some((carrier, (t0, t1)));
        }
        seam_read(&about_the_seam(
            &s,
            &b,
            &local,
            1,
            RUN.cell(0.02, (0.0, 0.0)),
        ))
    };
    let fine = read(1e-2 * eps());
    assert!(
        fine.as_ref().is_ok_and(|g| g.side == Side::YLo),
        "fine brackets: {fine:?}"
    );
    assert!(read(1e-2).is_err(), "coarse brackets: {:?}", read(1e-2));
}
