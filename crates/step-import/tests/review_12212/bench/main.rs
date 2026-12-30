#![allow(warnings, clippy::all)]
mod one_sheet;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SheetUnshown { ComesNear, Singular, Spent }
pub fn review_one_sheet_at<T: geom_core::SpanLocate>(s: &geom::Surface<T>, zero: f64, clear: f64) -> Result<(), SheetUnshown> {
    one_sheet::keeps_to_one_sheet(s, geom_core::Band::new(zero, clear).unwrap())
}
pub fn review_one_sheet<T: geom_core::SpanLocate>(s: &geom::Surface<T>) -> bool { review_one_sheet_at(s, 1e-9, 1e-8).is_ok() }
#[path = "r/net.rs"] mod net;
#[path = "r/proof.rs"] mod proof;
#[path = "r/more.rs"] mod more;
fn main() {
    let a = std::env::args().nth(1).unwrap_or_default();
    proof::all(&a); net::all(&a); more::all(&a);
}
