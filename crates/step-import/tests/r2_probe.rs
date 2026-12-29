//! Review probe: the scenes of `r2-scenes/`, a shard a test, and the scenes
//! that take a cut off under each fault.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, missing_docs)]
use crate::r2_runner::answer;
const A: &str = include_str!("../../../r2-scenes/a.txt");
const B: &str = include_str!("../../../r2-scenes/b.txt");
const C: &str = include_str!("../../../r2-scenes/c.txt");
const M: &str = include_str!("../../../r2-scenes/m.txt");
fn shard(of: &str, k: usize, n: usize) {
    let mut out = String::new();
    for line in of.lines().enumerate().filter(|(i, l)| i % n == k && !l.is_empty()).map(|x| x.1) {
        let clock = std::time::Instant::now();
        out += &format!("R2| {}: {} ({}s)\n", line.split(';').next().unwrap(), answer(line).replace('\n', " "), clock.elapsed().as_secs());
    }
    panic!("told\n{out}");
}
fn fault(n: u32) {
    topo::test_support::R2_MUT.store(n, std::sync::atomic::Ordering::Relaxed);
    let mut out = String::new();
    for line in M.lines() { out += &format!("M{n:02}| {}: {}\n", line.split(';').next().unwrap(), answer(line).replace('\n', " ").chars().take(260).collect::<String>()); }
    panic!("told\n{out}");
}
macro_rules! shards { ($of:ident, $n:expr, $($name:ident $k:expr),*) => { $(#[test] fn $name() { shard($of, $k, $n) })* } }
macro_rules! faults { ($($name:ident $k:expr),*) => { $(#[test] fn $name() { fault($k) })* } }
fn back(n: u32) {
    use crate::a_read_back_body_whose_seam_slides_shells as rows;
    topo::test_support::R2_MUT.store(n, std::sync::atomic::Ordering::Relaxed);
    let mut out = String::new();
    for (name, row) in rows::R2_ROWS { if let Err(e) = std::panic::catch_unwind(*row) {
        let s = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
        out += &format!("RB{n:02}| {name}: {}\n", s.replace('\n', " ").chars().take(200).collect::<String>()); } }
    panic!("told\nRB{n:02}| done\n{out}");
}
macro_rules! backs { ($($name:ident $k:expr),*) => { $(#[test] fn $name() { back($k) })* } }
shards!(A, 20, r2_a00 0, r2_a01 1, r2_a02 2, r2_a03 3, r2_a04 4, r2_a05 5, r2_a06 6, r2_a07 7, r2_a08 8, r2_a09 9, r2_a10 10, r2_a11 11, r2_a12 12, r2_a13 13, r2_a14 14, r2_a15 15, r2_a16 16, r2_a17 17, r2_a18 18, r2_a19 19);
shards!(B, 16, r2_b00 0, r2_b01 1, r2_b02 2, r2_b03 3, r2_b04 4, r2_b05 5, r2_b06 6, r2_b07 7, r2_b08 8, r2_b09 9, r2_b10 10, r2_b11 11, r2_b12 12, r2_b13 13, r2_b14 14, r2_b15 15);
faults!(r2_m00 0, r2_m02 2, r2_m03 3, r2_m04 4, r2_m05 5, r2_m06 6, r2_m07 7, r2_m08 8, r2_m09 9, r2_m10 10, r2_m11 11, r2_m12 12, r2_m13 13, r2_m14 14, r2_m15 15, r2_m16 16, r2_m17 17, r2_m18 18, r2_m19 19, r2_m20 20, r2_m21 21, r2_m22 22, r2_m23 23, r2_m24 24, r2_m26 26, r2_m27 27, r2_m28 28, r2_m29 29, r2_m30 30, r2_m31 31, r2_m32 32, r2_m99 99);
backs!(r2_rb00 0, r2_rb02 2, r2_rb03 3, r2_rb04 4, r2_rb05 5, r2_rb06 6, r2_rb07 7, r2_rb08 8, r2_rb09 9, r2_rb10 10, r2_rb11 11, r2_rb12 12, r2_rb13 13, r2_rb14 14, r2_rb15 15, r2_rb16 16, r2_rb17 17, r2_rb18 18, r2_rb19 19, r2_rb20 20, r2_rb21 21, r2_rb22 22, r2_rb23 23, r2_rb24 24, r2_rb26 26, r2_rb27 27, r2_rb28 28, r2_rb29 29, r2_rb30 30, r2_rb31 31, r2_rb32 32, r2_rb99 99);
shards!(C, 12, r2_c00 0, r2_c01 1, r2_c02 2, r2_c03 3, r2_c04 4, r2_c05 5, r2_c06 6, r2_c07 7, r2_c08 8, r2_c09 9, r2_c10 10, r2_c11 11);
