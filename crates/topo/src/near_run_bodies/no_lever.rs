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
