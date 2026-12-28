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
//! can only meet finitely often. Which triangles a predicate is asked of
//! is chosen by box queries (`bvh`) on bounds that enclose what they
//! stand for, so a float narrows the candidates and decides nothing.
//!
//! **What it costs.** Each triangle is paired with every triangle whose
//! box meets its own, so the pairs grow with the square of the number of
//! triangles through one point (a fan about a pole) or along one line (a
//! book of wedges about one edge); along one line each triangle also
//! holds a contact with every other, and reads the line's stretches
//! against all of them, so memory grows with that square too. Elsewhere
//! the pairs are about linear in the triangles, and each class's ray is
//! a box query: an ordinary closed mesh reads at 11–13 µs a triangle in
//! a release build, about 1.7 times the read's cost before its filter
//! became `interval_transcendentals::DInterval`, and a book of 4,000
//! wedges on one edge still fails to allocate under a 14 GB cap.
//! `work/tesslane/the-boundary-read-is-quadratic-in-the-triangles-through-one-point-or-line.md`
//! has the measurements.

use core::cmp::Ordering;
use std::collections::HashMap;

use bvh::{Aabb, Bvh};
use geom_core::k_stats::QuerySite;

use super::arith::sign;
use super::pred::{
    Arm, Dir, HPoint, Half, Line, LinePt, P, across_dot, along_diff, apart_component, built,
    cmp_along, corner, cross_component, crossing2, facing, jump, line_side, normal_component,
    on_plane, orient, orient2, orient2_built, plane_side, turn, weighted,
};

const PAIRS: QuerySite = QuerySite::new(
    "bounds::pairs",
    "the triangles of a solid whose boxes meet a triangle's box",
);
const HOLDERS: QuerySite = QuerySite::new(
    "bounds::held_by",
    "the triangles of a solid whose boxes meet a built point's bounds",
);
const ALONG_AXIS: QuerySite = QuerySite::new(
    "bounds::count",
    "the triangles of a solid whose boxes an axis ray from a built point can reach",
);

/// A triangle's box, from the coordinates the file holds: exact, so it
/// encloses the triangle. A triangle with no area gets the empty box,
/// which meets nothing (`bvh::Aabb`'s convention), and is never asked.
fn box_of(t: &Tri, live: bool) -> Aabb {
    if !live {
        return Aabb {
            min_x: f64::INFINITY,
            min_y: f64::INFINITY,
            min_z: f64::INFINITY,
            max_x: f64::NEG_INFINITY,
            max_y: f64::NEG_INFINITY,
            max_z: f64::NEG_INFINITY,
        };
    }
    let lo = |i: usize| t.p.iter().map(|c| c[i]).fold(f64::INFINITY, f64::min);
    let hi = |i: usize| t.p.iter().map(|c| c[i]).fold(f64::NEG_INFINITY, f64::max);
    Aabb {
        min_x: lo(0),
        min_y: lo(1),
        min_z: lo(2),
        max_x: hi(0),
        max_y: hi(1),
        max_z: hi(2),
    }
}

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
    let has: Vec<bool> = tris.iter().map(has_area).collect();
    let live: Vec<usize> = (0..tris.len()).filter(|&i| has[i]).collect();
    let boxes: Vec<Aabb> = tris.iter().zip(&has).map(|(t, &l)| box_of(t, l)).collect();
    let bvh = Bvh::build(&boxes);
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
    /// A line across `T` ([`Across`]).
    Interior(Box<Across>),
}

/// A line across `T`, where its plane meets `plane`.
#[derive(Clone, Debug)]
struct Across {
    /// `T`'s stretch of the line.
    chord: [LinePt; 2],
    /// The other triangle's corners: the other plane.
    plane: [P; 3],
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
        for &a in self.live {
            let near = self.bvh.overlapping(PAIRS, &self.boxes[a]);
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
            None => Along::Interior(Box::new(Across {
                chord: c,
                plane: other.p,
            })),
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
        if !separated(k, &ta.p, &tb.p) && !separated(k, &tb.p, &ta.p) {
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
                    let same = |g: &Vec<usize>| {
                        let Along::Interior(ref first) = contacts[g[0]].along else {
                            return false;
                        };
                        at.chord
                            .iter()
                            .all(|x| sign!(on_plane(&first.plane, x)) == Ordering::Equal)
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
            let own = Stretch {
                line: Line::Meet(tp, at.plane),
                span: at.chord,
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
        let order = |x: &(Half, usize), y: &(Half, usize)| {
            turning_order(line, &reference, &Arm::Half(x.0), &Arm::Half(y.0))
        };
        arms[1..].sort_by(order);
        if arms[1..]
            .iter()
            .any(|x| order(x, &arms[0]) == Ordering::Equal)
            || arms
                .windows(2)
                .skip(1)
                .any(|w| order(&w[0], &w[1]) == Ordering::Equal)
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
        let mut through = tris.to_vec();
        through.sort_unstable();
        let (x0, x1) = (built(&ends[0]), built(&ends[1]));
        let y = (1..)
            .take(self.live.len() + 1)
            .map(|j| weighted(&[&x0, &x1], &[1, j]))
            .find(|y| {
                self.held_by(y, Holding::Closed)
                    .iter()
                    .all(|u| through.binary_search(u).is_ok())
            })
            .unwrap_or_else(|| unreachable!("finitely many points of a line are on others"));
        let arms: Vec<Arm> = about.arms.iter().map(|(h, _)| Arm::Half(*h)).collect();
        let reference = arms[0];
        let offset = rays()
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
                    .filter(|a| turning_order(line, &reference, a, &ray) == Ordering::Less)
                    .count();
                let count = self.count(&y, r, &through)?;
                let wedge = if after + 1 == arms.len() {
                    0
                } else {
                    about.before[after + 1]
                };
                Some(count - wedge)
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

    /// How many of [`rays`] to try from one point so that one passes. A
    /// plane through the origin holds at most two of the parabola's
    /// directions. A live triangle stops a ray by holding it (its plane's
    /// directions) or by meeting it at an edge (the plane through the
    /// point and that edge): four planes, eight rays, the triangle the
    /// read stands on among them. Each of `arms` half-planes' planes holds
    /// two more, and the three axes tried before the parabola may all be
    /// degenerate. That is at most `8 · live + 2 · arms + 3` degenerate
    /// rays, so `8 · live + 2 · arms + 4` suffice; the bound allows one
    /// more.
    fn ray_bound(&self, arms: usize) -> usize {
        8 * self.live.len() + 2 * arms + 5
    }

    /// The live triangles that hold `o`, in index order: on their plane
    /// and inside them, closed, or `Strict`ly inside. Candidates are the
    /// triangles whose boxes meet `o`'s exact bounds, so none that holds
    /// it is missed.
    fn held_by(&self, o: &HPoint, how: Holding) -> Vec<usize> {
        let b = o.bounds();
        let q = Aabb {
            min_x: b[0].0,
            min_y: b[1].0,
            min_z: b[2].0,
            max_x: b[0].1,
            max_y: b[1].1,
            max_z: b[2].1,
        };
        let mut near = self.bvh.overlapping(HOLDERS, &q);
        near.retain(|&w| holds(&self.tris[w].p, o, how));
        near
    }

    /// The winding just past `o` along `r`: the signed count of the
    /// triangles the ray crosses, those of `skip` (sorted; they hold `o`)
    /// aside. `None` where the ray meets a triangle's edge or runs in its
    /// plane. Along an axis only the triangles whose boxes the ray can
    /// reach from `o`'s bounds are read.
    fn count(&self, o: &HPoint, r: [i64; 3], skip: &[usize]) -> Option<i64> {
        let axis = match r {
            [1, 0, 0] => Some(0),
            [0, 1, 0] => Some(1),
            [0, 0, 1] => Some(2),
            _ => None,
        };
        let reach: Vec<usize> = match axis {
            Some(k) => {
                let b = o.bounds();
                let lo = |i: usize| b[i].0;
                let hi = |i: usize| if i == k { f64::INFINITY } else { b[i].1 };
                self.bvh.overlapping(
                    ALONG_AXIS,
                    &Aabb {
                        min_x: lo(0),
                        min_y: lo(1),
                        min_z: lo(2),
                        max_x: hi(0),
                        max_y: hi(1),
                        max_z: hi(2),
                    },
                )
            }
            None => self.live.to_vec(),
        };
        let r = Dir::Ints(r);
        let mut count = 0;
        for w in reach {
            if skip.binary_search(&w).is_ok() {
                continue;
            }
            let p = &self.tris[w].p;
            let g = sign!(facing(p, &r));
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
            let sides = EDGES.map(|(i, j)| sign!(line_side(o, &r, &p[i], &p[j])));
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
    /// that lies on no other, it must be 0. The point is kept off every
    /// other triangle because where others meet `t` at a point (a
    /// tetrahedron's apex on its face), the wedges about that point need
    /// not border `t`, and a ray from it may leave into one that winds
    /// otherwise.
    fn classes(&mut self) -> Result<(), Found> {
        let mut seen = vec![false; self.tris.len()];
        for &t in self.live {
            let root = self.find(t);
            if std::mem::replace(&mut seen[root], true) {
                continue;
            }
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
                .find(|o| self.held_by(o, Holding::Closed) == [t])
                .unwrap_or_else(|| {
                    unreachable!("finitely many points of a triangle are on others")
                });
            let front = rays()
                .take(self.ray_bound(0))
                .find_map(|r| {
                    let side = sign!(facing(&p, &Dir::Ints(r)));
                    if side == Ordering::Equal {
                        return None;
                    }
                    let count = self.count(&o, r, &[t])?;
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
        let mut candidates: Vec<HPoint> = Vec::new();
        candidates.extend(ta.p.iter().filter(|p| inside(k, &tb.p, p)).map(corner));
        candidates.extend(tb.p.iter().filter(|p| inside(k, &ta.p, p)).map(corner));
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
        // The point is wanted strictly inside every triangle that holds
        // it, and each of those in the plane: then only they meet it, and
        // the winding steps across them alone.
        let (o, stack) = (0_i64..)
            .take(2 * self.live.len() + 1)
            .find_map(|j| {
                let o = weighted(&three, &[1 + j.pow(2), 1 + j, 1]);
                let held = self.held_by(&o, Holding::Closed);
                let flat = held.iter().all(|&w| {
                    let p = &self.tris[w].p;
                    p.iter().all(|c| sign!(orient(&ta.p, c)) == Ordering::Equal)
                        && holds(p, &o, Holding::Strict)
                });
                flat.then_some((o, held))
            })
            .unwrap_or_else(|| unreachable!("finitely many points of an overlap are on others"));
        let (count, other, toward) = rays()
            .take(self.ray_bound(0))
            .find_map(|r| {
                let toward = sign!(facing(&ta.p, &Dir::Ints(r)));
                if toward == Ordering::Equal {
                    return None;
                }
                let count = self.count(&o, r, &stack)?;
                let jumps: i64 = stack
                    .iter()
                    .map(|&w| {
                        if sign!(facing(&self.tris[w].p, &Dir::Ints(r))) == Ordering::Greater {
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

/// How a triangle holds a point: anywhere on it, edges included, or
/// strictly inside.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Holding {
    Closed,
    Strict,
}

/// Whether the triangle `p` holds `o`: on its plane, and on its inner
/// side of each edge (or on it, where `Closed`).
fn holds(p: &[P; 3], o: &HPoint, how: Holding) -> bool {
    sign!(plane_side(p, o)) == Ordering::Equal
        && EDGES.iter().all(|&(i, j)| {
            let s = sign!(line_side(o, &Dir::Normal(*p), &p[i], &p[j]));
            match how {
                Holding::Closed => s != Ordering::Less,
                Holding::Strict => s == Ordering::Greater,
            }
        })
}

/// Whether `c` lies in the closed triangle `t`, both in one plane seen
/// along axis `k`.
fn inside(k: usize, t: &[P; 3], c: &P) -> bool {
    let w = sign!(orient2(k, &t[0], &t[1], &t[2]));
    EDGES
        .iter()
        .all(|&(i, j)| sign!(orient2(k, &t[i], &t[j], c)) != w.reverse())
}

/// Whether an edge line of `x` leaves all of `y` on its outer side or on
/// it, both in one plane seen along axis `k`: then their interiors are
/// apart (two convex polygons whose interiors are apart are parted by an
/// edge line of one of them).
fn separated(k: usize, x: &[P; 3], y: &[P; 3]) -> bool {
    let w = sign!(orient2(k, &x[0], &x[1], &x[2]));
    EDGES
        .iter()
        .any(|&(i, j)| y.iter().all(|r| sign!(orient2(k, &x[i], &x[j], r)) != w))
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

/// **Turning order about a line**, from `reference`: `x` before `y`
/// where it is reached first turning counterclockwise about the line's
/// direction. The reference itself comes first, then the half turn after
/// it, then the arm straight opposite, then the half turn back.
fn turning_order(line: &Line, reference: &Arm, x: &Arm, y: &Arm) -> Ordering {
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
    class(x)
        .cmp(&class(y))
        .then_with(|| sign!(turn(line, x, y)).reverse())
}

/// Ray directions: the three axes, then `(1, s, s²)` for `s = 1, −1, 2,
/// −2, …`. A plane through the origin holds at most two of the parabola's
/// directions, a line at most one.
fn rays() -> impl Iterator<Item = [i64; 3]> {
    [[1, 0, 0], [0, 1, 0], [0, 0, 1]]
        .into_iter()
        .chain((1_i64..).map(|n| {
            let s = if n % 2 == 1 { (n + 1) / 2 } else { -(n / 2) };
            [1, s, s.pow(2)]
        }))
}

/// Three of `points` not on one line, seen along axis `k`.
fn three_apart(k: usize, points: &[HPoint]) -> Option<[&HPoint; 3]> {
    let a = points.first()?;
    let b = points[1..]
        .iter()
        .find(|b| (0..3).any(|i| sign!(apart_component(a, b, i)) != Ordering::Equal))?;
    let c = points
        .iter()
        .find(|c| sign!(orient2_built(k, a, b, c)) != Ordering::Equal)?;
    Some([a, b, c])
}
