//! `aggregation <tests dir>...`: what [`aggregation_violations`] says of each
//! directory against the `all.rs` in it, one line a violation under the
//! directory's path. Exits 0 where there is none, and 4 where there is one.
//!
//! `scripts/gates/test-aggregation.sh` runs it, so that the gate and each
//! crate's own `every_suite_file_is_aggregated` ask one reader.

use std::path::Path;
use std::process::ExitCode;

use test_utils::source::aggregation_violations;

fn main() -> std::io::Result<ExitCode> {
    let mut clean = true;
    for dir in std::env::args_os().skip(1) {
        let dir = Path::new(&dir);
        let all_rs = std::fs::read_to_string(dir.join("all.rs"))?;
        for violation in aggregation_violations(dir, &all_rs) {
            println!("  {}: {violation}", dir.display());
            clean = false;
        }
    }
    Ok(if clean {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(4)
    })
}
