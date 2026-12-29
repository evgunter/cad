//! Review probe: the unit's sweep rows, and each fault against all of them.
#![allow(clippy::all, clippy::pedantic, dead_code, unused, unsafe_code)]
mod common;
#[path = "shell_openings_beside_risen_walls.rs"]
mod shell_openings_beside_risen_walls;
mod r3_mut {
    use super::shell_openings_beside_risen_walls as rows;
    fn against(mutant: &str) {
        unsafe { std::env::set_var("R3_MUT", mutant) };
        let all: &[(&str, fn())] = &[
            ("an_l_opens_at_its_inner_sides", rows::an_l_opens_at_its_inner_sides),
            ("an_l_opens_beside_a_wall_that_leans", rows::an_l_opens_beside_a_wall_that_leans),
            ("a_bar_opens_beside_a_round_wall", rows::a_bar_opens_beside_a_round_wall),
            ("a_t_opens_at_its_undersides", rows::a_t_opens_at_its_undersides),
            ("a_cross_opens_at_the_sides_of_its_arms", rows::a_cross_opens_at_the_sides_of_its_arms),
            ("a_channel_opens_at_its_floor", rows::a_channel_opens_at_its_floor),
            ("a_cut_out_corner_opens_at_its_floor", rows::a_cut_out_corner_opens_at_its_floor),
            ("a_pocket_opens_at_its_floor", rows::a_pocket_opens_at_its_floor),
            ("a_pocket_opens_at_its_round_floor", rows::a_pocket_opens_at_its_round_floor),
            ("a_round_wall_past_half_way_round_opens", rows::a_round_wall_past_half_way_round_opens),
            ("half_a_stepped_shaft_opens_at_its_narrow_wall", rows::half_a_stepped_shaft_opens_at_its_narrow_wall),
            ("a_plate_opens_round_the_foot_of_an_arm", rows::a_plate_opens_round_the_foot_of_an_arm),
            ("a_boss_alone_would_float_and_refuses", rows::a_boss_alone_would_float_and_refuses),
            ("a_counterbore_opens_at_its_shoulder", rows::a_counterbore_opens_at_its_shoulder),
            ("an_l_shaped_void_opens_at_its_inner_side", rows::an_l_shaped_void_opens_at_its_inner_side),
            ("an_l_with_a_rounded_corner_opens_at_its_inner_side", rows::an_l_with_a_rounded_corner_opens_at_its_inner_side),
            ("an_l_opens_beside_a_bore_near_its_wall", rows::an_l_opens_beside_a_bore_near_its_wall),
            ("a_plate_opens_round_a_boss_near_its_edge", rows::a_plate_opens_round_a_boss_near_its_edge),
            ("a_plate_opens_round_an_arms_foot_near_its_edge", rows::a_plate_opens_round_an_arms_foot_near_its_edge),
            ("a_plate_opens_beside_a_tower_at_its_hole", rows::a_plate_opens_beside_a_tower_at_its_hole),
            ("an_uneven_counterbore_opens_at_its_shoulder", rows::an_uneven_counterbore_opens_at_its_shoulder),
            ("a_foot_no_longer_than_the_wall_is_thick_is_filled", rows::a_foot_no_longer_than_the_wall_is_thick_is_filled),
            ("half_a_stepped_shaft_opens_beside_a_slot_by_its_step", rows::half_a_stepped_shaft_opens_beside_a_slot_by_its_step),
            ("an_l_under_a_spline_top_opens_at_its_inner_side", rows::an_l_under_a_spline_top_opens_at_its_inner_side),
        ];
        let red: Vec<&str> = all.iter().filter(|(_, f)| std::panic::catch_unwind(*f).is_err()).map(|r| r.0).collect();
        assert!((mutant == "none") == red.is_empty(), "R3MUT {mutant}: red {red:?}");
        println!("R3MUT {mutant}: red {} {red:?}", red.len());
    }
    #[test]
    fn none() {
        against("none");
    }
    #[test]
    fn skip_ring_outer() {
        against("skip_ring_outer");
    }
    #[test]
    fn skip_ring_ring() {
        against("skip_ring_ring");
    }
    #[test]
    fn no_filled() {
        against("no_filled");
    }
    #[test]
    fn meet_other() {
        against("meet_other");
    }
    #[test]
    fn unread_empty() {
        against("unread_empty");
    }
    #[test]
    fn meet_empty() {
        against("meet_empty");
    }
    #[test]
    fn cut_group() {
        against("cut_group");
    }
    #[test]
    fn side() {
        against("side");
    }
    #[test]
    fn clear_ring() {
        against("clear_ring");
    }
    #[test]
    fn discs_all() {
        against("discs_all");
    }
    #[test]
    fn discs_none() {
        against("discs_none");
    }
    #[test]
    fn outermost() {
        against("outermost");
    }
    #[test]
    fn last() {
        against("last");
    }
    #[test]
    fn no_mixed() {
        against("no_mixed");
    }
    #[test]
    fn any_hole() {
        against("any_hole");
    }
    #[test]
    fn round_any() {
        against("round_any");
    }
    #[test]
    fn sense() {
        against("sense");
    }
    #[test]
    fn cross_names() {
        against("cross_names");
    }
    #[test]
    fn order() {
        against("order");
    }
    #[test]
    fn twin_any() {
        against("twin_any");
    }
    #[test]
    fn beside() {
        against("beside");
    }
    #[test]
    fn enters() {
        against("enters");
    }
    #[test]
    fn joined() {
        against("joined");
    }
}
