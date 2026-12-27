//! A plate drilled with `n` round holes, as one n-ary operation or one a hole.
use geom_core::{Point2, Tol};
use sweep::test_support as ts;
fn mb(k: &str) -> u64 {
    let s = std::fs::read_to_string("/proc/self/status").unwrap();
    s.lines().find(|l| l.starts_with(k)).unwrap().split_whitespace().nth(1).unwrap().parse::<u64>().unwrap() / 1024
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (chain, cols, rows) = (a[1] == "chain", a[2].parse::<usize>().unwrap(), a[3].parse::<usize>().unwrap());
    let tol = Tol::witness();
    let n = cols * rows;
    let plate = ts::finished("the plate", ts::block::<f64>(cols as f64, rows as f64, 0.5, tol), tol);
    let tools: Vec<_> = (0..n).map(|k| {
        let at = Point2::new((k % cols) as f64 + 0.5, (k / cols) as f64 + 0.5);
        ts::finished("a tool", ts::cylinder_of_arcs_at(2, 0.25, at, -0.25, 1.0, tol), tol)
    }).collect();
    println!("{} {n}: before {} MB", a[1], mb("VmRSS"));
    let t = std::time::Instant::now();
    if chain {
        let mut held = plate;
        for tool in &tools {
            let Ok(topo::BooleanResult::Body(b)) = topo::subtract(&held, tool, tol) else { panic!("not cut") };
            held = b.body;
        }
        println!("{} {n}: at the most {} MB, after {} MB, {:?}", a[1], mb("VmHWM"), mb("VmRSS"), t.elapsed());
    } else {
        let members: Vec<_> = std::iter::once(&plate).chain(&tools).enumerate()
            .map(|(rank, body)| topo::NaryMember::<f64> { body, rank: rank as _ }).collect();
        let mut run = topo::nary_boolean(topo::NaryOp::Subtract, &members, topo::SweepStrategy::Realized, tol);
        assert!(matches!(run.end, topo::NaryEnd::Built));
        println!("{} {n}: at the most {} MB, with the run held {} MB, {} judgements, {} steps, {:?}", a[1], mb("VmHWM"), mb("VmRSS"), run.judgements.len(), run.steps.len(), t.elapsed());
        unsafe extern "C" { fn malloc_trim(pad: usize) -> i32; }
        let mut let_go = |what: &str| { unsafe { malloc_trim(0); } println!("{} {n}: {what} let go: {} MB", a[1], mb("VmRSS")); };
        let last = run.steps.pop();
        let_go("nothing (one trim)");
        for s in &mut run.steps { s.holdings = Default::default(); s.parts = Vec::new(); s.restated = Vec::new(); }
        let_go("the steps' holdings, parts and restated rows");
        run.steps.clear(); let_go("every step's body but the last");
        run.judgements.clear(); let_go("the judgements");
        drop(last); let_go("the last step");
    }
}
