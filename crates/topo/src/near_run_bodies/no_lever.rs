//! **What refuses a body in the band once no length gates a cell's
//! certificate** (`docs/DESIGN.md` `[topology.tiers]`: "a certified pair
//! of cells is proved to meet only on what the cells share: no length
//! gates that proof"). The certificate then signs a narrow arm or a
//! tongue in the band on its sides alone, so the one reading that refuses
//! such a body is the asks' (`clearance::part_distance`), and it refuses
//! by naming the part. Read on [`super`]'s fixtures, at the scalar of the
//! module that compiles them.

use super::*;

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
/// pair of these bodies on its sides, so the pair is `Embedded`. Red too
/// where a run gates the certificate again and refuses first, at the
/// departure, naming no part.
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

/// **A rim lying a rounding off another face, met at a vertex alone,
/// is refused by the asks, naming it.** [`wall_over_a_rim`], as built
/// and in every pose of [`poses`]: the pair `A`, `B` refuses as a part
/// of `B` within the band of `A`, the part `Q2` or an edge out of it,
/// and the whole body refuses the same way. The asks are asked before
/// any cell of the pair is read, so they name the part first. Red where
/// the asks are not asked: the walk then reads the pair `Crosses`, two
/// stations about `1.1e-10` apart, naming no part.
#[test]
fn a_rim_lying_a_rounding_off_another_face_is_refused_by_the_asks_by_name() {
    for pose in poses() {
        let what = format!("the wall over a rim, {}, at {SCALAR}", pose.name);
        let built = wall_over_a_rim(pose);
        let body = &built.body;
        let q2 = (pose.map)(floor_at(90.0, 3.0));
        let at_q2 = |v: VertexKey| {
            let (p, q) = (
                body.get_point(body.get_vertex(v).unwrap().point).unwrap(),
                pt(q2),
            );
            // The point as stored is the corner as stated, to the bit.
            format!("{p:?}") == format!("{q:?}")
        };
        let names_q2 = |verdict: &Embedding| match verdict {
            Embedding::Refused(EngineRefusal::Sliver {
                near: Some(part), ..
            }) if part.length.1 < band() => match part.stranger {
                crate::clearance::StrangerPart::Vertex(v) => at_q2(v),
                crate::clearance::StrangerPart::Edge(e) => {
                    let e = body.get_edge(e).unwrap();
                    [e.he_plus, e.he_minus]
                        .iter()
                        .any(|&h| at_q2(body.get_half_edge(h).unwrap().start))
                }
            },
            _ => false,
        };
        let (pair, whole) = read_pair(&what, &built, ["A", "B"]);
        assert!(
            names_q2(&pair),
            "{what}: A, B refuse naming Q2 or an edge out of it: {pair:?}"
        );
        assert!(
            matches!(
                whole,
                Embedding::Refused(EngineRefusal::Sliver { near: Some(_), .. })
            ),
            "{what}: the body refuses by the asks: {whole:?}"
        );
    }
}
