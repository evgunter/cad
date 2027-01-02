//! Reads programs, one a line; prints the tip (or a closed loop's
//! vertices) in bits at f64, and with MODE=box its widths at Interval and
//! with MODE=dual its derivative in the seeded slot ("~" before a number).
use geom_core::{Bounds, Dual64, Interval, Point2, Real, Tol};
use profile::path::program::{ArcData, Step, Target, pen, replay};
use profile::{ArcSide, ConstructedProfile, CoordinateAxis, SketchPlane};
pub type N = (f64, bool);
pub fn parse<T: Real>(s: &str, f: &dyn Fn(N) -> T) -> Vec<Step<T>> {
    let t: Vec<&str> = s.split_whitespace().collect();
    let mut i = 0;
    let mut out = vec![];
    while i < t.len() {
        let k = t[i];
        i += 1;
        let mut n = || {
            let w = t[i];
            i += 1;
            let (w, seeded) = w.strip_prefix('~').map_or((w, false), |w| (w, true));
            f((w.parse().unwrap(), seeded))
        };
        out.push(match k {
            "S" => Step::Start(Point2::new(n(), n())),
            "W" => Step::Toward { dx: n(), dy: n() },
            "A" => Step::Angle(n()),
            "U" => Step::Turn(n()),
            "G" => Step::Tangent,
            "L" => Step::Line(n()),
            "X" => Step::LineToCoordinate { axis: CoordinateAxis::X, at: n() },
            "Y" => Step::LineToCoordinate { axis: CoordinateAxis::Y, at: n() },
            "P" => Step::LineTo(Target::Point(Point2::new(n(), n()))),
            "C" => Step::LineTo(Target::Start),
            "RL" => Step::ArcTo(ArcData::Sweep { r: n(), side: ArcSide::Left, angle: n() }),
            "RR" => Step::ArcTo(ArcData::Sweep { r: n(), side: ArcSide::Right, angle: n() }),
            "F" => Step::Fillet { radius: n() },
            "T" => Step::FarEndTo(Point2::new(n(), n())),
            _ => panic!("{k}"),
        });
    }
    out
}
fn run<T: profile::path::ArcCarrierScalar>(steps: &[Step<T>], tol: Tol) -> Result<Vec<Point2<T>>, String> {
    if matches!(steps.last(), Some(Step::LineTo(Target::Start))) {
        replay(steps, tol).map(|l| l.vertices().to_vec()).map_err(|e| format!("{e:?}").chars().take(300).collect())
    } else {
        pen(steps, None, tol).map(|p| vec![p.unwrap().at]).map_err(|e| format!("{e:?}").chars().take(300).collect())
    }
}
fn main() {
    let tol = Tol::witness();
    let mode = std::env::var("MODE").unwrap_or_default();
    for line in std::io::stdin().lines() {
        let line = line.unwrap();
        let (name, s) = line.split_once('|').unwrap();
        print!("{name}|");
        let show = |r: Result<String, String>| match r { Ok(s) => println!("{s}"), Err(e) => println!("ERR {e}") };
        match mode.as_str() {
            "box" => show(run(&parse(s, &|(v, w)| if w { Interval::from_bounds(v - 1e-3, v + 1e-3) } else { Interval::from_f64(v) }), tol).map(|v| v.iter().map(|p| {
                let e = |x: Interval| x.ends().map_or("inf inf".into(), |e| format!("{:016x} {:016x}", e.lo().to_bits(), e.hi().to_bits()));
                format!("{} {} ", e(p.x), e(p.y))
            }).collect())),
            "dual" => show(run(&parse(s, &|(v, w)| Dual64::new(v, if w { 1.0 } else { 0.0 })), tol).map(|v| v.iter().map(|p| format!("{:016x} {:016x} {:016x} {:016x} ", p.x.value.to_bits(), p.x.deriv.to_bits(), p.y.value.to_bits(), p.y.deriv.to_bits())).collect())),
            "valid" => show(replay(&parse(s, &|(v, _)| v), tol).map_err(|e| format!("replay {e:?}").chars().take(300).collect()).and_then(|l| {
                ConstructedProfile::new(SketchPlane::xy(), vec![l]).validate(tol).map(|_| "valid".into()).map_err(|e| format!("validate {e:?}").chars().take(300).collect())
            })),
            "sym" => {
                use geom_core::{ParamSymbol, Sym, SymBudget, SymRules};
                let k = std::cell::Cell::new(0);
                let half: f64 = std::env::var("HALF").map_or(1e-5, |h| h.parse().unwrap());
                let at = std::time::Instant::now();
                let (r, c) = geom_core::sym::with_session_rules(SymBudget { max_terms: 4096, max_degree: 128 }, SymRules::shipped(), || {
                    let st = parse(s, &|(v, w)| if w {
                        k.set(k.get() + 1);
                        Sym::param(ParamSymbol::new(test_utils::symbol_id(&format!("p{}", k.get()))), Interval::from_bounds(v - half, v + half))
                    } else { Sym::from_f64(v) });
                    let l = replay(&st, tol).map_err(|e| format!("replay {e:?}").chars().take(160).collect::<String>())?;
                    ConstructedProfile::new(SketchPlane::xy(), vec![l]).validate(tol).map(|_| ()).map_err(|e| format!("validate {e:?}").chars().take(160).collect::<String>())
                });
                println!("{r:?} {c:?} ms={:.1}", at.elapsed().as_secs_f64() * 1e3)
            }
            _ => show(run(&parse(s, &|(v, _)| v), tol).map(|v| v.iter().map(|p| format!("{:016x} {:016x} ", p.x.to_bits(), p.y.to_bits())).collect())),
        }
    }
}
