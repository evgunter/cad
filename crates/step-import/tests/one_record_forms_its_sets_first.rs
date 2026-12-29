//! **Records of one locus are gathered into sets, and only then is one
//! kept** (`step_import`'s `one_record`, `[topo.one-record.kept]`): which
//! records become one never turns on the order the file states them in,
//! and an undecided pair over faces that share no edge stays two records,
//! so the kernel's own export of a body holding such a pair imports.
//!
//! The scenes are the kernel's own exports: square posts on one base,
//! their tops at heights a few ε apart, each top a `PLANE` of its own,
//! and a shaft with two coaxial collars, their walls' radii a few ε
//! apart; and a faceted bump, written here. Heights are in units of the run's ε, which the export declares
//! and the file is read at.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use geom_core::{Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane};
use step_export::{StepOptions, step_string};
use step_import::{
    ImportOptions, InterpretationReading, InterpretationRefusal, NormalizationKind, StepImport,
    StepImportError, import_step,
};
use topo::test_support::{brick, finished};
use topo::{AtRestBody, BooleanResult};

fn export(body: &AtRestBody<f64>) -> String {
    step_string(body, &StepOptions::default(), Tol::witness()).expect("the body exports")
}

fn import(text: &str) -> Result<StepImport, StepImportError> {
    import_step(text, &ImportOptions::default(), Tol::witness())
}

/// `body` with the box `x` by `y` by `z` glued on.
fn glued(body: &AtRestBody<f64>, x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let block = finished("a block", brick::<f64>(x, y, z, tol), tol);
    let BooleanResult::Body(on) = topo::union(body, &block, tol).expect("the block glues") else {
        panic!("a union of two bodies is a body")
    };
    on.body
}

/// A 1 m base with a post for each of `tops`, a square of 1 m standing
/// `1 + top·ε` on it, the posts apart from each other.
fn posts(tops: &[f64]) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let base = finished(
        "the base",
        brick::<f64>((0.0, 2.0 * tops.len() as f64), (0.0, 2.0), (0.0, 1.0), tol),
        tol,
    );
    tops.iter().enumerate().fold(base, |body, (i, top)| {
        let x = 2.0 * i as f64 + 0.5;
        let top = 2.0 + top * tol.eps();
        glued(&body, (x, x + 1.0), (0.5, 1.5), (1.0, top))
    })
}

/// A shaft of radius 1 with a collar at each end, one of radius 2 and one
/// of radius `2 + off·ε`.
fn collars(off: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let r = 2.0 + off * tol.eps();
    let corners = [
        (0.0, 0.0),
        (2.0, 0.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 2.0),
        (r, 2.0),
        (r, 3.0),
        (0.0, 3.0),
    ]
    .map(|(x, y)| Point2::new(x, y));
    let outline = ProfileLoop::polygon(corners);
    let profile = Profile::new(SketchPlane::xy(), vec![outline])
        .validate(tol)
        .expect("the outline validates");
    let axis = sweep::RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    sweep::revolve(&profile, axis, sweep::Revolution::Full, tol)
        .expect("the outline revolves")
        .body
}

/// The distinct records of `body` that `of` picks.
fn records(body: &AtRestBody<f64>, of: impl Fn(&geom::Surface<f64>) -> bool) -> usize {
    body.faces()
        .map(|(_, f)| f.surface)
        .filter(|&s| of(body.get_surface(s).expect("a live record")))
        .collect::<BTreeSet<_>>()
        .len()
}

/// Whether `s` is the plane of a post's top.
fn a_top(s: &geom::Surface<f64>) -> bool {
    matches!(s, geom::Surface::Plane { frame }
        if frame.axis().z.abs() > 0.5 && (frame.origin().z - 2.0).abs() < 1e-2)
}

/// Whether `s` is a collar's wall.
fn a_collars_wall(s: &geom::Surface<f64>) -> bool {
    matches!(s, geom::Surface::Cylinder { radius, .. } if (radius.get() - 2.0).abs() < 1e-2)
}

/// The farthest a vertex of `back` stands from its nearest of `built`.
fn vertices_apart(built: &AtRestBody<f64>, back: &AtRestBody<f64>) -> f64 {
    back.vertex_points()
        .map(|(_, p)| {
            built
                .vertex_points()
                .map(|(_, q)| (p - q).norm())
                .fold(f64::INFINITY, f64::min)
        })
        .fold(0.0, f64::max)
}

/// **An export imports at the tolerance it was built at, within ε of the
/// body, whatever two faces that share no edge read as.** At 0 and 0.5ε
/// apart the two tops (or the two collars' walls) read one locus and are
/// one record; at 5ε, undecided, and at 50ε, apart, they stay the two
/// records the kernel built.
#[test]
fn an_undecided_pair_over_faces_that_share_no_edge_stays_two_records() {
    let eps = Tol::witness().eps();
    for (off, stay) in [(0.0, 1), (0.5, 1), (5.0, 2), (50.0, 2)] {
        for (scene, built, of) in [
            (
                "posts",
                posts(&[0.0, off]),
                a_top as fn(&geom::Surface<f64>) -> bool,
            ),
            ("collars", collars(off), a_collars_wall),
        ] {
            assert_eq!(records(&built, of), 2, "{scene} {off}ε apart as built");
            let imported = import(&export(&built))
                .unwrap_or_else(|e| panic!("{scene} {off}ε: {}", e.render()));
            let StepImport::Solid { body: back, .. } = imported else {
                panic!("{scene} {off}ε: a solid")
            };
            assert_eq!(records(&back, of), stay, "{scene} {off}ε apart, imported");
            assert_eq!(
                (back.faces().count(), back.vertices().count()),
                (built.faces().count(), built.vertices().count()),
                "{scene} {off}ε: the cells"
            );
            let moved = vertices_apart(&built, &back);
            assert!(
                moved <= eps,
                "{scene} {off}ε: within ε of the body, not {moved:e}"
            );
        }
    }
}

/// `text` with its `PLANE`s numbered `ids` stated in that order, in the
/// places the file gives them.
fn stated_in_order(text: &str, ids: &[u64]) -> String {
    let mut lines: Vec<&str> = text.lines().collect();
    let place = |id: u64| {
        let head = format!("#{id} = PLANE(");
        lines
            .iter()
            .position(|l| l.starts_with(&head))
            .expect("the record's line")
    };
    let mut places: Vec<usize> = ids.iter().map(|&id| place(id)).collect();
    let stated: Vec<&str> = places.iter().map(|&at| lines[at]).collect();
    places.sort_unstable();
    for (at, line) in places.into_iter().zip(stated) {
        lines[at] = line;
    }
    lines.join("\n")
}

/// Every order of `ids`.
fn orders(ids: &[u64]) -> impl Iterator<Item = Vec<u64>> {
    topo::test_support::meeting::orders(ids.len())
        .into_iter()
        .map(|order| order.into_iter().map(|i| ids[i]).collect())
}

/// The horizontal `PLANE`s `text` states, each with its placement's point.
fn level_planes(text: &str) -> Vec<(u64, [f64; 3])> {
    let args = |id: u64| {
        let head = format!("#{id} = ");
        let line = text.lines().find(|l| l.starts_with(&head));
        line.expect("a record")[head.len()..].to_owned()
    };
    let refs = |record: &str| -> Vec<u64> {
        let after = record.split('#').skip(1);
        after
            .map(|r| {
                let end = r.find(|c: char| !c.is_ascii_digit()).expect("a reference");
                r[..end].parse().expect("an id")
            })
            .collect()
    };
    let coords = |id: u64| -> [f64; 3] {
        let record = args(id);
        let list = &record[record.rfind('(').expect("a list") + 1..];
        let mut list = list[..list.find(')').expect("its end")].split(',');
        [(); 3].map(|()| {
            let real = list.next().expect("three reals");
            real.trim().parse().expect("a real")
        })
    };
    text.lines()
        .filter(|l| l.contains(" = PLANE("))
        .filter_map(|l| {
            let id = l[1..l.find(' ').expect("an id")].parse().expect("an id");
            let placed = refs(&args(refs(&args(id))[0]));
            (coords(placed[1])[2].abs() > 0.5).then(|| (id, coords(placed[0])))
        })
        .collect()
}

/// The export of [`posts`] at `tops`, and each top's `PLANE`, by post.
fn stated(tops: &[f64]) -> (String, Vec<u64>) {
    let text = export(&posts(tops));
    let planes = level_planes(&text);
    let ids = (0..tops.len())
        .map(|i| {
            let x = 2.0 * i as f64 + 1.0;
            let mut on = planes
                .iter()
                .filter(|(_, at)| at[2] > 1.5 && (at[0] - x).abs() < 0.75);
            let (id, _) = on.next().expect("the post's top");
            assert!(on.next().is_none(), "one top plane on post {i}: {planes:?}");
            *id
        })
        .collect();
    (text, ids)
}

/// The joins `(joined, kept)` among `tops`, or the refusal.
fn joins(text: &str, tops: &[u64]) -> Result<BTreeSet<(u64, u64)>, StepImportError> {
    let imported = import(text)?;
    Ok(imported
        .normalizations()
        .iter()
        .filter_map(|n| match n.kind {
            NormalizationKind::OneRecord { kept, joined, .. } => Some((joined, kept)),
            _ => None,
        })
        .filter(|(joined, _)| tops.contains(joined))
        .collect())
}

/// **A chain is kept on the record that holds it, in every order.** Tops
/// A, B, C at 0, 0.8ε, 1.6ε: A–B and B–C read Zero, A–C is undecided. B
/// alone holds the other two, so both join it wherever the file states it.
#[test]
fn a_chain_joins_the_one_record_that_holds_it_in_every_order() {
    let (text, tops) = stated(&[0.0, 0.8, 1.6]);
    let [a, b, c] = tops[..] else {
        panic!("three tops")
    };
    for order in orders(&tops) {
        let joined = joins(&stated_in_order(&text, &order), &tops)
            .unwrap_or_else(|e| panic!("{order:?} of {tops:?}: {}", e.render()));
        assert_eq!(joined, BTreeSet::from([(a, b), (c, b)]), "{order:?}");
    }
}

/// **An undecided record keeps no two others apart, and joins neither, in
/// every order.** Top G at 0, Q at 0.8ε and P at 5ε: G and Q read Zero,
/// and P is undecided against both. G and Q are one record, the earlier of
/// them, and P its own, wherever the file states P.
#[test]
fn an_undecided_record_changes_no_join_whichever_order_states_it() {
    let (text, tops) = stated(&[0.0, 0.8, 5.0]);
    let [g, q, _] = tops[..] else {
        panic!("three tops")
    };
    for order in orders(&tops) {
        let joined = joins(&stated_in_order(&text, &order), &tops)
            .unwrap_or_else(|e| panic!("{order:?} of {tops:?}: {}", e.render()));
        let place = |id: u64| order.iter().position(|&o| o == id);
        let (kept, moved) = if place(g) < place(q) { (g, q) } else { (q, g) };
        assert_eq!(joined, BTreeSet::from([(moved, kept)]), "{order:?}");
    }
}

/// **A set no record holds refuses the file, in every order.** Four tops
/// 0.8ε apart each read Zero with the next, and each stands 1.6ε or more
/// off some other. The refusal names the top farthest from the first
/// stated, by that distance, and the step between two tops.
#[test]
fn a_chain_no_record_holds_refuses_in_every_order() {
    let eps = Tol::witness().eps();
    let heights = [0.0, 0.8, 1.6, 2.4];
    let (text, tops) = stated(&heights);
    for order in orders(&tops) {
        let first = tops.iter().position(|&t| t == order[0]).unwrap();
        let farthest = heights
            .iter()
            .map(|h| (h - heights[first]).abs())
            .fold(0.0, f64::max);
        match joins(&stated_in_order(&text, &order), &tops) {
            Err(StepImportError::Interpretation {
                id,
                refusal:
                    InterpretationRefusal::Unheld {
                        reading, gap, step, ..
                    },
                ..
            }) => {
                assert_eq!(reading, InterpretationReading::OneRecord, "{order:?}");
                assert!(tops.contains(&id) && id != order[0], "{order:?}: #{id}");
                assert!(
                    (gap - farthest * eps).abs() <= 0.05 * eps,
                    "{order:?}: {gap:e} off the first stated, not {farthest}ε"
                );
                assert!(
                    (step - 0.8 * eps).abs() <= 0.05 * eps,
                    "{order:?}: steps of 0.8ε, not {step:e}"
                );
            }
            other => panic!("{order:?}: a set no record holds refuses: {other:?}"),
        }
    }
}

/// **The refusal's two ways out both import the file.** The four tops of a
/// chain 800ε a step, read at an ε_in of 1000ε, are held by none. At the
/// smaller ε_in the refusal names they are four records, and just past the
/// larger one record. It asks for no other file, for this one states its surfaces
/// exactly.
#[test]
fn a_set_no_record_holds_imports_by_either_way_out_its_refusal_names() {
    let eps = Tol::witness().eps();
    let text = export(&posts(&[0.0, 800.0, 1600.0, 2400.0]));
    let at = |eps_in: f64| {
        let options = ImportOptions {
            eps_in: Some(eps_in),
        };
        import_step(&text, &options, Tol::witness())
    };
    let refused = at(1000.0 * eps).expect_err("no top holds the four");
    let StepImportError::Interpretation {
        refusal: InterpretationRefusal::Unheld { gap, step, k, .. },
        ..
    } = refused
    else {
        panic!("a set no record holds: {}", refused.render())
    };
    let said = refused.render();
    assert!(
        said.contains("import with ε_in below") && said.contains("import with ε_in ≥"),
        "{said}"
    );
    assert!(!said.contains("re-export the file"), "{said}");
    for (eps_in, stay) in [(0.99 * step / k, 4), (1.001 * gap, 1)] {
        match at(eps_in) {
            Ok(StepImport::Solid { body, .. }) => {
                assert_eq!(records(&body, a_top), stay, "at ε_in {eps_in:e}");
            }
            Ok(_) => panic!("at ε_in {eps_in:e}: a solid"),
            Err(e) => panic!("at ε_in {eps_in:e}: {}", e.render()),
        }
    }
}

/// **Two records link only where each one's faces read Zero on the
/// other, on a whole file.** One post's top is stated on a plane that
/// leans 0.44ε a metre along the posts: its own face still reads Zero on the
/// far post's level plane, and the far post's face, whose far side stands
/// 1.1ε off it, not on the leaning one. Neither joins the other, whichever is stated first.
#[test]
fn a_top_leaning_off_a_far_one_stays_a_record_of_its_own() {
    let (text, tops) = stated(&[0.0, 0.0]);
    let [lean, _] = tops[..] else {
        panic!("two tops")
    };
    let line = |head: String| {
        let line = text.lines().find(|l| l.starts_with(&head));
        line.expect("a record")
    };
    let of = |l: &str, i: usize| -> String {
        let after = l.split('#').nth(i).expect("a reference");
        after.chars().take_while(char::is_ascii_digit).collect()
    };
    let placed = line(format!("#{} = ", of(line(format!("#{lean} = ")), 2)));
    let normal = format!("#{},", of(placed, 3));
    let leaning = format!(
        "#90000 = DIRECTION('',({:e},0.,1.));\n{}",
        0.44 * Tol::witness().eps(),
        placed.replace(&normal, "#90000,")
    );
    let text = text.replace(placed, &leaning);
    for order in orders(&tops) {
        let joined = joins(&stated_in_order(&text, &order), &tops)
            .unwrap_or_else(|e| panic!("{order:?}: {}", e.render()));
        assert_eq!(joined, BTreeSet::new(), "{order:?}");
    }
}

/// **A joined record's other-facing face is read before it moves, on a
/// whole file.** The plane at 1 is worn both ways, by a step's top and by an
/// overhang's underside; a post's top facing up stands 0.8ε above it and a
/// second overhang's underside facing down 0.8ε below. The outer two are
/// 1.6ε apart and face opposite ways, so neither holds the other's face,
/// and both join the middle one even where it is stated last.
#[test]
fn two_records_facing_apart_join_the_one_between_that_holds_both() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let (up, down) = (1.0 + 0.8 * eps, 1.0 - 0.8 * eps);
    let y = (0.0, 1.0);
    let base = brick::<f64>((0.0, 12.0), y, (0.0, 0.5), tol);
    let body = [
        ((0.0, 1.0), (0.5, 1.0)),
        ((0.5, 2.0), (1.0, 2.0)),
        ((4.0, 5.0), (0.5, up)),
        ((7.0, 8.0), (0.5, down)),
        ((7.0, 9.0), (down, 2.0)),
    ]
    .into_iter()
    .fold(finished("the base", base, tol), |body, (x, z)| {
        glued(&body, x, y, z)
    });
    let text = export(&body);
    let mut near: Vec<(u64, f64)> = level_planes(&text)
        .into_iter()
        .map(|(id, at)| (id, at[2]))
        .filter(|(_, z)| (z - 1.0).abs() < 0.25)
        .collect();
    near.sort_by(|a, b| a.1.total_cmp(&b.1));
    let [(below, _), (middle, _), (above, _)] = near[..] else {
        panic!("three planes near 1: {near:?}")
    };
    for order in [[above, below, middle], [below, above, middle]] {
        let joined = joins(&stated_in_order(&text, &order), &order)
            .unwrap_or_else(|e| panic!("{order:?}: {}", e.render()));
        assert_eq!(
            joined,
            BTreeSet::from([(above, middle), (below, middle)]),
            "{order:?}"
        );
    }
}

/// A square prism standing on z = −1 whose top is a terraced bump, as a
/// mesh-based writer states it: every face planar, on a `PLANE` of its own.
/// `rings` are the top's squares, each its half side and its height,
/// outermost first; the last bounds the crest.
fn terraced(rings: &[(f64, f64)]) -> String {
    let square = |(half, z): (f64, f64)| {
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(x, y)| Point3::new(half * x, half * y, z))
    };
    let mut points = square((rings[0].0, -1.0)).to_vec();
    let mut faces = vec![vec![3, 2, 1, 0]];
    for &ring in rings {
        let below = points.len() - 4;
        points.extend(square(ring));
        faces.extend((0..4).map(|i| {
            let j = (i + 1) % 4;
            vec![below + i, below + j, below + 4 + j, below + 4 + i]
        }));
    }
    let top = points.len() - 4;
    faces.push((top..top + 4).collect());

    // The rest of the file is a box's export, its shell given these faces.
    let tol = Tol::witness();
    let cube = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    let text = export(&finished("a box", cube, tol));
    let mut entities: Vec<String> = Vec::new();
    let mut entity = |stated: String| {
        let id = 10_000 + entities.len();
        entities.push(format!("#{id} = {stated};"));
        id
    };
    let triple = |[x, y, z]: [f64; 3]| format!("('',({x:?},{y:?},{z:?}))");
    let point = |p: Point3<f64>| format!("CARTESIAN_POINT{}", triple([p.x, p.y, p.z]));
    let direction = |d: Vec3<f64>| {
        let d = d * (1.0 / d.norm());
        format!("DIRECTION{}", triple([d.x, d.y, d.z]))
    };
    let vertices: Vec<(usize, usize)> = points
        .iter()
        .map(|&p| {
            let at = entity(point(p));
            (at, entity(format!("VERTEX_POINT('',#{at})")))
        })
        .collect();
    let mut edges = std::collections::BTreeMap::new();
    let mut stated = Vec::new();
    for face in &faces {
        let uses: Vec<String> = (0..4)
            .map(|i| {
                let (a, b) = (face[i], face[(i + 1) % 4]);
                let (s, t) = (a.min(b), a.max(b));
                let edge = *edges.entry((s, t)).or_insert_with(|| {
                    let along = entity(direction(points[t] - points[s]));
                    let along = entity(format!("VECTOR('',#{along},1.)"));
                    let line = entity(format!("LINE('',#{},#{along})", vertices[s].0));
                    let (s, t) = (vertices[s].1, vertices[t].1);
                    entity(format!("EDGE_CURVE('',#{s},#{t},#{line},.T.)"))
                });
                let sense = if a < b { 'T' } else { 'F' };
                let used = entity(format!("ORIENTED_EDGE('',*,*,#{edge},.{sense}.)"));
                format!("#{used}")
            })
            .collect();
        let bound = entity(format!("EDGE_LOOP('',({}))", uses.join(",")));
        let bound = entity(format!("FACE_OUTER_BOUND('',#{bound},.T.)"));
        let [p, q, r, s] = [0, 1, 2, 3].map(|i| points[face[i]]);
        let normal = entity(direction((r - p).cross(s - q)));
        let across = entity(direction(q - p));
        let origin = vertices[face[0]].0;
        let placed = entity(format!(
            "AXIS2_PLACEMENT_3D('',#{origin},#{normal},#{across})"
        ));
        let plane = entity(format!("PLANE('',#{placed})"));
        stated.push(format!(
            "#{}",
            entity(format!("ADVANCED_FACE('',(#{bound}),#{plane},.T.)"))
        ));
    }
    let shell = text
        .lines()
        .find(|l| l.contains(" = CLOSED_SHELL("))
        .expect("the box's shell");
    let id = &shell[..shell.find(' ').expect("an id")];
    let restated = format!(
        "{}\n{id} = CLOSED_SHELL('',({}));",
        entities.join("\n"),
        stated.join(",")
    );
    text.replace(shell, &restated)
}

/// **A faceted bump lower than ε is one top, and a higher one refuses.**
/// Its bands' slopes step by 0.05ε a metre, up and back down, so each reads
/// one locus with the next. Where the crest stands under ε the flat ring's
/// record holds every facet, though the steeper bands' planes, run out over
/// the far side of the ring, are past ε off it: the facets join and the top
/// is one face. A crest past ε is held by no record, and the refusal's
/// distance is its height.
#[test]
fn a_faceted_bump_joins_whole_under_eps_and_refuses_past_it() {
    let eps = Tol::witness().eps();
    for (steepest, crest) in [(3_i32, 0.45), (5, 1.25)] {
        let rise = |k: i32| 0.05 * eps * f64::from(steepest - (steepest - k).abs());
        let bands = 2 * steepest - 1;
        // Out from the crest: up by the rises, level, and down again.
        let slopes: Vec<f64> = (1..=bands)
            .map(rise)
            .chain([0.0])
            .chain((1..=bands).map(|k| -rise(k)))
            .collect();
        let outermost = slopes.len() as f64 + 3.0;
        let mut rings = vec![(outermost, 0.0), (outermost - 1.0, 0.0)];
        for slope in slopes {
            let (half, z) = rings[rings.len() - 1];
            rings.push((half - 1.0, z + slope));
        }
        let height = rings.iter().map(|r| r.1).fold(0.0, f64::max);
        assert!((height - crest * eps).abs() < 1e-3 * eps, "{height:e}");
        match (import(&terraced(&rings)), crest < 1.0) {
            (Ok(StepImport::Solid { body, .. }), true) => {
                assert_eq!(body.faces().count(), 6, "a crest of {crest}ε: a box");
            }
            (
                Err(StepImportError::Interpretation {
                    refusal: InterpretationRefusal::Unheld { gap, .. },
                    ..
                }),
                false,
            ) => assert!(
                (gap - height).abs() < 0.05 * eps,
                "a crest of {crest}ε: {gap:e} off"
            ),
            (Ok(_), _) => panic!("a crest of {crest}ε imports"),
            (Err(e), _) => panic!("a crest of {crest}ε: {}", e.render()),
        }
    }
}
