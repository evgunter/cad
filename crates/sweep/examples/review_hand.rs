//! Review probe, not for merge.
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("near") => topo::review_probe::review_a_lune_from_near_a_pole(),
        _ => topo::review_probe::review_how_thin_a_remainder_is_missed(),
    }
}
