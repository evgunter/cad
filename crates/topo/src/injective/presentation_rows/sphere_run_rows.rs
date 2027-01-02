//! **Two shared arcs of a sphere read as one run through their vertex**
//! ([`straight_run`]): two circles of [`unit_sphere`] tangent at a point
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
    /// The longitude of `P`, everything above turned with it.
    lon: f64,
}

/// A straight angle at latitude 0.6, off the poles.
const RUN: Arcs = Arcs {
    at: 0.6,
    normals: [1.1, 2.0],
    spans: [1.0, -1.0],
    turned: 0.0,
    plus: true,
    lon: 0.0,
};

impl Arcs {
    fn p(&self) -> Vec3<f64> {
        self.at_lon(self.at.cos(), self.at.sin())
    }

    /// The vector of the meridian plane of `P`, `out` from the axis and `z` up.
    fn at_lon(&self, out: f64, z: f64) -> Vec3<f64> {
        let (s, c) = self.lon.sin_cos();
        Vec3::new(out * c, out * s, z)
    }

    /// The `i`th plane's unit normal, turned toward higher latitude.
    fn normal(&self, i: usize) -> Vec3<f64> {
        let (s, c) = self.normals[i].sin_cos();
        let n = self.at_lon(c, s);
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
                arc: Some(RunEdge::new(carrier, (iv0(span.0), iv0(span.1)))),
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
            walk: None,
            facts: None,
            posed: false,
        }
        .with_tier_3_read()
    }

    /// The square cell of half-width `h` about `P`, its middle moved by
    /// `by`.
    fn cell(&self, h: f64, by: (f64, f64)) -> ((f64, f64), (f64, f64)) {
        let v = self.at + by.1;
        let u = self.lon + by.0;
        ((u - h, u + h), (v - h, v + h))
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
/// They can cross again in a cell of finite size about it
/// (`shared_run_rows`' `a_second_crossing_beside_the_junction_is_not_parted`).
#[test]
fn a_partner_on_a_spheres_side_of_two_shared_arcs_is_not_parted() {
    let got = against(RUN.plus);
    assert!(!matches!(got, Outcome::Certified { .. }), "{got:?}");
}

/// **Two faces that both run on past the one edge they share are not
/// parted** ([`past_read`]): [`against`]'s two faces, on opposite sides of
/// the run and parted where they share both arcs, share the first alone.
/// Each is presented, its zero past the vertex along the second arc, which
/// is then no shared cell's though both faces reach it: the pair could
/// meet there. Red if a past curve is read against a partner whose zero is
/// past the shared cell too.
#[test]
fn two_faces_running_on_past_the_edge_they_share_are_not_parted() {
    let (s, local) = (unit_sphere(), both_arcs());
    let near = Near {
        edges: vec![(0, 0)],
        vertices: vec![vertex(1)],
    };
    let (face, partner) = (
        RUN.boundary(),
        Arcs {
            plus: !RUN.plus,
            ..RUN
        }
        .boundary(),
    );
    let a = about_the_seam(&s, &face, &local, 1, RUN.cell(0.02, (0.0, 0.0)));
    let b = about_the_seam(&s, &partner, &local, 2, RUN.cell(0.02, (0.01, 0.01)));
    for (piece, what) in [(&a, "the face"), (&b, "the partner")] {
        let got = seam_read_on(piece, &[0]);
        assert!(
            got.as_ref()
                .is_ok_and(|g| (g.run, g.past) == (Some(edge(11)), Some(vertex(1)))),
            "{what} runs on past the vertex: {got:?}"
        );
    }
    let got = certify_pair(&a, &b, &near, band());
    assert!(!matches!(got, Outcome::Certified { .. }), "{got:?}");
}

/// **What is no run is not read as one.** Each differs from [`RUN`] in the
/// one thing named, and is unread at any depth:
/// - *a decided angle*: the second circle turned at `P` by a
///   thousand times ε: no corner reading;
/// - *either arc past a turn*: a circle about the pole, over seven
///   radians. Red if [`straight_run`] does not ask that arc's reach.
///
/// A cusp has a reading, its lean being a straight angle's, and is told by
/// its advance (`shared_run_rows`' `a_cusp_of_two_shared_edges_is_no_run`).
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
/// its rectangle would hold points of the face twice. The helix is steep,
/// so neither far end is in the rectangle's reach to refuse it. Red if
/// [`graph_read`]'s `clear` does not refuse a rectangle a turn wide.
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
        walk: None,
        facts: None,
        posed: false,
    }
    .with_tier_3_read();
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
/// chart row at all, its azimuth jumping there, so its corner is read by
/// nothing whatever [`straight_run`] would say of it.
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
    let b = through.boundary();
    assert!(
        b.edges[1].uses[0].curve.is_none(),
        "no row through the pole"
    );
    assert!(
        seam_corner(&unit_sphere(), &b).is_none(),
        "through the pole"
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
            let (_, (t0, t1)) = r.curve_and_span().expect("an arc");
            r.uses[0].curve = geom_brep::chart_pcurve_over(&carrier, t0, t1, &s, band())
                .ok()
                .and_then(|row| ChartCurve::of(row, (t0.lo(), t1.hi()), false));
            r.arc = Some(RunEdge::new(carrier, (t0, t1)));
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

/// What the cell of half-width `h` about `P` is read as with the first arc
/// alone shared, and the pieces of the second read on the way.
fn alone(arcs: &Arcs, h: f64) -> (Result<SeamRead, String>, usize) {
    let (s, b, local) = (unit_sphere(), arcs.boundary(), both_arcs());
    let before = super::super::NEXT_EDGE_PIECES.get();
    let cell = arcs.cell(h, (0.0, 0.0));
    let got = seam_read_on(&about_the_seam(&s, &b, &local, 1, cell), &[0]);
    (got, super::super::NEXT_EDGE_PIECES.get() - before)
}

/// **A next edge that all but keeps to its meridian is not walked.** The arc
/// read has no form past the vertex, and past it no arm reads a corner of two
/// curves on a sphere, so the one thing asked of the next edge is whether the
/// corner is reflex, which its piece at the vertex tells ([`leaves_reflex`]).
/// The next edge is a great circle turned a ten-thousandth off the meridian of
/// `P`, so its azimuth's rate is about that, of terms that cancel off longitude
/// zero: its sign is told over no piece much longer than that, and asked one
/// advance over the cell the edge takes 3,275 pieces. Red where the walk goes on
/// past the vertex. No nearer the meridian: a great circle ten ε off the pole
/// has no chart curve.
#[test]
fn a_next_edge_by_its_meridian_is_read_at_the_vertex_alone() {
    use core::f64::consts::FRAC_PI_2;
    for (quarter, span) in [(FRAC_PI_2, 1.0), (-FRAC_PI_2, -1.0)] {
        for off in [1e-4, -1e-4] {
            let arcs = Arcs {
                normals: [1.6, RUN.at + FRAC_PI_2],
                spans: [1.0, span],
                turned: quarter + off,
                lon: 0.7,
                ..RUN
            };
            let (got, read) = alone(&arcs, 0.2);
            assert!(got.is_ok(), "{quarter}, {off}: {got:?}");
            assert!((1..=8).contains(&read), "{quarter}, {off}: {read} pieces");
        }
    }
}
