# How far a drawn corner stands off its written numbers

A survey of outlines drawn by lengths, turns and heights, taken on 2027-01-02
with a tip's position held as the last written number and the displacement
since (`crates/profile/src/path/pose.rs`), and the program behind it. `main.rs`
draws random outlines through `profile`'s steps and prints each step and each
stored corner in bits. `ref.py` works the same written numbers at 160 bits and
says the worst distance.

**Its reach**: nearly level outlines folded back by turns, and chains of
corners of 0.4 to 1.2 rad with 10 m legs, drawn as below. It says nothing of
arcs, fillets, traced faces or any other outline.

## What it found

**The drawings.** A nearly level outline, folded back every 300 m by two turns
of about 90° and a leg of 1 to 2 m down, in reaches of a tenth of the run
between 10 and 100 m, each fall drawn at random within 30% of the nominal.
Each corner, as stored, is read against the one that its written `f64` numbers
fix, worked at 160 bits. 400 drawings a cell. No
drawing was refused.

**Worst corner, in units of 1e-9 m**, y near 600 m. Near y = 0 every cell of
0.01 or more is the same to about 15%. The corners are the same numbers at
every ε, where the headroom `(K − 1)·ε` is 9000 at 1e-6, 9 at 1e-9 and 0.012
at 1.37e-12:

| Start and run | 1:200 | 1:1000 | 1:2000 | 1:5000 | 1:10000 | 1:50000 |
|---|---|---|---|---|---|---|
| every height, headings by deflection, 0.1 km | < 0.001 | < 0.001 | < 0.001 | < 0.001 | < 0.001 | < 0.001 |
| every height, headings by deflection, 1 km | < 0.001 | 0.0038 | 0.0053 | 0.018 | 0.032 | 0.12 |
| every height, headings by deflection, 2 km | 0.002 | 0.01 | 0.018 | 0.036 | 0.079 | 0.39 |
| every height, headings by deflection, 10 km | 0.021 | 0.091 | 0.18 | 0.47 | 0.96 | 4 |
| height at start and close, 0.1 km | < 0.001 | < 0.001 | < 0.001 | < 0.001 | < 0.001 | < 0.001 |
| height at start and close, 1 km | 0.0011 | 0.0044 | 0.0074 | 0.015 | 0.029 | 0.14 |
| height at start and close, 2 km | 0.0029 | 0.0087 | 0.018 | 0.052 | 0.088 | 0.43 |
| height at start and close, 10 km | 0.046 | 0.099 | 0.23 | 0.62 | 0.99 | 4.8 |

Under 0.001 in every cell: heights with each heading typed afresh as a pair,
and nothing written after the first point. Corners of 0.4 to 1.2 rad with 10 m
legs, 10 km of them: 0.011.

**What passes the headroom:**

- at 1e-6 and 1e-9, **nothing drawn**, out to 10 km and 1:50000. The most is
  about half of it;
- at 1.37e-12, 1 km at 1:5000 and flatter, 2 km at 1:2000 and flatter, and
  10 km at every fall. Nothing at 0.1 km, at 1 km to 1:2000, or at 2 km to
  1:1000.

**The same with main's pen**, rounded at 600 m on every leg. Heights written at
every leg read alike. The other start passed the headroom at 1e-9:

| Start and run | 1:200 | 1:1000 | 1:2000 | 1:5000 | 1:10000 | 1:50000 |
|---|---|---|---|---|---|---|
| height at start and close, 0.1 km | 0.064 | 0.37 | 0.68 | 1.8 | 3.1 | 20 |
| height at start and close, 1 km | 0.11 | 0.36 | 0.8 | 1.8 | 4.5 | 20 |
| height at start and close, 2 km | 0.12 | 0.64 | 1.5 | 2.7 | 5.9 | 33 |
| height at start and close, 10 km | 0.28 | 1.2 | 2.3 | 6.2 | 15 | 72 |

**What the sum buys at `Interval`**, the last corner's widest box, 60 drawings
a cell:

| Drawing | pen and summed heading | pen only |
|---|---|---|
| every height written, 1 km at 1:10000 | 36 | 2.7 |
| the same, 10 km | 2990 | 1570 |
| 40 corners of 0.4 to 1.2 rad, 10 m legs | 0.004 | 51 |
| 80 such corners | 0.018 | 2e7 |

On the drawings with real corners the two are level at `f64`, under 1e-12 m.
A compensated sum in two parts is as good as the pen only at `f64`, and its
boxes are far wider than either (1280ε in the first row).

**The heading off one sum of its angles** was built too, and came out: a sum
near π is rounded at π's size (up to 2.2e-16 rad at every turn), and a fall
divides that by its slope. It put a 10 km outline at 1:10000 about 190 of these
units off. A ray turned in place keeps a small sine to its own last place.

## The program

Make a crate of its own outside the workspace, with an empty `[workspace]`,
`edition = "2024"`, path dependencies on `profile` and `geom-core`, and this
repo's `Cargo.lock` and `rust-toolchain.toml` beside it. `ref.py` needs
`mpmath`.

```
survey <start> <run m> <fall 1:n> <y0> <drawings> <seed> | python ref.py <label>
BOX=1 survey ...    # the last corner's widest box at Interval instead, one line a drawing
```

Starts: `H` heights written and headings by deflection, `T` heights written and
each heading typed as a pair, `S` a height at the start and lengths and turns
to a closing height, `N` nothing written after the first point, `Z` as `N` with
corners of 0.4 to 1.2 rad and 10 m legs. The tables use
seed 1 and 400 drawings a cell, and 60 for `Z` at 2 km and longer.

Corners are the same numbers at every ε. To compare two ways of holding a
pen or a heading, build it against two checkouts.

## main.rs

```rust
//! survey <start H|T|S|N> <run m> <fall 1:n> <y0> <trials> <seed>
//! H: heights, headings by deflection. T: heights, each heading typed as
//! a pair. S: a height at the start, lengths and turns, closing on a
//! height. N: nothing after the first point.
use geom_core::{Point2, Tol};
use profile::path::program::{Step, pen};
use profile::CoordinateAxis;
use geom_core::{Bounds, Interval, Real};
fn lift(s: &Step<f64>) -> Step<Interval> {
    let f = Interval::from_f64;
    match *s {
        Step::Start(p) => Step::Start(Point2::new(f(p.x), f(p.y))),
        Step::Turn(a) => Step::Turn(f(a)),
        Step::Angle(a) => Step::Angle(f(a)),
        Step::Toward { dx, dy } => Step::Toward { dx: f(dx), dy: f(dy) },
        Step::Line(l) => Step::Line(f(l)),
        Step::LineToCoordinate { axis, at } => Step::LineToCoordinate { axis, at: f(at) },
        _ => unreachable!(),
    }
}

struct R(u64);
impl R {
    fn f(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
}
fn dec(x: f64, places: usize) -> f64 { format!("{x:.places$}").parse().unwrap() }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (start, run, n, y0, trials, seed) = (a[1].as_str(), a[2].parse::<f64>().unwrap(), a[3].parse::<f64>().unwrap(), a[4].parse::<f64>().unwrap(), a[5].parse::<u64>().unwrap(), a[6].parse::<u64>().unwrap());
    let tol = Tol::witness();
    let fall = 1.0 / n;
    let (half, reach) = (150.0_f64, (run / 10.0).clamp(10.0, 100.0));
    let mut out = String::new();
    let mut refused = 0; let mut why = String::new();
    for t in 0..trials {
        let mut r = R(seed.wrapping_mul(1_000_003) ^ t.wrapping_mul(0xD1342543DE82EF95));
        let slope = |r: &mut R| fall * (0.7 + 0.6 * r.f());
        let mut steps: Vec<Step<f64>> = vec![];
        let mut text = String::new();
        let y0 = dec(y0 + r.f(), 3);
        let x0 = dec(-half * r.f(), 3);
        let (mut x, mut y, mut dir) = (x0, y0, 1.0_f64);
        steps.push(Step::Start(Point2::new(x0, y0)));
        text += &format!("P {:016x} {:016x}\n", x0.to_bits(), y0.to_bits());
        let mut head: Option<f64> = None; // nominal heading as summed
        let mut done = 0.0;
        let mut before = 9.0_f64;
        // heading `to` (radians), by the drawing's means
        macro_rules! aim { ($to:expr) => {{
            let to: f64 = $to;
            match head {
                Some(was) if start != "T" => {
                    let by = dec(to - was, 7);
                    steps.push(Step::Turn(by)); text += &format!("U {:016x}\n", by.to_bits());
                    head = Some(was + by);
                }
                _ if start == "T" => {
                    let (s, c) = to.sin_cos();
                    let (dx, dy) = (dec(c * 100.0, 5), dec(s * 100.0, 5));
                    steps.push(Step::Toward { dx, dy }); text += &format!("W {:016x} {:016x}\n", dx.to_bits(), dy.to_bits());
                    head = Some(dy.atan2(dx));
                }
                _ => { let to = dec(to, 7); steps.push(Step::Angle(to)); text += &format!("A {:016x}\n", to.to_bits()); head = Some(to); }
            }
        }}}
        macro_rules! leg { ($len:expr, $height:expr) => {{
            let (len, (s, c)) = ($len, head.unwrap().sin_cos());
            if $height {
                let to = dec(y + len * s, 5);
                steps.push(Step::LineToCoordinate { axis: CoordinateAxis::Y, at: to }); text += &format!("Y {:016x}", to.to_bits());
                x += (to - y) / s * c; y = to;
            } else {
                let len = dec(len, 3);
                steps.push(Step::Line(len)); text += &format!("L {:016x}", len.to_bits());
                x += len * c; y += len * s;
            }
            match pen(&steps, None, tol) {
                Ok(Some(p)) => { text += &format!(" {:016x} {:016x}\n", p.at.x.to_bits(), p.at.y.to_bits()); true }
                Ok(None) => panic!("no pen"),
                Err(e) => { if why.is_empty() { why = format!("{e}").replace('\n', " "); } false }
            }
        }}}
        let heights = start == "H" || start == "T";
        let mut side = 1.0_f64;
        let ok = loop {
            if start == "Z" {
                let by = side * (0.4 + 0.8 * r.f());
                side = -side;
                aim!(head.map_or(0.1, |h| h + by));
                if !leg!(10.0, false) { break false; }
                done += 10.0;
                if done >= run { break true; }
                continue;
            }
            let left = run - done;
            // Two legs in line are no corner: draw again.
            let s = loop { let s = slope(&mut r); if (s - before).abs() > 0.05 * fall { break s; } };
            before = s;
            aim!(if dir > 0.0 { -s } else { -core::f64::consts::PI + s });
            let room = half - dir * x;
            let len = (reach * (0.6 + 0.8 * r.f())).min(left).min(room.max(1.0));
            let last = left - len < 1.0;
            if !leg!(len, heights || (start == "S" && last)) { break false; }
            done += len;
            if last { break true; }
            if half - dir * x < 5.0 {
                aim!(-core::f64::consts::FRAC_PI_2 + 0.02 * (r.f() - 0.5));
                if !leg!(1.0 + r.f(), heights) { break false; }
                dir = -dir;
            }
        };
        if !ok { refused += 1; continue; }
        if std::env::var("BOX").is_ok() {
            let up: Vec<_> = steps.iter().map(lift).collect();
            match pen(&up, None, tol) {
                Ok(Some(p)) => {
                    let wide = |v: Interval| v.ends().map_or(f64::INFINITY, |e| e.hi() - e.lo());
                    let w = wide(p.at.x).max(wide(p.at.y));
                    println!("B {w:e}");
                }
                Ok(None) => unreachable!(),
                Err(e) => println!("R {}", format!("{e}").replace('\n', " ")),
            }
            continue;
        }
        out += &text; out += "E\n";
    }
    print!("{out}");
    println!("Z {refused} {why}");
}
```

## ref.py

```python
import sys, struct
from mpmath import mp, mpf, sin, cos, sqrt
mp.prec=160
def d(h): return struct.unpack('>d',bytes.fromhex(h))[0]
def m(h): return mpf(d(h))
tag=sys.argv[1]; eps=1e-9
worst=[]; ends=[]; legs=0
W=0
for l in sys.stdin:
    f=l.split()
    k=f[0]
    if k=='P': x,y=m(f[1]),m(f[2]); w=0.; s=mpf(0); legs=0
    elif k=='A': s=m(f[1]); u=(cos(s),sin(s))
    elif k=='U': s+=m(f[1]); u=(cos(s),sin(s))
    elif k=='W':
        a,b=m(f[1]),m(f[2]); h=sqrt(a*a+b*b); u=(a/h,b/h)
    elif k in 'LY':
        t=m(f[1]) if k=='L' else (m(f[1])-y)/u[1]
        x+=t*u[0]; y = y+t*u[1] if k=='L' else m(f[1])
        o=float(sqrt((m(f[2])-x)**2+(m(f[3])-y)**2)); w=max(w,o); legs+=1
    elif k=='E': worst.append(w); ends.append(o)
    elif k=='Z': ref=f[1]; why=' '.join(f[2:])[:200]
n=len(worst)
if n:
    h=n//2; print(tag, "worst %.3e"%max(worst), "half %.3e"%max(worst[:h] or [0]), "median %.3e"%sorted(worst)[n//2], "end %.3e"%max(ends), "legs",legs,"n",n,"refused",ref,why)
else: print(tag,"none refused",ref,why)
```
