//! **A strip that holds two shared edges, one along each side, is halved
//! between them first** (`topo`'s touching split, `injective::Refine::of`).
//! No cell that holds both sides is certified, however short it is, and by
//! metres alone the walk halved a sliver along its length down to cells
//! about as short as the sliver is wide. Halved across, one is embedded in
//! under twenty splits. Shared edges on ONE side of a cell ask for no such cut.
#![allow(clippy::expect_used)]

use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use profile::{SketchPlane, test_support::bulge_loop};
use sweep::loft_body;
use sweep::test_support::extruded;
use topo::clearance::{
    Budgets, CertificateArm, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal, embedded,
};
use topo::construction::Construct;
use topo::{Body, EdgeKey, Geometric};

/// The rod's radius.
const R: f64 = 0.5;

/// `of` is embedded, at the gate's budgets, in fewer than `most` splits.
#[track_caller]
fn embedded_within(what: &str, of: &Geometric<'_, f64>, most: usize, tol: Tol) {
    let faces = of.body().faces().map(|(f, _)| f).collect();
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    let band = Band::linear(tol).expect("the witness band");
    let report = embedded(of, faces, band, budgets);
    println!("[sliver] {what}: {:?} {:?}", report.verdict, report.receipt);
    assert_eq!(
        report.verdict,
        Embedding::Embedded,
        "{what}: {:?}",
        report.receipt
    );
    assert!(report.receipt.splits < most, "{what}: {:?}", report.receipt);
}

/// `body`'s edges whose carrier `is` holds of.
fn edges(body: &Body<f64>, is: impl Fn(&geom::Curve3<f64>) -> bool) -> Vec<EdgeKey> {
    body.edges()
        .filter(|(_, e)| {
            let curve = body.get_curve_geom(e.curve).and_then(|g| g.certified());
            curve.is_some_and(|c| is(c.carrier()))
        })
        .map(|(k, _)| k)
        .collect()
}

/// `body` with its edge `e` cut `share` of the way along.
fn cut(body: &Body<f64>, e: EdgeKey, share: f64, tol: Tol) -> Body<f64> {
    let mut body = body.clone();
    let curve = body.get_edge(e).expect("the edge").curve;
    let (t0, t1) = body
        .get_curve_geom(curve)
        .and_then(|g| g.certified())
        .expect("a certified curve")
        .params();
    body.split_edge(e, t0 + share * (t1 - t0), tol)
        .expect("the edge is cut");
    body
}

/// The slice `100 ε` thick a plane cuts off a rod near its top, a metre
/// long.
fn slice(tol: Tol) -> Body<f64> {
    let deep = 100.0 * tol.eps();
    let half = (deep * (2.0 * R - deep)).sqrt();
    extruded(
        SketchPlane::xy(),
        vec![bulge_loop(vec![
            (Point2::new(-half, 0.0), 0.0),
            (Point2::new(half, 0.0), deep / half),
        ])],
        1.0,
        tol,
    )
}

/// **A thin slice's wall and flat share both its long edges**: it takes 5
/// splits. By metres alone it spent its budget of 65,536 pairs.
#[test]
fn a_slice_a_hundred_bands_thick_is_embedded_in_a_few_cells() {
    let tol = Tol::witness();
    let slice = slice(tol);
    let of = topo::geometric(&slice, tol).expect("the slice passes tier 3");
    embedded_within("the slice", &of, 20, tol);
}

/// **A long side in two edges is one side still**: the slice with either of
/// its long edges cut, whose faces then share three edges. Asked on fixture
/// facts: tier 3 refuses a vertex in the middle of a line, which could be
/// joined away.
#[test]
fn a_slice_with_a_long_side_in_two_edges_is_embedded_as_cheaply() {
    let tol = Tol::witness();
    let slice = slice(tol);
    let mut long = 0;
    for e in edges(&slice, |c| matches!(c, geom::Curve3::Line(_))) {
        let (a, b) = slice.edge_vertices(e).expect("the edge's ends");
        let at = |v| topo::readback::vertex_point(&slice, v).expect("a point");
        if (at(a) - at(b)).norm() < 0.5 {
            continue;
        }
        long += 1;
        let cut = cut(&slice, e, 0.3, tol);
        embedded_within(
            &format!("the slice with {e:?} cut"),
            &Geometric::fixture(&cut),
            20,
            tol,
        );
    }
    assert_eq!(long, 2, "the slice's long edges");
}

/// **The two shared edges may be the short ones**: a lens's two arcs
/// extruded a hundredth, whose walls share an edge at each end of the lens.
/// The cut between them is the one metres choose too: it takes 5 splits either
/// way. Red where a long thin cell is cut across whatever parts its edges.
#[test]
fn a_flat_lens_whose_walls_share_its_two_short_edges_is_embedded_in_a_few_cells() {
    let tol = Tol::witness();
    for bulge in [0.02, 0.2] {
        let lens = extruded(
            SketchPlane::xy(),
            vec![bulge_loop(vec![
                (Point2::new(-1.0, 0.0), bulge),
                (Point2::new(1.0, 0.0), bulge),
            ])],
            0.01,
            tol,
        );
        let of = topo::geometric(&lens, tol).expect("the lens passes tier 3");
        embedded_within(&format!("the lens of bulge {bulge}"), &of, 20, tol);
    }
}

/// A circle elbow turned `0.1` about an axis `300 ε` past its rim and
/// tilted by `tilt`: its wall on that side is some 27 times as long as it
/// is wide at its widest, and all but pinched. Its rims are whole, or where
/// `ended` end where the wall turns through a cap, as the loft ends them.
fn elbow(tilt: f64, ended: bool, tol: Tol) -> Body<f64> {
    let start = core::f64::consts::FRAC_PI_4;
    let rim = |t: f64| Point2::new(t.cos(), t.sin());
    let circle = vec![bulge_loop(vec![
        (rim(start), 1.0),
        (rim(start + core::f64::consts::PI), 1.0),
    ])];
    let turned = Affine3::rotation_about_axis(
        Point3::new(1.0 + 300.0 * tol.eps(), 0.0, 0.0),
        Vec3::new(0.0, tilt.cos(), tilt.sin()),
        0.1,
    );
    let places = [Affine3::identity(), turned]
        .map(|m| SketchPlane::from_frame(geom_core::test_support::rigid(&m, tol)));
    let sections = vec![circle; 2];
    if ended {
        let matching = sweep::LoftMatch::InOrder;
        let built = loft_body::<f64>(&sections, &places, &matching, 1, tol);
        return built.expect("the elbow builds").body.into_body();
    }
    let built = sweep::test_support::loft_body_unparted::<f64>(&sections, &places, 1, tol);
    let whole = built.expect("the elbow builds").body;
    topo::test_support::finished("the elbow", whole, tol).into_body()
}

/// **A wall as long and as thin is not halved across where its shared edges
/// lie on one side of it.** The pinched elbow's wall against itself
/// (untilted) and its cap against its wall (tilted) are read best whole
/// across. Red where any thin cell is halved across: the first then spends
/// its budget of 65,536 pairs, and the second is refused on `Departure`.
///
/// **And however its rims are cut**: each arc of a rim in two edges, and in
/// three. A cap and a wall then share two or three edges, all on one side.
/// Red where a count of shared edges asks for the cut: the tilted elbow is
/// then refused on `Departure`.
///
/// **The tilted elbow as the loft ends its rims is not certified** at the
/// default ε, and is at `1e-6`, where it is as much wider. The
/// certificate has no reading for a vertex where its two faces are tangent
/// (`work/embedwalk/the-injectivity-certificate-has-no-arm-for-a-turned-seams-pieces.md`).
/// Red when it is `Embedded` again: that item is then done.
///
/// The tilted elbow is not asked below `1e-10`, where it refuses on that arm
/// whatever its cells
/// (`work/embedwalk/a-tilted-circle-elbows-cap-against-its-wall-refuses-departure-at-1e-12.md`).
#[test]
fn a_pinched_elbow_is_embedded_however_its_rims_are_cut() {
    let tol = Tol::witness();
    let ask = |what: &str, body: &Body<f64>| {
        let of = topo::geometric(body, tol).expect("the elbow passes tier 3");
        embedded_within(what, &of, 1_000, tol);
    };
    ask("the untilted elbow", &elbow(0.0, true, tol));
    if tol.eps() < 1e-10 {
        return;
    }
    let ended = elbow(0.3, true, tol);
    if tol.eps() < 1e-8 {
        let of = topo::geometric(&ended, tol).expect("the elbow passes tier 3");
        let faces = ended.faces().map(|(f, _)| f).collect();
        let budgets = Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        };
        let band = Band::linear(tol).expect("the witness band");
        let read = embedded(&of, faces, band, budgets).verdict;
        assert!(
            matches!(
                read,
                Embedding::Refused(EngineRefusal::Uncertified {
                    arm: CertificateArm::Departure,
                    ..
                })
            ),
            "{read:?}"
        );
    } else {
        ask("the tilted elbow, its rims ended", &ended);
    }

    let elbow = elbow(0.3, false, tol);
    ask("the tilted elbow", &elbow);
    let mut arcs = 0;
    for e in edges(&elbow, |c| matches!(c, geom::Curve3::Circle(_))) {
        let in_two = cut(&elbow, e, 0.5, tol);
        arcs += 1;
        ask(&format!("{e:?} in two"), &in_two);
        ask(&format!("{e:?} in three"), &cut(&in_two, e, 0.5, tol));
    }
    assert_eq!(arcs, 8, "each rim is four arcs");
}

/// **A seam between two of its walls may be two edges as well**: each of the
/// elbow's four seams cut part way along, at a vertex that nothing else meets,
/// untilted and tilted. The two walls are smooth to each other there, and are
/// parted by the one graph over the seam's two pieces. Asked on fixture facts,
/// since no door leaves such a vertex.
///
/// Red if two pieces of one spline offer no graph.
#[test]
fn a_pinched_elbow_with_a_seam_in_two_edges_is_embedded() {
    let tol = Tol::witness();
    for tilt in [0.0, 0.3] {
        let elbow = elbow(tilt, false, tol);
        let seams = edges(&elbow, |c| matches!(c, geom::Curve3::Nurbs(_)));
        assert_eq!(seams.len(), 4, "tilted by {tilt}");
        for e in seams {
            for share in [0.4, 0.7] {
                embedded_within(
                    &format!("{e:?} cut at {share}, tilted by {tilt}"),
                    &Geometric::fixture(&cut(&elbow, e, share, tol)),
                    1_000,
                    tol,
                );
            }
        }
    }
}
