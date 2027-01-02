//! **An elliptic wall is read wherever its round twin is**: each row takes
//! one body on a circular wall, whose answer is settled, and the same body
//! with the section stretched along one axis, which keeps every contact
//! and every crossing of it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, Tol, Vec3};
use step_import::{ImportOptions, StepImport, StepImportError, import_step};
use sweep::test_support::brick;
use topo::test_support::stands_as_recorded;
use topo::{AtRestBody, Body, Built, Cell, EdgeKey, FaceKey, ValidationError};

fn import(text: &str) -> Result<AtRestBody<f64>, StepImportError> {
    match import_step(text, &ImportOptions::default(), Tol::witness())? {
        StepImport::Solid { body, .. } => Ok(body),
        StepImport::Wireframe { .. } => panic!("the file states a solid"),
    }
}

/// `body`'s conic walls are all of one kind: circular where `round`, and
/// elliptic where not.
fn assert_walls(what: &str, body: &Body<f64>, round: bool) {
    use geom::SurfaceKind::{Cylinder, EllipticCylinder};
    let count = |want| {
        body.faces()
            .filter(|(_, f)| body.get_surface(f.surface).unwrap().kind() == want)
            .count()
    };
    let (circular, elliptic) = (count(Cylinder), count(EllipticCylinder));
    let (kept, other) = if round {
        (circular, elliptic)
    } else {
        (elliptic, circular)
    };
    assert!(
        kept > 0 && other == 0,
        "{what}: {circular} circular, {elliptic} elliptic"
    );
}

/// **A void pinched against its block's side is refused**: its wall touches
/// the side along a ruling, material on both sides and no edge on it.
///
/// `census::sweep_same_solid_tangent_lines` skips a pair that
/// `geom_brep::tangent_locus_kinds` does not name.
#[test]
fn a_void_pinched_on_its_blocks_side_is_refused() {
    for (what, text) in [
        (
            "round",
            include_str!("fixtures/elliptic-wall/void_tangent_round.stp"),
        ),
        (
            "oval",
            include_str!("fixtures/elliptic-wall/void_tangent_oval.stp"),
        ),
    ] {
        match import(text) {
            Ok(_) => panic!("{what}: a pinched body imports as valid"),
            Err(e) => assert!(e.to_string().contains("pinched together"), "{what}: {e}"),
        }
    }
}

/// The body with its void's axis at `y`, in a file read to the run's ε.
fn void_at(text: &str, y: f64) -> String {
    let eps = Tol::witness().eps();
    let moved = text.replace(", 2.0, ", &format!(", {y:?}, ")).replace(
        "LENGTH_MEASURE(1.E-09)",
        &format!("LENGTH_MEASURE({eps:E})"),
    );
    assert_ne!(moved, text, "the fixture states the void's axis at 2");
    moved
}

/// **A void a hair short of its block's side is refused as undecided, and
/// one clear of it imports.**
#[test]
fn a_void_a_hair_short_of_its_blocks_side_is_undecided() {
    let eps = Tol::witness().eps();
    for (what, text) in [
        (
            "round",
            include_str!("fixtures/elliptic-wall/void_tangent_round.stp"),
        ),
        (
            "oval",
            include_str!("fixtures/elliptic-wall/void_tangent_oval.stp"),
        ),
    ] {
        assert!(
            import(&void_at(text, 2.0 - 3.0 * eps)).is_err(),
            "{what}: 3 ε"
        );
        let clear = import(&void_at(text, 2.0 - 1e3 * eps))
            .unwrap_or_else(|e| panic!("{what}: 1000 ε clear: {e}"));
        assert_walls(what, &clear, what == "round");
    }
}

/// **A plug's side that runs on past the bore it left is an overlap**, and
/// one that ends on the bore rests in it.
///
/// `census::wall_comes_back` answers `false`, which its caller reads as
/// clear, for any face or wall that is no circular cylinder.
#[test]
fn a_plug_through_the_far_side_of_its_bore_is_an_overlap() {
    for (what, bore, plug, x, overlaps) in [
        (
            "round, flush",
            include_str!("fixtures/elliptic-wall/bore_round.stp"),
            include_str!("fixtures/elliptic-wall/plug_flush_round.stp"),
            0.6,
            false,
        ),
        (
            "round, past",
            include_str!("fixtures/elliptic-wall/bore_round.stp"),
            include_str!("fixtures/elliptic-wall/plug_past_round.stp"),
            0.6,
            true,
        ),
        (
            "oval, flush",
            include_str!("fixtures/elliptic-wall/bore_oval.stp"),
            include_str!("fixtures/elliptic-wall/plug_flush_oval.stp"),
            0.75,
            false,
        ),
        (
            "oval, past",
            include_str!("fixtures/elliptic-wall/bore_oval.stp"),
            include_str!("fixtures/elliptic-wall/plug_past_oval.stp"),
            0.75,
            true,
        ),
    ] {
        assert_walls(what, &import(bore).unwrap(), what.starts_with("round"));
        let found = plugged(bore, plug, x);
        if overlaps {
            assert!(
                matches!(found[..], [ValidationError::TouchInterference { .. }]),
                "{what}: {found:?}"
            );
        } else {
            assert!(found.is_empty(), "{what}: {found:?}");
        }
    }
}

/// What the gate finds of `plug` in `bore`, handed the records of the
/// plug's edge at `(x, 0.8)` lying in the bore's wall.
fn plugged(bore: &str, plug: &str, x: f64) -> Vec<ValidationError> {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let host: Body<f64> = (*import(bore).unwrap()).clone();
    let mut body = host.clone();
    topo::graft_disjoint(&mut body, &import(plug).unwrap()).unwrap();
    let line = [0.2, 0.8].map(|z| Point3::new(x, 0.8, z));
    let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let on = |a, b| {
        [a, b]
            .into_iter()
            .zip(line)
            .all(|(v, p)| (at(v) - p).norm() < 1e-6)
    };
    let edges: Vec<_> = body
        .edges()
        .filter_map(|(e, _)| Some((e, body.edge_vertices(e)?)))
        .filter(|&(_, (a, b))| on(a, b) || on(b, a))
        .collect();
    let [(edge, (a, b))] = edges[..] else {
        panic!("one edge of the plug on the line: {edges:?}");
    };
    let mid = line[0] + (line[1] - line[0]) * 0.5;
    let faces: Vec<FaceKey> = host
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            let held = topo::test_support::face_holds(&host, f, mid, band);
            matches!(held, Ok(Some(topo::FaceContainment::In)))
        })
        .collect();
    let [face] = faces[..] else {
        panic!("one face of the bore holds the line: {faces:?}");
    };
    let rows = [Cell::Edge(edge), Cell::Vertex(a), Cell::Vertex(b)].map(|c| (c, Cell::Face(face)));
    let records = topo::test_support::records(&body, rows);
    match topo::finish(Built::of(body).recording(records), tol) {
        Ok(_) => Vec::new(),
        Err(refused) => refused.as_slice().to_vec(),
    }
}

/// **A flat side joins a half ellipse smoothly at import** as it does a
/// half circle, the slot of a slanted cutter; and the slot's own export
/// imports as the same body.
#[test]
fn a_slot_with_oval_ends_imports_and_round_trips() {
    round_trips([
        (
            "round",
            include_str!("fixtures/elliptic-wall/slot_round.stp"),
        ),
        ("oval", include_str!("fixtures/elliptic-wall/slot_oval.stp")),
    ]);
}

/// **Two arcs that bend opposite ways join smoothly at import**, each a
/// half ellipse as each a half circle: a bar bent to an S, its edges along
/// the joint the line the two walls touch along.
#[test]
fn a_bar_bent_to_an_s_of_oval_arcs_imports_and_round_trips() {
    round_trips([
        (
            "round",
            include_str!("fixtures/elliptic-wall/s_curve_round.stp"),
        ),
        (
            "oval",
            include_str!("fixtures/elliptic-wall/s_curve_oval.stp"),
        ),
    ]);
}

/// **And two that bend the same way**: an oval of four arcs, each touching
/// the next from inside.
#[test]
fn an_oval_of_four_arcs_imports_and_round_trips() {
    round_trips([
        (
            "round",
            include_str!("fixtures/elliptic-wall/four_arcs_round.stp"),
        ),
        (
            "oval",
            include_str!("fixtures/elliptic-wall/four_arcs_oval.stp"),
        ),
    ]);
}

/// Each body imports, and its own export imports as the same body.
fn round_trips(bodies: [(&str, &str); 2]) {
    let tol = Tol::witness();
    let volume = |of: &AtRestBody<f64>| {
        let at = topo::test_support::pinned_resolution(tol);
        let read = topo::mass_properties(of, tol, at).expect("a measured body");
        read.enclosure.volume
    };
    for (what, text) in bodies {
        let body = import(text).unwrap_or_else(|e| panic!("{what}: {e}"));
        assert_walls(what, &body, what == "round");
        let written = step_export::step_string(&body, &step_export::StepOptions::default(), tol)
            .unwrap_or_else(|e| panic!("{what}: exports: {e}"));
        let back = import(&written).unwrap_or_else(|e| panic!("{what}: comes back: {e}"));
        let kinds = |of: &AtRestBody<f64>| {
            let kind = |(_, f): (_, &topo::Face)| of.get_surface(f.surface).unwrap().kind();
            let mut kinds: Vec<_> = of.faces().map(kind).collect();
            kinds.sort_by_key(|k| k.name());
            kinds
        };
        assert_eq!(kinds(&back), kinds(&body), "{what}");
        let (one, two) = (volume(&body), volume(&back));
        assert!(
            (one / two - 1.0).abs() < 1e-12,
            "{what}: {one} against {two}"
        );
    }
}

/// `leaned_cap_round.stp`'s post with its section's longer semi-axis `over`
/// more than one metre, in a file read to `eps`: the cap's edge printed as
/// the ellipse that its plane cuts the wall in, on that ellipse's own axes.
fn leaned_post(over: f64, eps: f64) -> String {
    let a = 1.0 + over;
    // The cap is `z = 1 + 0.2x + 0.1y`, so its edge is
    // `(0, 0, 1) + cos t (a, 0, 0.2a) + sin t (0, 1, 0.1)`.
    let (p, q) = ([a, 0.0, 0.2 * a], [0.0, 1.0, 0.1]);
    let dot = |x: [f64; 3], y: [f64; 3]| x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
    let t = 0.5 * (2.0 * dot(p, q)).atan2(dot(p, p) - dot(q, q));
    let (s, c) = t.sin_cos();
    let long = [0, 1, 2].map(|i| c * p[i] + s * q[i]);
    let short = [0, 1, 2].map(|i| c * q[i] - s * p[i]);
    let (major, minor) = (dot(long, long).sqrt(), dot(short, short).sqrt());
    let [x, y, z] = long.map(|v| v / major);
    let mut text = include_str!("fixtures/elliptic-wall/leaned_cap_round.stp").to_owned();
    for (from, to) in [
        (
            "(1.0, 0.0, 0.0));\n#2 ",
            format!("({a:?}, 0.0, 0.0));\n#2 "),
        ),
        (
            "(1.0, 0.0, 1.2)",
            format!("({a:?}, 0.0, {:?})", 1.0 + 0.2 * a),
        ),
        (
            "(-1.0, 1.2246467991473532E-16, 0.0)",
            format!("({:?}, 0.0, 0.0)", -a),
        ),
        (
            "(-1.0, 1.2246467991473532E-16, 0.8)",
            format!("({:?}, 0.0, {:?})", -a, 1.0 - 0.2 * a),
        ),
        (
            "(1.0, 0.0, 0.0));\n#10 ",
            format!("({a:?}, 0.0, 0.0));\n#10 "),
        ),
        (", 1.0, 1.0)", format!(", {a:?}, 1.0)")),
        (
            "(0.8728715609439696, 0.43643578047198456, 0.2182178902359924)",
            format!("({x:?}, {y:?}, {z:?})"),
        ),
        ("1.02469507659596, 1.0)", format!("{major:?}, {minor:?})")),
        ("LENGTH_MEASURE(1.E-09)", format!("LENGTH_MEASURE({eps:E})")),
    ] {
        assert!(text.contains(from), "the fixture states {from}");
        text = text.replace(from, &to);
    }
    text
}

/// **A post imports under a leaned cap however near round it is**: on a
/// circular wall where its section is a circle, and on an elliptic one the
/// least off it. A nearly round cut has its axes elsewhere than the file's
/// ellipse, which says nothing of how far apart the two stand.
fn leaned_posts_import(overs: &[f64]) {
    let eps = Tol::witness().eps();
    for &over in overs {
        let what = format!("{over} ε from round");
        let post = import(&leaned_post(over * eps, eps)).unwrap_or_else(|e| panic!("{what}: {e}"));
        assert_walls(&what, &post, over == 0.0);
    }
}

#[test]
fn a_nearly_round_post_imports_under_a_leaned_cap() {
    leaned_posts_import(&[0.3, 0.499, 0.501]);
}

#[test]
fn a_post_imports_under_a_leaned_cap_from_round_to_far_from_it() {
    leaned_posts_import(&[
        0.0, 0.01, 0.1, 0.45, 0.5, 0.55, 0.7, 1.0, 1.5, 2.0, 5.0, 10.0, 30.0, 1e3,
    ]);
}

/// **An oval post stands on a plate as its round twin does**: on its seat
/// where the seat is on record, and beside a plate only clear of it. Where
/// the plate touches it along a ruling between its two rims, the rims on
/// record do not answer for the ruling.
///
/// Mutants: the oval wall not read, its ruling between two touches not asked
/// for.
#[test]
fn an_oval_post_stands_on_a_plate_as_a_round_one_does() {
    let tol = Tol::witness();
    let far = (-9.0, 9.0);
    // Both posts reach `y = -1`, off their seams.
    for over in [0.0, 1.0] {
        let post = import(&leaned_post(over, tol.eps())).expect("a post");
        let walls: Vec<FaceKey> = post
            .faces()
            .filter(|(_, f)| {
                post.get_surface(f.surface).unwrap().kind() != geom::SurfaceKind::Plane
            })
            .map(|(f, _)| f)
            .collect();
        assert!(!walls.is_empty(), "the premise");
        let rims = |wall: FaceKey, low: &dyn Fn(Point3<f64>) -> bool| -> Vec<EdgeKey> {
            let of = |&(e, _): &(EdgeKey, _)| {
                let (a, b) = topo::readback::edge_sides(&post, e).unwrap().faces();
                let curve = post.edge(e).unwrap().certified().unwrap();
                let (t0, t1) = curve.params();
                let touches = (0..=64)
                    .any(|k| low(curve.carrier().eval(t0 + (t1 - t0) * f64::from(k) / 64.0)));
                (a == wall || b == wall) && curve.carrier().conic().is_some() && touches
            };
            post.edges().filter(of).map(|(e, _)| e).collect()
        };
        let stands = |wall, plate: &Body<f64>, up: Vec3<f64>, seats: &[_], edges: &[_]| {
            let top = plate
                .faces()
                .map(|(f, _)| f)
                .find(|&f| topo::readback::face_pose(plate, f).unwrap().axis.dot(up) > 0.9)
                .expect("a top");
            stands_as_recorded((&post, wall), (plate, top), (&[], seats, edges), tol)
        };
        let under = brick(far, far, (-1.0, 0.0), tol);
        let beside = |y: f64| brick(far, (-9.0, y), far, tol);
        let mut touched = 0;
        for &wall in &walls {
            let seat = rims(wall, &|p| p.z.abs() < 1e-9);
            assert!(
                stands(wall, &under, Vec3::unit_z(), &seat, &[]),
                "{over}: its seat"
            );
            assert!(
                !stands(wall, &under, Vec3::unit_z(), &[], &[]),
                "{over}: no seat"
            );
            assert!(
                stands(wall, &beside(-1.1), Vec3::unit_y(), &[], &[]),
                "{over}: clear"
            );
            let reaches = rims(wall, &|p| p.y < -0.99);
            if reaches.is_empty() {
                continue;
            }
            touched += 1;
            for y in [-1.0, -0.9] {
                assert!(
                    !stands(wall, &beside(y), Vec3::unit_y(), &[], &reaches),
                    "{over}: a plate at {y}"
                );
            }
        }
        assert_eq!(touched, 1, "{over}: one wall reaches the plate");
    }
}

/// A shaft along `z` with semi-axes 10 and `b` mm, its wall in two bands
/// that meet at `z = 20`, the upper one's seam at anomaly `seam` from the
/// lower's. The wall is swept from its section drawn at `z = drawn`.
fn banded(b: f64, seam: f64, drawn: f64) -> String {
    let mut t = crate::common::step_text::Text::default();
    let (up, x) = ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let at = |u: f64, z: f64| [10.0 * u.cos(), b * u.sin(), z];
    let mut section = |z: f64| {
        let frame = t.frame([0.0, 0.0, z], up, x);
        t.add(format!("ELLIPSE('',#{frame},10.,{b:?})"))
    };
    let [low, middle, high, swept] = [0.0, 20.0, 40.0, drawn].map(&mut section);
    let along = t.dir(up);
    let along = t.add(format!("VECTOR('',#{along},1.)"));
    let wall = t.add(format!("SURFACE_OF_LINEAR_EXTRUSION('',#{swept},#{along})"));
    let [v0, v1, v2, v3] =
        [(0.0, 0.0), (0.0, 20.0), (seam, 20.0), (seam, 40.0)].map(|(u, z)| t.vertex(at(u, z)));
    let (foot, top) = (t.edge(v0, v0, low), t.edge(v3, v3, high));
    let (first, second) = (t.edge(v1, v2, middle), t.edge(v2, v1, middle));
    let mut ruling = |a, b, u: f64, z: f64| {
        let line = t.line(at(u, z), up);
        t.edge(a, b, line)
    };
    let (lower, upper) = (ruling(v0, v1, 0.0, 0.0), ruling(v2, v3, seam, 20.0));
    let mut plane = |z: f64| {
        let frame = t.frame([0.0, 0.0, z], up, x);
        t.add(format!("PLANE('',#{frame})"))
    };
    let [base, lid] = [0.0, 40.0].map(&mut plane);
    let (on, off) = (true, false);
    let faces = [
        t.face(
            wall,
            &[
                (foot, on),
                (lower, on),
                (second, off),
                (first, off),
                (lower, off),
            ],
        ),
        t.face(
            wall,
            &[
                (second, on),
                (first, on),
                (upper, on),
                (top, off),
                (upper, off),
            ],
        ),
        t.face_sensed(base, &[(foot, off)], off),
        t.face(lid, &[(top, on)]),
    ];
    t.solid(&faces, "1.E-6")
}

/// **An oval wall in two bands imports with the section between them**, as
/// its round twin does with the circle, and comes back as it was.
#[test]
fn an_oval_wall_in_two_bands_imports_and_round_trips() {
    let (round, oval) = (banded(10.0, 0.7, 0.0), banded(4.0, 0.7, 0.0));
    for (what, text) in [("round", &round), ("oval", &oval)] {
        let body = import(text).unwrap_or_else(|e| panic!("{what}: {e}"));
        let between = body.edges().filter(|&(e, _)| {
            let curve = body.edge(e).unwrap().certified().unwrap();
            let [a, b] = topo::edge_faces(&body, e);
            let of = |f| body.get_face(f).unwrap().surface;
            a != b && of(a) == of(b) && !matches!(curve.carrier(), geom::Curve3::Line(_))
        });
        assert_eq!(between.count(), 2, "{what}: the two arcs of the joint");
    }
    round_trips([("round", &round), ("oval", &oval)]);
}

/// **A wall swept from a section drawn 1,000 km down its axis is held
/// beside the part**, round or oval, at its axis' point nearest the origin,
/// as a stated cylinder is (`crates/geom-core/README.md`, "Where a carrier
/// is held"). *Breaks if* it is held at the section's own centre, which the
/// finished-body gate refuses.
#[test]
fn a_wall_swept_from_a_far_section_is_held_beside_the_part() {
    for (what, b, kind) in [
        ("round", 10.0, geom::SurfaceKind::Cylinder),
        ("oval", 4.0, geom::SurfaceKind::EllipticCylinder),
    ] {
        let body = import(&banded(b, 0.7, -1e9)).unwrap_or_else(|e| panic!("{what}: {e}"));
        let walls: Vec<_> = body
            .faces()
            .map(|(_, f)| body.get_surface(f.surface).unwrap())
            .filter(|s| s.kind() == kind)
            .collect();
        assert_eq!(walls.len(), 2, "{what}: the wall's two bands");
        for wall in walls {
            let at = wall.frame().unwrap().origin();
            assert_eq!([at.x, at.y, at.z], [0.0; 3], "{what}");
        }
    }
}

/// An egg along `z`: half an ellipse of semi-axes 10 and `b` mm above the
/// `x` axis and half a circle under it, which touch at `x = 10` and stand
/// `apart` mm from each other at the far end, in a file read to 1e-3 mm.
fn egg(b: f64, apart: f64) -> String {
    let mut t = crate::common::step_text::Text::default();
    let (up, x) = ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let half = 0.5 * apart;
    let mut frame = |at| t.frame(at, up, x);
    let [low, high] = [0.0, 20.0].map(|z| [frame([0.0, 0.0, z]), frame([-half, 0.0, z])]);
    let mut sections = |[oval, round]: [usize; 2]| {
        let round = format!("CIRCLE('',#{round},{:?})", 10.0 + half);
        [
            t.add(format!("ELLIPSE('',#{oval},10.,{b:?})")),
            t.add(round),
        ]
    };
    let ([over, under], [over_top, under_top]) = (sections(low), sections(high));
    let along = t.dir(up);
    let along = t.add(format!("VECTOR('',#{along},1.)"));
    let mut wall = |of| t.add(format!("SURFACE_OF_LINEAR_EXTRUSION('',#{of},#{along})"));
    let (oval, round) = (wall(over), wall(under));
    let mut ends = |z: f64| [t.vertex([10.0, 0.0, z]), t.vertex([-10.0 - half, 0.0, z])];
    let ([near, far], [near_top, far_top]) = (ends(0.0), ends(20.0));
    let (over, under) = (t.edge(near, far, over), t.edge(far, near, under));
    let over_top = t.edge(near_top, far_top, over_top);
    let under_top = t.edge(far_top, near_top, under_top);
    let mut ruling = |a, b, x: f64| {
        let line = t.line([x, 0.0, 0.0], up);
        t.edge(a, b, line)
    };
    let touch = ruling(near, near_top, 10.0);
    let gap = ruling(far, far_top, -10.0 - half);
    let mut plane = |z: f64| {
        let frame = t.frame([0.0, 0.0, z], up, x);
        t.add(format!("PLANE('',#{frame})"))
    };
    let [base, lid] = [0.0, 20.0].map(&mut plane);
    let (on, off) = (true, false);
    let faces = [
        t.face(
            oval,
            &[(over, on), (gap, on), (over_top, off), (touch, off)],
        ),
        t.face(
            round,
            &[(under, on), (touch, on), (under_top, off), (gap, off)],
        ),
        t.face_sensed(base, &[(under, off), (over, off)], off),
        t.face(lid, &[(over_top, on), (under_top, on)]),
    ];
    t.solid(&faces, "1.E-3")
}

/// **An edge of two walls that touch along another line as well imports
/// where it is a ruling of both to within the run's ε, and elsewhere is
/// refused for the touch that is not read, as no miss of the file's.** It is
/// certified by lying on both walls, and nothing asks how they meet along
/// it. *Breaks if* the one line that the walls are read to touch along
/// answers for the far edge, or the refusal says that the edge is on no
/// touch of theirs.
#[test]
fn an_eggs_far_edge_imports_where_both_walls_hold_it() {
    let eps = Tol::witness().eps();
    for (b, apart) in [(16.0, 2e-4), (6.0, 2e-5), (16.0, 0.0)] {
        // The edge is printed midway between the walls, in millimetres.
        let off = 0.5 * apart * 1e-3;
        match import(&egg(b, apart)) {
            Ok(body) => {
                assert!(off < eps, "{b}, {apart}: imports");
                let rows = body.edges().filter(|&(edge, _)| {
                    let stored = body.stored_curve(edge).unwrap();
                    stored.description().shared_row().is_some()
                });
                assert!(rows.count() >= 1, "{b}, {apart}: the far edge is a row");
            }
            Err(e @ StepImportError::NotYetSupported { .. }) if off > eps => {
                let said = e.to_string();
                assert!(
                    said.contains("may touch along more than the one line"),
                    "{b}, {apart}: {said}"
                );
            }
            Err(e) => panic!("{b}, {apart}: {e}"),
        }
    }
}

/// **A post whose wall holds a pocket's mouth is cut across the mouth and
/// beside it**, where the mouth stays whole in one piece of the wall. Which
/// piece holds it is read by the ring lane on the wall's round image. No
/// split of an extruded wall leaves a hole in it, so none needs the lane.
///
/// The oval post is the round one with `x` stretched by half again, and its
/// volumes with it.
///
/// Mutant: the mouth's side read as the other piece's.
#[test]
fn a_cut_across_or_beside_a_hole_in_an_oval_wall_holds_its_volumes() {
    let tol = Tol::witness();
    let cut = |body: &AtRestBody<f64>, z: f64| {
        let plane = topo::test_support::split_plane(
            Point3::new(0.0, 0.0, z),
            geom_core::Vec3::unit_z(),
            tol,
        );
        topo::splitting::split(body, &plane, tol)
    };
    let volumes = |cut: &topo::splitting::SplitResult<f64>| {
        [&cut.above, &cut.below].map(|side| {
            topo::test_support::pinned_volume("a half", side.body().unwrap(), tol).volume
        })
    };
    let round = import(include_str!(
        "fixtures/elliptic-wall/pocketed_post_round.stp"
    ))
    .unwrap();
    let oval = import(include_str!(
        "fixtures/elliptic-wall/pocketed_post_oval.stp"
    ))
    .unwrap();
    assert_walls("round", &round, true);
    assert_walls("oval", &oval, false);

    for z in [1.0, 1.6, 0.4] {
        let [round, oval] = [&round, &oval]
            .map(|post| volumes(&cut(post, z).unwrap_or_else(|e| panic!("at {z}: {e}"))));
        for (round, oval) in round.into_iter().zip(oval) {
            assert!(
                (1.5 * round - oval).abs() <= 1e-6,
                "at {z}: {round}, {oval}"
            );
        }
    }
}

/// **A box combines with a body that has a round wall and a leaned one**,
/// across both and across the ledge between them: a post leaned along
/// `(0.7, −0.4, 2)` that stands on an upright base half again as wide. Three
/// kinds of surface are in the one operation, and each pair of them that
/// may meet has a plane in it. (An extruded body whose two walls share an edge
/// is `sweep`'s, `a_body_of_round_and_elliptic_walls_combines_as_its_twin`.)
///
/// What the box and the body share is what the box shares with each of the
/// two posts, which stand apart in the oracle. The union and both
/// differences follow by addition.
#[test]
fn a_box_across_a_leaned_post_and_the_round_base_under_it_holds_its_volumes() {
    let tol = Tol::witness();
    let both = import(include_str!(
        "fixtures/elliptic-wall/leaned_post_on_a_round_base.stp"
    ))
    .unwrap();
    let kinds: Vec<_> = both
        .faces()
        .map(|(f, _)| both.face_surface(f).unwrap().kind())
        .collect();
    for (kind, many) in [
        (geom::SurfaceKind::Cylinder, 2),
        (geom::SurfaceKind::EllipticCylinder, 2),
    ] {
        let got = kinds.iter().filter(|&&k| k == kind).count();
        assert_eq!(got, many, "walls that are a {kind:?}");
    }
    let half = |x: f64| {
        let arc = geom_core::Arc2 {
            centre: geom_core::Point2::new(0.0, 0.0),
            radius: x.abs(),
            sweep: core::f64::consts::PI,
        };
        (geom_core::Point2::new(x, 0.0), profile::Segment::Arc(arc))
    };
    let post = |r: f64, v: [f64; 3]| {
        let disc = profile::RawLoop::new([half(r), half(-r)]);
        let disc = profile::Profile::new(profile::SketchPlane::xy(), vec![disc]);
        let along = sweep::Extrusion::Vector(geom_core::Vec3::new(v[0], v[1], v[2]));
        let made = sweep::extrude(&disc.validate(tol).unwrap(), along, tol).unwrap();
        topo::test_support::finished("a post", made.body, tol)
    };
    let (leaned, round) = (post(1.0, [0.7, -0.4, 2.0]), post(1.5, [0.0, 0.0, -1.0]));
    let volume = |what: &str, body: &AtRestBody<f64>| {
        topo::test_support::pinned_volume(what, body, tol).volume
    };
    let made = |what: &str, made: Result<topo::BooleanResult<f64>, topo::BooleanError>| match made
        .unwrap_or_else(|e| panic!("{what}: {e}"))
    {
        topo::BooleanResult::Body(made) => volume(what, &made.body),
        topo::BooleanResult::Empty => 0.0,
    };
    let whole = volume("the two of them", &both);
    assert!(
        (whole - 4.25 * core::f64::consts::PI).abs() < 1e-9,
        "{whole}"
    );
    for (name, x, y, z) in [
        ("across the ledge", (0.3, 6.0), (-0.25, 0.5), (-0.5, 0.8)),
        ("right through both", (-6.0, 6.0), (-0.3, 0.25), (-0.5, 0.8)),
        ("a corner on both", (0.3, 6.0), (0.1, 6.0), (-0.5, 0.8)),
        ("a slab about it", (-6.0, 6.0), (-6.0, 6.0), (-0.5, 0.8)),
        ("down through all", (0.0, 0.4), (-0.3, 0.2), (-6.0, 6.0)),
        ("on the ledge", (0.3, 6.0), (-0.25, 0.5), (0.0, 0.8)),
        ("under the ledge", (0.3, 6.0), (-0.25, 0.5), (-0.5, 0.0)),
    ] {
        let brick = topo::test_support::brick::<f64>(x, y, z, tol);
        let brick = topo::test_support::finished(name, brick, tol);
        let say = |op: &str| format!("{name}, {op}");
        let shared: f64 = [&leaned, &round]
            .map(|post| made(&say("one post"), topo::intersect(post, &brick, tol)))
            .iter()
            .sum();
        let own = volume(name, &brick);
        for (op, got, want) in [
            ("the meet", topo::intersect(&both, &brick, tol), shared),
            (
                "the union",
                topo::union(&both, &brick, tol),
                whole + own - shared,
            ),
            (
                "the cut",
                topo::subtract(&both, &brick, tol),
                whole - shared,
            ),
            ("the rest", topo::subtract(&brick, &both, tol), own - shared),
        ] {
            let got = made(&say(op), got);
            assert!((got - want).abs() < 1e-6, "{name}, {op}: {got}, not {want}");
        }
    }
}
