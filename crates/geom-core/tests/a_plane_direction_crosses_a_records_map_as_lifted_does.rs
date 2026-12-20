//! **A plane direction crosses a stored record's map as its own lift
//! does** (`geom_core::linalg::unit_vec2`, "Crossing scalars"): from
//! `f64` to `Interval` the record map's image is `UnitVec2::lifted`'s,
//! end for end, and no wider than a few roundings; between two scalars
//! of one witness kind the numbers are carried bit for bit.
//!
//! Red where the record map carries the rounded numbers across kinds
//! (a point box that holds no unit), or re-derives the direction at the
//! target (`v/‖v‖` in interval arithmetic, a different box from the
//! enclosure of the nearest unit).

use geom_core::lift::{Bracket, Embed, ValueChannel};
use geom_core::scalar_map::mapped;
use geom_core::{Bounds, Dual, Interval, UnitVec2, Vec2};

/// Directions whose `f64` numbers are each a unit only to rounding.
fn rounded() -> [UnitVec2<f64>; 3] {
    [
        UnitVec2::normalized(Vec2::new(3.0, 1.0)),
        UnitVec2::of_angle(0.7),
        UnitVec2::chord(Vec2::new(-2.5, 0.3)).0,
    ]
}

fn ends(u: UnitVec2<Interval>) -> [u64; 4] {
    let v = u.get();
    [v.x.lo(), v.x.hi(), v.y.lo(), v.y.hi()].map(f64::to_bits)
}

#[test]
fn a_records_map_carries_a_plane_direction_as_lifted_does() {
    for v in rounded() {
        let up: UnitVec2<Interval> = mapped(&v, &Embed);
        assert_eq!(
            ends(up),
            ends(v.lifted::<Interval>()),
            "to Interval: the record map's box is the lift's: {up:?}"
        );
        let width = (up.get().x.hi() - up.get().x.lo()).max(up.get().y.hi() - up.get().y.lo());
        assert!(
            width > 0.0 && width <= 4.0 * f64::EPSILON,
            "to Interval: an enclosure a few roundings wide: {up:?}"
        );
        let same: UnitVec2<f64> = mapped(&v, &ValueChannel);
        assert_eq!(
            [same.get().x, same.get().y].map(f64::to_bits),
            [v.get().x, v.get().y].map(f64::to_bits),
            "within f64: the bits"
        );
        let jet: UnitVec2<Dual<f64>> = mapped(&v, &Embed);
        assert_eq!(
            (
                jet.get().x.value.to_bits(),
                jet.get().y.value.to_bits(),
                jet.get().x.deriv,
                jet.get().y.deriv
            ),
            (v.get().x.to_bits(), v.get().y.to_bits(), 0.0, 0.0),
            "to Dual<f64>, one witness kind: the numbers, constant"
        );
        let again: UnitVec2<Interval> = mapped(&up, &Bracket);
        assert_eq!(
            ends(again),
            ends(up),
            "within Interval: the brackets, end for end"
        );
    }
}
