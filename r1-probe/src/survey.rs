//! One list of random operands, run at main and at the head: a line for
//! each body and opening, for `diff`. `survey <from> <to>`.
use crate::*;

fn operand(i: u64, g: &mut Rng) -> Option<(String, AtRestBody<f64>)> {
    let d = |g: &mut Rng| [0., 0., 0.05, -0.05, 0.1, -0.1, 0.25, -0.25][g.n(8)];
    match i % 8 {
        0 => { // polygon prism, star-shaped, some arcs
            let n = 3 + g.n(5);
            let mut o = vec![];
            for k in 0..n {
                let a = (k as f64 + g.r(-0.3, 0.3)) / n as f64 * 6.283185307;
                let r = g.r(12., 30.);
                o.push((r * a.cos(), r * a.sin(), if g.n(3) == 0 { g.r(-0.25, 0.35) } else { 0. }));
            }
            let h = g.r(8., 30.);
            Some((format!("star{n} {o:.2?} h{h:.1}"), quiet(|| bar(&o, h)).ok()?))
        }
        1 => { // drafted block
            let w = [g.r(12., 30.), g.r(12., 30.), g.r(12., 30.), g.r(12., 30.)];
            let k = [d(g), d(g), d(g), d(g)];
            let h = g.r(8., 30.);
            Some((format!("draft {w:.1?} {k:?} h{h:.1}"), frustum(w, k, h)?))
        }
        2 => { // drafted, corners rounded
            let w = [g.r(12., 25.), g.r(12., 25.), g.r(12., 25.), g.r(12., 25.)];
            let k = [d(g), d(g), d(g), d(g)];
            let (h, r) = (g.r(8., 20.), g.r(3., 6.));
            let b = frustum(w, k, h)?;
            Some((format!("round {w:.1?} {k:?} h{h:.1} r{r:.1}"), fillet_some(&b, r, |a, b| (a[2] - b[2]).abs() > h / 2.0)?))
        }
        3 => { // all or bottom edges rounded, upright
            let w = [g.r(12., 25.), g.r(12., 25.), g.r(12., 25.), g.r(12., 25.)];
            let (h, r) = (g.r(12., 20.), g.r(3., 5.));
            let b = frustum(w, [0.; 4], h)?;
            let m = g.n(4);
            Some((format!("edges{m} {w:.1?} h{h:.1} r{r:.1}"), fillet_some(&b, r, |a, b| match m {
                0 => true, 1 => a[2].max(b[2]) < 1e-6, 2 => a[2].min(b[2]) > h - 1e-6,
                _ => a[2].max(b[2]) > 1e-6 && (a[0] - b[0]).abs() < 1e-6,
            })?))
        }
        4 => { // full turn
            let o = turn(g);
            Some((format!("turn {o:.2?}"), quiet(|| rev(&o, Revolution::Full)).ok()?))
        }
        5 => {
            let o = turn(g);
            let a = [1.2, 1.5707963267948966, 3.141592653589793, 4.0][g.n(4)];
            Some((format!("wedge{a:.2} {o:.2?}"), quiet(|| rev(&o, Revolution::Partial(a))).ok()?))
        }
        6 => { // block with one or two holes or pockets, round or square, maybe drafted block
            let k = [d(g), 0., d(g), 0.];
            let h = g.r(10., 20.);
            let mut b = frustum([25., 25., 20., 20.], k, h)?;
            let m = 1 + g.n(2);
            let mut s = format!("holes {k:?} h{h:.1}");
            for j in 0..m {
                let (x, y) = (if j == 0 { g.r(-14., -9.) } else { g.r(9., 14.) }, g.r(-6., 6.));
                let floor = if g.n(2) == 0 { -5.0 } else { h * 0.5 };
                let r = g.r(2., 5.);
                let round = g.n(2) == 0;
                s += &format!(" ({x:.1},{y:.1},{r:.1},{floor:.1},{round})");
                let tool = if round { rev(&[(0., 0., 0.), (r, 0., 0.), (r, 40., 0.), (0., 40., 0.)], Revolution::Full) } else { flatbar(&[(-r, -r), (r, -r), (r, r), (-r, r)], 40.) };
                let q = quiet(|| if round {
                    // y axis up to z
                    topo::test_support::finished("t", posed(&tool, [1., 0., 0.], 1.5707963267948966, [x, y, floor]), tol())
                } else { topo::test_support::finished("t", posed(&tool, [1., 0., 0.], 0.0, [x, y, floor]), tol()) }).ok()?;
                let c = quiet(|| topo::subtract(&b, &q, tol())).ok()?.ok()?;
                b = redo(&c.body()?.body);
            }
            Some((s, b))
        }
        _ => { // slanted cut of a drafted block or a turn
            let k = [d(g), d(g), 0., 0.];
            let turned = g.n(2) == 0;
            let o = [(0., 0., 0.), (15., 0., 0.), (15. + g.r(-5., 5.), 40., 0.), (0., 40., 0.)];
            let b = if turned { let r = rev(&o, Revolution::Full); redo(&posed(&r, [1., 0., 0.], 1.5707963267948966, [0.; 3])) } else { frustum([20., 20., 15., 15.], k, 40.)? };
            let a = g.r(0.05, 0.5);
            let cut = posed_box("below", [(-0.2, 0.2), (-0.2, 0.2), (-0.2, 0.0)], &Pose::turn("s", [1., g.r(0., 1.), 0.], a, [0., 0., 0.025]), tol());
            let c = quiet(|| topo::intersect(&b, &cut, tol())).ok()?.ok()?;
            Some((format!("slant {turned} {k:?} {o:.1?} a{a:.2}"), redo(&c.body()?.body)))
        }
    }
}
fn turn(g: &mut Rng) -> Vec<(f64, f64, f64)> {
    let mut o = vec![(0., 0., 0.)];
    let n = 2 + g.n(3);
    let mut y = 0.0;
    for k in 0..n {
        o.push((g.r(10., 25.), y, if g.n(3) == 0 { g.r(-0.2, 0.3) } else { 0. }));
        if g.n(3) == 0 && k > 0 { let x = o[o.len() - 2].0; o.last_mut().unwrap().0 = x; }
        y += g.r(8., 16.);
    }
    let top = o.last().unwrap().1;
    o.last_mut().unwrap().2 = 0.0;
    o.push((0., top, 0.));
    o
}
pub fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let a: Vec<u64> = std::env::args().skip(2).map(|s| s.parse().unwrap()).collect();
    for i in a[0]..a[1] {
        let mut g = Rng(1000 + i);
        let Some((what, b)) = operand(i, &mut g) else { println!("{i}\t-\tNOBODY"); continue };
        println!("{i}\t#\t{what}");
        let t = [0.5, 1.0, 1.0, 2.0][g.n(4)];
        let faces: Vec<FaceKey> = b.faces().map(|(f, _)| f).collect();
        let mut sets: Vec<Vec<usize>> = (0..faces.len()).map(|k| vec![k]).collect();
        for _ in 0..3 { let (x, y) = (g.n(faces.len()), g.n(faces.len())); if x < y { sets.push(vec![x, y]); } }
        let whole = volume(&b);
        for s in sets {
            let f: Vec<_> = s.iter().map(|&k| faces[k]).collect();
            // a surface's faces are named together
            let kinds: Vec<_> = f.iter().map(|&k| format!("{:?}", b.face_surface(k).unwrap().kind())).collect();
            let start = std::time::Instant::now();
            match open(&b, &f, t) {
                Err(e) => println!("{i}\t{s:?} {kinds:?} t{t}\tREFUSE\t{}", e.chars().take(230).collect::<String>().replace('\n', " ")),
                Ok(r) => {
                    let ms = start.elapsed().as_millis();
                    let v = volume(&r.body);
                    let mut note = String::new();
                    match meshed(&r.body, 0.05) {
                        Err(e) => note = e,
                        Ok(m) => {
                            let (bad, at) = m.bad(&mut Rng(3), 250, 0.6 * t);
                            if bad > 2 { note = format!("OVERLAP {bad} {at:.3?}"); }
                            if (m.volume() - v).abs() > 0.02 * v { note += &format!(" MESHVOL {:.3}", m.volume()); }
                        }
                    }
                    println!("{i}\t{s:?} {kinds:?} t{t}\tOPEN\t{v:.4}\tof {whole:.4}\t{ms}ms\t{note}");
                }
            }
        }
    }
}
