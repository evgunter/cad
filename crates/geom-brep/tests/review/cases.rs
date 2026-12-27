//! Reviewer's probe of a spheroid face's measures against `review/oracle.py`.
//! `REVIEW_CASES=<file> cargo nextest run -p geom-brep review_probe --no-capture --run-ignored all`
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;
use geom::{Curve3, Ellipse, Frame, SpheroidRadii, Surface};
use geom_brep::FaceSense;
use geom_brep::props::quad::{FaceCutBounds, LaneRun, RoundWindow};
use geom_brep::props::{
    LoopEdge, PropsError, curved_face_holding, reads_by_quadrature, spheroid_face_rounds,
    state_vertex_points,
};
use geom_core::interval::Interval;
use geom_core::scalar_map::Reads as _;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Point3, Real as _, Size, Tol, Vec3};

pub fn edge<T: geom_core::Real>(c: Curve3<T>, a: f64, b: f64, start: u32, end: u32) -> LoopEdge<T> {
    let (t0, t1, forward) = if a < b { (a, b, true) } else { (b, a, false) };
    LoopEdge::hand_built(c, T::from_f64(t0), T::from_f64(t1), forward, start, end)
}
pub fn band() -> Band {
    Band::linear_at(Tol::witness(), 1e-9).unwrap()
}
pub fn conic(c: Point3<f64>, p: Vec3<f64>, q: Vec3<f64>, t0: f64, t1: f64, tags: (u32, u32)) -> LoopEdge<f64> {
    let (n, long, short) = (p.cross(q), p.norm(), q.norm());
    let size = Size::fixture;
    if (long - short).abs() <= 1e-10 * long {
        return edge(Curve3::circle(c, n, size(long), p), t0, t1, tags.0, tags.1);
    }
    let (frame, long, short, from) = if long > short {
        (Frame::new(c, n, p), long, short, 0.0)
    } else {
        (Frame::new(c, n, q), short, long, FRAC_PI_2)
    };
    edge(Curve3::Ellipse(Ellipse::new(frame, size(long), size(short))), t0 - from, t1 - from, tags.0, tags.1)
}
pub fn stated(edges: Vec<LoopEdge<f64>>) -> Vec<LoopEdge<f64>> {
    let points = edges.iter().map(LoopEdge::traversal_start).collect();
    state_vertex_points(edges, points).unwrap()
}
pub fn lane(s: &Surface<f64>, loops: &[Vec<LoopEdge<f64>>], held: &[Point3<f64>], sense: FaceSense) -> Result<LaneRun, PropsError> {
    let iv = Interval::from_f64;
    let loops: Vec<Vec<LoopEdge<Interval>>> = loops.iter().map(|l| l.iter().map(LoopEdge::read_brackets).collect()).collect();
    let loops: Vec<&[LoopEdge<Interval>]> = loops.iter().map(Vec::as_slice).collect();
    let held: Vec<_> = held.iter().map(|p| Point3::new(iv(p.x), iv(p.y), iv(p.z))).collect();
    spheroid_face_rounds::<f64>(&s.read_brackets(), &loops, &held, sense, Point3::origin(), band(), RoundWindow::at(0), &mut |_, _| Ok(true))
}
pub fn closed_iv(s: &Surface<f64>, loops: &[Vec<LoopEdge<f64>>], held: &[Point3<f64>], sense: FaceSense) -> Result<FaceCutBounds, PropsError> {
    let iv = Interval::from_f64;
    let loops: Vec<Vec<LoopEdge<Interval>>> = loops.iter().map(|l| l.iter().map(LoopEdge::read_brackets).collect()).collect();
    let loops: Vec<&[LoopEdge<Interval>]> = loops.iter().map(Vec::as_slice).collect();
    let held: Vec<_> = held.iter().map(|p| Point3::new(iv(p.x), iv(p.y), iv(p.z))).collect();
    let r = curved_face_holding(&s.read_brackets(), &loops, &held, sense, band())?;
    Ok(FaceCutBounds { flux: r.flux, area: r.area })
}
pub fn closed_f64(s: &Surface<f64>, loops: &[Vec<LoopEdge<f64>>], held: &[Point3<f64>], sense: FaceSense) -> Result<[f64; 2], PropsError> {
    let loops: Vec<&[LoopEdge<f64>]> = loops.iter().map(Vec::as_slice).collect();
    let r = curved_face_holding(s, &loops, held, sense, band())?;
    Ok([r.area, r.flux])
}
pub fn backwards(lp: &[LoopEdge<f64>]) -> Vec<LoopEdge<f64>> {
    lp.iter().rev().map(|e| LoopEdge { forward: !e.forward, start: e.end, end: e.start, ..e.clone() }).collect()
}

#[test]
#[ignore = "reviewer's probe"]
fn review_probe_cases() {
    let text = std::fs::read_to_string(std::env::var("REVIEW_CASES").unwrap()).unwrap();
    let v3 = |x: &[f64]| Vec3::new(x[0], x[1], x[2]);
    for case in text.split("end\n").filter(|c| !c.trim().is_empty()) {
        let (mut name, mut k, mut a) = (String::new(), 0.0, 0.0);
        let (mut frame, mut want, mut held, mut loops) = (vec![], vec![], vec![], Vec::<Vec<Vec<f64>>>::new());
        for line in case.lines() {
            let mut it = line.split_whitespace();
            let tag = it.next().unwrap();
            if tag == "case" {
                name = it.next().unwrap().into();
                k = it.next().unwrap().parse().unwrap();
                a = it.next().unwrap().parse().unwrap();
                continue;
            }
            let x: Vec<f64> = it.map(|x| x.parse().unwrap()).collect();
            match tag {
                "frame" => frame = x,
                "want" => want = x,
                "held" => held.push(Point3::origin() + v3(&x)),
                "loop" => loops.push(vec![]),
                "edge" => loops.last_mut().unwrap().push(x),
                _ => panic!(),
            }
        }
        let o = Point3::origin() + v3(&frame);
        let s = Surface::Spheroid {
            frame: Frame::new(o, v3(&frame[3..]), v3(&frame[6..])),
            radii: SpheroidRadii::fixture(a, a * k, Tol::witness()),
        };
        let loops: Vec<Vec<LoopEdge<f64>>> = loops.iter().map(|lp| {
            let n = lp.len() as u32;
            stated(lp.iter().zip(0u32..).map(|(e, i)| conic(Point3::origin() + v3(e), v3(&e[3..]), v3(&e[6..]), e[9], e[10], (i, (i + 1) % n))).collect())
        }).collect();
        let far = (o - Point3::origin()).norm();
        let big = a * k.max(1.0);
        let ulp = [(far + big) / k.min(1.0) * big, (far + big) / k.min(1.0) * big * (far + big)].map(|x| x * f64::EPSILON);
        let show = |tag: &str, got: Result<[Interval; 2], PropsError>, sign: f64| match got {
            Err(e) => println!("{name} k={k} a={a} far={far:.0} {tag}: REFUSED {e:?}"),
            Ok(got) => {
                let w = [want[0], want[1] * sign];
                let mut line = String::new();
                let mut bad = false;
                for i in 0..2 {
                    let miss = (got[i].lo() - w[i]).max(w[i] - got[i].hi()).max(0.0);
                    bad |= miss > 0.0;
                    let size = [want[0], a * a * a * k][i];
                    line += &format!(" miss {:.1}ulp rel {:.1e} wide {:.1e}", miss / ulp[i], miss / size, (got[i].hi() - got[i].lo()) / size);
                }
                println!("{name} k={k} a={a} far={far:.0} {tag}: {}{line}", if bad { "MISS" } else { "ok" });
            }
        };
        let by_quad = reads_by_quadrature(&s, loops.iter().flatten(), band());
        let back: Vec<_> = loops.iter().map(|l| stated(backwards(l))).collect();
        for (sense, loops, sign, t) in [(FaceSense::ALONG, &loops, 1.0, "along"), (FaceSense::AGAINST, &back, -1.0, "against")] {
            let start = std::time::Instant::now();
            let run = lane(&s, loops, &held, sense);
            let took = start.elapsed();
            let work = run.as_ref().map_or(0, |r| r.spent);
            show(&format!("lane-{t}[{took:.0?},{work}]"), run.map(|r| [r.bounds.area, r.bounds.flux]), sign);
            if !held.is_empty() && sign > 0.0 {
                show("lane-unheld", lane(&s, loops, &[], sense).map(|r| [r.bounds.area, r.bounds.flux]), sign);
            }
            if !by_quad {
                show(&format!("closed-iv-{t}"), closed_iv(&s, loops, &held, sense).map(|b| [b.area, b.flux]), sign);
                show(&format!("closed-f64-{t}"), closed_f64(&s, loops, &held, sense).map(|b| b.map(Interval::from_f64)), sign);
            }
        }
    }
}
