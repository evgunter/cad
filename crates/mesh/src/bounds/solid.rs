//! **One solid's read**: the edges' balance, then the winding along
//! every triangle.
//!
//! The winding is read through its jumps. Where a point crosses a
//! triangle the winding jumps by one, so it is a function of where the
//! triangles meet one another. A triangle with area (one with none
//! changes no winding) is cut by the lines along which others meet it
//! into pieces, and the clause holds when every piece winds 1 just
//! behind and 0 just in front: every cell off the mesh then borders some
//! piece, so it winds 0 or 1 as well.
//!
//! - **Where two triangles' interiors overlap in one plane**, some piece
//!   is covered twice, and no winding along it can be 1 behind and 0 in
//!   front for both: that fails at once.
//! - **Along every line where triangles meet**, each stretch of it with
//!   the same triangles through it is read alone: the half-planes the
//!   triangles make about the line are put in turning order, and the
//!   winding of the wedges between them follows from the jumps. Every
//!   half-plane there must have the same winding `k` in front of it and
//!   `k + 1` behind. That joins the triangles at the line into one
//!   class, and a triangle the line crosses keeps one `k` on both sides.
//! - **One winding per class**, counted along a ray from a point of one
//!   of its triangles that is on no other, must be `k = 0`.
//!
//! Every predicate is a polynomial sign, decided exactly (`super::arith`);
//! a ray or a point the read chooses is chosen again until no predicate
//! it meets is zero, from a family that a finite set of planes and lines
//! can only meet finitely often.

use core::cmp::Ordering;
use std::collections::HashMap;

use super::arith::sign;
use super::bvh::{Aabb, Bvh};
use super::pred::{
    Arm, Dir, HPoint, Half, Line, LinePt, P, across_dot, along_pair, built, cmp_along, corner,
    cross_component, crossing2, facing, jump, line_side, normal_component, on_plane, orient,
    orient2, orient2_built, plane_side, turn, weighted,
};

/// A triangle of one solid, its corners as the file holds them.
pub(super) struct Tri {
    pub(super) p: [P; 3],
    /// Its corners' coordinates, numbered: equal coordinates, equal ids.
    pub(super) v: [u32; 3],
    /// The patch it came from.
    pub(super) patch: usize,
}

/// What the read found, in triangle indices.
pub(super) enum Found {
    Edge {
        from: P,
        to: P,
        forward: u32,
        backward: u32,
        tris: Vec<usize>,
    },
    Winding {
        at: [f64; 3],
        winding: i64,
        tris: Vec<usize>,
    },
    Side {
        at: [f64; 3],
        tri: usize,
        behind: i64,
        front: i64,
        tris: Vec<usize>,
    },
}

/// Reads one solid's triangles; `coords` holds each corner id's
/// coordinate.
pub(super) fn read(tris: &[Tri], coords: &[P]) -> Result<(), Found> {
    balance(tris, coords)?;
    let live: Vec<usize> = (0..tris.len()).filter(|&i| has_area(&tris[i])).collect();
    let boxes: Vec<Aabb> = tris.iter().map(|t| Aabb::of(&t.p)).collect();
    let bvh = Bvh::new(&boxes, live.clone());
    let mut read = Read {
        tris,
        live: &live,
        boxes: &boxes,
        bvh: &bvh,
        contacts: vec![Vec::new(); tris.len()],
        parent: (0..tris.len()).collect(),
    };
    read.pairs()?;
    for &t in &live {
        read.lines_of(t)?;
    }
    read.classes()
}

/// **(a)**: every edge, between two coordinates, used as often one way as
/// the other. A side whose ends share a coordinate is no edge.
fn balance(tris: &[Tri], coords: &[P]) -> Result<(), Found> {
    let mut uses: HashMap<(u32, u32), (u32, u32)> = HashMap::new();
    for t in tris {
        for e in 0..3 {
            let (a, b) = (t.v[e], t.v[(e + 1) % 3]);
            let entry = uses.entry((a.min(b), a.max(b))).or_default();
            match a.cmp(&b) {
                Ordering::Less => entry.0 += 1,
                Ordering::Greater => entry.1 += 1,
                Ordering::Equal => {}
            }
        }
    }
    let worst = uses
        .iter()
        .filter(|(_, (f, b))| f != b)
        .map(|(&k, &c)| (k, c))
        .min_by_key(|&(k, _)| k);
    let Some(((a, b), (forward, backward))) = worst else {
        return Ok(());
    };
    let tris = (0..tris.len())
        .filter(|&i| {
            (0..3).any(|e| {
                let (x, y) = (tris[i].v[e], tris[i].v[(e + 1) % 3]);
                (x, y) == (a, b) || (x, y) == (b, a)
            })
        })
        .collect();
    Err(Found::Edge {
        from: coords[a as usize],
        to: coords[b as usize],
        forward,
        backward,
        tris,
    })
}

/// A triangle has area unless two corners share a coordinate or all
/// three lie on one line.
fn has_area(t: &Tri) -> bool {
    if t.v[0] == t.v[1] || t.v[1] == t.v[2] || t.v[2] == t.v[0] {
        return false;
    }
    (0..3).any(|i| sign!(cross_component(&t.p[0], &t.p[1], &t.p[2], i)) != Ordering::Equal)
}

/// Where a triangle `T` meets another along a stretch of line.
#[derive(Clone, Debug)]
struct Contact {
    other: usize,
    along: Along,
    /// The other's stretch of the line.
    span: [LinePt; 2],
    /// The other's half-plane at the line (both sides, if it crosses it).
    half: Half,
    /// The other has `T`'s edge by corner ids, traversed the other way.
    reversed: bool,
}

/// Which line of `T` a contact is on.
#[derive(Clone, Debug)]
enum Along {
    /// `T`'s edge `e`, from corner `e` to `e + 1`.
    Edge(usize),
    /// A line across `T`, where its plane meets `plane`; `chord` is `T`'s
    /// stretch of it.
    Interior(Box<([LinePt; 2], [P; 3])>),
}

struct Read<'a> {
    tris: &'a [Tri],
    live: &'a [usize],
    boxes: &'a [Aabb],
    bvh: &'a Bvh,
    contacts: Vec<Vec<Contact>>,
    parent: Vec<usize>,
}

const EDGES: [(usize, usize); 3] = [(0, 1), (1, 2), (2, 0)];

fn edge_of(s: &[Ordering; 3]) -> Option<usize> {
    match s.map(|o| o == Ordering::Equal) {
        [true, true, false] => Some(0),
        [false, true, true] => Some(1),
        [true, false, true] => Some(2),
        _ => None,
    }
}

fn one_side(s: &[Ordering; 3]) -> bool {
    s.iter().all(|&o| o == Ordering::Greater) || s.iter().all(|&o| o == Ordering::Less)
}

fn opposite(a: Ordering, b: Ordering) -> bool {
    a != Ordering::Equal && b == a.reverse()
}

/// `t`'s stretch on the plane of `plane`, by the sides `s` of its corners.
fn chord(t: &Tri, s: &[Ordering; 3], plane: &[P; 3]) -> Option<[LinePt; 2]> {
    let mut pts = Vec::with_capacity(2);
    for (&side, &p) in s.iter().zip(&t.p) {
        if side == Ordering::Equal {
            pts.push(LinePt::At(p));
        }
    }
    for (i, j) in EDGES {
        if opposite(s[i], s[j]) {
            let (pos, neg) = if s[i] == Ordering::Greater {
                (t.p[i], t.p[j])
            } else {
                (t.p[j], t.p[i])
            };
            pts.push(LinePt::Cross {
                pos,
                neg,
                plane: *plane,
            });
        }
    }
    match pts[..] {
        [a, b] => Some([a, b]),
        _ => None,
    }
}

fn half_of(t: &Tri, edge: Option<usize>) -> Half {
    match edge {
        Some(e) => Half::Edge {
            on: t.p[e],
            third: t.p[(e + 2) % 3],
        },
        None => Half::Across {
            plane: t.p,
            flip: false,
        },
    }
}

/// The two ends of a stretch, in order along `line`.
fn ordered(line: &Line, s: [LinePt; 2]) -> [LinePt; 2] {
    if sign!(cmp_along(line, &s[0], &s[1])) == Ordering::Greater {
        [s[1], s[0]]
    } else {
        s
    }
}

/// The axis along which a triangle's plane is seen face-on enough to
/// read orientations in the other two: one where its normal has a
/// component.
fn face_axis(t: &[P; 3]) -> usize {
    (0..3)
        .find(|&i| sign!(normal_component(t, i)) != Ordering::Equal)
        .unwrap_or_else(|| unreachable!("a triangle with area has a normal"))
}

impl Read<'_> {
    fn find(&mut self, mut i: usize) -> usize {
        while self.parent[i] != i {
            self.parent[i] = self.parent[self.parent[i]];
            i = self.parent[i];
        }
        i
    }

    fn union(&mut self, a: usize, b: usize) {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra != rb {
            self.parent[ra.max(rb)] = ra.min(rb);
        }
    }

    /// Every pair of triangles with area whose boxes meet, classified.
    fn pairs(&mut self) -> Result<(), Found> {
        let mut near = Vec::new();
        for &a in self.live {
            near.clear();
            self.bvh.query(&self.boxes[a], &mut near, self.boxes);
            near.sort_unstable();
            for &b in near.iter().filter(|&&b| b > a) {
                if let Some((ca, cb)) = self.classify(a, b)? {
                    self.contacts[a].push(ca);
                    self.contacts[b].push(cb);
                }
            }
        }
        Ok(())
    }

    /// The sides of `u`'s corners against `t`'s plane, a shared corner
    /// on it by id.
    fn sides(&self, t: usize, u: usize) -> [Ordering; 3] {
        let (t, u) = (&self.tris[t], &self.tris[u]);
        core::array::from_fn(|i| {
            if t.v.contains(&u.v[i]) {
                Ordering::Equal
            } else {
                sign!(orient(&t.p, &u.p[i]))
            }
        })
    }

    /// Where `a` and `b` meet along a stretch of line, as a contact of
    /// each; `None` where they meet in a point or not at all.
    fn classify(&self, a: usize, b: usize) -> Result<Option<(Contact, Contact)>, Found> {
        let sb = self.sides(a, b);
        if one_side(&sb) {
            return Ok(None);
        }
        let sa = self.sides(b, a);
        if one_side(&sa) {
            return Ok(None);
        }
        if sb.iter().all(|&o| o == Ordering::Equal) {
            return self.coplanar(a, b);
        }
        let (ta, tb) = (&self.tris[a], &self.tris[b]);
        let (Some(ca), Some(cb)) = (chord(ta, &sa, &tb.p), chord(tb, &sb, &ta.p)) else {
            return Ok(None);
        };
        let (ea, eb) = (edge_of(&sa), edge_of(&sb));
        let mut reversed = false;
        let shared = match (ea, eb) {
            (Some(ea), Some(eb)) => {
                let (a0, a1) = (ta.v[ea], ta.v[(ea + 1) % 3]);
                let (b0, b1) = (tb.v[eb], tb.v[(eb + 1) % 3]);
                reversed = (a0, a1) == (b1, b0);
                reversed || (a0, a1) == (b0, b1)
            }
            _ => false,
        };
        if !shared {
            let line = Line::Meet(ta.p, tb.p);
            let (oa, ob) = (ordered(&line, ca), ordered(&line, cb));
            let lo = if sign!(cmp_along(&line, &oa[0], &ob[0])) == Ordering::Less {
                ob[0]
            } else {
                oa[0]
            };
            let hi = if sign!(cmp_along(&line, &oa[1], &ob[1])) == Ordering::Less {
                oa[1]
            } else {
                ob[1]
            };
            if sign!(cmp_along(&line, &lo, &hi)) != Ordering::Less {
                return Ok(None);
            }
        }
        let along = |e: Option<usize>, c: [LinePt; 2], other: &Tri| match e {
            Some(e) => Along::Edge(e),
            None => Along::Interior(Box::new((c, other.p))),
        };
        Ok(Some((
            Contact {
                other: b,
                along: along(ea, ca, tb),
                span: cb,
                half: half_of(tb, eb),
                reversed,
            },
            Contact {
                other: a,
                along: along(eb, cb, ta),
                span: ca,
                half: half_of(ta, ea),
                reversed,
            },
        )))
    }

    /// Two triangles in one plane: a failure where their interiors
    /// overlap, a contact where edges of each lie along one stretch of
    /// line.
    fn coplanar(&self, a: usize, b: usize) -> Result<Option<(Contact, Contact)>, Found> {
        let (ta, tb) = (&self.tris[a], &self.tris[b]);
        let k = face_axis(&ta.p);
        let o2 = |p: &P, q: &P, r: &P| sign!(orient2(k, p, q, r));
        let wa = o2(&ta.p[0], &ta.p[1], &ta.p[2]);
        let wb = o2(&tb.p[0], &tb.p[1], &tb.p[2]);
        let separated = |x: &Tri, w: Ordering, y: &Tri| {
            EDGES
                .iter()
                .any(|&(i, j)| y.p.iter().all(|r| o2(&x.p[i], &x.p[j], r) != w))
        };
        if !separated(ta, wa, tb) && !separated(tb, wb, ta) {
            return Err(self.overlap(a, b, k));
        }
        for (ea, &(i, j)) in EDGES.iter().enumerate() {
            let (p, q) = (ta.p[i], ta.p[j]);
            for (eb, &(m, n)) in EDGES.iter().enumerate() {
                let (r, s) = (tb.p[m], tb.p[n]);
                if o2(&p, &q, &r) != Ordering::Equal || o2(&p, &q, &s) != Ordering::Equal {
                    continue;
                }
                // Positions along p → q: p at 0, q at |pq|².
                let at = |x: &P, y: &P| sign!(along_diff(&p, &q, x, y));
                let (rs_lo, rs_hi) = if at(&r, &s) == Ordering::Greater {
                    (s, r)
                } else {
                    (r, s)
                };
                let lo = if at(&rs_lo, &p) == Ordering::Greater {
                    rs_lo
                } else {
                    p
                };
                let hi = if at(&rs_hi, &q) == Ordering::Less {
                    rs_hi
                } else {
                    q
                };
                if at(&lo, &hi) != Ordering::Less {
                    continue;
                }
                let reversed = (ta.v[i], ta.v[j]) == (tb.v[n], tb.v[m]);
                return Ok(Some((
                    Contact {
                        other: b,
                        along: Along::Edge(ea),
                        span: [LinePt::At(r), LinePt::At(s)],
                        half: half_of(tb, Some(eb)),
                        reversed,
                    },
                    Contact {
                        other: a,
                        along: Along::Edge(eb),
                        span: [LinePt::At(p), LinePt::At(q)],
                        half: half_of(ta, Some(ea)),
                        reversed,
                    },
                )));
            }
        }
        Ok(None)
    }

    /// Every line along which others meet `t`, read stretch by stretch.
    fn lines_of(&mut self, t: usize) -> Result<(), Found> {
        let contacts = std::mem::take(&mut self.contacts[t]);
        let tp = self.tris[t].p;
        let mut edges: [Vec<usize>; 3] = Default::default();
        let mut interior: Vec<Vec<usize>> = Vec::new();
        for (ci, c) in contacts.iter().enumerate() {
            match c.along {
                Along::Edge(e) => edges[e].push(ci),
                Along::Interior(ref at) => {
                    let chord = at.0;
                    let same = |g: &Vec<usize>| {
                        let Along::Interior(ref first) = contacts[g[0]].along else {
                            return false;
                        };
                        let plane = first.1;
                        chord
                            .iter()
                            .all(|x| sign!(on_plane(&plane, x)) == Ordering::Equal)
                    };
                    match interior.iter_mut().find(|g| same(g)) {
                        Some(g) => g.push(ci),
                        None => interior.push(vec![ci]),
                    }
                }
            }
        }
        let mut result = Ok(());
        for (e, group) in edges.iter().enumerate() {
            let (i, j) = EDGES[e];
            let own = Stretch {
                line: Line::Edge(tp[i], tp[j]),
                span: [LinePt::At(tp[i]), LinePt::At(tp[j])],
                halves: vec![Half::Edge {
                    on: tp[i],
                    third: tp[(e + 2) % 3],
                }],
            };
            result = result.and_then(|()| self.read_line(t, &own, &contacts, group));
        }
        for group in &interior {
            let Along::Interior(ref at) = contacts[group[0]].along else {
                unreachable!("an interior group holds interior contacts")
            };
            let (chord, plane) = **at;
            let own = Stretch {
                line: Line::Meet(tp, plane),
                span: chord,
                halves: [false, true]
                    .map(|flip| Half::Across { plane: tp, flip })
                    .to_vec(),
            };
            result = result.and_then(|()| self.read_line(t, &own, &contacts, group));
        }
        self.contacts[t] = contacts;
        result
    }

    /// One line of `t`: each stretch of it with the same triangles
    /// through it.
    fn read_line(
        &mut self,
        t: usize,
        own: &Stretch,
        contacts: &[Contact],
        group: &[usize],
    ) -> Result<(), Found> {
        if let [ci] = group
            && contacts[*ci].reversed
        {
            self.union(t, contacts[*ci].other);
            return Ok(());
        }
        let line = &own.line;
        let spans: Vec<[LinePt; 2]> = std::iter::once(own.span)
            .chain(group.iter().map(|&ci| contacts[ci].span))
            .map(|s| ordered(line, s))
            .collect();
        let mut points: Vec<LinePt> = spans.iter().flatten().copied().collect();
        points.sort_by(|x, y| sign!(cmp_along(line, x, y)));
        points.dedup_by(|x, y| sign!(cmp_along(line, x, y)) == Ordering::Equal);
        let rank = |x: &LinePt| {
            points
                .iter()
                .position(|y| sign!(cmp_along(line, x, y)) == Ordering::Equal)
                .unwrap_or_else(|| unreachable!("every end is among the points"))
        };
        let ranks: Vec<(usize, usize)> = spans.iter().map(|s| (rank(&s[0]), rank(&s[1]))).collect();
        let (from, to) = ranks[0];
        for i in from..to {
            let members: Vec<usize> = group
                .iter()
                .zip(&ranks[1..])
                .filter(|&(_, &(lo, hi))| lo <= i && i < hi)
                .map(|(&ci, _)| ci)
                .collect();
            if members.is_empty() && own.halves.len() == 2 {
                continue;
            }
            let mut arms: Vec<(Half, usize)> = own.halves.iter().map(|&h| (h, t)).collect();
            for &ci in &members {
                let c = &contacts[ci];
                match c.half {
                    Half::Across { plane, .. } => {
                        arms.extend(
                            [false, true].map(|flip| (Half::Across { plane, flip }, c.other)),
                        );
                    }
                    h @ Half::Edge { .. } => arms.push((h, c.other)),
                }
            }
            let tris: Vec<usize> = std::iter::once(t)
                .chain(members.iter().map(|&ci| contacts[ci].other))
                .collect();
            match self.wedges(line, arms) {
                Ok(()) => {
                    for &u in &tris[1..] {
                        self.union(t, u);
                    }
                }
                Err(about) => {
                    return Err(self.line_failure(line, &about, &tris, [points[i], points[i + 1]]));
                }
            }
        }
        Ok(())
    }

    /// The half-planes about a line in turning order, and the winding of
    /// the wedges between them relative to the first: a failure unless
    /// every half-plane has the same winding in front.
    fn wedges(&self, line: &Line, mut arms: Vec<(Half, usize)>) -> Result<(), About> {
        let reference = Arm::Half(arms[0].0);
        let class = |h: &Arm| -> u8 {
            match sign!(turn(line, &reference, h)) {
                Ordering::Greater => 1,
                Ordering::Less => 3,
                Ordering::Equal => match sign!(across_dot(line, &reference, h)) {
                    Ordering::Less => 2,
                    _ => 0,
                },
            }
        };
        let order = |x: &Arm, y: &Arm| -> Ordering {
            class(x)
                .cmp(&class(y))
                .then_with(|| match sign!(turn(line, x, y)) {
                    Ordering::Greater => Ordering::Less,
                    Ordering::Less => Ordering::Greater,
                    Ordering::Equal => Ordering::Equal,
                })
        };
        arms[1..].sort_by(|x, y| order(&Arm::Half(x.0), &Arm::Half(y.0)));
        if arms[1..]
            .iter()
            .any(|x| order(&Arm::Half(x.0), &reference) == Ordering::Equal)
            || arms
                .windows(2)
                .skip(1)
                .any(|w| order(&Arm::Half(w[0].0), &Arm::Half(w[1].0)) == Ordering::Equal)
        {
            unreachable!(
                "two half-planes at a stretch of line coincide only where two triangles \
                 overlap in a plane, which the pairs refused"
            );
        }
        let mut before = Vec::with_capacity(arms.len());
        let mut fronts = Vec::with_capacity(arms.len());
        let mut value = 0_i64;
        for (h, u) in &arms {
            before.push(value);
            let step = if sign!(jump(line, h, &self.tris[*u].p)) == Ordering::Greater {
                -1
            } else {
                1
            };
            fronts.push(if step < 0 { value - 1 } else { value });
            value += step;
        }
        if value != 0 {
            unreachable!("the jumps about a line sum to zero where every edge is balanced");
        }
        if fronts.iter().all(|&f| f == fronts[0]) {
            Ok(())
        } else {
            Err(About { arms, before })
        }
    }

    /// The failure at a stretch of line: the windings of its wedges made
    /// absolute by one ray from a point of it.
    fn line_failure(&self, line: &Line, about: &About, tris: &[usize], ends: [LinePt; 2]) -> Found {
        let (x0, x1) = (built(&ends[0]), built(&ends[1]));
        let y = (1..)
            .take(self.live.len() + 1)
            .map(|j| weighted(&[&x0, &x1], &[1, j]))
            .find(|y| self.held_by(y).iter().all(|u| tris.contains(u)))
            .unwrap_or_else(|| unreachable!("finitely many points of a line are on others"));
        let arms: Vec<Arm> = about.arms.iter().map(|(h, _)| Arm::Half(*h)).collect();
        let reference = arms[0];
        let (offset, _) = rays()
            .take(self.ray_bound(arms.len()))
            .filter(|r| {
                arms.iter()
                    .all(|a| sign!(turn(line, a, &Arm::Ray(*r))) != Ordering::Equal)
            })
            .find_map(|r| {
                let ray = Arm::Ray(r);
                // The wedge the ray leaves into: after every half-plane that
                // comes before it in turning order from the first.
                let after = arms[1..]
                    .iter()
                    .filter(|a| before_in_turn(line, &reference, a, &ray))
                    .count();
                let count = self.count(&y, &Dir::Ints(r), tris)?;
                let wedge = if after + 1 == arms.len() {
                    0
                } else {
                    about.before[after + 1]
                };
                Some((count - wedge, r))
            })
            .unwrap_or_else(|| unreachable!("finitely many rays from a point are degenerate"));
        let at = y.estimate();
        let all = |v: i64| v + offset;
        if let Some(&w) = about.before.iter().find(|&&b| !matches!(all(b), 0 | 1)) {
            return Found::Winding {
                at,
                winding: all(w),
                tris: tris.to_vec(),
            };
        }
        for (k, (h, u)) in about.arms.iter().enumerate() {
            let here = about.before[k];
            let next = about.before.get(k + 1).copied().unwrap_or(0);
            let (behind, front) = if sign!(jump(line, h, &self.tris[*u].p)) == Ordering::Greater {
                (here, next)
            } else {
                (next, here)
            };
            if (all(behind), all(front)) != (1, 0) {
                return Found::Side {
                    at,
                    tri: *u,
                    behind: all(behind),
                    front: all(front),
                    tris: tris.to_vec(),
                };
            }
        }
        unreachable!("a stretch whose fronts differ has a wedge or a side the clause refuses")
    }

    /// How many of [`rays`] can be degenerate from one point: a
    /// triangle's plane and the three planes through the point and its
    /// edges hold two each, so do the facing triangle's plane and each of
    /// `arms` half-planes' planes, and one more is a ray that passes.
    fn ray_bound(&self, arms: usize) -> usize {
        8 * self.live.len() + 2 * arms + 3
    }

    /// The live triangles that hold `o` (closed).
    fn held_by(&self, o: &HPoint) -> Vec<usize> {
        let at = o.estimate();
        let slack = |v: f64| v.abs() * 1e-6 + 1e-200;
        let q = Aabb {
            lo: at.map(|v| v - slack(v)),
            hi: at.map(|v| v + slack(v)),
        };
        let mut near = Vec::new();
        self.bvh.query(&q, &mut near, self.boxes);
        near.sort_unstable();
        near.retain(|&w| self.holds(w, o));
        near
    }

    fn holds(&self, w: usize, o: &HPoint) -> bool {
        let p = &self.tris[w].p;
        sign!(plane_side(p, o)) == Ordering::Equal
            && EDGES.iter().all(|&(i, j)| {
                sign!(line_side(o, &Dir::Normal(*p), &p[i], &p[j])) != Ordering::Less
            })
    }

    /// The winding just past `o` along `r`: the signed count of the
    /// triangles the ray crosses, those of `skip` (which hold `o`) aside.
    /// `None` where the ray meets a triangle's edge or runs in its plane.
    fn count(&self, o: &HPoint, r: &Dir, skip: &[usize]) -> Option<i64> {
        let mut count = 0;
        for &w in self.live {
            if skip.contains(&w) {
                continue;
            }
            let p = &self.tris[w].p;
            let g = sign!(facing(p, r));
            let f = sign!(plane_side(p, o));
            if g == Ordering::Equal {
                if f == Ordering::Equal {
                    return None;
                }
                continue;
            }
            if f == Ordering::Equal || f == g {
                continue;
            }
            let sides = EDGES.map(|(i, j)| sign!(line_side(o, r, &p[i], &p[j])));
            let (pos, neg) = (
                sides.contains(&Ordering::Greater),
                sides.contains(&Ordering::Less),
            );
            if pos && neg {
                continue;
            }
            if sides.contains(&Ordering::Equal) {
                return None;
            }
            count += if g == Ordering::Greater { 1 } else { -1 };
        }
        Some(count)
    }

    /// One winding per class: in front of a point of its first triangle
    /// that lies on no other, it must be 0.
    fn classes(&mut self) -> Result<(), Found> {
        let mut seen = Vec::new();
        for &t in self.live {
            let root = self.find(t);
            if seen.contains(&root) {
                continue;
            }
            seen.push(root);
            let p = self.tris[t].p;
            let corners = p.map(|c| corner(&c));
            let o = (0_i64..)
                .take(2 * self.live.len() + 1)
                .map(|j| {
                    weighted(
                        &[&corners[0], &corners[1], &corners[2]],
                        &[1 + j.pow(2), 1 + j, 1],
                    )
                })
                .find(|o| self.held_by(o) == [t])
                .unwrap_or_else(|| {
                    unreachable!("finitely many points of a triangle are on others")
                });
            let front = rays()
                .take(self.ray_bound(0))
                .find_map(|r| {
                    let dir = Dir::Ints(r);
                    let side = sign!(facing(&p, &dir));
                    if side == Ordering::Equal {
                        return None;
                    }
                    let count = self.count(&o, &dir, &[t])?;
                    Some(if side == Ordering::Greater {
                        count
                    } else {
                        count - 1
                    })
                })
                .unwrap_or_else(|| unreachable!("finitely many rays from a point are degenerate"));
            if front != 0 {
                return Err(Found::Winding {
                    at: o.estimate(),
                    winding: if front < 0 { front } else { front + 1 },
                    tris: vec![t],
                });
            }
        }
        Ok(())
    }

    /// Two triangles in one plane overlap: the windings on the two sides
    /// of a point both hold, made absolute by one ray.
    fn overlap(&self, a: usize, b: usize, k: usize) -> Found {
        let (ta, tb) = (&self.tris[a], &self.tris[b]);
        let o2 = |p: &P, q: &P, r: &P| sign!(orient2(k, p, q, r));
        let inside = |x: &Tri, p: &P| {
            let w = o2(&x.p[0], &x.p[1], &x.p[2]);
            EDGES
                .iter()
                .all(|&(i, j)| o2(&x.p[i], &x.p[j], p) != w.reverse())
        };
        let mut candidates: Vec<HPoint> = Vec::new();
        candidates.extend(ta.p.iter().filter(|p| inside(tb, p)).map(corner));
        candidates.extend(tb.p.iter().filter(|p| inside(ta, p)).map(corner));
        for (i, j) in EDGES {
            for (m, n) in EDGES {
                let (p, q, r, s) = (ta.p[i], ta.p[j], tb.p[m], tb.p[n]);
                if opposite(o2(&r, &s, &p), o2(&r, &s, &q))
                    && opposite(o2(&p, &q, &r), o2(&p, &q, &s))
                {
                    candidates.push(crossing2(k, &p, &q, &r, &s));
                }
            }
        }
        let three = three_apart(k, &candidates)
            .unwrap_or_else(|| unreachable!("an overlap with area has three corners apart"));
        let (o, stack) = (0_i64..)
            .take(2 * self.live.len() + 1)
            .find_map(|j| {
                let o = weighted(&three, &[1 + j.pow(2), 1 + j, 1]);
                let held = self.held_by(&o);
                let flat = held.iter().all(|&w| {
                    let p = &self.tris[w].p;
                    p.iter().all(|c| sign!(orient(&ta.p, c)) == Ordering::Equal)
                        && EDGES.iter().all(|&(i, j)| {
                            sign!(line_side(&o, &Dir::Normal(*p), &p[i], &p[j]))
                                == Ordering::Greater
                        })
                });
                flat.then_some((o, held))
            })
            .unwrap_or_else(|| unreachable!("finitely many points of an overlap are on others"));
        let (count, other, toward) = rays()
            .take(self.ray_bound(0))
            .find_map(|r| {
                let dir = Dir::Ints(r);
                let toward = sign!(facing(&ta.p, &dir));
                if toward == Ordering::Equal {
                    return None;
                }
                let count = self.count(&o, &dir, &stack)?;
                let jumps: i64 = stack
                    .iter()
                    .map(|&w| {
                        if sign!(facing(&self.tris[w].p, &dir)) == Ordering::Greater {
                            1
                        } else {
                            -1
                        }
                    })
                    .sum();
                Some((count, count + jumps, toward))
            })
            .unwrap_or_else(|| unreachable!("finitely many rays from a point are degenerate"));
        let at = o.estimate();
        if let Some(w) = [count, other].into_iter().find(|w| !matches!(w, 0 | 1)) {
            return Found::Winding {
                at,
                winding: w,
                tris: stack,
            };
        }
        let (behind, front) = if toward == Ordering::Greater {
            (other, count)
        } else {
            (count, other)
        };
        Found::Side {
            at,
            tri: a,
            behind,
            front,
            tris: stack,
        }
    }
}

/// A line of `t` and its own part in it.
struct Stretch {
    line: Line,
    span: [LinePt; 2],
    halves: Vec<Half>,
}

/// A stretch the wedges refused: its half-planes in turning order and
/// the winding before each, relative to the first.
struct About {
    arms: Vec<(Half, usize)>,
    before: Vec<i64>,
}

/// `(p → q) · (x − y)`: where `x` falls against `y` along `p → q`.
fn along_diff<R: super::arith::Ring>(p: &P, q: &P, x: &P, y: &P) -> R {
    along_pair::<R>(p, q, x).sub(&along_pair::<R>(p, q, y))
}

/// Whether `a` comes before `x` turning from `reference`.
fn before_in_turn(line: &Line, reference: &Arm, a: &Arm, x: &Arm) -> bool {
    let class = |h: &Arm| -> u8 {
        match sign!(turn(line, reference, h)) {
            Ordering::Greater => 1,
            Ordering::Less => 3,
            Ordering::Equal => match sign!(across_dot(line, reference, h)) {
                Ordering::Less => 2,
                _ => 0,
            },
        }
    };
    match class(a).cmp(&class(x)) {
        Ordering::Less => true,
        Ordering::Greater => false,
        Ordering::Equal => sign!(turn(line, a, x)) == Ordering::Greater,
    }
}

/// Ray directions `(1, s, s²)` for `s = 0, 1, −1, 2, −2, …`: a plane
/// through the origin holds at most two of them, a line at most one.
fn rays() -> impl Iterator<Item = [i64; 3]> {
    (0_i64..).map(|n| {
        let s = if n % 2 == 1 { (n + 1) / 2 } else { -(n / 2) };
        [1, s, s.pow(2)]
    })
}

/// Three of `points` not on one line, seen along axis `k`.
fn three_apart(k: usize, points: &[HPoint]) -> Option<[&HPoint; 3]> {
    let a = points.first()?;
    let b = points[1..]
        .iter()
        .find(|b| (0..3).any(|i| sign!(cross_held(a, b, i)) != Ordering::Equal))?;
    let c = points
        .iter()
        .find(|c| sign!(orient2_built(k, a, b, c)) != Ordering::Equal)?;
    Some([a, b, c])
}

/// A component of `a − b`, times `den_a · den_b`.
fn cross_held<R: super::arith::Ring>(a: &HPoint, b: &HPoint, i: usize) -> R {
    R::held(&a.num[i])
        .mul(&R::held(&b.den))
        .sub(&R::held(&b.num[i]).mul(&R::held(&a.den)))
}
