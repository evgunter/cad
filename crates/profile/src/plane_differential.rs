#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, unreachable_pub, dead_code)]
#[path = "../tests/common/plane_differential.rs"]
mod read;
pub(crate) use read::Lane;
use crate::seg::{Seg, SharedEnds};
use crate::test_support::PairAsRead;
use geom_core::Band;
pub(crate) fn tap<T: Lane>(s1: &Seg<T>, s2: &Seg<T>, shared: Option<SharedEnds>, band: Band) {
    let Some(p) = PairAsRead::of(s1, s2, shared.is_some(), shared, band) else { return };
    let who = std::thread::current().name().unwrap_or("").rsplit("::").next().unwrap().to_owned();
    read::report(&format!("rows {who}"), "", &p, band);
}
