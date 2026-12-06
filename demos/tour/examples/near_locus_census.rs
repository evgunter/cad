//! Measurement only: the near run of every face beside every edge of
//! every tour body, read from the edge's span, its whole carrier and the
//! other face's extent along it (`pncad::topo::near_locus_probe`). One
//! `NEARLOCUS` JSON line per edge on stdout.
//!
//! ```sh
//! cd demos/tour
//! CARGO_TARGET_DIR=/home/user/<lane>-target \
//!   cargo run --release --example near_locus_census | grep '^NEARLOCUS\|^STOPS'
//! ```
use pncad::geom_core::Tol;

fn main() {
    let tol = Tol::witness();
    let work = std::env::temp_dir().join("near-locus-store");
    std::fs::create_dir_all(&work).expect("create the assembly stop's store");
    let mut stops = 0;
    let mut bodies = 0;
    demo_tour::walk_tour(
        &mut |stop| {
            stops += 1;
            for sb in &stop.bodies {
                bodies += 1;
                let reach = pncad::topo::WedgeReach::for_runs(&sb.body);
                for row in reach.near_locus_census() {
                    println!("{}", row.json(&format!("{}/{}", stop.name, sb.name)));
                }
            }
        },
        &work,
        tol,
    );
    println!("STOPS {stops} BODIES {bodies}");
}
