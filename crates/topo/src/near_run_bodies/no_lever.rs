//! **What refuses a body in the band**: no length gates a cell's
//! certificate (`crates/topo/README.md`, "The embedding question"), so it
//! signs a narrow arm or a tongue in the band on its sides alone, and the
//! one reading that refuses such a body is the asks'
//! (`clearance::part_distance`), by naming the part. And **a valid body
//! that a length would refuse** ([`the_lid`]), beside its neighbour in
//! the band. Read on [`super`]'s fixtures, at the scalar of the
//! module that compiles them.

use super::*;
use crate::clearance::Crossing;

/// A fixture of [`super`], built at a width in a pose.
type Build = fn(f64, Pose) -> Built;

/// Whether `verdict` refuses a part of one face within the band of the
/// other, by name.
fn names_a_part(verdict: &Embedding) -> bool {
    matches!(
        verdict,
        Embedding::Refused(EngineRefusal::Sliver { near: Some(part), .. })
            if part.length.1 < band()
    )
}

/// **A narrow arm within the band of its partner is refused by the asks,
/// naming the part.** The L and the notch with `S` cut back to
/// [`in_band`], as built and in every pose of [`poses`]: the pair `S`, `P`
/// refuses as a part of one face within the band of the other, and the
/// whole body is never `Embedded`. The tongue whose edge `T` hangs half a
/// band over `A` is the same reading's
/// (`a_part_within_the_band_of_the_other_face_refuses_by_name`).
///
/// Red where the asks are not asked: the certificate signs every cell
/// pair of these bodies on its sides, so the pair is `Embedded`. A length
/// that gates the certificate moves nothing here, since the ask is asked
/// before the walk.
#[test]
fn a_narrow_arm_in_the_band_is_refused_by_the_asks_by_name() {
    let arms: [(&str, Build); 2] = [("the L", the_l), ("the notch", the_notch)];
    for pose in poses() {
        for (shape, build) in arms {
            refused_by_name(&format!("{shape}, {}", pose.name), &build(in_band(), pose));
        }
    }
}

/// **An edge that leaves the shared vertex and lies within the band of
/// the other face is refused by the asks, naming the part.** The taper
/// with `S` cut back to [`in_band`]: `S`'s edge from `P0`, a vertex of
/// the shared edge, runs to `S4`, which hangs within the band over `P`.
/// The certificate signs the pair's cells on their sides, as the cell
/// row `a_partner_on_one_edge_crossing_the_other_piece_is_never_parted`
/// pins a half-plane along an edge a rounding off at exactly 180°, so
/// what refuses the body is `S4`'s distance to `P`, a vertex off what the
/// two share. Red where the asks are not asked: the pair is then
/// `Embedded`.
#[test]
fn an_edge_from_the_shared_vertex_within_the_band_is_refused_by_the_asks_by_name() {
    for pose in poses() {
        refused_by_name(
            &format!("the taper, {}", pose.name),
            &the_taper(in_band(), pose),
        );
    }
}

/// The pair `S`, `P` of `built` refuses a part in the band by name, and
/// the whole body is never `Embedded`.
fn refused_by_name(what: &str, built: &Built) {
    let (pair, body) = read(what, built);
    assert!(
        names_a_part(&pair),
        "{what} at {SCALAR}: S, P refuse a part in the band by name: {pair:?}"
    );
    assert!(
        !matches!(body, Embedding::Embedded),
        "{what} at {SCALAR}: the body is never embedded: {body:?}"
    );
}

/// The heading `deg` degrees round from `+x` in `z = 0`, `reach` out,
/// as `cos` and `sin` round it.
fn floor_at(deg: f64, reach: f64) -> P {
    let r = deg.to_radians();
    [reach * r.cos(), reach * r.sin(), 0.0]
}

/// The heading `deg` in the wall `x = 0`, at `reach·(0, sin, cos)`.
fn wall_at(deg: f64, reach: f64) -> P {
    let r = deg.to_radians();
    [0.0, reach * r.sin(), reach * r.cos()]
}

/// **The wall over a pinched floor's rim, closed as a body**: a
/// bipyramid with apexes `O` (the origin) and `Pk`. About `O` its faces
/// are `B`, the floor `z = 0` from 35° to 90° (the rim `O`–`Q2` along
/// `+y`, three units out, as `cos 90°` rounds it, so `Q2` stands
/// `1.8e-16` off `x = 0`), and `A`, the wall `x = 0` from 60° to 120°,
/// four units out, which holds that rim inside its sector; `X1`, `X2`
/// fan from `Q2` to `W1` over `x > 0`, and `Y` closes `W2` to `Q1`. The
/// faces about `Pk` close the ring. `A` and `B` share the vertex `O`
/// alone, and `B`'s rim lies on `A`: the cell pair of
/// `injective`'s `pinched_faces_meeting_a_rounding_apart_are_the_asks`.
fn wall_over_a_rim(pose: Pose) -> Built {
    polyhedron(
        &[
            ("O", [0.0, 0.0, 0.0]),
            ("Q1", floor_at(35.0, 4.0)),
            ("Q2", floor_at(90.0, 3.0)),
            ("Z", [0.9, 2.7, 0.9]),
            ("W1", wall_at(60.0, 4.0)),
            ("W2", wall_at(120.0, 4.0)),
            ("Pk", [1.0, 6.0, 0.3]),
        ],
        &[
            ("B", &["O", "Q1", "Q2"]),
            ("X1", &["O", "Q2", "Z"]),
            ("X2", &["O", "Z", "W1"]),
            ("A", &["O", "W1", "W2"]),
            ("Y", &["O", "W2", "Q1"]),
            ("PB", &["Pk", "Q2", "Q1"]),
            ("PX1", &["Pk", "Z", "Q2"]),
            ("PX2", &["Pk", "W1", "Z"]),
            ("PA", &["Pk", "W2", "W1"]),
            ("PY", &["Pk", "Q1", "W2"]),
        ],
        pose,
    )
}

/// **A rim lying a rounding off another face, met at a vertex alone, is
/// refused by the asks, naming it.** [`wall_over_a_rim`], as built and in
/// every pose of [`poses`]: the certificate signs the pair `A`, `B` on
/// its sides wherever a rounding leaves one, so what rejects the pair is
/// the asks' refusal, held while it is walked: an edge or a vertex of the
/// one face off `O` within the band of the other. The whole body is
/// rejected by that refusal, or by two stations the walk finds within the
/// band of each other, which outrank it (at ε 1e-6). The walk is given a
/// short budget: nothing it certifies lifts a held refusal. Red where the
/// asks are not asked, or a certificate lifts one.
#[test]
fn a_rim_lying_a_rounding_off_another_face_is_refused_by_the_asks_by_name() {
    let short = Budgets {
        max_cell_pairs: 1024,
        ..budgets()
    };
    let band = Band::linear(tol()).unwrap();
    for pose in poses() {
        let built = wall_over_a_rim(pose);
        let geometric = crate::geometric(&built.body, tol()).expect("tier 3 passes the wall");
        let pair = ["A", "B"].map(|name| built.faces[name]).to_vec();
        let all = built.body.faces().map(|(k, _)| k).collect();
        for (what, faces) in [("A, B", pair), ("the body", all)] {
            let verdict = crate::clearance::embedded(&geometric, faces, band, short).verdict;
            let together = matches!(
                verdict,
                Embedding::Crosses(Crossing::Coincidence { distance, .. })
                    if distance < super::band()
            );
            assert!(
                names_a_part(&verdict) || (what == "the body" && together),
                "the wall over a rim, {}, {what} at {SCALAR}: refused by its part in the band: \
                 {verdict:?}",
                pose.name
            );
        }
    }
}

/// **A lid that leaves its plate at a shallow corner at both ends of
/// their edge**: `P`, the plate in `z = 0`, and `S`, the lid, share
/// `P0`–`P1`, one long. At each end `P` turns 176° and `S` 175°, each onto
/// an edge that ends five units out, so near each end `S` hangs over `P`.
/// `S` opens from `P` by `phi` about `P0`–`P1` and reaches two across it;
/// its near corners `SL`, `SR` hang `5·sin 5°·phi = 0.436·phi` over `P`,
/// and every other part of it off `P0`–`P1` stands farther. `riseL`,
/// `riseR` and `riseB` climb from `S`'s free edges to the outer walls, so
/// no wall is low along its length. `S`'s and `P`'s charts start along
/// `P0`–`P1` in every pose.
fn the_lid(phi: f64, pose: Pose) -> Built {
    let (sin, cos) = 5.0_f64.to_radians().sin_cos();
    let (left, right, near) = (-5.0 * cos, 1.0 + 5.0 * cos, 5.0 * sin);
    let front = 5.0 * cos * 4.0_f64.to_radians().tan();
    let up = |x: f64, y: f64| [x, y * phi.cos(), y * phi.sin()];
    // A mirrored body's cycles are run backward: turned so that they too
    // start on `P0`–`P1`.
    let charted = |mut cycle: [&'static str; 6]| {
        if pose.mirrored {
            cycle.rotate_left(2);
        }
        &*Box::leak(Box::new(cycle))
    };
    polyhedron(
        &[
            ("P0", [0.0, 0.0, 0.0]),
            ("P1", [1.0, 0.0, 0.0]),
            ("L0", [left, front, 0.0]),
            ("L1", [left, 3.0, 0.0]),
            ("R0", [right, front, 0.0]),
            ("R1", [right, 3.0, 0.0]),
            ("SL", up(left, near)),
            ("SR", up(right, near)),
            ("BL", up(left, 2.0)),
            ("BR", up(right, 2.0)),
            ("TL", [left, front, 0.5]),
            ("TR", [right, front, 0.5]),
            ("UL", [left, 3.0, 1.0]),
            ("UR", [right, 3.0, 1.0]),
        ],
        &[
            ("S", charted(["P0", "P1", "SR", "BR", "BL", "SL"])),
            ("P", charted(["P1", "P0", "L0", "L1", "R1", "R0"])),
            ("left", &["L0", "TL", "SL", "BL", "UL", "L1"]),
            ("right", &["R0", "R1", "UR", "BR", "SR", "TR"]),
            ("back", &["L1", "UL", "UR", "R1"]),
            ("riseB", &["BL", "BR", "UR", "UL"]),
            ("frontL", &["P0", "TL", "L0"]),
            ("frontR", &["P1", "R0", "TR"]),
            ("riseL", &["P0", "SL", "TL"]),
            ("riseR", &["P1", "TR", "SR"]),
        ],
        pose,
    )
}

/// **A valid body that a length refuses, and its neighbour in the band
/// that tier 3 refuses**: [`the_lid`], in every pose of [`poses`].
/// - `phi` of five bands: the near corners clear `P` by 2.2 bands, so the
///   body is valid, and the pair `S`, `P` and the whole body are
///   `Embedded`. At either end of `P0`–`P1` the two faces part at a sine of
///   at most `sin 5°·phi`, which times the two that `S` reaches is 0.87 of
///   a band. With that product held past the band the walk halves the pair
///   at the ends until its budget is spent, 65,533 splits.
/// - `phi` of two bands: the near corners stand 0.87 of a band off the
///   plate, over its two rims `L0`–`L1` and `R0`–`R1`. The outer walls
///   `left` and `right` each hold such a corner and the rim under it in one
///   loop, so tier 3 refuses each by its boundary's reading against itself,
///   and the question is not asked. The asks' own refusal of a part this
///   near is this module's other rows'.
///
/// Red on the first where a length gates a cell's certificate, and on the
/// second where tier 3 passes the lid.
#[test]
fn a_lid_shallow_at_both_ends_of_its_edge_is_embedded_and_in_the_band_is_refused_by_name() {
    let ask = |pose: Pose| {
        let built = the_lid(5.0 * band(), pose);
        let geometric = crate::geometric(&built.body, tol()).expect("tier 3 passes the lid");
        let pair = ["S", "P"].map(|name| built.faces[name]).to_vec();
        let all = built.body.faces().map(|(k, _)| k).collect();
        [pair, all].map(|faces| {
            let budgets = Budgets {
                max_cell_pairs: 4096,
                ..budgets()
            };
            let band = Band::linear(tol()).unwrap();
            crate::clearance::embedded(&geometric, faces, band, budgets).verdict
        })
    };
    for pose in poses() {
        let [pair, body] = ask(pose);
        assert!(
            matches!((&pair, &body), (Embedding::Embedded, Embedding::Embedded)),
            "the lid five bands open, {}, at {SCALAR}: embedded: {pair:?}, {body:?}",
            pose.name
        );
        let built = the_lid(2.0 * band(), pose);
        let found = crate::geometric(&built.body, tol()).map(|_| ());
        let refused = |wall: &str| {
            found.as_ref().is_err_and(|errors| {
                errors.iter().any(|e| {
                    matches!(e, crate::ValidationError::LoopSelfMeetingUndecided { face, .. }
                        if *face == built.faces[wall])
                })
            })
        };
        assert!(
            refused("left") && refused("right"),
            "the lid two bands open, {}, at {SCALAR}: refused by its near corners: {found:?}",
            pose.name
        );
    }
}

/// **A floor and a wall on one edge whose other rims run along one ray**,
/// closed as a body about `O` (the origin): `F`, the floor `z = 0` from
/// `+x` round to 180°, and `G`, the wall `y = 0` from `+x` up and round to
/// `-x`, on the shared edge `O`–`E`. `F`'s rim `O`–`F2` is three units
/// long, as `sin 180°` rounds it, so `F2` stands `3.7e-16` off `G`'s
/// longer rim `O`–`G2`; `X1` to `X3` fan between the two rims beneath, and
/// the faces about `Pk` close the ring. `F` and `G` are the cell pair of
/// `injective`'s `a_partner_on_one_edge_crossing_the_other_piece_is_never_parted`
/// at 180°.
fn rims_along_one_ray(pose: Pose) -> Built {
    polyhedron(
        &[
            ("O", [0.0, 0.0, 0.0]),
            ("E", [4.0, 0.0, 0.0]),
            ("Fy", [0.0, 4.0, 0.0]),
            ("F2", floor_at(180.0, 3.0)),
            ("Gz", [0.0, 0.0, 4.0]),
            ("G2", [-4.0, 0.0, 0.0]),
            ("Z1", [-2.0, 1.0, -1.7]),
            ("Z2", [-2.0, -1.9, 0.7]),
            ("Pk", [-1.0, 3.0, 3.0]),
        ],
        &[
            ("F", &["O", "F2", "Fy", "E"]),
            ("G", &["O", "E", "Gz", "G2"]),
            ("X1", &["O", "Z1", "F2"]),
            ("X2", &["O", "Z2", "Z1"]),
            ("X3", &["O", "G2", "Z2"]),
            ("PF1", &["Pk", "Fy", "F2"]),
            ("PF2", &["Pk", "E", "Fy"]),
            ("PG1", &["Pk", "Gz", "E"]),
            ("PG2", &["Pk", "G2", "Gz"]),
            ("P1", &["Pk", "F2", "Z1"]),
            ("P2", &["Pk", "Z1", "Z2"]),
            ("P3", &["Pk", "Z2", "G2"]),
        ],
        pose,
    )
}

/// **An edge lying a rounding off another face's own edge is refused by
/// the asks, naming its far vertex**: [`rims_along_one_ray`]'s pair `F`,
/// `G`, as built and in every pose of [`poses`]. The far vertex's nearest
/// point of `G` is on `G`'s rim, where the taper's is inside `P`. Red
/// where the asks are not asked. The walk is given a short budget:
/// nothing it certifies lifts a held refusal.
#[test]
fn an_edge_along_the_other_faces_edge_is_refused_by_the_asks_by_name() {
    let short = Budgets {
        max_cell_pairs: 64,
        ..budgets()
    };
    for pose in poses() {
        let built = rims_along_one_ray(pose);
        let geometric = crate::geometric(&built.body, tol()).expect("tier 3 passes the rims");
        let band = Band::linear(tol()).unwrap();
        let pair = ["F", "G"].map(|name| built.faces[name]).to_vec();
        let verdict = crate::clearance::embedded(&geometric, pair, band, short).verdict;
        assert!(
            names_a_part(&verdict),
            "the rims along one ray, {}, at {SCALAR}: refused by its part in the band: {verdict:?}",
            pose.name
        );
    }
}
