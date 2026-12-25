//! REVIEW ROWS (PR 11155, never merged): `topo::one_side_rows` run.
use topo::{one_side_author_rows as author, one_side_rows as rows};

#[test]
fn hunt_alone() {
    rows::hunt_alone();
}
#[test]
fn hunt_cut_plates() {
    rows::hunt_cut_plates();
}
#[test]
fn hunt_uncut_shells() {
    rows::hunt_uncut_shells();
}
#[test]
fn hunt_result_sort() {
    rows::hunt_result_sort();
}
#[test]
fn author_brick() {
    author::a_brick_beside_a_brick_records_what_every_member_records();
}
#[test]
fn author_section() {
    author::a_section_read_inside_records_what_every_member_records();
}
#[test]
fn on_rests_on_the_point_read() {
    rows::on_rests_on_the_point_read();
}
/// What `across_edges`' two silent skips read at a box whose denominator, or
/// direction, holds zero: poison is a silent skip, anything else is decided.
#[test]
fn a_straddling_denominator() {
    use geom_core::k_stats::Bracket;
    use geom_core::{Band, Decide, Interval, Margin, ParamSymbol, Real, Sym, SymBudget, Tol, UnitVec3, Vec3};
    fn at<T: Decide>(what: &str, den: T) {
        let s = T::one() / den;
        let log = Bracket::open();
        let read = geom_core::k_stats::decide(
            geom_core::test_support::StandIn::Reading,
            Margin::of(s),
            Band::linear(Tol::witness()).unwrap(),
        );
        let open = log.finish().escalations.len();
        let w = UnitVec3::squared(Vec3::new(den, T::zero(), T::zero()));
        eprintln!(
            "{what}: 1/den {s:?} finite {} sign {:?} open {open}; unit poison {:?}",
            geom_core::is_finite_length(s),
            read.is_ok(),
            [w.get().x, w.get().y, w.get().z].map(|c| c.is_poison())
        );
    }
    at("f64 zero", 0.0_f64);
    for (lo, hi) in [(-1e-3, 1e-3), (0.0, 1e-3), (0.0, 0.0), (1e-4, 1e-3)] {
        at(&format!("interval [{lo:e}, {hi:e}]"), Interval::from_bounds(lo, hi));
    }
    let budget = SymBudget { max_terms: 64, max_degree: 8 };
    let _ = geom_core::sym::with_session(budget, || {
        let p = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(-1e-3, 1e-3), -1e-3, 1e-3);
        at("sym p", p);
        at("sym p - p", p - p);
    });
}
