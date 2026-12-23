//! Reviewer probe (PR 9827): a cone's other arc over nearly a whole turn.
use super::*;

#[test]
fn review_a_cones_arc_of_nearly_a_turn_main_read_is_still_read() {
    use core::f64::consts::{FRAC_PI_2, PI};
    let s = cone();
    let (carrier, _) = seam_section(true, None).edges[1].arc.clone().expect("an arc");
    for len in [PI, 5.0, 6.0, 6.2, 6.28, TURN - 1e-4, TURN - 1e-6, TURN - 1e-9, TURN - 1e-12] {
        let end = PI + FRAC_PI_2;
        let b = seam_section(true, Some((carrier.clone(), (end - len, end))));
        let (e, o) = (&b.edges[0], &b.edges[1]);
        let main = conic_arc(e) && conic_arc(o) && under_a_turn(o);
        println!(
            "REVIEW turn cone other {len}: main {main} head {} reach e {} o {}",
            seam_corner(&s, &b).is_some(),
            reaches_under_a_turn(&s, e, band()),
            reaches_under_a_turn(&s, o, band())
        );
    }
    for len in [PI, 5.0, 6.0, 6.2, 6.28, TURN - 1e-6, TURN - 1e-9] {
        let mut b = seam_section(true, None);
        let (c, _) = b.edges[0].arc.clone().expect("an arc");
        b.edges[0].arc = Some((c, (iv0(0.0), iv0(len))));
        let (e, o) = (&b.edges[0], &b.edges[1]);
        let main = conic_arc(e) && conic_arc(o) && under_a_turn(o);
        println!(
            "REVIEW turn cone read {len}: main {main} head {}",
            seam_corner(&s, &b).is_some()
        );
    }
}
