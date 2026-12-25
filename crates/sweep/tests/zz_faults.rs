//! Scratch: each planted fault against the suites, one after another.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#[test]
fn faults_survive() {
    let exe = std::env::current_exe().unwrap();
    for f in "none one_way fold_flat no_pinch no_newton runs_back no_reverse room worst_pair opposed_any opposed_least no_rest held_each held_none to_swapped cut_all".split(' ') {
        let out = std::process::Command::new(&exe)
            .env("CAD_FAULT", f)
            .env_remove("NEXTEST")
            .args(["--test-threads", "4", "--skip", "zz_faults", "--skip", "a_circle_elbows_pinched_wall_is_embedded", "a_seam_that_turns", "pinned_corners", "degree1_loft_slabs", "a_lofts_match_decides"])
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        println!("FAULT {f}");
        for l in text.lines().filter(|l| l.contains("FAILED")) {
            println!("   FAULT {f} {l}");
        }
    }
    panic!("printed");
}
