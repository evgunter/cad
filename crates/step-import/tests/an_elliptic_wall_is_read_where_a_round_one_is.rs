//! **An elliptic wall is read wherever its round twin is**: each row takes
//! one body on a circular wall, whose answer is settled, and the same body
//! with the section stretched along one axis, which keeps every contact
//! and every crossing of it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, Tol};
use step_import::{ImportOptions, StepImport, StepImportError, import_step};
use topo::{AtRestBody, Body, Built, Cell, FaceKey, ValidationError};

macro_rules! file {
    ($name:literal) => {
        include_str!(concat!("fixtures/elliptic-wall/", $name, ".stp"))
    };
}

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
        ("round", file!("void_tangent_round")),
        ("oval", file!("void_tangent_oval")),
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
        ("round", file!("void_tangent_round")),
        ("oval", file!("void_tangent_oval")),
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
            file!("bore_round"),
            file!("plug_flush_round"),
            0.6,
            false,
        ),
        (
            "round, past",
            file!("bore_round"),
            file!("plug_past_round"),
            0.6,
            true,
        ),
        (
            "oval, flush",
            file!("bore_oval"),
            file!("plug_flush_oval"),
            0.75,
            false,
        ),
        (
            "oval, past",
            file!("bore_oval"),
            file!("plug_past_oval"),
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
    let tol = Tol::witness();
    let volume = |body: &AtRestBody<f64>| {
        let at = topo::test_support::pinned_resolution(tol);
        let read = topo::mass_properties(body, tol, at).expect("a measured slot");
        read.enclosure.volume
    };
    for (what, text) in [("round", file!("slot_round")), ("oval", file!("slot_oval"))] {
        let slot = import(text).unwrap_or_else(|e| panic!("{what}: {e}"));
        assert_walls(what, &slot, what == "round");
        let written = step_export::step_string(&slot, &step_export::StepOptions::default(), tol)
            .unwrap_or_else(|e| panic!("{what}: exports: {e}"));
        let back = import(&written).unwrap_or_else(|e| panic!("{what}: comes back: {e}"));
        let kinds = |body: &AtRestBody<f64>| {
            let kind = |(_, f): (_, &topo::Face)| body.get_surface(f.surface).unwrap().kind();
            let mut kinds: Vec<_> = body.faces().map(kind).collect();
            kinds.sort_by_key(|k| k.name());
            kinds
        };
        assert_eq!(kinds(&back), kinds(&slot), "{what}");
        let (one, two) = (volume(&slot), volume(&back));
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
    let mut text = file!("leaned_cap_round").to_owned();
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
    let round = import(file!("pocketed_post_round")).unwrap();
    let oval = import(file!("pocketed_post_oval")).unwrap();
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
    let both = import(file!("leaned_post_on_a_round_base")).unwrap();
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
