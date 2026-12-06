//! **What refuses a body in the band once no length gates a cell's
//! certificate** (`docs/DESIGN.md` `[topology.tiers]`: "a certified pair
//! of cells is proved to meet only on what the cells share: no length
//! gates that proof"). The certificate then signs a narrow arm or a
//! tongue in the band on its sides alone, so the one reading that refuses
//! such a body is the asks' (`clearance::part_distance`), and it refuses
//! by naming the part. Read on [`super`]'s fixtures, at the scalar of the
//! module that compiles them.

use super::*;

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
/// naming the part.** The L, the notch and the taper with `S` cut back to
/// [`in_band`], as built and in every pose of [`poses`]: the pair `S`, `P`
/// refuses as a part of one face within the band of the other, and the
/// whole body is never `Embedded`. The tongue whose edge `T` hangs half a
/// band over `A` is the same reading's
/// (`a_part_within_the_band_of_the_other_face_refuses_by_name`).
///
/// Red where the asks are not asked: the certificate signs every cell
/// pair of these bodies on its sides, so the pair is `Embedded`
/// (measured with the asks skipped, PR body). Red too where a run gates
/// the certificate again and refuses first, at the departure, naming no
/// part.
#[test]
fn a_narrow_arm_in_the_band_is_refused_by_the_asks_by_name() {
    let arms: [(&str, fn(f64, Pose) -> Built); 3] = [
        ("the L", the_l),
        ("the notch", the_notch),
        ("the taper", the_taper),
    ];
    for pose in poses() {
        for (shape, build) in arms {
            let what = format!("{shape}, {}", pose.name);
            let (pair, body) = read(&what, &build(in_band(), pose));
            assert!(
                names_a_part(&pair),
                "{what} at {SCALAR}: S, P refuse a part in the band by name: {pair:?}"
            );
            assert!(
                !matches!(body, Embedding::Embedded),
                "{what} at {SCALAR}: the body is never embedded: {body:?}"
            );
        }
    }
}
