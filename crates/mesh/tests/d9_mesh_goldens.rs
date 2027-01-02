//! **The D9 mesh contract, made checkable: committed digests of the
//! whole `Mesh` value for a named corpus at two δ each.**
//!
//! D9 promises a byte-identical mesh for identical `(body, δ, ε)`. The
//! rows elsewhere in this suite check PROPERTIES of a mesh
//! (watertightness, volume, certificate bounds); none of them pins the
//! bytes, so a refactor that reorders ids or renumbers a patch passes
//! all of them while breaking the promise. This row pins the bytes: an
//! FNV-1a digest over every position's bit pattern, every patch's face
//! key and triangle indices, and every boundary polyline, against a
//! constant committed beside it.
//!
//! **A moved digest is not a re-cut.** It says the mesh a body produces
//! changed. Decide whether the new mesh is right; if it is, move the
//! constant in the same change that moved the mesh and say in the PR
//! which bodies moved and why. The way to tell a mesh change from a
//! renumbering is to run this row on the tree WITHOUT the change and
//! on the tree with it — the constants are one tree's reading, and the
//! comparison is between trees.
//!
//! **Corpus coverage**, one line per lane the dispatch in
//! `tessellate` can take:
//!
//! - planar (`planar::tessellate_planar`): every body here has caps;
//!   `holed_prism` carries a ring, `wedge`/`axis_wedge` the degenerate
//!   corners.
//! - the chart lane's walk (`ruled_walk`), on a cylinder or cone face
//!   whose lift is two rows: `rounded_prism` + `washer` (the washer is two
//!   full cylinder walls closed by planar annuli, not a torus) and `cone`
//!   + `cone_wedge`, `cone`'s apex among them.
//! - the chart lane's lattice on a face that is an iso rectangle of its
//!   chart, one body per other `ChartKind`: `ball` + `sphere_wedge`
//!   (Sphere, `ball`'s two poles), `donut` (Torus), and the filleted
//!   holes' bands (thin torus strips with one slit whose chord points
//!   fall between the rows, `the_one_slit_band.rs`) at the δ their rows
//!   read.
//! - the chart lane (`trimmed::tessellate_trimmed`) on an ANALYTIC
//!   carrier and a trim no iso line takes:
//!   `tilted_above` / `tilted_below`, the two halves of a cylinder cut
//!   by an oblique plane — the cut rim is an ellipse, whose stored image
//!   is no iso line of the chart, so the route sends the wall through
//!   the pcurve-driven lane with `cert::cert_cylinder` certificates.
//!   `wide_tilted_above` is the same cut at radius 100, and at its
//!   first δ it is **a corrected face**: its wall's first
//!   triangulation reads over δ and takes three correction rounds
//!   (`mesh::correction`), the most of any natural face measured, so
//!   its digest pins a corrected face's bytes, at each ε the suite runs.
//!   A point at the centroid moves it; the middle of the longest free
//!   side does not, since on that wall the longest free side is the one
//!   that sags most. `wide_barred_wall` (`common::rowless::walls`' pipe
//!   with a bar of half-width 0.6 through it) is the second corrected
//!   body: at δ 0.1 its cylinder faces take ten points, and the longest
//!   side's middle moves its digest. No other corpus body holds a
//!   corrected face. `wide_barred_wall` moved by PR 9015
//!   (`oneround/line-foot`: a line's roots on a quadric read from the
//!   line's datum), from `0xe64a_491b_7fc7_8d4b` and
//!   `0x152e_9594_3822_6fad`: the same 36 and 89 positions and as many
//!   triangles; the bar's four corners on the wall, `(±0.8, ∓0.6, ±0.4)`,
//!   moved by two ulps (2.2e-16 m) onto `x = ±0.8` exactly, and the quads
//!   they bound took their other diagonals.
//!   `notched_wall` and `holed_wall` (`common::rowless::walls`: a pipe
//!   notched across its seam, and one with a bar through it) are walls
//!   bounded by rims and rulings, with a ring on the second; the lane lays
//!   no rows on a cylinder, so these and the tilted halves are its
//!   boundary-point triangulations, and their digests at the three ε are
//!   that triangulation's bytes, which no ε moves. `notched_wall` moved
//!   by PR 7543 (`oneround/conic-pair-readers`: the plane door's roots
//!   on a circle held at its centre are the crest ± the half-chord read
//!   from the extreme that crossed the less, `ConicPoly::roots`, where they
//!   were `acos(−d₀/R)` about the crest; equal in ℝ), from
//!   `0xd6d3_dbb7_1e3f_5f8f` and `0xe61d_4386_75ed_2af5`: the same 28 and
//!   72 positions and the same triangles, 4 and 10 rim points moved by at
//!   most 3.3e-16 m.
//! - trimmed on NURBS: `loft_prism` (walls of degree 1×2) and
//!   `swept_elbow` (1×3), the described-NURBS lane with its
//!   hull-derived certificate and its correction;
//!   `pinned_wedge` and `corner_pinned_through_three`, walls with a
//!   collapsed side, which the lane walks through its vertex. A
//!   `Surface::Approx` face shares the `Nurbs` dispatch arm and the
//!   same lane, on its fit, so these rows cover its code path; what no
//!   fixture in this crate carries is a body that reaches it through
//!   the `Approx` half of the arm.
//!
//! **Thread count.** `the_corpus_digests_the_same_bytes_at_one_and_four_threads`
//! runs the same corpus under an explicit 1-thread and an explicit
//! 4-thread rayon pool: `tessellate`'s per-face dispatch is D9 idiom 1,
//! and a digest that moved between the two widths would be the map
//! leaking its schedule into the bytes.
//!
//! **ε.** ONE table, asserted at whatever ε the run committed. Every
//! digest below was taken at 1e-6, 1e-9 and 1e-12 — the three rows the
//! CI matrix gates — and all three agree, which is the claim
//! `review_m2_pr6_determinism::survives_eps_row_bitwise_independence`
//! makes and argues (the mesh is bitwise a function of `(body, δ)`
//! because ε's one structural consumer, pole/apex identification, is
//! unexercised by these bodies — unexercised, not impossible). This
//! corpus extends that measurement over the trimmed and NURBS bodies
//! that row does not carry. Asserting unconditionally is what keeps it
//! a standing claim: an ε-sensitivity anywhere this corpus reaches
//! turns the row red on the ε row that has it, and the failure message
//! names the committed ε.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use sweep::ExtrudeSide;
use topo::Body;

use crate::common;
use common::*;

fn fnv(h: &mut u64, x: u64) {
    for b in x.to_le_bytes() {
        *h ^= u64::from(b);
        *h = h.wrapping_mul(0x0100_0000_01b3);
    }
}

fn fnv_str(h: &mut u64, s: &str) {
    fnv(h, s.len() as u64);
    for b in s.bytes() {
        fnv(h, u64::from(b));
    }
}

/// Every byte of the mesh value: positions, patches (face key and
/// triangle indices, in patch order) and boundaries (edge key,
/// polyline ids, endpoint vertex ids, in boundary order). A refusal
/// hashes its own typed `Debug`, so a body that stops meshing — or
/// starts — moves the digest.
fn digest(body: &topo::AtRestBody<f64>, delta: f64) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    match mesh::tessellate(body, delta, Tol::witness()) {
        Ok(m) => {
            fnv(&mut h, m.positions.len() as u64);
            for p in &m.positions {
                fnv(&mut h, p.x.to_bits());
                fnv(&mut h, p.y.to_bits());
                fnv(&mut h, p.z.to_bits());
            }
            fnv(&mut h, m.patches.len() as u64);
            for q in &m.patches {
                fnv_str(&mut h, &format!("{:?}", q.face));
                fnv(&mut h, q.triangles.len() as u64);
                for t in &q.triangles {
                    fnv(&mut h, u64::from(t[0]));
                    fnv(&mut h, u64::from(t[1]));
                    fnv(&mut h, u64::from(t[2]));
                }
            }
            fnv(&mut h, m.boundaries.len() as u64);
            for b in &m.boundaries {
                fnv_str(&mut h, &format!("{:?}", b.edge));
                fnv(&mut h, b.points.len() as u64);
                for id in &b.points {
                    fnv(&mut h, u64::from(*id));
                }
                fnv_str(&mut h, &format!("{:?}", b.start_vertex));
                fnv_str(&mut h, &format!("{:?}", b.end_vertex));
            }
        }
        Err(e) => {
            fnv(&mut h, 0xdead_beef);
            fnv_str(&mut h, &format!("{e:?}"));
        }
    }
    h
}

/// The corpus: name, body, and the two δ it is digested at. The
/// NURBS-walled bodies take the δ their own acceptance rows use — a
/// coarse δ there refuses on the certificate, which is a digest too
/// but a less informative one.
/// The δ at which `wide_tilted_above`'s wall takes three correction
/// rounds: the nineteenth of `m5_pr11_trimmed`'s twenty log-spaced δ at
/// `r = 100`, written as the literal that expression rounds to, since a
/// digest's δ is not to pass through `powf`.
const WIDE_TILTED_CORRECTED_DELTA: f64 = 3.926_997_841_830_231e-2;

fn corpus() -> Vec<(&'static str, topo::AtRestBody<f64>, [f64; 2])> {
    vec![
        ("l_prism", l_prism(), [0.05, 0.15]),
        ("holed_prism", holed_prism(), [0.05, 0.15]),
        ("wedge", wedge(), [0.05, 0.15]),
        ("axis_wedge", axis_wedge(), [0.05, 0.15]),
        ("rounded_prism", rounded_prism(), [0.05, 0.15]),
        ("ball", ball(), [0.05, 0.15]),
        ("sphere_wedge", sphere_wedge(1.2), [0.05, 0.15]),
        ("cone", cone(), [0.05, 0.15]),
        ("cone_wedge", cone_wedge(1.0, 1.2), [0.05, 0.15]),
        ("donut", donut(), [0.05, 0.15]),
        ("washer", washer(), [0.05, 0.15]),
        ("tilted_above", tilted_halves().0, [0.1, 0.01]),
        ("tilted_below", tilted_halves().1, [0.1, 0.01]),
        (
            "wide_tilted_above",
            tilted_halves_of(100.0).0,
            [WIDE_TILTED_CORRECTED_DELTA, 1.0],
        ),
        (
            "notched_wall",
            rowless_wall("a notch across the seam"),
            [0.1, 0.01],
        ),
        ("holed_wall", rowless_wall("a bar through"), [0.1, 0.01]),
        (
            "wide_barred_wall",
            rowless_wall("a bar through, half-width 0.6"),
            [0.1, 0.01],
        ),
        ("loft_prism", nurbs_bodies::loft_prism(), [6e-3, 2e-2]),
        ("pinned_wedge", nurbs_bodies::pinned_wedge(), [1e-2, 3e-2]),
        (
            "corner_pinned_through_three",
            nurbs_bodies::corner_pinned_through_three(),
            [1e-2, 3e-2],
        ),
        (
            "swept_elbow",
            sweep::test_support::swept_elbow_lofted(Tol::witness()).body,
            [3e-3, 1e-2],
        ),
        (
            "filleted_hole_three_arcs",
            filleted_plate(0.3, 1e-3, 3),
            [1e-3, 3e-4],
        ),
        (
            "filleted_hole_five_arcs",
            filleted_plate(0.3, 5e-3, 5),
            [3e-3, 1e-3],
        ),
    ]
}

/// One of `common::rowless::walls`, by name.
fn rowless_wall(what: &str) -> topo::AtRestBody<f64> {
    topo::test_support::finished(
        "the body",
        rowless::walls()
            .into_iter()
            .find(|(w, _)| *w == what)
            .unwrap()
            .1,
        geom_core::Tol::witness(),
    )
}

/// The oblique cut of a cylinder, whose two halves carry an elliptical
/// trim rim on an analytic wall — `m5_pr11_trimmed`'s fixture, whose
/// header carries its provenance.
pub(crate) fn tilted_halves() -> (topo::AtRestBody<f64>, topo::AtRestBody<f64>) {
    tilted_halves_of(1.0)
}

/// [`tilted_halves`] at cylinder radius `r` (same height, same cut).
fn tilted_halves_of(r: f64) -> (topo::AtRestBody<f64>, topo::AtRestBody<f64>) {
    use geom_core::{Point2, Point3, Vec3};
    use profile::{Profile, SketchPlane, test_support::bulge_loop};
    use sweep::{Extrusion, extrude};
    use topo::splitting::{SplitPart, split};

    const H: f64 = 2.5;
    const PHI: f64 = 0.3;

    let disc = Profile::new(
        SketchPlane::xy(),
        vec![bulge_loop(vec![
            (Point2::new(-r, 0.0), 1.0),
            (Point2::new(r, 0.0), 1.0),
        ])],
    )
    .validate(Tol::witness())
    .expect("the disc validates");
    let cylinder = extrude(
        &disc,
        Extrusion::straight(H, ExtrudeSide::Along),
        Tol::witness(),
    )
    .expect("the disc extrudes")
    .body;
    let cylinder = topo::test_support::finished("the cylinder", cylinder, Tol::witness());
    let plane = topo::test_support::split_plane(
        Point3::new(0.0, 0.0, H / 2.0),
        Vec3::new(PHI.sin(), 0.0, PHI.cos()),
        geom_core::Tol::witness(),
    );
    let result = split(&cylinder, &plane, Tol::witness()).expect("the oblique cut splits");
    let (SplitPart::Body(above), SplitPart::Body(below)) = (&result.above, &result.below) else {
        panic!("both sides of the oblique cut carry material");
    };
    (
        topo::test_support::finished("the body", Body::clone(above), geom_core::Tol::witness()),
        topo::test_support::finished("the body", Body::clone(below), geom_core::Tol::witness()),
    )
}

/// The NURBS-walled corpus bodies. One name per body, kept because
/// `patch_memo` reads them by it; the bodies themselves are
/// `sweep::test_support`'s, whose doc comments carry the provenance
/// and the derived volumes.
pub(crate) mod nurbs_bodies {
    use geom_core::Tol;

    pub(crate) fn loft_prism() -> topo::AtRestBody<f64> {
        topo::test_support::finished(
            "the body",
            sweep::test_support::loft_prism(Tol::witness()),
            geom_core::Tol::witness(),
        )
    }

    /// A two-section loft of `sweep::test_support::pinned_square` placed
    /// by `ms`, at `v_degree`: `sweep`'s `pinned_corners_build` bodies.
    fn pinned(ms: &[geom_core::Affine3<f64>], v_degree: usize) -> topo::AtRestBody<f64> {
        use sweep::test_support::{pinned_square, rigid_places};
        let tol = Tol::witness();
        sweep::loft_body::<f64>(
            &vec![pinned_square(); ms.len()],
            &rigid_places(ms, tol),
            &sweep::LoftMatch::InOrder,
            v_degree,
            tol,
        )
        .expect("the pinned loft builds")
        .body
    }

    /// The square turned half a radian about its edge x = −1: a hinge,
    /// its two triangle walls each with a collapsed side.
    pub(crate) fn pinned_wedge() -> topo::AtRestBody<f64> {
        let hinge = sweep::test_support::turn_about([-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], 0.5);
        pinned(&[geom_core::Affine3::identity(), hinge], 1)
    }

    /// The square's corner (−1, −1) pinned through three sections at
    /// v-degree 2: one wall over the three, collapsed at the corner.
    pub(crate) fn corner_pinned_through_three() -> topo::AtRestBody<f64> {
        let corner = |a| sweep::test_support::turn_about([-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], a);
        pinned(
            &[geom_core::Affine3::identity(), corner(0.3), corner(0.6)],
            2,
        )
    }
}

/// The committed digest of each corpus body at each of its two δ, in
/// corpus order. Taken on the tree that introduced this row; see the
/// module docs for what moving one means.
const GOLDEN: &[(&str, [u64; 2])] = &[
    // Re-taken after PR 10790 (every frame a rotation): positions identical (the swept elbow's within one rounding, 1.1e-16 m), triangles re-chosen or re-ordered.
    // Re-taken after PR 11713 (a stored direction is a unit vector): positions identical, triangles re-chosen or re-ordered.
    ("l_prism", [0x56fe_6d85_7e52_407c, 0x56fe_6d85_7e52_407c]),
    // Re-taken after PR 10790: positions identical (the swept elbow's within one rounding, 1.1e-16 m), triangles re-chosen or re-ordered.
    // Re-taken after PR 11713 (a stored direction is a unit vector): positions identical, triangles re-chosen or re-ordered.
    (
        "holed_prism",
        [0x7f08_3826_6bd7_5197, 0x7f08_3826_6bd7_5197],
    ),
    // Re-taken when a turn's diagonal came to name its cosine once (`Mat3::rodrigues`): four positions within 1e-16 m,
    // the triangles the same (δ 0.15: re-ordered).
    ("wedge", [0xf313_e0b5_498a_4956, 0xd1dc_0ded_61f0_904a]),
    // Re-taken when a turn's diagonal came to name its cosine once (`Mat3::rodrigues`): two positions within 5e-17 m,
    // the triangles the same.
    ("axis_wedge", [0x1243_d12b_1a89_28ca, 0xa594_ec71_1085_79ee]),
    // Re-taken after PR 10790: positions identical (the swept elbow's within one rounding, 1.1e-16 m), triangles re-chosen or re-ordered.
    // Re-taken after PR 11713 (a stored direction is a unit vector): positions identical, triangles re-chosen or re-ordered.
    (
        "rounded_prism",
        [0xa239_2176_ce3b_d2a9, 0xa239_2176_ce3b_d2a9],
    ),
    ("ball", [0xf617_d594_5ca8_df84, 0x6374_5245_805b_a27b]),
    (
        "sphere_wedge",
        [0xa8ea_eeb4_4e71_1533, 0x9021_be3a_9b50_da59],
    ),
    ("cone", [0x02da_2b2a_7dcc_89d2, 0x1309_6cd8_f2fa_66cc]),
    ("cone_wedge", [0x71ec_6787_8f4c_ac2d, 0x71ec_6787_8f4c_ac2d]),
    ("donut", [0x646e_6ee7_efb7_df63, 0x7549_10a4_dc07_d306]),
    // Re-taken after δ 0.05 re-taken after PR 10790: positions identical, triangles re-ordered.
    // δ 0.05 re-taken after PR 11713 (a stored direction is a unit vector): positions and triangles identical, re-ordered.
    ("washer", [0x4c2c_5629_bad0_2b45, 0x2965_b1fc_027c_1db5]),
    // Re-taken after PR 10682 (a split pairs its crossings face by face): the same positions and triangles, renumbered, its faces keyed otherwise.
    (
        "tilted_above",
        [0x892f_8bc0_19d1_32d2, 0x2082_326e_e73f_1280],
    ),
    // Re-taken after PR 10682: the same positions and triangles, renumbered, its faces keyed otherwise.
    (
        "tilted_below",
        [0x9727_1c5f_af14_55c0, 0xbe83_fb6c_d789_1a98],
    ),
    // Re-taken after PR 10790 (triangles re-chosen), then PR 10682: two rim points within an ulp at radius 100 (7.1e-15 m), 10 and 2 triangles re-chosen, faces keyed otherwise.
    // Re-taken after PR 11713 (a stored direction is a unit vector): positions identical, triangles re-chosen or re-ordered.
    (
        "wide_tilted_above",
        [0x8017_d2bb_b8db_1689, 0xc4f1_462d_51a5_fb30],
    ),
    // Re-taken after PR 11156 (a join compares no pairs whose order moves nothing): positions identical, its faces and edges
    // keyed otherwise, one quad's diagonal re-chosen.
    (
        "notched_wall",
        [0x974d_6718_eb5f_c806, 0x9cc1_4d91_b888_a327],
    ),
    // Re-taken after PR 11713 (a stored direction is a unit vector): positions identical, triangles re-chosen or re-ordered.
    ("holed_wall", [0x85ff_a576_c5f5_794a, 0xd2de_2931_1b87_5a36]),
    (
        "wide_barred_wall",
        [0x1db3_e932_f2c5_847b, 0xe7b0_9df8_c210_8a33],
    ),
    // Re-taken after PR 10790: positions identical, triangles re-chosen or re-ordered.
    // Re-taken after PR 11713 (a stored direction is a unit vector): positions identical, triangles re-chosen or re-ordered.
    ("loft_prism", [0xd3ce_dece_149d_e356, 0x6d45_152a_ef26_f951]),
    // δ 0.01 re-taken after PR 9006's cross form: positions identical, triangles re-chosen.
    // Re-taken after PR 10790: positions identical, triangles re-chosen.
    // Re-taken after PR 11713 (a stored direction is a unit vector): positions identical, triangles re-chosen or re-ordered.
    (
        "pinned_wedge",
        [0x8515_0ebc_dedf_cb80, 0x8c4e_63f5_1bb8_b49a],
    ),
    // δ 0.01 re-taken after PR 9073 decided the planar chart frame, δ 0.03 after PR 9006's
    // cross form: positions identical, triangles re-chosen or re-ordered.
    // Re-taken after PR 10790: positions identical, triangles re-chosen or re-ordered.
    // Re-taken after PR 11642 (no door takes twelve numbers as a rigid motion) and PR 11713 (a stored direction
    // is a unit vector); at PR 11713 positions identical, triangles re-chosen or re-ordered.
    // Re-taken when a turn's diagonal came to name its cosine once (`Mat3::rodrigues`): 694 and 257 positions within
    // 2.2e-16 m, six and two triangles re-chosen.
    (
        "corner_pinned_through_three",
        [0x7b37_2202_6d8f_4b56, 0x1a94_6288_e3af_c2a6],
    ),
    // Re-taken after PR 9031 tightened the mint invariant: positions within
    // one rounding (1.1e-16 m), counts and triangles the same, check_mesh passes.
    // Re-taken after PR 10790: 666 and 259 positions within one rounding (1.1e-16 m), two triangles re-chosen.
    // Re-taken after PR 11713 (a stored direction is a unit vector): positions identical, triangles re-chosen or re-ordered.
    // Re-taken when a turn's diagonal came to name its cosine once (`Mat3::rodrigues`): 3,330 and 1,383 positions within
    // 8.9e-16 m, four triangles re-chosen at δ 0.003.
    (
        "swept_elbow",
        [0x7d01_a761_f6c2_4ff1, 0x63e9_6975_2988_8787],
    ),
    // Re-taken after PR 10790: positions identical, triangles re-chosen.
    // Re-taken after PR 11713 (a stored direction is a unit vector): positions identical, triangles re-chosen or re-ordered.
    (
        "filleted_hole_three_arcs",
        [0x6634_e156_aefe_5160, 0xf5f7_08c8_e0f1_be85],
    ),
    // Re-taken after PR 10790: positions identical, triangles re-chosen.
    // Re-taken after PR 11713 (a stored direction is a unit vector): positions identical, triangles re-chosen or re-ordered.
    (
        "filleted_hole_five_arcs",
        [0xf78f_e8df_8bc6_ae3d, 0xdbe6_3804_1cab_b6d8],
    ),
];

#[test]
fn every_corpus_body_meshes_to_its_committed_digest() {
    let eps = common::eps();
    let corpus = corpus();
    assert_eq!(
        GOLDEN.len(),
        corpus.len(),
        "the committed digest table and the corpus must name the same bodies"
    );
    let mut moved: Vec<String> = Vec::new();
    for ((name, body, deltas), (gname, want)) in corpus.iter().zip(GOLDEN) {
        assert_eq!(name, gname, "corpus and golden table disagree on order");
        for (k, &delta) in deltas.iter().enumerate() {
            let got = digest(body, delta);
            if got != want[k] {
                moved.push(format!(
                    "{name} at delta={delta}: {got:016x}, committed {:016x}",
                    want[k]
                ));
            }
        }
    }
    assert!(
        moved.is_empty(),
        "the mesh moved for {} of {} body/δ pairs at eps={eps}:\n  {}",
        moved.len(),
        2 * corpus.len(),
        moved.join("\n  ")
    );
}

/// Every corpus digest, in corpus order, labelled `body at delta=δ`.
///
/// One derivation for both rows above and below: the committed-table
/// row and the thread-count row must digest the same bodies at the same
/// δ in the same order, or the second proves nothing about the first.
fn corpus_digests(
    corpus: &[(&'static str, topo::AtRestBody<f64>, [f64; 2])],
) -> Vec<(String, u64)> {
    corpus
        .iter()
        .flat_map(|(name, body, deltas)| {
            deltas
                .iter()
                .map(move |&delta| (format!("{name} at delta={delta}"), digest(body, delta)))
        })
        .collect()
}

/// The committed table flattened into [`corpus_digests`]' order.
fn golden_digests() -> Vec<u64> {
    GOLDEN.iter().flat_map(|(_, d)| *d).collect()
}

/// **The thread-count pin.** The corpus digests to the SAME bytes under
/// an explicit 1-thread rayon pool, under an explicit 4-thread one, and
/// against the committed table.
///
/// `tessellate`'s per-face dispatch is D9 idiom 1 — an indexed parallel
/// map into a pre-sized buffer, combined by the sequential arena-order
/// fold that places the patches (idiom 2). Both idioms are
/// schedule-invariant by construction, so this row is not a search for
/// a race: it is the standing evidence that the construction holds, at
/// the two widths that distinguish "no parallelism ran" from "the map
/// ran on several threads".
///
/// **Why an explicit pool rather than `RAYON_NUM_THREADS`.** The
/// environment variable configures the GLOBAL pool, once, at its first
/// use — so a second value in the same process is ignored and a row
/// that set it would silently measure one width twice. A
/// `ThreadPoolBuilder` pool is per-call and `install` binds it for the
/// closure, which is what lets one test binary run both widths.
///
/// The row above digests the same corpus at whatever width the run's
/// ambient pool has, so between them the corpus is pinned at three
/// points, one of them the machine's.
#[test]
fn the_corpus_digests_the_same_bytes_at_one_and_four_threads() {
    let corpus = corpus();
    let at = |threads: usize| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .expect("a rayon pool of the requested width")
            .install(|| corpus_digests(&corpus))
    };
    let one = at(1);
    let four = at(4);
    let want = golden_digests();
    // Both lengths, because every comparison below is a `zip` and a
    // `zip` over a short side is silently a shorter comparison.
    assert_eq!(
        one.len(),
        four.len(),
        "the two pools digested different numbers of body/δ pairs"
    );
    assert_eq!(
        one.len(),
        want.len(),
        "the committed digest table and the corpus must name the same bodies"
    );

    let mut moved: Vec<String> = Vec::new();
    for ((label, got1), (_, got4)) in one.iter().zip(&four) {
        if got1 != got4 {
            moved.push(format!(
                "{label}: 1 thread {got1:016x}, 4 threads {got4:016x} — the map's \
                 result depends on its schedule"
            ));
        }
    }
    for ((label, got1), want) in one.iter().zip(&want) {
        if got1 != want {
            moved.push(format!(
                "{label}: 1 thread {got1:016x}, committed {want:016x}"
            ));
        }
    }
    assert!(
        moved.is_empty(),
        "the mesh is not a function of (body, delta) alone at eps={}:\n  {}",
        common::eps(),
        moved.join("\n  ")
    );
}
