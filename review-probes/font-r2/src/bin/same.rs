// The answer depends on the request alone: 8 threads, shuffled, refusals between, against one answer each from a fresh process order.
use text_outlines::*;
fn main() {
    let d = std::env::args().nth(1).unwrap();
    let fonts: Vec<Vec<u8>> = ["Caladea-Regular.ttf", "Cantarell-Regular.otf", "NotoNaskhArabic-Regular.ttf", "NotoSansDevanagari-Regular.ttf"].iter().map(|f| std::fs::read(format!("{d}/{f}")).unwrap()).collect();
    let mut bad = fonts[1].clone(); bad[300..3000].fill(0xff);
    let mut jobs: Vec<(&[u8], &str)> = vec![(&bad, "fix"), (b"x", "a")];
    for f in &fonts { for t in ["AVATAR", "fix", "سلام", "नमस्ते", "", "a\nb"] { jobs.push((f, t)); } }
    let n = jobs.len();
    let first: Vec<_> = std::thread::scope(|s| { let h: Vec<_> = (0..8).map(|k| { let jobs = &jobs; s.spawn(move || (0..n * 5).map(|i| { let j = (i * (2 * k + 3) + k * 7) % n; (j, outlines(&newest(), jobs[j].0, jobs[j].1)) }).collect::<Vec<_>>()) }).collect(); h.into_iter().flat_map(|h| h.join().unwrap()).collect() });
    let mut m = vec![None; n]; let mut diff = 0;
    for (j, r) in first { match &m[j] { None => m[j] = Some(r), Some(o) => diff += usize::from(*o != r) } }
    println!("{n} requests, {diff} differ");
}
