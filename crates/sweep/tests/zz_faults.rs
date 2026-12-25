//! Scratch: each planted fault against the suites, one after another.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#[test]
fn faults_survive() {
    let exe = std::env::current_exe().unwrap();
    for f in "none panics held_each held_none one_way".split(' ') {
        let out = std::process::Command::new(&exe)
            .env("CAD_FAULT", f)
            .env_remove("NEXTEST")
            .args([
                "--test-threads",
                "4",
                "--skip",
                "zz_faults",
                "a_circle_elbows_pinched_wall_is_embedded",
                "a_seam_that_turns",
                "elbow",
                "a_loft",
            ])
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
