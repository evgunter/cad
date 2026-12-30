#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code)]
fn driven(eps: &str, seeds: &[u64]) {
    let exe = std::env::current_exe().unwrap();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|sc| {
        for _ in 0..4 {
            sc.spawn(|| {
                while let Some(seed) =
                    seeds.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                {
                    let out = std::process::Command::new(&exe)
                        .args(["shell_pipe_tee::a_shell_does_not_depend", "--nocapture"])
                        .env("CAD_TOLERANCE_EPS", eps)
                        .env("CAD_FUZZ_SEED", format!("0x{seed:016x}"))
                        .output()
                        .unwrap();
                    let text = format!(
                        "{}{}",
                        String::from_utf8_lossy(&out.stdout),
                        String::from_utf8_lossy(&out.stderr)
                    );
                    let bad: Vec<String> = text
                        .lines()
                        .filter(|l| {
                            l.contains(" thick, ")
                                || l.contains("left:")
                                || l.contains("shell_pipe_tee.rs:")
                        })
                        .map(|l| l.chars().take(1500).collect())
                        .collect();
                    println!(
                        "@@{eps}@@ FUZZ {seed:016x} {} {}",
                        out.status.success(),
                        bad.join(" || ")
                    );
                }
            });
        }
    });
    panic!("shown");
}
fn seeds() -> Vec<u64> {
    (0..12u64)
        .map(|k| 0x9e37_79b9_7f4a_7c15u64.wrapping_mul(k + 7))
        .collect()
}
#[test]
fn driver_fuzz_a() {
    driven("1.37e-12", &seeds())
}
#[test]
fn driver_fuzz_b() {
    driven("1e-9", &seeds())
}
#[test]
fn driver_fuzz_c() {
    let mut s = vec![0xf46b_f968_f053_ef01, 0x0167_535a_7ae0_599b];
    s.extend((0..30u64).map(|k| 0x9e37_79b9_7f4a_7c15u64.wrapping_mul(k + 101)));
    driven("1e-6", &s)
}
