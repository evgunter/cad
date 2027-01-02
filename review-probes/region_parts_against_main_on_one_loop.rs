#![allow(dead_code)]
mod geom_brep {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum ChartAxis {
        U,
        V,
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    WithChannel,
    AgainstChannel,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Turn {
    CounterClockwise,
    Clockwise,
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct ChartRect {
    u: (f64, f64),
    v: (f64, f64),
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Side {
    axis: geom_brep::ChartAxis,
    value: f64,
    way: Way,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum ChartLine {
    /// `v` held at this value.
    Row(f64),
    /// `u` held at this value.
    Column(f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct LoopSide {
    line: ChartLine,
    /// What it covers of the channel that it runs along, `.0 < .1`.
    over: (f64, f64),
    way: Way,
}

impl LoopSide {
    /// Whether it and `other`, which share no corner, have no point in common.
    fn clear_of(&self, other: &Self) -> bool {
        use ChartLine::{Column, Row};
        let holds = |(lo, hi): (f64, f64), x: f64| lo <= x && x <= hi;
        match (self.line, other.line) {
            (Row(a), Row(b)) | (Column(a), Column(b)) => {
                a != b || self.over.1 < other.over.0 || other.over.1 < self.over.0
            }
            (Row(a), Column(b)) | (Column(a), Row(b)) => {
                !(holds(self.over, b) && holds(other.over, a))
            }
        }
    }

    /// Whether the ray from `(u, v)` along `v` crosses it. Each side has its
    /// lower end and not its upper one, so a ray through a corner crosses the
    /// loop as often as one beside it; a column runs along the ray, and the
    /// sides at its ends say all of it.
    fn passes_over(&self, (u, v): (f64, f64)) -> bool {
        match self.line {
            ChartLine::Row(at) => at > v && self.over.0 <= u && u < self.over.1,
            ChartLine::Column(_) => false,
        }
    }

    /// One of its ends.
    fn corner(&self) -> (f64, f64) {
        match self.line {
            ChartLine::Row(at) => (self.over.0, at),
            ChartLine::Column(at) => (at, self.over.0),
        }
    }
}

fn simple_loop(sides: &[Side]) -> Option<Vec<LoopSide>> {
    use geom_brep::ChartAxis;
    let n = sides.len();
    if n < 4 || !(0..n).all(|k| sides[k].axis != sides[(k + 1) % n].axis) {
        return None;
    }
    let walk: Vec<LoopSide> = (0..n)
        .map(|k| {
            let (from, to) = (sides[(k + n - 1) % n].value, sides[(k + 1) % n].value);
            let Side { axis, value, way } = sides[k];
            let over = match way {
                Way::WithChannel => (from, to),
                Way::AgainstChannel => (to, from),
            };
            let line = match axis {
                ChartAxis::V => ChartLine::Row(value),
                ChartAxis::U => ChartLine::Column(value),
            };
            (over.0 < over.1).then_some(LoopSide { line, over, way })
        })
        .collect::<Option<_>>()?;
    // A row and the column after it meet at their corner alone.
    let neighbours = |j: usize, k: usize| k == j + 1 || (j == 0 && k == n - 1);
    (0..n)
        .all(|j| (j + 1..n).all(|k| neighbours(j, k) || walk[j].clear_of(&walk[k])))
        .then_some(walk)
}

fn region_parts(loops: &[Vec<Side>]) -> Option<(Vec<(bool, ChartRect)>, Turn)> {
    let loops: Vec<Vec<LoopSide>> = loops
        .iter()
        .map(|sides| simple_loop(sides))
        .collect::<Option<_>>()?;
    let apart = |a: &[LoopSide], b: &[LoopSide]| a.iter().all(|s| b.iter().all(|t| s.clear_of(t)));
    if !(0..loops.len()).all(|j| (0..j).all(|k| apart(&loops[j], &loops[k]))) {
        return None;
    }
    // Of loops that do not meet, one lies inside another with any point of it.
    let holds = |of: usize, inner: usize| {
        let at = loops[inner][0].corner();
        loops[of].iter().filter(|s| s.passes_over(at)).count() % 2 == 1
    };
    let outer = (0..loops.len())
        .find(|&of| (0..loops.len()).all(|inner| inner == of || holds(of, inner)))?;
    let holes = || (0..loops.len()).filter(|&k| k != outer);
    if holes().any(|of| holes().any(|inner| inner != of && holds(of, inner))) {
        return None;
    }
    let (_, turn) = lowest_row(&loops[outer])?;
    for hole in holes() {
        if lowest_row(&loops[hole])?.1 == turn {
            return None;
        }
    }
    // The outer loop's lowest row is below every hole.
    let (base, _) = lowest_row(&loops[outer])?;
    let with = match turn {
        Turn::CounterClockwise => Way::WithChannel,
        Turn::Clockwise => Way::AgainstChannel,
    };
    let parts = loops
        .iter()
        .flatten()
        .filter_map(|side| match side.line {
            ChartLine::Row(at) if at > base => {
                let rect = ChartRect {
                    u: side.over,
                    v: (base, at),
                };
                Some((side.way != with, rect))
            }
            ChartLine::Row(_) | ChartLine::Column(_) => None,
        })
        .collect();
    Some((parts, turn))
}

fn lowest_row(walk: &[LoopSide]) -> Option<(f64, Turn)> {
    walk.iter()
        .filter_map(|side| match side.line {
            ChartLine::Row(at) => Some((at, side.way)),
            ChartLine::Column(_) => None,
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(at, way)| match way {
            Way::WithChannel => (at, Turn::CounterClockwise),
            Way::AgainstChannel => (at, Turn::Clockwise),
        })
}

use geom_brep::ChartAxis::{U, V};
struct R(u64);
impl R {
    fn n(&mut self, k: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) as usize) % k
    }
}
const N: usize = 7;
type C = Vec<(i32, i32)>;
fn corners(s: &[Side]) -> C {
    let n = s.len();
    (0..n)
        .map(|k| {
            let (a, b) = (s[(k + n - 1) % n], s[k]);
            if a.axis == U {
                (a.value as i32, b.value as i32)
            } else {
                (b.value as i32, a.value as i32)
            }
        })
        .collect()
}
fn sides(c: &C) -> Vec<Side> {
    let n = c.len();
    (0..n)
        .map(|k| {
            let (a, b) = (c[k], c[(k + 1) % n]);
            if a.1 == b.1 {
                Side {
                    axis: V,
                    value: a.1 as f64,
                    way: if b.0 > a.0 {
                        Way::WithChannel
                    } else {
                        Way::AgainstChannel
                    },
                }
            } else {
                Side {
                    axis: U,
                    value: a.0 as f64,
                    way: if b.1 > a.1 {
                        Way::WithChannel
                    } else {
                        Way::AgainstChannel
                    },
                }
            }
        })
        .collect()
}
// independent: trace doubled grid, windings of cells, flood fill.
fn oracle(ls: &[Vec<Side>]) -> Option<(i32, Turn)> {
    if ls.is_empty() {
        return None;
    }
    const M: i32 = 2 * (N as i32) + 1;
    let mut seen = vec![false; (M * M) as usize];
    let mut w = [[0i32; N]; N];
    for s in ls {
        let n = s.len();
        if n < 4 || n % 2 == 1 || (0..n).any(|k| s[k].axis == s[(k + 1) % n].axis) {
            return None;
        }
        let c = corners(s);
        for k in 0..n {
            let (a, b) = (c[k], c[(k + 1) % n]);
            let d = ((b.0 - a.0).signum(), (b.1 - a.1).signum());
            let len = (b.0 - a.0).abs() + (b.1 - a.1).abs();
            if len == 0 {
                return None;
            }
            let up = d.0 + d.1 > 0;
            if up != (s[k].way == Way::WithChannel) {
                return None;
            }
            for t in 0..2 * len {
                let p = (2 * a.0 + d.0 * t, 2 * a.1 + d.1 * t);
                let i = (p.1 * M + p.0) as usize;
                if seen[i] {
                    return None;
                }
                seen[i] = true;
            }
            // winding by columns: leftward ray
            if d.1 != 0 {
                for y in a.1.min(b.1)..a.1.max(b.1) {
                    for x in a.0..N as i32 {
                        w[y as usize][x as usize] -= d.1;
                    }
                }
            }
        }
    }
    let (lo, hi) = (
        w.iter().flatten().min().copied()?,
        w.iter().flatten().max().copied()?,
    );
    let s = match (lo.min(0), hi.max(0)) {
        (0, 1) => 1,
        (-1, 0) => -1,
        _ => return None,
    };
    let tot = w.iter().flatten().filter(|&&x| x == s).count() as i32;
    let mut st = vec![];
    'o: for y in 0..N {
        for x in 0..N {
            if w[y][x] == s {
                st.push((x, y));
                w[y][x] = 9;
                break 'o;
            }
        }
    }
    let mut got = 0;
    while let Some((x, y)) = st.pop() {
        got += 1;
        for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let (a, b) = (x as i32 + dx, y as i32 + dy);
            if a >= 0
                && b >= 0
                && (a as usize) < N
                && (b as usize) < N
                && w[b as usize][a as usize] == s
            {
                w[b as usize][a as usize] = 9;
                st.push((a as usize, b as usize));
            }
        }
    }
    if got != tot {
        return None;
    }
    // winding of a ccw loop is +1 under d.1 up at right side => w -= ... sign
    Some((
        tot,
        if s == 1 {
            Turn::CounterClockwise
        } else {
            Turn::Clockwise
        },
    ))
}
fn randloop(r: &mut R) -> Vec<Side> {
    match r.n(4) {
        0 | 1 => {
            let (a, b) = (r.n(N), r.n(N));
            let (c, d) = (a + 1 + r.n(N - a), b + 1 + r.n(N - b));
            let mut c = vec![
                (a as i32, b as i32),
                (c as i32, b as i32),
                (c as i32, d as i32),
                (a as i32, d as i32),
            ];
            if r.n(2) == 0 {
                c.reverse()
            }
            let k = r.n(4);
            c.rotate_left(k);
            sides(&c)
        }
        _ => {
            let n = 2 * (2 + r.n(4));
            let a = r.n(2);
            let vs: Vec<usize> = (0..n).map(|_| r.n(N + 1)).collect();
            (0..n)
                .map(|k| {
                    let up = vs[(k + 1) % n] > vs[(k + n - 1) % n];
                    Side {
                        axis: if (k + a) % 2 == 0 { U } else { V },
                        value: vs[k] as f64,
                        way: if up ^ (r.n(60) == 0) {
                            Way::WithChannel
                        } else {
                            Way::AgainstChannel
                        },
                    }
                })
                .collect()
        }
    }
}
// boundary loops of a random cell set, interior to the left, turning left at pinches or right
fn blob(r: &mut R) -> Vec<Vec<Side>> {
    let n = 3 + r.n(N - 2);
    let fill = 1 + r.n(4);
    let mut c = [[false; N + 2]; N + 2];
    if r.n(2) == 0 {
        for y in 1..=n {
            for x in 1..=n {
                c[y][x] = true;
            }
        }
        for _ in 0..r.n(8) {
            let (x, y) = (1 + r.n(n), 1 + r.n(n));
            c[y][x] = false;
        }
    } else {
        for y in 1..=n {
            for x in 1..=n {
                c[y][x] = r.n(5) >= fill;
            }
        }
    }
    use std::collections::HashMap;
    let mut e: HashMap<(i32, i32), Vec<(i32, i32)>> = HashMap::new();
    for y in 1..=n {
        for x in 1..=n {
            if c[y][x] {
                let (a, b) = (x as i32 - 1, y as i32 - 1);
                if !c[y - 1][x] {
                    e.entry((a, b)).or_default().push((a + 1, b))
                }
                if !c[y][x + 1] {
                    e.entry((a + 1, b)).or_default().push((a + 1, b + 1))
                }
                if !c[y + 1][x] {
                    e.entry((a + 1, b + 1)).or_default().push((a, b + 1))
                }
                if !c[y][x - 1] {
                    e.entry((a, b + 1)).or_default().push((a, b))
                }
            }
        }
    }
    let mut out = vec![];
    loop {
        let Some(&s) = e
            .iter()
            .filter(|(_, v)| !v.is_empty())
            .map(|(k, _)| k)
            .min()
        else {
            break;
        };
        let mut p = s;
        let mut path = vec![];
        loop {
            let v = e.get_mut(&p).unwrap();
            let i = r.n(v.len());
            let q = v.swap_remove(i);
            path.push(p);
            p = q;
            if p == s {
                break;
            }
        }
        let m = path.len();
        let mut k: C = (0..m)
            .filter(|&i| {
                let (a, b, c) = (path[(i + m - 1) % m], path[i], path[(i + 1) % m]);
                (b.0 - a.0, b.1 - a.1) != (c.0 - b.0, c.1 - b.1)
            })
            .map(|i| path[i])
            .collect();
        let z = r.n(k.len());
        k.rotate_left(z);
        out.push(sides(&k));
    }
    out
}
fn stepped_parts(sides: &[Side]) -> Option<(Vec<(bool, ChartRect)>, Turn)> {
    use geom_brep::ChartAxis;
    let n = sides.len();
    if n < 4 || !(0..n).all(|k| sides[k].axis != sides[(k + 1) % n].axis) {
        return None;
    }
    // Side `k` holds its value and runs between its neighbours'.
    let run = |k: usize| (sides[(k + n - 1) % n].value, sides[(k + 1) % n].value);
    let stated = |k: usize| match (run(k), sides[k].way) {
        ((from, to), Way::WithChannel) => from < to,
        ((from, to), Way::AgainstChannel) => to < from,
    };
    if !(0..n).all(stated) {
        return None;
    }
    let span = |(a, b): (f64, f64)| (a.min(b), a.max(b));
    let holds = |(lo, hi): (f64, f64), x: f64| lo <= x && x <= hi;
    for j in 0..n {
        for k in j + 1..n {
            let (a, b) = (span(run(j)), span(run(k)));
            let apart = if sides[j].axis == sides[k].axis {
                sides[j].value != sides[k].value || a.1 < b.0 || b.1 < a.0
            } else {
                // Neighbours share the corner that both end at.
                k == j + 1
                    || (j == 0 && k == n - 1)
                    || !(holds(a, sides[k].value) && holds(b, sides[j].value))
            };
            if !apart {
                return None;
            }
        }
    }
    let rows = || (0..n).filter(|&k| sides[k].axis == ChartAxis::V);
    let base = rows().map(|k| sides[k].value).fold(f64::INFINITY, f64::min);
    // The lowest row has the region above it, so it runs with `u` where the
    // walk is counter-clockwise.
    let lowest = rows().find(|&k| sides[k].value == base)?;
    let turn = if sides[lowest].way == Way::WithChannel {
        Turn::CounterClockwise
    } else {
        Turn::Clockwise
    };
    let parts = rows()
        .filter(|&k| sides[k].value > base)
        .map(|k| {
            let rect = ChartRect {
                u: span(run(k)),
                v: (base, sides[k].value),
            };
            (sides[k].way != sides[lowest].way, rect)
        })
        .collect();
    Some((parts, turn))
}

fn main() {
    let mut r = R(0x9E3779B97F4A7C15);
    let (mut y, mut n, mut bad) = (0, 0, 0);
    for _ in 0..8_000_000 {
        let l = if r.n(3) == 0 {
            blob(&mut r).pop()
        } else {
            Some(randloop(&mut r))
        };
        let Some(mut l) = l else { continue };
        if r.n(20) == 0 {
            l.pop();
        }
        let a = stepped_parts(&l);
        let b = region_parts(&[l.clone()]);
        if a != b {
            bad += 1;
            if bad < 4 {
                println!("{l:?} {a:?} {b:?}")
            }
        }
        if a.is_some() { y += 1 } else { n += 1 }
    }
    println!("one loop, main vs head: some {y} none {n} differ {bad}");
}
