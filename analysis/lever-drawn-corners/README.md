# How far a drawn corner stands off its written numbers

A survey of random outlines drawn by lengths, turns, heights and swept arcs,
taken on 2027-01-02, and the program behind it. Every corner, as `profile`
stores it, is read against the one that its written `f64` numbers fix, worked
at 180 bits. **Here** is the pen that holds a tip as its last written numbers
and the steps since, summed once (`crates/profile/src/path/pose.rs`). **Main**
is the pen that rounded the running position at every step (`bbeae204f8`).

**Its reach** is the families below, and no fillets or traced faces. Each was
drawn 2 to 400 times, so a cell is the worst of what was drawn and not a bound.

## What it found

**The pen adds no more than the last place of the corner it stores.** Where a
step is itself exact, as along the axes, every corner is right to that place.
What is left anywhere else is what rounds the steps: a leg at its own length,
about 1e-13 m at 900 m, a swept arc at its radius, and a heading at each turn. A
nearly level leg until a height divides what the height has lost by its slope,
and main and this pen are alike in that.

Of 136 rows, here is the worse in 3, by 1.26 times at most (1e-9 m, in the
swings at 1:10000). There the steps' own rounding decides, and it falls either
way. At `Interval` no row's widest box is wider than main's.

**Worst corner, in units of 1e-9 m.** The headroom `(K − 1)·ε` is 9000 in these
units at ε = 1e-6, 9 at 1e-9 and 0.012 at 1.37e-12. Each drawing ends in a nearly
level leg until a height, at the fall heading the column:

| Drawing | Build | 1:100 | 1:1000 | 1:10000 | 1:100000 | 1:500000 |
|---|---|---|---|---|---|---|
| back to 0 | main | < 0.001 | < 0.001 | < 0.001 | < 0.001 | < 0.001 |
|  | here | < 0.001 | < 0.001 | < 0.001 | < 0.001 | < 0.001 |
| 20 short legs at 600 m | main | 0.039 | 0.32 | 3.9 | 35 | 2.1e+02 |
|  | here | < 0.001 | 0.0032 | 0.046 | 0.54 | 1.6 |
| along the axes, 3 | main | 0.0075 | 0.1 | 0.85 | 6 | 51 |
|  | here | < 0.001 | < 0.001 | < 0.001 | < 0.001 | < 0.001 |
| along the axes, 40 | main | 0.03 | 0.32 | 2.4 | 17 | 1.7e+02 |
|  | here | < 0.001 | < 0.001 | < 0.001 | < 0.001 | < 0.001 |
| swings of 950 m, 12 | main | 0.057 | 0.44 | 4.3 | 59 | 2.5e+02 |
|  | here | 0.044 | 0.44 | 5.4 | 55 | 2.5e+02 |

- *Back to 0*: a leg down from 300 to 950 m to near 0. *Along the axes*: 3 or 40
  legs, short and long, the height passing through 0 and back.
- *Swings*: slanted legs between 1 m and 950 m up, with a nearly level leg after
  each.

**After long legs**, one or six, and no height written between:

| Drawing | Build | 1:100 | 1:1000 | 1:5000 | 1:10000 | 1:50000 | 1:100000 | 1:500000 |
|---|---|---|---|---|---|---|---|---|
| 1 leg of 10 m | main | 0.0058 | 0.057 | 0.29 | 0.57 | 2.8 | 5.6 | 28 |
|  | here | < 0.001 | 0.0014 | 0.0064 | 0.013 | 0.069 | 0.13 | 0.65 |
| 1 leg of 100 m | main | 0.0064 | 0.065 | 0.32 | 0.65 | 3.3 | 6.9 | 32 |
|  | here | 0.0011 | 0.011 | 0.057 | 0.11 | 0.56 | 1.2 | 6 |
| 1 leg of 300 m | main | 0.0089 | 0.084 | 0.43 | 0.81 | 4.2 | 9.4 | 47 |
|  | here | 0.004 | 0.039 | 0.21 | 0.45 | 1.9 | 4.3 | 19 |
| 1 leg of 1000 m | main | 0.02 | 0.2 | 1 | 2.1 | 9.3 | 20 | 1.1e+02 |
|  | here | 0.01 | 0.099 | 0.49 | 1 | 5.1 | 10 | 50 |
| 6 legs of 10 m | main | 0.023 | 0.25 | 1.1 | 2.4 | 11 | 21 | 1.2e+02 |
|  | here | < 0.001 | 0.0076 | 0.04 | 0.091 | 0.4 | 0.7 | 4.9 |
| 6 legs of 100 m | main | 0.021 | 0.2 | 1 | 2 | 14 | 22 | 1.1e+02 |
|  | here | 0.0073 | 0.076 | 0.36 | 0.57 | 3.3 | 7.3 | 37 |
| 6 legs of 300 m | main | 0.037 | 0.33 | 2.1 | 3.5 | 16 | 37 | 1.5e+02 |
|  | here | 0.024 | 0.23 | 1.2 | 1.8 | 12 | 23 | 1.2e+02 |
| 6 legs of 1000 m | main | 0.12 | 1 | 4.8 | 9 | 53 | 81 | 4.1e+02 |
|  | here | 0.082 | 0.74 | 3.4 | 8.6 | 42 | 69 | 3.4e+02 |

**Nearly level outlines folded back** every 300 m by two turns of about 90° and
a leg of 1 to 2 m down, with a height written only at the start and at the
close. The run is the whole length:

| Drawing | Build | 1:200 | 1:1000 | 1:2000 | 1:5000 | 1:10000 | 1:50000 |
|---|---|---|---|---|---|---|---|
| folded, height at the close, 100 m | main | 0.061 | 0.33 | 0.62 | 1.6 | 3.5 | 15 |
|  | here | < 0.001 | < 0.001 | < 0.001 | < 0.001 | < 0.001 | < 0.001 |
| folded, height at the close, 1000 m | main | 0.09 | 0.4 | 0.7 | 2.7 | 4.1 | 19 |
|  | here | < 0.001 | 0.0024 | 0.0043 | 0.01 | 0.027 | 0.1 |
| folded, height at the close, 2000 m | main | 0.12 | 0.59 | 0.91 | 3.2 | 5.2 | 28 |
|  | here | 0.0022 | 0.0062 | 0.013 | 0.032 | 0.053 | 0.29 |
| folded, height at the close, 10000 m | main | 0.26 | 0.98 | 1.9 | 5.2 | 7.2 | 51 |
|  | here | 0.027 | 0.052 | 0.14 | 0.37 | 0.48 | 2.5 |

With every height written, the same outlines read alike in both, to 4% past
100 m of run. The most is at 10 km and 1:50000, 3.7.

**With no leg until a height** nothing drawn is as much as 0.01 off:

| Drawing | main | here |
|---|---|---|
| back to 0, 100 short legs | < 0.001 | < 0.001 |
| back to 0, 3000 short legs | < 0.001 | < 0.001 |
| free legs, 40 | < 0.001 | < 0.001 |
| free legs, 300 | 0.0021 | < 0.001 |
| 12 arcs, r < 900, sweep < 0.01 | < 0.001 | < 0.001 |
| 12 arcs, r < 300, sweep < 1 | < 0.001 | < 0.001 |
| 12 arcs, r < 20, sweep < 6.2 | < 0.001 | < 0.001 |

**Another pen was tried**: the last written number and one sum of the
displacements since. It is as good near the written number, and far worse after
a leg back toward the origin, since the sum is then large and every later step
is rounded at its size: 28 in these units at 1:500000, where main has 0.00002.

**The heading off one sum of its angles** was tried too. A sum near π is
rounded at π's size (up to 2.2e-16 rad at every turn), which a fall divides by
its slope, so it put a 10 km folded outline at 1:10000 about 190 off. At
`Interval` it is the better on real corners. After 80 corners of 0.4 to 1.2 rad
and 10 m legs, the last corner's box is 0.018 wide off the sum and 2e7 wide
turned step by step
(`work/lever/a-heading-at-interval-widens-at-every-turn.md`).

## The program

Make a crate `tips` of its own outside the workspace, with an empty
`[workspace]`, `edition = "2024"`, path dependencies on `profile` and
`geom-core`, and this repo's `Cargo.lock` and `rust-toolchain.toml` beside it.
Build it in release against each checkout to compare. `survey.py` needs
`mpmath`, and takes about a minute:

```
python survey.py main=<its tips> here=<its tips>
```

## main.rs

```rust
//! Reads programs, one a line, and prints the bits of each one's tip, or
//! with `BOX=1` of the ends of its box at `Interval`. A refusal is `ERR`.
use geom_core::{Bounds, Interval, Point2, Real, Tol};
use profile::path::program::{ArcData, Step, pen};
use profile::{ArcSide, CoordinateAxis, path::ArcCarrierScalar};

fn read<T: Real>(program: &str) -> Vec<Step<T>> {
    let mut words = program.split_whitespace();
    let mut steps = vec![];
    while let Some(verb) = words.next() {
        let mut n = || T::from_f64(words.next().unwrap().parse().unwrap());
        steps.push(match verb {
            "S" => Step::Start(Point2::new(n(), n())),
            "W" => Step::Toward { dx: n(), dy: n() },
            "A" => Step::Angle(n()),
            "U" => Step::Turn(n()),
            "G" => Step::Tangent,
            "L" => Step::Line(n()),
            "X" => Step::LineToCoordinate { axis: CoordinateAxis::X, at: n() },
            "Y" => Step::LineToCoordinate { axis: CoordinateAxis::Y, at: n() },
            "RL" => Step::ArcTo(ArcData::Sweep { r: n(), side: ArcSide::Left, angle: n() }),
            "RR" => Step::ArcTo(ArcData::Sweep { r: n(), side: ArcSide::Right, angle: n() }),
            _ => panic!("{verb}"),
        });
    }
    steps
}

fn tip<T: ArcCarrierScalar>(program: &str, bits: impl Fn(T) -> String) -> String {
    match pen(&read::<T>(program), None, Tol::witness()) {
        Ok(at) => at.map(|p| [p.at.x, p.at.y].map(bits).join(" ")).unwrap(),
        Err(_) => "ERR".into(),
    }
}

fn main() {
    let boxed = std::env::var("BOX").is_ok();
    for line in std::io::stdin().lines() {
        let line = line.unwrap();
        println!("{}", if boxed {
            tip::<Interval>(&line, |x| x.ends().map_or("ERR".into(), |e| {
                format!("{:016x} {:016x}", e.lo().to_bits(), e.hi().to_bits())
            }))
        } else {
            tip::<f64>(&line, |x| format!("{:016x}", x.to_bits()))
        });
    }
}
```

## survey.py

```python
"""survey.py <name>=<the program built on a checkout> ...: every tip of random
outlines against the one their written numbers fix, at 180 bits."""
import random, struct, subprocess, sys, os
from multiprocessing import Pool
from mpmath import mp, mpf, sin, cos, sqrt
mp.prec = 180
f = lambda v, p=3: f'{v:.{p}f}'

def run(exe, programs, **env):
    o = subprocess.run([exe], input='\n'.join(programs), text=True, capture_output=True, check=True, env={**os.environ, **env})
    return [None if 'ERR' in l else [struct.unpack('>d', bytes.fromhex(h))[0] for h in l.split()] for l in o.stdout.splitlines()]

def tips(program):
    """Every tip, as the program so far and the corner that it fixes."""
    t = program.split(); i = 0; x = y = mpf(0); u = None; out = []
    def n():
        nonlocal i; i += 1; return mpf(float(t[i-1]))
    turn = lambda u, a: (u[0]*cos(a)-u[1]*sin(a), u[0]*sin(a)+u[1]*cos(a))
    while i < len(t):
        k = t[i]; i += 1; drew = k in ('L', 'X', 'Y', 'RL', 'RR')
        if k == 'S': x, y = n(), n()
        elif k == 'W': a, b = n(), n(); m = sqrt(a*a+b*b); u = (a/m, b/m)
        elif k == 'A': u = turn((mpf(1), mpf(0)), n())
        elif k == 'U': u = turn(u, n())
        elif k == 'L': l = n(); x += l*u[0]; y += l*u[1]
        elif k == 'X': to = n(); y += (to-x)/u[0]*u[1]; x = to
        elif k == 'Y': to = n(); x += (to-y)/u[1]*u[0]; y = to
        elif drew:
            r, a = n(), n(); a = a if k == 'RL' else -a
            m = turn(u, a/2); c = 2*r*abs(sin(a/2)); x += m[0]*c; y += m[1]*c; u = turn(u, a)
        if drew: out.append((' '.join(t[:i]), x, y))
    return out

height = lambda p: float(tips(p)[-1][2])
def shallow(r, p, slope):  # a leg until a height 10 to 60 m along
    s = slope*r.choice([-1, 1]); return p + f' W 1 {s!r} Y {f(height(p) + s*r.uniform(10, 60), 9)}'

# ---- The families: each draws one program.
def back(slope):  # from far up down to near 0, and a shallow leg
    def g(r):
        far = f(r.uniform(300, 950)); down = f(float(far) - r.uniform(.05, .4))
        return f'S 0 {far} W 0 -1 L {down} W 1 {slope!r} Y {f(float(far)-float(down) + slope*r.uniform(20, 70), 9)}'
    return g
def back_short(n):  # the same, and short legs there
    def g(r):
        far = f(950 + r.random()); p = f'S {far} 0.25 W -1 0 L {f(float(far)-0.3)}'
        return p + ''.join(f' U {f((-1)**k*(1+r.random()), 4)} L {f(.01+.05*r.random(), 4)}' for k in range(n))
    return g
def near(slope):  # short legs near y = 600, and a shallow one
    def g(r):
        p = f'S {f(-r.random())} {f(600 + r.random())} W 1 0 L 0.5'
        return shallow(r, p + ''.join(f' U {f((-1)**k*(.4+.8*r.random()), 4)} L {f(.1+r.random())}' for k in range(20)), slope)
    return g
def axes(slope, n):  # along the axes, short and long, the height through 0 and back; a shallow leg
    def g(r):
        y = r.uniform(-950, 950); p = f'S {f(r.uniform(-1, 1))} {f(y)}'; y = float(f(y))
        for k in range(n):
            l = r.uniform(.001, .4) if r.random() < .6 else abs(y) + r.choice([r.uniform(.01, 1), r.uniform(100, 900)])
            s = (1 if y < 0 else -1) if l > 1 else r.choice([-1, 1])
            p += (f' W {r.choice([-1, 1])} 0 L {f(r.uniform(.1, 1))}' if k else '') + f' W 0 {s} L {f(l, 7)}'; y += s*float(f(l, 7))
        return shallow(r, p, slope)
    return g
def swings(slope, n):  # slanted legs between 1 m and 950 m up, short ones at each end, a shallow one each time
    def g(r):
        p = f'S {f(r.uniform(-1, 1))} {f(r.uniform(.3, 3))}'; up = True
        for _ in range(n):
            for _ in range(r.randint(1, 4)): p += f' W {f(r.uniform(-1, 1))} {r.choice([-1, 1])} L {f(r.uniform(.01, .3))}'
            to = r.uniform(200, 950) if up else r.uniform(.5, 3)
            p = shallow(r, p + f' W {f(r.uniform(-.2, .2))} {1 if up else -1} L {f(abs(to-height(p)))}', slope); up = not up
        return p
    return g
def free(n):  # legs of 1 cm to 800 m, all ways
    return lambda r: f'S {f(r.uniform(-950, 950))} {f(r.uniform(-950, 950))}' + ''.join(f' W {f(r.uniform(-1, 1))} {f(r.uniform(-1, 1))} L {f(10**r.uniform(-2, 2.9))}' for _ in range(n))
def arcs(big, sweep):  # swept arcs, smooth joints and corners in turn
    def g(r):
        p = f'S {f(r.uniform(-900, 900))} {f(r.uniform(-900, 900))} A {f(r.uniform(0, 6.2), 5)}'
        for k in range(12): p += f' {r.choice(["RL", "RR"])} {f(r.uniform(big/3, big))} {f(r.uniform(sweep/3, sweep), 5)}' + (' G' if k % 2 else f' U {f(r.uniform(.2, 1.5), 4)}')
        return p + f' L {f(r.uniform(1, 9))}'
    return g
def folded(every, run, n):  # nearly level, folded back every 300 m by two turns; heights at every leg, or at the close
    def g(r):
        x = -150*r.random(); y = 600 + r.random(); p = f'S {f(x)} {f(y)}'; way, done, was, last = 1, 0., None, 9.
        reach = min(max(run/10, 10), 100)
        def leg(to, l, up):
            nonlocal p, x, y, was
            by = f(to if was is None else to - was, 7); p += f' {"A" if was is None else "U"} {by}'; was = float(by) + (was or 0)
            s, c = float(sin(was)), float(cos(was)); x += l*c; y += l*s; p += f' Y {f(y, 5)}' if up else f' L {f(l)}'
            if up: y = float(f(y, 5))
        while True:
            s = (.7 + .6*r.random())/n
            if abs(s - last) < .05/n: continue
            last = s; room = 150 - way*x; l = min(reach*(.6 + .8*r.random()), run - done, max(room, 1)); end = run - done - l < 1
            leg(-s if way > 0 else s - 3.141592653589793, l, every or end); done += l
            if end: return p
            if 150 - way*x < 5: leg(-1.5707963 + .02*(r.random() - .5), 1 + r.random(), every); way = -way
    return g
def long(legs, size, slope):  # one leg, or some turned ones, and a shallow leg: no written height between
    def g(r):
        p = f'S {f(r.random())} {f(r.choice([600, 0]) + r.random())} A {f(r.uniform(1, 2) if legs == 1 else r.uniform(0, 6), 4)} L {f(size*r.uniform(.5, 1))}'
        return shallow(r, p + ''.join(f' U {f(r.uniform(.5, 2)*r.choice([-1, 1]), 4)} L {f(size*r.uniform(.5, 1))}' for _ in range(legs - 1)), slope)
    return g

FALLS = (100, 1000, 10000, 100000, 500000)
at = lambda what, g, n, falls=FALLS: [(f'{what}, 1:{s}', g(1/s), n) for s in falls]
F = at('back to 0', back, 100) + [(f'back to 0, {n} short legs', back_short(n), k) for n, k in ((100, 20), (3000, 2))] \
  + at('20 short legs at 600 m', near, 60) + [c for n in (3, 40) for c in at(f'along the axes, {n}', lambda s, n=n: axes(s, n), 40)] \
  + at('swings of 950 m, 12', lambda s: swings(s, 12), 30) + [(f'free legs, {n}', free(n), 8) for n in (40, 300)] \
  + [(f'12 arcs, r < {b}, sweep < {s}', arcs(b, s), 40) for b, s in ((900, .01), (300, 1), (20, 6.2))] \
  + [c for e, w in ((True, 'every height'), (False, 'height at the close')) for run in (100, 1000, 2000, 10000) for c in at(f'folded, {w}, {run} m', lambda s, e=e, run=run: folded(e, run, 1/s), 200 if run < 10000 else 50, (200, 1000, 2000, 5000, 10000, 50000))] \
  + [c for k in (1, 6) for z in (10, 100, 300, 1000) for c in at(f'{k} legs of {z} m', lambda s, k=k, z=z: long(k, z, s), 400, (100, 1000, 5000, 10000, 50000, 100000, 500000))]

def one(a):
    j, builds = a; name, draw, n = F[j]; r = random.Random(100 + j); Q = []
    for _ in range(n): q = tips(draw(r)); Q += q[::max(1, len(q)//20)] + [q[-1]]
    L = [q[0] for q in Q]; row = [f'{name:34}']
    for what, exe in builds:
        e = [float(sqrt((mpf(t[0])-q[1])**2 + (mpf(t[1])-q[2])**2)) for t, q in zip(run(exe, L), Q) if t]
        b = [(t, q) for t, q in zip(run(exe, L, BOX='1'), Q) if t]
        assert all(t[0] <= q[1] <= t[1] and t[2] <= q[2] <= t[3] for t, q in b), 'a box misses its corner'
        row.append(f'{what} {max(e, default=0):.1e} box {max((max(t[1]-t[0], t[3]-t[2]) for t, _ in b), default=0):.1e} refused {len(L)-len(e)},{len(L)-len(b)}')
    return ' | '.join(row)

if __name__ == '__main__':
    builds = [a.split('=') for a in sys.argv[1:]]
    with Pool() as p:
        for row in p.imap(one, [(j, builds) for j in range(len(F))]): print(row, flush=True)
```
