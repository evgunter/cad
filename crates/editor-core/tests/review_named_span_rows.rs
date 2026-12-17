//! Rows from the review of the named-span unit (PR 9196).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::analysis::AxisScalar;
use editor_core::VarId;
use editor_core::analysis::SpanRefusal;
use geom_core::{Interval, Sym};

/// **The pair's named door reads a span's width by bits, as `f64`'s
/// door does**: `[-0.0, 0.0]` is a span of width to it, so with no
/// session installed it refuses `NeedsSession`, and inside one it binds.
/// Red where the guard compares by value (`lo != hi`), under which the
/// door binds `[-0.0, 0.0]` with no session.
#[test]
fn the_pairs_named_door_reads_a_signed_zero_span_by_bits() {
    let var = VarId::new(0, 7);
    assert_eq!(
        f64::axis(-0.0, 0.0).err(),
        Some(SpanRefusal::Unrepresentable)
    );
    assert_eq!(
        <Sym<Interval> as AxisScalar>::axis_of(var, -0.0, 0.0).err(),
        Some(SpanRefusal::NeedsSession)
    );
    assert_eq!(
        <Sym<Interval> as AxisScalar>::axis_of_in(11, var, -0.0, 0.0).err(),
        Some(SpanRefusal::NeedsSession)
    );
    assert!(crate::fixture::in_session(|| {
        <Sym<Interval> as AxisScalar>::axis_of(var, -0.0, 0.0).is_ok()
    }));
}
