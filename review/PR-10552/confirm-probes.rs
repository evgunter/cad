// Append to crates/step-import/tests/a_swept_bar_round_trips.rs at a84e36951e. `r52_slivers` and `r52_ball` are the
// first review's; `made_of` in a_bent_pipe_round_trips.rs must be pub(super). On main, copy both test files and all.rs.

#[allow(clippy::all, clippy::pedantic, clippy::print_stdout, dead_code)]
mod r52c {
    use super::*;
    use crate::a_bent_pipe_round_trips::made_of;
    fn cut(s: String, n: usize) -> String { s.chars().take(n).collect::<String>().replace('\n', " ") }
    fn vol(b: &AtRestBody<f64>) -> String {
        match b.measure(topo::test_support::pinned_resolution::<f64>(tol())) { Ok(m) => format!("{:.12e}", m.enclosure.volume), Err(e) => cut(format!("measure {e:?}"), 60) }
    }
    fn text_of(b: &AtRestBody<f64>) -> String { step_export::step_string(b, &step_export::StepOptions::default(), tol()).unwrap_or_else(|e| format!("export refuses {}", cut(format!("{e:?}"), 100))) }
    fn edges(b: &Body<f64>) -> Vec<(String, usize)> { made_of(b).into_iter().filter(|(k, _)| k.starts_with("edge")).collect() }
    fn sliver(w: f64, alpha: f64, eps: &str) -> String {
        let mut t = Text::default();
        let (h, r) = (1000.0, 1000.0 * alpha.tan());
        let o = [0.0; 3];
        let (p, q) = ([r * w.cos(), -r * w.sin(), h], [r * w.cos(), r * w.sin(), h]);
        let (vo, vp, vq) = (t.vertex(o), t.vertex(p), t.vertex(q));
        let u = |a: [f64; 3]| { let n = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt(); [a[0] / n, a[1] / n, a[2] / n] };
        let l = t.line(o, u(p)); let op = t.edge(vo, vp, l);
        let l = t.line(o, u(q)); let oq = t.edge(vo, vq, l);
        let c = t.circle([0.0, 0.0, h], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], r); let arc = t.edge(vp, vq, c);
        let l = t.line(p, [0.0, 1.0, 0.0]); let chord = t.edge(vp, vq, l);
        let f = t.frame([0.0, 0.0, h], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        let cone = t.add(format!("CONICAL_SURFACE('',#{f},{r:?},{alpha:?})"));
        let top = t.add(format!("PLANE('',#{f})"));
        // plane through the apex and the chord, outward toward -x
        let n = u([-h, 0.0, r * w.cos()]);
        let f = t.frame(o, n, [0.0, 1.0, 0.0]); let side = t.add(format!("PLANE('',#{f})"));
        let faces = [t.face(cone, &[(oq, true), (arc, false), (op, false)]), t.face(top, &[(arc, true), (chord, false)]), t.face(side, &[(op, true), (chord, true), (oq, false)])];
        t.solid(&faces, eps)
    }
    #[test]
    fn r52_slivers() {
        for eps in ["1.E-6", "1.E-3", "1.E-7"] { for alpha in [0.1, 0.8, 1.4] {
            let mut w = 2e-5; while w < 1.5 {
                let name = format!("sliver eps {eps} alpha {alpha} w {w:.3e}");
                match read(&sliver(w, alpha, eps)) { Ok(b) => println!("{name}: imports {} {:?}", vol(&b), edges(&b)), Err(e) => println!("{name}: refuses {}", cut(e.render(), 170)) }
                w *= 1.35;
            }
        }}
    }
    #[test]
    fn r52_ball() {
        let (r, half) = (1.2_f64, 0.15); let x = 1.0 - (r * r - half * half).sqrt(); let on_axis = (0.5 * (half / r).asin()).tan();
        let sec = vec![(Point2::new(x, half), on_axis), (Point2::new(x, -half), 0.0), (Point2::new(0.2, -half), 0.0), (Point2::new(0.2, half), 0.0)];
        for (l, legs) in [("s-bend", &[bend(1.0, 0.8), bend(-1.3, 0.7)][..]), ("one side", &[bend(1.0, 0.8), bend(3.0, 0.5)][..])] {
            let b = sweep_bar(&sec, legs); let text = text_of(&b);
            let id = text.lines().find(|l| l.contains("SPHERICAL_SURFACE")).unwrap().split('#').nth(2).unwrap().split(',').next().unwrap().to_owned();
            let place = text.lines().find(|l| l.starts_with(&format!("#{id} ="))).unwrap().split('#').nth(2).unwrap().split(',').next().unwrap().to_owned();
            let line = text.lines().find(|l| l.starts_with(&format!("#{place} ="))).unwrap().to_owned();
            let open = line.rfind('(').unwrap() + 1; let close = line.find("))").unwrap();
            let at: Vec<f64> = line[open..close].split(',').map(|v| v.trim().parse().unwrap()).collect();
            let unit = if at[0].abs() > 100.0 { 1e3 } else { 1.0 };
            println!("ball {l}: {line}");
            for k in [0.0, 0.2, 0.4, 0.6, 0.9, 3.0] { for (d, v) in [("+x", [1.0, 0.0, 0.0]), ("-x", [-1.0, 0.0, 0.0]), ("+z", [0.0, 0.0, 1.0])] {
                let c = [0, 1, 2].map(|i| at[i] + v[i] * k * tol().eps() * unit);
                let moved = format!("{}{:?}, {:?}, {:?}{}", &line[..open], c[0], c[1], c[2], &line[close..]);
                println!("ball {l} {k} eps {d}: {}", match read(&text.replace(&line, &moved)) { Ok(b) => format!("joined {:?}", edges(&b)), Err(e) => cut(e.render(), 200) });
            }}
        }
    }
    /// More slivers: finer in width, more angles and uncertainties, turned and moved as well.
    #[test]
    fn r52_fine() {
        for eps in ["1.E-6", "1.E-5", "1.E-4", "1.E-3", "1.E-2", "1.E-1"] { for alpha in [0.02, 0.3, 0.8, 1.2, 1.55] {
            let mut w = 1e-6; while w < 1.0 {
                match read(&sliver(w, alpha, eps)) { Ok(b) => println!("FINE eps {eps} alpha {alpha} w {w:.3e}: imports {} {:?}", vol(&b), edges(&b)), Err(e) => println!("FINE eps {eps} alpha {alpha} w {w:.3e}: refuses {}", cut(e.render(), 260)) }
                w *= 1.17;
            }
        }}
    }
}
