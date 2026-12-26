//! M5 PR 9 acceptance shape (ii): cylinder boss ∪ plate — the first
//! transverse curved boolean end to end. The boss pierces the plate's
//! top face; the seam is the rim circle where the wall crosses the
//! top plane, minted as THREE conic arcs (the boss's three walls),
//! carried by exact `Circle` carriers on BOTH operands' sides,
//! described intrinsically, certified pcurves at rest, tier-3 valid.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::operands::{slab as plate, three_arc_cylinder};
use geom_core::Point2;
use geom_core::Tol;
use geom_core::{Point3, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::ExtrudeSide;
use sweep::test_support::{
    CircleAt, RealizedBody, Within, assert_circle, assert_circle_census, assert_closed_circle,
    finished,
};
use sweep::{Extrusion, extrude};
use topo::Body;

/// The boss: a radius-0.5 disc centered at (2, 2) authored as THREE
/// 120° arcs (three wall faces on ONE cylinder surface, meridian
/// struts every 120° — a 120° seam arc's endpoint tangents face its
/// chord definitely, which the join's mutual-facing germ test
/// requires; the two-arc disc's semicircles leave the germ exactly
/// perpendicular to the chord). Sketched at z = 0.4 (strictly inside
/// the plate), extruded 1.2: it pierces the top face transversally
/// and pokes out to z = 1.6.
fn boss() -> Body<f64> {
    three_arc_cylinder(Point2::new(2.0, 2.0), 0.5, 0.4, 1.2, 0.0)
}

#[test]
fn the_boss_union_lands_end_to_end() {
    let a = finished("the plate", plate::<f64>(), Tol::witness());
    let b = finished("the boss", boss(), Tol::witness());
    let made = RealizedBody::of(
        topo::union(&a, &b, Tol::witness()).expect("the first transverse curved boolean"),
    )
    .expect("a seamed result");
    let body = &made.body;

    // Tier 3 in full: dihedrals, descriptions, pcurve caches, +V.
    if let Err(errs) = topo::validate_geometric(body, Tol::witness()) {
        panic!("shape (ii) must be tier-3 valid: {errs:?}");
    }

    // The seam the union recorded: three arcs (one per boss wall) that
    // between them cover the circle radius 0.5 about (2, 2, 1) on the
    // boss's axis once, each described intrinsically as Intersection —
    // and no other edge of the body lies on that circle. 1e-9 (a length
    // and a sine) covers the boss's centre and radius surviving its
    // three-arc authoring (each arc's centre is recovered from its
    // bulge) and the plane–cylinder rung; the turns are summed within
    // the same 1e-9 radians.
    let seam = made.seam_edges();
    assert_eq!(seam.len(), 3, "the rim seam is three arcs (three walls)");
    let rim = CircleAt {
        centre: Point3::new(2.0, 2.0, 1.0),
        axis: Vec3::unit_z(),
        radius: 0.5,
    };
    let within = Within {
        length: 1e-9,
        angle: 1e-9,
    };
    assert_closed_circle(body, &seam, rim, within, "the seam");
    assert_circle_census(body, &seam, rim, within, "the seam");
    for &e in &seam {
        let c = assert_circle(body, e, rim, within, "a seam edge");
        assert!(
            matches!(
                c.description(),
                geom_brep::EdgeDescription::Intersection { .. }
            ),
            "a transverse curved seam edge is intrinsic (D6)"
        );
    }

    // Volume: plate (16) + protruding boss (π·0.25·0.6), within the
    // exact-B-rep props' honesty.
    let vol = topo::test_support::pinned_volume(
        "the measured body",
        &finished("the measured body", Body::clone(body), Tol::witness()),
        Tol::witness(),
    )
    .volume;
    let expect = 16.0 + core::f64::consts::PI * 0.25 * 0.6;
    assert!(
        (vol - expect).abs() < 1e-6,
        "vol(A∪B) = {vol}, expected {expect}"
    );
}

/// **The M5 pin, RETIRED AS WRITTEN (M9-2)**: the pin promised that a
/// touching curved result "refuses HERE by design" only until the
/// curved census landed. It has: the census admits the curved
/// inventory, so the same body with the same fabricated record now
/// answers with the record's own honest verdict (stale — a == b is
/// not a contact) and NO blanket CensusUnsupported.
#[test]
fn the_curved_inventory_is_admitted_and_the_bogus_record_is_stale() {
    let b = boss();
    let mut vs = b.vertices().map(|(k, _)| k);
    let (v, w) = (vs.next().unwrap(), vs.next().unwrap());
    let contacts =
        topo::test_support::records(&b, [(topo::Cell::Vertex(v), topo::Cell::Vertex(w))]);
    let errs = topo::validate_pseudomanifold(&b, &contacts, Tol::witness())
        .expect_err("the bogus record is refused");
    assert!(
        errs.iter()
            .all(|e| !matches!(e, topo::ValidationError::CensusUnsupported { .. })),
        "the exact-on-planar wall is retired — no blanket refusal: {errs:?}"
    );
    assert!(
        errs.iter()
            .any(|e| matches!(e, topo::ValidationError::StaleContactDeclaration { .. })),
        "two vertices apart are not a contact — the record is stale: {errs:?}"
    );
}

/// **The M9-2 acceptance: the touching curved result at 3′.** The boss
/// rests ON the plate (a two-instance touching assembly — the graft
/// currency, same as an ASM placement): with its interface DECLARED
/// at the census's granularity, the pair of faces and the rim's joints,
/// it validates at 3′; undeclared it is the F1 hard error. The boss's
/// curved walls and arc rims ride through the admitted curved inventory
/// in both directions.
#[test]
fn a_touching_curved_assembly_validates_declared_and_refuses_undeclared() {
    let a = plate();
    // The boss RESTING on the plate: sketched at the plate's top.
    let boss_on_top = three_arc_cylinder(Point2::new(2.0, 2.0), 0.5, 1.0, 0.6, 0.0);
    let mut body = a.clone();
    topo::graft_disjoint(&mut body, &boss_on_top).unwrap();

    // UNDECLARED: the census finds the boss cap's rim-joint vertices
    // resting on the plate's top face — the hard error, typed.
    let errs =
        topo::validate_pseudomanifold(&body, &topo::ContactRecords::default(), Tol::witness())
            .expect_err("an undeclared touching assembly is the F1 hard error");
    assert!(
        errs.iter()
            .any(|e| matches!(e, topo::ValidationError::UnrecordedContact { .. })),
        "{errs:?}"
    );
    assert!(
        errs.iter()
            .all(|e| !matches!(e, topo::ValidationError::CensusUnsupported { .. })),
        "the refusal is the contact, not the inventory: {errs:?}"
    );

    // DECLARED: the pair of faces that meet over an area, the plate's top
    // and the boss's foot, and the three joints of the rim on the top.
    let seat: Vec<topo::FaceKey> = body
        .faces()
        .filter(|&(k, _)| match body.face_surface(k) {
            Ok(geom::Surface::Plane { frame, .. }) => {
                (frame.origin().z - 1.0).abs() < 1e-9 && frame.axis().z.abs() > 0.5
            }
            _ => false,
        })
        .map(|(k, _)| k)
        .collect();
    let [x, y] = seat[..] else {
        panic!("two faces at the seat: {seat:?}")
    };
    let one = |a, b| {
        topo::Cited::new(
            topo::Contact::new(&body, a, b).unwrap(),
            topo::Cites::decided(0),
        )
    };
    let on_rim: Vec<_> = body
        .vertex_points()
        .filter(|(_, p)| {
            (p.z - 1.0).abs() < 1e-9
                && ((p.x - 2.0).powi(2) + (p.y - 2.0).powi(2) - 0.25).abs() < 1e-9
        })
        .map(|(v, _)| v)
        .collect();
    assert_eq!(on_rim.len(), 3, "the three arc joints");
    let top = [x, y]
        .into_iter()
        .find(|&f| a.get_face(f).is_some())
        .expect("the plate's own top keeps its key");
    let pair = [one(topo::Cell::Face(x), topo::Cell::Face(y))];
    let joints: Vec<_> = on_rim
        .into_iter()
        .map(|v| one(topo::Cell::Vertex(v), topo::Cell::Face(top)))
        .collect();
    let validate = |records: &[topo::Cited<topo::Contact>]| {
        let records: topo::ContactRecords = records.iter().cloned().collect();
        topo::validate_pseudomanifold(&body, &records, Tol::witness())
    };
    assert_eq!(
        validate(&[&pair[..], &joints[..]].concat()),
        Ok(()),
        "the declared touching curved assembly validates at 3′"
    );

    // The joints alone name no area: the pair is unrecorded.
    let refused = validate(&joints).expect_err("three points do not say an area");
    assert!(
        refused.iter().any(|e| matches!(
            e,
            topo::ValidationError::UnrecordedContact {
                contact: topo::CensusContact::ConformalPatch { finding },
                ..
            } if [finding.pair.a, finding.pair.b] == [x, y]
                || [finding.pair.a, finding.pair.b] == [y, x]
        )),
        "{refused:?}"
    );

    // The pair alone says nothing of the walls about it: each is within
    // reach of the plate's top, and a joint's record is what answers.
    let walls = validate(&pair).expect_err("the walls are unread");
    let near_top = walls
        .iter()
        .filter(|e| {
            matches!(
                e,
                topo::ValidationError::CensusUndecidable {
                    a: topo::EntityId::Face(a),
                    b: topo::EntityId::Face(b),
                    ..
                } if a == &top || b == &top
            )
        })
        .count();
    assert_eq!(near_top, 3, "{walls:?}");
}

// ---------------------------------------------------------------------
// R1 review probes (m9-2b-r1)
// ---------------------------------------------------------------------

/// The pin: three 120-degree arcs, radius 0.5 about (2, 2), struts at
/// 60/180/300 degrees (all OFF the cradle's slab so no strut ever
/// meets a cradle plane's region), sketched at z0, extruded by h.
fn r1_pin(z0: f64, h: f64) -> Body<f64> {
    three_arc_cylinder(Point2::new(2.0, 2.0), 0.5, z0, h, 60.0)
}

/// The cradle: a slab with a 60-degree concave bite of radius 0.5
/// about (2, 2) cut into its left wall — the bite wall is VALUE-EQUAL
/// to the pin's wall carrier (same axis, same radius) with the
/// opposed (concave) sense, but a DISTINCT SurfaceKey once the two
/// instances share an arena.
fn r1_cradle(bulge: f64) -> Body<f64> {
    // Bite endpoints at +/-30 degrees: x = 2 + 0.5 cos 30, y = 2 +/- 0.25.
    let xw = 2.0 + 0.5 * (30f64).to_radians().cos();
    let lp = bulge_loop(vec![
        (Point2::new(5.0, 1.0), 0.0),
        (Point2::new(5.0, 3.0), 0.0),
        (Point2::new(xw, 3.0), 0.0),
        (Point2::new(xw, 2.25), bulge),
        (Point2::new(xw, 1.75), 0.0),
        (Point2::new(xw, 1.0), 0.0),
    ]);
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .unwrap();
    extrude(
        &profile,
        Extrusion::straight(1.0, ExtrudeSide::Along),
        Tol::witness(),
    )
    .unwrap()
    .body
    .into_body()
}

/// **R1 probe (claim 1), FIXED by the union pass (F1): a conformal
/// curved touch between DISTINCT-KEY value-equal carriers.** The pin
/// rests in the cradle's bite: a genuine 60-degree x 1.0 conformal
/// patch contact between two instances — no coincident vertices, no
/// line-edge events, no planar-face rests, so no exact sweep and no
/// same-key conformal arm can see it. Pre-fix this probe pinned the
/// silent Ok(()) (the R1 review's core finding); the conservative
/// loudness backstop now refuses the pair as UNDECIDABLE, naming the
/// conformal-rest class the C9 exclusion ring would certify.
#[test]
fn r1_probe_conformal_touch_between_instances_refuses_undecidable() {
    let b60 = (15f64).to_radians().tan(); // bulge of a 60-degree arc
    let cradle = [b60, -b60]
        .into_iter()
        .map(r1_cradle)
        .find(|b| {
            topo::validate_geometric(b, Tol::witness()).is_ok()
                && b.faces().any(|(fk, _)| {
                    matches!(
                        b.face_surface(fk),
                        Ok(geom::Surface::Cylinder { frame, radius, .. })
                            if (frame.origin().x - 2.0).abs() < 1e-9
                                && (frame.origin().y - 2.0).abs() < 1e-9
                                && (radius.get() - 0.5).abs() < 1e-9
                    )
                })
        })
        .expect("one bulge sign yields the valid bitten cradle");
    // Pin taller than the cradle so no cap plane meets a cradle strut.
    let pin = r1_pin(-0.2, 1.4);
    assert_eq!(
        topo::validate_geometric(&pin, Tol::witness()),
        Ok(()),
        "pin is tier-3"
    );
    let mut body = cradle.clone();
    topo::graft_disjoint(&mut body, &pin).unwrap();
    assert_eq!(
        topo::validate_geometric(&body, Tol::witness()),
        Ok(()),
        "tier 3 cannot see the touch (the #382 half-1 statement)"
    );
    let cyl_faces = |b: &Body<f64>| -> Vec<topo::FaceKey> {
        b.faces()
            .filter_map(|(k, _)| match b.face_surface(k) {
                Ok(geom::Surface::Cylinder { frame, radius, .. })
                    if (frame.origin().x - 2.0).abs() < 1e-9
                        && (frame.origin().y - 2.0).abs() < 1e-9
                        && (radius.get() - 0.5).abs() < 1e-9 =>
                {
                    Some(k)
                }
                _ => None,
            })
            .collect()
    };
    let faces = cyl_faces(&body);
    assert_eq!(faces.len(), 4, "bite wall + three pin walls: {faces:?}");
    // The union fix (F1): the conservative loudness backstop refuses
    // the cross-solid curved pair as UNDECIDABLE — the conformal-rest class,
    // named — instead of validating silently. (Pre-fix this probe
    // pinned the silent Ok(()) the R1 review found.)
    let errs =
        topo::validate_pseudomanifold(&body, &topo::ContactRecords::default(), Tol::witness())
            .expect_err("the cross-solid curved proximity refuses loudly");
    assert!(
        errs.iter()
            .any(|e| matches!(e, topo::ValidationError::CensusUndecidable { .. })),
        "the backstop names the undecidable pair: {errs:?}"
    );
    // The DECLARED direction: a patch record naming the cross-key
    // pair certifies — both walls store their rows at rest, so the chart
    // region measures the contact — and what is left is the backstop's
    // refusal of the pairs nothing declares.
    let bite = faces[0];
    let pin_wall = *faces.last().unwrap();
    let mut records = topo::ContactRecords::default();
    records.extend([topo::Cited::new(
        topo::Contact::new(&body, topo::Cell::Face(bite), topo::Cell::Face(pin_wall)).unwrap(),
        topo::Cites::decided(0),
    )]);
    let errs = topo::validate_pseudomanifold(&body, &records, Tol::witness())
        .expect_err("the undeclared curved proximities still refuse");
    let names =
        |e: &topo::ValidationError, f: topo::FaceKey| format!("{e:?}").contains(&format!("{f:?}"));
    assert!(
        errs.iter().all(
            |e| matches!(e, topo::ValidationError::CensusUndecidable { .. })
                && !(names(e, bite) && names(e, pin_wall))
        ),
        "the declared pair certifies; only the backstop speaks, about other pairs: {errs:?}"
    );
}

/// **R1 DELTA probe (backstop exclusion attack): curved x planar
/// transverse overlap with NO vertex/line/planar evidence.** A unit
/// ball (revolved meridian — curved faces and curved seam edges only,
/// no line edges) grafted with a plate whose slab swallows the ball's
/// upper cap: genuine cross-instance material overlap. The backstop
/// excludes curved x planar pairs ("their contact classes either
/// leave vertex/line/planar evidence ... or are the pure-tangency
/// class"); this configuration leaves neither, and is transverse
/// interference, not tangency. The probe records the gate's answer.
#[test]
fn r1_delta_probe_ball_cap_embedded_in_plate() {
    let ball_lp = bulge_loop(vec![
        (Point2::new(0.0, -1.0), 1.0),
        (Point2::new(0.0, 1.0), 0.0),
    ]);
    let axis = sweep::RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: geom_core::Vec2::new(0.0, 1.0),
    };
    let profile = Profile::new(SketchPlane::xy(), vec![ball_lp])
        .validate(Tol::witness())
        .unwrap();
    let ball = sweep::revolve(&profile, axis, sweep::Revolution::Full, Tol::witness())
        .unwrap()
        .body;
    assert_eq!(
        topo::validate_geometric(&ball, Tol::witness()),
        Ok(()),
        "ball is tier-3"
    );
    // The plate: x, y in [-3, 3], z in [0.3, 1.3] — the ball's upper
    // cap (z > 0.3) is inside the plate's material; the ball's poles
    // (y = +/-1, z = 0) and seam circles (z = 0 plane) never meet the
    // plate's boundary, and the plate's line edges (|x| = 3 or
    // |y| = 3) are far from the ball.
    let lp = bulge_loop(vec![
        (Point2::new(-3.0, -3.0), 0.0),
        (Point2::new(3.0, -3.0), 0.0),
        (Point2::new(3.0, 3.0), 0.0),
        (Point2::new(-3.0, 3.0), 0.0),
    ]);
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, 0.3));
    let plate = extrude(
        &Profile::new(plane, vec![lp])
            .validate(Tol::witness())
            .unwrap(),
        Extrusion::straight(1.0, ExtrudeSide::Along),
        Tol::witness(),
    )
    .unwrap()
    .body;
    assert_eq!(
        topo::validate_geometric(&plate, Tol::witness()),
        Ok(()),
        "plate is tier-3"
    );
    let mut body = plate.clone().into_body();
    topo::graft_disjoint(&mut body, &ball).unwrap();
    let verdict =
        topo::validate_pseudomanifold(&body, &topo::ContactRecords::default(), Tol::witness());
    println!("ball-cap-in-plate verdict: {verdict:?}");
    let errs = verdict.expect_err(
        "R1 DELTA FINDING if this fires as Ok: a curved x planar transverse \
         overlap validated SILENTLY — the class the backstop's curved x planar \
         exclusion claims always leaves evidence or is pure tangency",
    );
    assert!(
        errs.iter().any(|e| matches!(
            e,
            topo::ValidationError::CensusUndecidable { .. }
                | topo::ValidationError::UnrecordedContact { .. }
        )),
        "loud somehow: {errs:?}"
    );
}

/// **R1 FINAL-DELTA probe (F5 lemma edge): a REFLEX (270-degree) arc
/// cap.** The plane reach box's lemma says an arc bulges at most its
/// radius from its chord — false for major arcs (sagitta up to 2r),
/// so the cap's box misses the far half of the disc. A ball tangent
/// to the cap INSIDE that uncovered zone probes whether the system
/// still refuses (the arc's neighbouring wall face's own sound box
/// must catch the ball) or validates silently through the lemma gap.
#[test]
fn r1_final_delta_probe_reflex_arc_cap_stays_loud() {
    // Pac-man prism: 270-degree arc r 1 about the origin, endpoints
    // at angles -135/+135 degrees (chord on the left), extruded 1.
    let b270 = (67.5f64).to_radians().tan();
    let at = |deg: f64| {
        let th = deg.to_radians();
        Point2::new(th.cos(), th.sin())
    };
    let lp = bulge_loop(vec![
        // chord from 135 to 225 (straight)
        (at(135.0), 0.0),
        // the 270-degree arc from 225 around to 135
        (at(225.0), b270),
    ]);
    let pac = extrude(
        &Profile::new(SketchPlane::xy(), vec![lp])
            .validate(Tol::witness())
            .unwrap(),
        Extrusion::straight(1.0, ExtrudeSide::Along),
        Tol::witness(),
    )
    .unwrap()
    .body;
    assert_eq!(
        topo::validate_geometric(&pac, Tol::witness()),
        Ok(()),
        "pac prism tier-3"
    );
    // The ball: radius 0.3, tangent to the top cap (z = 1) at
    // (0.65, 0), i.e. resting on the cap deep inside the reflex zone
    // (the cap's vertex hull is the chord x = cos 135 ~ -0.707, so
    // the +x half of the disc is beyond hull + pad on no axis... the
    // probe asks the gate, not the box).
    let ball_lp = bulge_loop(vec![
        (Point2::new(0.0, -0.3), 1.0),
        (Point2::new(0.0, 0.3), 0.0),
    ]);
    let axis = sweep::RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: geom_core::Vec2::new(0.0, 1.0),
    };
    // Place the ball by translating the SKETCH plane: center lands at
    // (0.65, 0, 1.3) — beyond even the cap's padded box on x (box hi
    // ~ 0.293), tangent to the cap plane z = 1 at (0.65, 0, 1).
    let ball_plane = SketchPlane::xy_at(Point3::new(0.65, 0.0, 1.3));
    let ball = sweep::revolve(
        &Profile::new(ball_plane, vec![ball_lp])
            .validate(Tol::witness())
            .unwrap(),
        axis,
        sweep::Revolution::Full,
        Tol::witness(),
    )
    .unwrap()
    .body;
    assert_eq!(
        topo::validate_geometric(&ball, Tol::witness()),
        Ok(()),
        "ball tier-3"
    );
    let mut body = pac.clone().into_body();
    topo::graft_disjoint(&mut body, &ball).unwrap();
    let verdict =
        topo::validate_pseudomanifold(&body, &topo::ContactRecords::default(), Tol::witness());
    println!("reflex-arc cap + tangent ball verdict: {verdict:?}");
    let errs = verdict.expect_err(
        "R1 FINAL-DELTA FINDING if Ok: the reflex-arc lemma gap admits a silent \
         tangent touch",
    );
    assert!(
        errs.iter()
            .any(|e| matches!(e, topo::ValidationError::CensusUndecidable { .. })),
        "loud somehow else: {errs:?}"
    );
}
