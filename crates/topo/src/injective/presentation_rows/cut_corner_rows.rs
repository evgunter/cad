//! **A plane's corner cut into two pieces** ([`present_cut`]), at a vertex
//! the pair shares alone ([`present_cut_corner`]) and at the end of the one
//! line it shares ([`on_an_edge`], [`present_cut_on_an_edge`]): two plane
//! faces that meet at vertex 1, the origin, or along the line to it, and
//! nowhere else near it, though a rim of each runs on through it or turns
//! past a straight angle. Every certificate here is also held to
//! [`Pair::common`], the points the two stored faces share, read in closed
//! form off the planes' common line and the arcs and nothing of the
//! question's: none but the shared line's where neither face is moved, and
//! else none outside what [`Pair::held_to_the_grant`] states, or
//! [`on_an_edge::held_to_the_grant`].

use core::f64::consts::{FRAC_PI_2, PI, SQRT_2};

use super::*;

pub(super) type V = [f64; 3];

const X: V = [1.0, 0.0, 0.0];

fn dot(a: V, b: V) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn along(p: V, d: V, t: f64) -> V {
    core::array::from_fn(|k| t.mul_add(d[k], p[k]))
}

/// An edge at the vertex: its heading in the face's chart, and its bend
/// counter-clockwise there, per metre (a line at zero).
pub(super) type Arm = (f64, f64);

/// The face of the plane of `u` and `w`, counter-clockwise from the arm
/// `out`, which its loop leaves the vertex on, round to `into`, which it
/// arrives on. Its vertex is listed at the origin; the face is moved by
/// `shift`, and the arm `into` ends `apart` from there in the chart.
#[derive(Clone, Copy, Debug)]
pub(super) struct Face {
    pub(super) u: V,
    pub(super) w: V,
    pub(super) out: Arm,
    pub(super) into: Arm,
    pub(super) shift: V,
    pub(super) apart: [f64; 2],
}

impl Face {
    /// The face beside a rim running straight through the vertex along
    /// `±t`, on the side `toward`: at the distance `s` along `t` the rim
    /// has bent `ahead·s²/2` along `+x`, and `behind·s²/2` along `−t`.
    fn beside(t: V, toward: f64, (ahead, behind): (f64, f64)) -> Self {
        Self {
            u: t,
            w: X.map(|c| toward * c),
            out: (0.0, toward * ahead),
            into: (PI, -toward * behind),
            shift: [0.0; 3],
            apart: [0.0; 2],
        }
    }

    fn moved(self, h: f64) -> Self {
        Self {
            shift: X.map(|c| h * c),
            ..self
        }
    }

    /// The heading `a` of the chart in space, and its left.
    fn heading(&self, a: f64) -> (V, V) {
        let (s, c) = a.sin_cos();
        let mix = |x: f64, y: f64| core::array::from_fn(|k| x.mul_add(self.u[k], y * self.w[k]));
        (mix(c, s), mix(-s, c))
    }

    /// Where the arms `out` and `into` end near the vertex.
    fn ends(&self) -> [V; 2] {
        let into = along(
            along(self.shift, self.u, self.apart[0]),
            self.w,
            self.apart[1],
        );
        [self.shift, into]
    }

    /// The heading midway through the face's sector, and its left.
    fn middle(&self) -> (V, V) {
        self.heading(0.5 * (self.out.0 + self.into.0))
    }

    /// **Whether the face holds `p`**, a point of its plane nearer the
    /// vertex than its arms reach: between an arm and the middle ray from
    /// that arm's end, or between the two middle rays. A circle's point at
    /// the distance `r` from a point of it is `asin(κr/2)` off the tangent
    /// there.
    fn holds(&self, p: V) -> bool {
        let middle = 0.5 * (self.out.0 + self.into.0);
        let turn = |a: f64| a.rem_euclid(2.0 * PI);
        let [out, into] = self.ends().map(|c| along(p, c, -1.0));
        let from = |q: V, (a, k): Arm, sense: f64| {
            let (x, y) = (dot(q, self.u), dot(q, self.w));
            let at = a + (0.5 * k * x.hypot(y)).asin();
            turn(sense * (y.atan2(x) - at)) <= turn(sense * (middle - at))
        };
        let (ray, left) = self.middle();
        from(out, self.out, 1.0)
            || from(into, self.into, -1.0)
            || (dot(out, ray) > 0.0
                && dot(into, ray) > 0.0
                && dot(out, left) >= 0.0
                && dot(into, left) <= 0.0)
    }

    /// Where the line `q + t·d` of the face's plane crosses an arm's
    /// circle, a middle ray's line, or the line square to it at its start.
    fn crossings(&self, q: V, d: V) -> Vec<f64> {
        let (ray, across) = self.middle();
        let mut found = Vec::new();
        for (c, (a, k)) in self.ends().into_iter().zip([self.out, self.into]) {
            let (q, (_, left)) = (along(q, c, -1.0), self.heading(a));
            found.extend([across, ray].map(|w| -dot(q, w) / dot(d, w)));
            // `k|x|² = 2x·left` for `x` from the arm's end.
            let b = k * dot(q, d) - dot(d, left);
            let c = k.mul_add(dot(q, q), -2.0 * dot(q, left));
            let s = -(b + b.mul_add(b, -k * c).max(0.0).sqrt().copysign(b));
            found.extend([s / k, c / s]);
        }
        found
    }

    fn normal(&self) -> V {
        let ([a, b, c], [d, e, f]) = (self.u, self.w);
        [b * f - c * e, c * d - a * f, a * e - b * d]
    }

    /// A corner about `+x` whose arms end `half` either side of the vertex,
    /// across it.
    fn apart_by(self, half: f64) -> Self {
        Self {
            shift: [0.0, -half, 0.0],
            apart: [0.0, 2.0 * half],
            ..self
        }
    }

    /// The face slid by `slide` in its chart and lifted by `lift` off its
    /// plane.
    pub(super) fn posed(self, slide: [f64; 2], lift: f64) -> Self {
        let slid = along(along(self.shift, self.u, slide[0]), self.w, slide[1]);
        Self {
            shift: along(slid, self.normal(), lift),
            ..self
        }
    }

    pub(super) fn built(&self, keys: (u64, u64)) -> (Surface<Interval>, Boundary) {
        let v3 = |[x, y, z]: V| Vec3::new(iv0(x), iv0(y), iv0(z));
        let point = |p: V| origin() + v3(p);
        let [out, into] = self.ends();
        let rim = |key: u64, end: V, (a, k): Arm, plus: bool| {
            let (t, left) = self.heading(a);
            let arc = if k == 0.0 {
                chord_segment(point(end), point(along(end, t, 0.5)))
            } else {
                let toward = v3(left.map(|c| -c * k.signum()));
                let circle = Curve3::circle(
                    point(along(end, left, k.recip())),
                    toward.cross(v3(t)),
                    geom_core::Size::fixture(iv0(k.recip().abs())),
                    toward,
                );
                (circle, (iv0(0.0), iv0(0.5 * k.abs())))
            };
            // A line along the chart's own axis is told to be, as a body's is:
            // the corner it ends at is then read with the arc as one run.
            let iso = (k == 0.0 && a.sin().abs() < 1e-12).then(|| Iso {
                held: Axis::V,
                at: iv0(dot(along(end, self.shift, -1.0), self.w)),
                full: false,
            });
            Rim {
                stated: None,
                key: edge(key),
                arc: Some(run_edge(arc)),
                ends: [vertex(1), vertex(key + 100)],
                uses: vec![Use {
                    plus,
                    image: None,
                    iso,
                    curve: None,
                }],
                ..Rim::bare()
            }
        };
        let edges = vec![
            rim(keys.0, into, self.into, false),
            rim(keys.1, out, self.out, true),
        ];
        let far = |r: &Rim| {
            let (c, (_, t)) = r.over().unwrap();
            c.eval(*t)
        };
        // A vertex of the face off both arms: its run from a rim that runs
        // straight on is read off its vertices.
        let vertices = BTreeMap::from([
            (vertex(1), origin()),
            (vertex(keys.0 + 100), far(&edges[0])),
            (vertex(keys.1 + 100), far(&edges[1])),
            (
                vertex(keys.0 + 200),
                point(along(self.shift, self.middle().0, 0.5)),
            ),
        ]);
        (
            Surface::Plane {
                frame: geom::Frame::new(point(self.shift), v3(self.normal()), v3(self.u)),
            },
            Boundary {
                sense: geom_brep::FaceSense::ALONG,
                edges,
                vertices,
                ..Boundary::default()
            }
            .with_tier_3_read(),
        )
    }
}

/// Two faces, and the half width of the cells about the vertex they share
/// alone that they are asked in.
pub(super) struct Pair<'a> {
    pub(super) f: &'a Face,
    pub(super) g: &'a Face,
    pub(super) half: f64,
}

/// A run of the planes' common line that both faces hold.
#[derive(Clone, Copy, Debug)]
pub(super) struct Run {
    from: V,
    to: V,
}

impl Pair<'_> {
    /// `read` of the pair's cells.
    fn asked<R>(&self, read: impl FnOnce(&Piece<'_>, &Piece<'_>, &Near) -> R) -> R {
        let (f, g) = (self.f.built((10, 11)), self.g.built((20, 21)));
        let local = both_rims_and_vertex_1();
        let about = (-self.half, self.half);
        let near = Near {
            edges: Vec::new(),
            vertices: vec![vertex(1)],
        };
        read(
            &cell_keyed(1, &f, &local, about, about),
            &cell_keyed(2, &g, &local, about, about),
            &near,
        )
    }

    /// What the cells are told, first face first and second face first.
    fn told(&self) -> [Outcome; 2] {
        let none = FacePoses::default();
        self.asked(|x, y, near| {
            [(x, y), (y, x)].map(|(x, y)| departure(x, y, near, band(), true, (&none, &none)))
        })
    }

    /// **The runs both faces hold**, within `half` of the vertex: the
    /// planes' common line cut where it crosses an arm or a middle ray, each
    /// stretch held as its middle is. A run a rounding long is none.
    pub(super) fn common(&self) -> Vec<Run> {
        let (f, g) = (self.f, self.g);
        let (n, m) = (f.normal(), g.normal());
        let ([a, b, c], [d, e, h]) = (n, m);
        let line = [b * h - c * e, c * d - a * h, a * e - b * d];
        let sine2 = dot(line, line);
        let line = line.map(|x| x / sine2.sqrt());
        // The line's point nearest the vertex, by how far each plane stands
        // off it.
        let (p, q, cosine) = (dot(f.shift, n), dot(g.shift, m), dot(n, m));
        let near = along(
            n.map(|x| x * (p - q * cosine) / sine2),
            m,
            (q - p * cosine) / sine2,
        );
        let mut cuts = vec![-self.half, self.half];
        for face in [f, g] {
            cuts.extend(
                face.crossings(near, line)
                    .into_iter()
                    .filter(|t| t.abs() < self.half),
            );
        }
        cuts.sort_by(f64::total_cmp);
        cuts.windows(2)
            .filter(|w| {
                let middle = along(near, line, 0.5 * (w[0] + w[1]));
                w[1] - w[0] > 1e-15 && f.holds(middle) && g.holds(middle)
            })
            .map(|w| Run {
                from: along(near, line, w[0]),
                to: along(near, line, w[1]),
            })
            .collect()
    }

    /// **Holds every common point of a certified pair to what a separator
    /// grants** (the module docs, "A corner at a listed vertex"): under each
    /// separator that parts the two pieces the point is in, it is no deeper
    /// than ε off it, and no farther than ε over the piece's lesser
    /// departure sine from the corner of the piece on whose wrong side it
    /// is. A point in no piece is in the triangle between a corner's two
    /// ends and the corner moved ([`present_cut_corner`]), so no farther
    /// from the vertex than a slide and a lift of ε each. How far the
    /// farthest is from the vertex, over ε.
    pub(super) fn held_to_the_grant(&self) -> f64 {
        let common = self.common();
        if common.is_empty() {
            return 0.0;
        }
        self.asked(|x, y, near| held(self, &common, x, y, near))
    }
}

/// [`Pair::held_to_the_grant`] of the points `common` to two faces, held to
/// the pieces their cells `x` and `y` are presented in.
pub(super) fn held(
    told: &dyn core::fmt::Debug,
    common: &[Run],
    x: &Piece<'_>,
    y: &Piece<'_>,
    near: &Near,
) -> f64 {
    let eps = Tol::witness().eps();
    let none = FacePoses::default();
    let poses = Poses::of(&none);
    let whole = [x, y].map(|p| present(p, &[], &near.vertices, band(), &poses));
    let cut = [x, y].map(|p| present_cut_corner(p, vertex(1), band()));
    let pieces = |k: usize| match (&cut[k], &whole[k]) {
        (Ok(p), _) | (Err(_), Ok(p)) => p.pieces(),
        (Err(_), Err(_)) => Vec::new(),
    };
    let (px, py) = (pieces(0), pieces(1));
    let mut farthest = 0.0_f64;
    for p in common.iter().flat_map(|r| [r.from, r.to]) {
        let mut read = 0;
        // Under one face's own plane, which holds its every point.
        for (sep, others) in [(x, &py), (y, &px)] {
            let psi = Psi::Carrier(implicit_of(sep, band()).unwrap());
            let signed = |q: &Presented<'_>| sign_on(&psi, None, q, None, band());
            if let Some(reads) = each_piece(others, signed) {
                for (q, got) in others.iter().zip(reads) {
                    if in_cone(q, p) {
                        read += 1;
                        granted(&psi, q, got, 0.0, p, told);
                    }
                }
            }
        }
        for (qx, qy) in px
            .iter()
            .flat_map(|qx| py.iter().map(move |qy| (*qx, *qy)))
            .filter(|(qx, qy)| in_cone(qx, p) && in_cone(qy, p))
        {
            read += parting_grants((x, y), near, (qx, qy), p, told);
        }
        assert!(
            read > 0 || dot(p, p).sqrt() <= 1.000_001 * SQRT_2 * eps,
            "a common point no separator reads: {told:?}"
        );
        farthest = farthest.max(dot(p, p).sqrt() / eps);
    }
    farthest
}

/// A point as the engine's vector.
fn v3(p: V) -> Vec3<Interval> {
    Vec3::new(at(p[0]), at(p[1]), at(p[2]))
}

/// Whether a plane's quadrant holds the point `p` in its cone, to a
/// rounding.
fn in_cone(q: &Presented<'_>, p: V) -> bool {
    let (Surface::Plane { frame }, Map::Affine { o, a, b }) = (q.surface, q.map) else {
        panic!("a plane's quadrant");
    };
    let off = origin() + v3(p) - frame.origin();
    let d = [off.dot(frame.u_ref()) - o[0], off.dot(frame.v_ref()) - o[1]];
    let cross = |x: [Interval; 2], y: [Interval; 2]| mid(x[0] * y[1] - x[1] * y[0]);
    let slack = 1e-9 * dot(p, p).sqrt() + 1e-15;
    cross(d, b) / cross(a, b) > -slack && cross(a, d) / cross(a, b) > -slack
}

/// Holds the common point `p`, at the depth `past` on the wrong side of the
/// separator `psi` the piece `q` was `read` under, to what `q`'s corner lets it
/// be: no deeper than ε, and where it is on the wrong side, no farther from
/// the corner than ε over the lesser departure sine.
fn granted(
    psi: &Psi,
    q: &Presented<'_>,
    read: Departs,
    past: f64,
    p: V,
    what: &dyn core::fmt::Debug,
) {
    let eps = Tol::witness().eps();
    assert!(
        matches!(read, Departs::At(_)),
        "a corner on the separator: {what:?}"
    );
    // The sine each side leaves the separator at, read here: the certificate
    // keeps its sign alone.
    let sine = |s: Side| {
        let rate = rate_on(psi, q, s.axis(), q.x, q.y);
        (rate / (psi.gradient_norm() * q.leaving(s).norm())).abs()
    };
    let sine = match &q.zero {
        Zero::Point(s, t, _) => sine(*s).min(sine(*t)),
        Zero::Side(s, _) | Zero::Past(s, _) | Zero::Through(s, ..) => sine(*s),
        other => panic!("a quadrant's zero, not {other:?}: {what:?}"),
    };
    let reach = mid((origin() + v3(p) - q.corner(Side::XLo, Side::YLo)).norm());
    assert!(past <= 1.000_001 * eps, "{past:e} deep: {what:?}");
    assert!(
        past < 0.0 || reach <= 1.000_001 * eps / sine.lo(),
        "{reach:e} from the corner, at the sine {sine:?}: {what:?}"
    );
}

/// [`granted`] of the common point `p` of two pieces under each plane that
/// parts them, `near` what they share: how many do.
fn parting_grants(
    (x, y): (&Piece<'_>, &Piece<'_>),
    near: &Near,
    (qx, qy): (&Presented<'_>, &Presented<'_>),
    p: V,
    what: &dyn core::fmt::Debug,
) -> usize {
    planes_through(x, y, near, qx, qy)
        .into_iter()
        .filter(|sep| {
            read_apart(
                qx,
                qy,
                &[EdgeEnds::none(), EdgeEnds::none()],
                sep.clone(),
                band(),
            )
            .is_some_and(OneSpread::parts)
        })
        .map(|(psi, on)| {
            let at_p = mid(psi.value(origin() + v3(p)).unwrap() / psi.gradient_norm());
            for (q, other) in [(qx, qy), (qy, qx)] {
                let got = sign_on(&psi, Some(&on), q, Some(other), band()).unwrap();
                let past = if got.side() == Sign::Positive {
                    -at_p
                } else {
                    at_p
                };
                granted(&psi, q, got, past, p, what);
            }
        })
        .count()
}

impl core::fmt::Debug for Pair<'_> {
    fn fmt(&self, to: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self { f, g, half: _ } = self;
        write!(to, "{f:?} {g:?} sharing {:?}", self.common())
    }
}

/// Whether the pair is certified in cells `±half`, alike either way, a
/// certificate held to [`Pair::held_to_the_grant`].
fn certified_in(f: &Face, g: &Face, half: f64) -> bool {
    let pair = Pair { f, g, half };
    let [a, b] = pair
        .told()
        .map(|got| matches!(got, Outcome::Certified { .. }));
    assert_eq!(a, b, "either face first");
    if a {
        pair.held_to_the_grant();
    }
    a
}

/// Whether the two faces share a run of points, in the cells
/// [`certified`] asks.
fn meet(f: &Face, g: &Face) -> bool {
    !Pair { f, g, half: 0.01 }.common().is_empty()
}

/// [`certified_in`] a 2 cm cell, of two faces neither of them moved: a
/// certificate leaves no common point at all.
fn certified(f: &Face, g: &Face) -> bool {
    let got = certified_in(f, g, 0.01);
    assert!(
        !(got && meet(f, g)),
        "certified, and the faces meet: {f:?} {g:?}"
    );
    got
}

/// The four poses of ordinary bodies whose rims both run on through the
/// vertex: `F` toward `+x`, `G` toward `−x`, on planes 7.77°, 36.87°, 90°
/// and 26.57° apart, a rim of each pose bending across `x = 0`.
fn poses() -> [(&'static str, Face, Face); 4] {
    let r = |c: f64, s: f64| {
        let l = c.hypot(s);
        [0.0, c / l, s / l]
    };
    let pose = |f: V, a: (f64, f64), g: V, b: (f64, f64)| {
        (Face::beside(f, 1.0, a), Face::beside(g, -1.0, b))
    };
    let (f1, g1) = pose(r(5.0, 2.0), (0.862, 0.138), r(4.0, 1.0), (0.059, 0.941));
    let (f2, g2) = pose(r(2.0, 1.0), (0.2, 0.8), r(1.0, 2.0), (0.2, 0.2));
    let (f3, g3) = pose(r(1.0, 0.0), (0.0, -1.0), r(0.0, 1.0), (-1.0, -1.0));
    let (f4, g4) = pose(r(1.0, 0.0), (0.0, -1.0), r(2.0, 1.0), (-0.2, -0.2));
    [
        ("a trace between two edges", f1, g1),
        ("a steep foot off a node", f2, g2),
        ("a rod's foot on a plate", f3, g3),
        ("a square mouth and a foot", f4, g4),
    ]
}

/// **Two faces whose rims both run on through a vertex they share alone
/// are parted there**, whichever way a rim bends across the plane that
/// holds both tangents. Red if a corner not under a straight angle is
/// read whole: that plane is then the only one, and a rim crosses it.
#[test]
fn rims_running_on_through_a_vertex_shared_alone_are_parted() {
    for (what, f, g) in poses() {
        assert!(certified(&f, &g), "{what}");
    }
}

/// **A cell too wide to cut a corner in splits**: over half a metre, the
/// first pose's rims bend out of their quadrants, though each face is read
/// there as a run through the vertex, which no smaller cell parts from
/// another run. Red if such a pair is refused at once.
#[test]
fn a_cell_too_wide_to_cut_a_corner_splits() {
    let [(_, f, g), ..] = poses();
    for got in (Pair {
        f: &f,
        g: &g,
        half: 0.25,
    })
    .told()
    {
        assert!(matches!(got, Outcome::Split { .. }), "{got:?}");
    }
}

/// **The same faces on one side of the vertex cross, and are not
/// parted**: `G` turned onto `F`'s side of the common line, or `F` onto
/// `G`'s, so the two share the line from the vertex on. The control the
/// poses above are certified beside: the line is on both faces' cuts, in
/// both pieces of each.
#[test]
fn rims_running_on_through_a_vertex_on_one_side_of_it_are_not_parted() {
    for (what, f, g) in poses() {
        let turned = |f: &Face| Face {
            w: f.w.map(|c| -c),
            ..*f
        };
        assert!(meet(&f, &turned(&g)), "{what}: a crossing");
        assert!(!certified(&f, &turned(&g)), "{what}: G on F's side");
        assert!(!certified(&turned(&f), &g), "{what}: F on G's side");
    }
}

/// **A corner's slide along its face off the vertex is held within ε.** `G`
/// moved by `h` along the planes' common line onto `F`, the vertex still
/// listed: the move is a slide, and the two overlap along the line by `h`.
/// At `0.5ε` that is the shared vertex's own error, and the pair is parted;
/// from `1.2ε` on it is not. Red if the corner is read by its part across
/// the separator alone, which for the 7.77° pose is a fifteenth of `h`.
#[test]
fn a_corner_moved_past_eps_off_its_vertex_is_not_parted() {
    let eps = Tol::witness().eps();
    for (what, f, g) in poses() {
        assert!(certified_in(&f, &g.moved(0.5 * eps), 0.01), "{what}: 0.5ε");
        for h in [1.2 * eps, 2.0 * eps, 1e-3] {
            assert!(!certified_in(&f, &g.moved(h), 0.01), "{what}: {h:e}");
            assert!(!certified_in(&f.moved(-h), &g, 0.01), "{what}: F by {h:e}");
        }
    }
}

/// **What is granted: the slide and the offset off the face, each within
/// ε**, as tier 3 decides them. On the 90° pose, `G` slid `0.9ε` and lifted
/// `0.6ε` off its plane stands `1.08ε` from the vertex and is parted, its
/// part across each separator within ε too; slid `1.2ε` and not lifted, it
/// is not. The most the two leave is about `1.41ε`.
#[test]
fn a_corner_slid_and_lifted_each_within_eps_is_parted() {
    let eps = Tol::witness().eps();
    let [_, _, (_, f, g), _] = poses();
    let at = |slide: f64, lift: f64| {
        let n = g.normal();
        let shift = core::array::from_fn(|k| eps * slide.mul_add(X[k], lift * n[k]));
        certified_in(&f, &Face { shift, ..g }, 0.01)
    };
    assert!(at(0.9, 0.6) && at(0.9, -0.6), "1.08ε from the vertex");
    assert!(!at(1.2, 0.0), "a slide of 1.2ε");
}

/// **Tier 3 passes no body with an edge's end that far off its vertex**, so
/// the question is never asked of one: a cube with a corner stored `h`
/// along its edge on `x`, off the point that edge ends at. Valid at `0.6ε`;
/// at `1.2ε` refused, naming that edge, which the slide leaves on its own
/// line. Red if an end is read by its distance off the edge's line.
#[test]
fn an_edges_end_past_eps_off_its_vertex_is_no_valid_body() {
    let tol = Tol::witness();
    let unit = (0.0, 1.0);
    let cube = crate::test_support_fixtures::brick::<f64>(unit, unit, unit, tol);
    let at = |v: VertexKey| {
        let (_, p) = cube.vertex_points().find(|&(w, _)| w == v).unwrap();
        [p.x, p.y, p.z]
    };
    let on_x = |&e: &EdgeKey| {
        let (a, b) = crate::query::edge_ends(&cube, e);
        [a, b].iter().all(|&v| at(v)[1..] == [0.0, 0.0])
    };
    let edge = cube.edges().map(|(e, _)| e).find(on_x).unwrap();
    let corner = cube.vertices.keys().find(|&v| at(v) == [0.0; 3]).unwrap();
    let moved = |h: f64| {
        let mut body = cube.clone();
        let key = body.vertices[corner].point;
        body.points[key].x += h;
        crate::geometric(&body, tol).map(|_| ())
    };
    let eps = tol.eps();
    assert!(moved(0.6 * eps).is_ok(), "0.6ε");
    let found = moved(1.2 * eps).expect_err("1.2ε");
    assert!(
        found
            .iter()
            .any(|f| format!("{f:?}").contains(&format!("{edge:?}"))),
        "the edge along the slide: {edge:?} in {found:?}"
    );
}

/// **A reflex corner of two arcs is parted from a face leaving into the
/// sector it leaves open, and from none that runs into it.** The corner
/// is the floor less the 80° sector about `−x`; the partner a wall
/// standing on a chord of that sector. Red if the corner is read by one
/// quadrant, or its two pieces leave out part of it.
#[test]
fn a_reflex_corner_of_two_arcs_is_parted_from_a_face_in_the_open_sector() {
    let (y, z) = ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    let open = 40.0_f64.to_radians();
    for bend in [-0.8, 0.0, 0.8] {
        let floor = Face {
            u: X,
            w: y,
            out: (PI + open, bend),
            into: (3.0 * PI - open, 0.5),
            shift: [0.0; 3],
            apart: [0.0; 2],
        };
        let wall = |heading: f64| {
            let (s, c) = heading.to_radians().sin_cos();
            // Upright on the heading, its lower rim 10° under the floor.
            Face {
                u: [c, s, 0.0],
                w: z,
                out: (-10.0_f64.to_radians(), 0.3),
                into: (FRAC_PI_2, -0.3),
                shift: [0.0; 3],
                apart: [0.0; 2],
            }
        };
        for heading in [150.0, 180.0, 205.0] {
            assert!(certified(&floor, &wall(heading)), "{bend}: {heading}°");
        }
        for heading in [0.0, 60.0, 135.0, 225.0, 300.0] {
            assert!(meet(&floor, &wall(heading)), "{bend}: {heading}° crosses");
            assert!(!certified(&floor, &wall(heading)), "{bend}: {heading}°");
        }
    }
}

/// **The planes' angle closes on a sign, not on a length**: the 90° pose
/// turned until its planes are `angle` apart is parted while its signs
/// are decided past the band, and is not at `1e-9` rad, nor in one plane.
#[test]
fn rims_through_a_vertex_on_planes_closing_together_stop_parting() {
    let at = |angle: f64| {
        let (s, c) = angle.sin_cos();
        let f = Face::beside([0.0, 1.0, 0.0], 1.0, (0.2, 0.8));
        let g = Face::beside([0.0, c, s], -1.0, (0.2, 0.2));
        certified_in(&f, &g, 0.01)
    };
    assert!(at(1e-3), "a milliradian");
    assert!(!at(1e-9), "a nanoradian");
    assert!(!at(0.0), "one plane");
}

/// Draws from `lo..hi`, off a fixed seed.
pub(super) struct Drawn(pub(super) u64);

impl Drawn {
    pub(super) fn of(&mut self, lo: f64, hi: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        #[allow(clippy::cast_precision_loss)]
        let t = (self.0 >> 11) as f64 / (1_u64 << 53) as f64;
        (hi - lo).mul_add(t, lo)
    }

    /// A face on the plane of `u` and `w`, its two headings 0.2 to 6.1 rad
    /// apart.
    fn face(&mut self, (u, w): (V, V)) -> Face {
        let start = self.of(0.0, 2.0 * PI);
        Face {
            u,
            w,
            out: (start, self.of(-1.0, 1.0)),
            into: (start + self.of(0.2, 6.1), self.of(-1.0, 1.0)),
            shift: [0.0; 3],
            apart: [0.0; 2],
        }
    }

    /// Two unit directions square to a drawn one.
    pub(super) fn plane(&mut self) -> (V, V) {
        let (a, b) = (self.of(-PI, PI), self.of(-1.4, 1.4));
        let ((sa, ca), (sb, cb)) = (a.sin_cos(), b.sin_cos());
        ([-sa, ca, 0.0], [-ca * sb, -sa * sb, cb])
    }

    /// A slide no longer than `most`.
    pub(super) fn slide(&mut self, most: f64) -> [f64; 2] {
        let (s, c) = self.of(-PI, PI).sin_cos();
        let r = self.of(0.0, most);
        [r * c, r * s]
    }
}

/// **No certificate over drawn faces holds a common point**: each face's
/// plane, headings and bends drawn at random, neither moved, the pair asked
/// at a vertex shared alone. The count keeps the row from passing on
/// nothing.
#[test]
fn no_drawn_pair_certified_at_a_vertex_alone_meets_off_it() {
    let mut draw = Drawn(3_u64.wrapping_mul(0x9e37_79b9_7f4a_7c15));
    let mut wide = 0;
    let (mut apart, mut parted) = (0, 0);
    for _ in 0..60 {
        let mut face = || {
            let plane = draw.plane();
            draw.face(plane)
        };
        let (f, g) = (face(), face());
        let clear = !meet(&f, &g);
        let got = certified(&f, &g);
        apart += usize::from(clear);
        parted += usize::from(got);
        wide += usize::from(got && f.into.0 - f.out.0 > PI);
    }
    assert!(
        parted * 10 >= apart * 7 && wide >= 5,
        "{parted} parted of {apart} apart, {wide} past a straight angle"
    );
}

/// **Two moved faces meet only inside what their separators grant**: drawn
/// pairs, each face slid and lifted by up to 1.3ε and one arm's end up to
/// 0.5ε from the other's, half of the pairs on planes 0.1 mrad to 0.1 rad
/// apart. The counts keep it from passing on pairs that meet nowhere, or on
/// none that meets far off.
#[test]
fn drawn_faces_moved_within_eps_meet_only_inside_the_grant() {
    let eps = Tol::witness().eps();
    let mut draw = Drawn(0x2545_f491_4f6c_dd1d);
    let (mut sharing, mut far) = (0, 0);
    for k in 0..150 {
        let (u, w) = draw.plane();
        let other = if k % 2 == 0 {
            draw.plane()
        } else {
            let (s, c) = 10.0_f64.powf(draw.of(-4.0, -1.0)).sin_cos();
            let n = Face::beside(u, 1.0, (0.0, 0.0));
            let n = Face { w, ..n }.normal();
            (u, core::array::from_fn(|i| c.mul_add(w[i], s * n[i])))
        };
        let mut face = |plane| {
            let (slide, lift) = (draw.slide(1.3 * eps), draw.of(-1.3, 1.3) * eps);
            let face = draw.face(plane).posed(slide, lift);
            let apart = draw.slide(1.2 * eps);
            // A corner under a straight angle is one quadrant about one
            // arm's end, and main's.
            let cut = face.into.0 - face.out.0 > PI;
            Face {
                apart: if cut { apart } else { [0.0; 2] },
                ..face
            }
        };
        let (f, g) = (face((u, w)), face(other));
        let pair = Pair {
            f: &f,
            g: &g,
            half: 0.01,
        };
        if pair
            .told()
            .iter()
            .all(|got| matches!(got, Outcome::Certified { .. }))
        {
            let from = pair.held_to_the_grant();
            sharing += usize::from(from > 0.0);
            far += usize::from(from > 5.0);
        }
    }
    assert!(sharing >= 5 && far >= 1, "{sharing} meet, {far} past 5ε");
}

/// **What a lift within ε grants on two planes a small angle apart**: the
/// faces' common line moved off the vertex by the lift over the angle's
/// sine. `G`, on a plane `0.1·√ε` rad off `F`'s, is lifted `0.9ε` and meets
/// it `9·√ε` m from the vertex, where `F`'s rim, bending at 5/m onto `G`'s
/// side, has crossed `G`'s: the two share a run of the line 202ε long and
/// are certified. It is no deeper than `0.9ε` off the separator, and no
/// farther than ε over the piece's lesser sine from its corner. Red if that
/// bound is not what a certificate holds.
#[test]
fn a_lift_within_eps_may_leave_a_common_run_far_along_a_shallow_angle() {
    let eps = Tol::witness().eps();
    let (s, c) = (0.1 * eps.sqrt()).sin_cos();
    let f = Face::beside([0.0, 1.0, 0.0], 1.0, (-5.0, -5.0));
    let g = Face::beside([0.0, c, s], -1.0, (0.0, 0.0)).posed([0.0; 2], 0.9 * eps);
    let pair = Pair {
        f: &f,
        g: &g,
        half: 0.01,
    };
    let runs = pair.common();
    let [run] = runs[..] else {
        panic!("one run: {runs:?}");
    };
    let long = dot(along(run.to, run.from, -1.0), X).abs();
    let away = 0.9 * eps / s;
    assert!(
        (long / (2.5 * away * away) - 1.0).abs() < 0.01,
        "{long:e} long"
    );
    assert!(certified_in(&f, &g, 0.01));
    let from = pair.held_to_the_grant();
    assert!(
        (from * eps / away - 1.0).abs() < 0.01,
        "{from} ε from the vertex"
    );
}

/// **The strip between two arms' ends is in the pieces**, across its whole
/// width: a reflex corner about `+x` whose arms end 0.32ε either side of the
/// vertex, and a face on a plane 0.3 rad off its own whose straight rim
/// slants 0.3 rad across the strip, slid 0.64ε onto it, so that the two reach less
/// than ε past each other. Its common line runs
/// along the strip at five places across it, for 1.2ε or more. Red if either
/// piece keeps its own edge's end for its corner, or a corner moves part of
/// the way: the run's far end is then in neither piece, past the triangle at
/// the vertex, and no separator reads it.
#[test]
fn the_strip_between_two_arms_ends_is_held_by_the_pieces() {
    let eps = Tol::witness().eps();
    let f = about_x(4.0, 0.5).0.apart_by(0.32 * eps);
    let (s, c) = 0.3_f64.sin_cos();
    let g = Face {
        u: [c, s * c, s * s],
        w: [-s, c * c, c * s],
        ..Face::beside(X, 1.0, (0.2, 0.2))
    };
    for y in [-0.28, -0.16, 0.0, 0.16, 0.28] {
        let onto = g.normal()[1] * y * eps;
        let g = g.posed([0.0, -0.64 * eps], onto);
        let pair = Pair {
            f: &f,
            g: &g,
            half: 0.01,
        };
        let far = |r: &Run| dot(r.to, r.to).max(dot(r.from, r.from)).sqrt();
        assert!(
            pair.common().iter().any(|r| far(r) > 1.2 * eps),
            "{y}: {pair:?}"
        );
        assert!(certified_in(&f, &g, 0.01), "{y}ε across");
    }
}

/// [`the_strip_between_two_arms_ends_is_held_by_the_pieces`] with its slips a
/// quarter greater, its rim crossing the strip by one arm's end: 1.17ε past the
/// other face, each slip within ε, and refused. Red if a corner's image is where one
/// of its arms ends alone.
#[test]
fn a_strip_between_two_arms_ends_that_reaches_past_eps_is_not_parted() {
    let eps = Tol::witness().eps();
    let f = about_x(4.0, 0.5).0.apart_by(0.4 * eps);
    let (s, c) = 0.3_f64.sin_cos();
    let g = Face {
        u: [c, s * c, s * s],
        w: [-s, c * c, c * s],
        ..Face::beside(X, 1.0, (0.2, 0.2))
    };
    let g = g.posed([0.0, -0.8 * eps], g.normal()[1] * -0.35 * eps);
    assert!(!certified_in(&f, &g, 0.01));
}

/// **Two faces signed one off the other's own plane are held to one ε there
/// too**, and not only under a plane between them: two sectors about `+x`, the one
/// turned a radian up from the other, lifted 0.4ε toward each other, and on each the
/// edge that its corner is not placed by ending 0.9ε behind the vertex. They lie
/// 1.37ε past each other under either face's own plane. With the lifts alone, or the
/// ends alone, they are within ε. Red if a face's edges' ends are not asked where it
/// is signed off its partner's carrier.
#[test]
fn a_face_off_its_partners_own_plane_is_held_over_where_its_edges_end() {
    let eps = Tol::witness().eps();
    for up in [0.5_f64, 1.0, 1.4] {
        let faces = |ends: f64, lift: f64| {
            let f = about_x(1.0, 0.5).0;
            let g = Face {
                u: [up.cos(), 0.0, up.sin()],
                ..about_x(1.0, 0.5).0
            };
            let of = |face: Face, lift: f64| {
                Face {
                    apart: [ends * eps, 0.0],
                    ..face
                }
                .posed([-ends * eps, 0.0], lift * eps)
            };
            (of(f, lift), of(g, -lift))
        };
        for (ends, lift, within) in [(0.0, 0.4, true), (0.9, 0.0, true), (0.9, 0.4, false)] {
            let (f, g) = faces(ends, lift);
            assert_eq!(
                certified_in(&f, &g, 0.01),
                within,
                "{up} rad up, ends {ends}ε, lifts {lift}ε"
            );
        }
    }
}

/// **A corner is read alike whichever of its arms is stored first**, a line
/// and an arc whose ends stand up to 0.75ε either side of the vertex, or two
/// arcs. Red if the corner moved is the first stored, an arc's: it then
/// starts past ε from its quadrant's corner, and is not read.
#[test]
fn a_corner_is_cut_alike_whichever_arm_is_stored_first() {
    let eps = Tol::witness().eps();
    for (ks, half) in [((0.0, 0.5), 0.75), ((0.5, 0.0), 0.75), ((0.5, 0.5), 0.4)] {
        let (f, g) = about_x(3.6, 0.5);
        let f = Face {
            out: (f.out.0, ks.0),
            into: (f.into.0, ks.1),
            ..f
        }
        .apart_by(half * eps);
        assert!(certified_in(&f, &g, 0.01), "{ks:?}");
    }
}

/// A corner of the plane `z = 0` about `+x`, `turn` wide between two arcs
/// bending at `k` per metre, and a face of a straight rim through the
/// vertex on its other side.
fn about_x(turn: f64, k: f64) -> (Face, Face) {
    let f = Face {
        u: X,
        w: [0.0, 1.0, 0.0],
        out: (-0.5 * turn, k),
        into: (0.5 * turn, k),
        shift: [0.0; 3],
        apart: [0.0; 2],
    };
    (f, Face::beside([0.0, 0.8, 0.6], -1.0, (0.2, 0.2)))
}

/// **What refuses a corner in every cell refuses the pair at once**, and is
/// not split for: rims so wide that their ends' enclosures are past ε, and
/// corners so near a full turn that no quadrant holds one rim without the
/// other, or that no ray is decided into them. A corner a smaller cell does
/// cut still splits, 0.2 rad short of a full turn. Red if [`cut_apart`] asks
/// for a smaller cell wherever this one is not cut, or for none.
#[test]
fn a_corner_no_smaller_cell_cuts_is_refused_at_once() {
    let eps = Tol::witness().eps();
    let told = |turn: f64, k: f64, half: f64| {
        let (f, g) = about_x(turn, k);
        Pair { f: &f, g: &g, half }.told()
    };
    for (what, turn, k) in [
        ("rims 1e14·ε m in radius", 1.5 * PI, 1e-14 / eps),
        ("1e-4 rad short of a turn", 2.0 * PI - 1e-4, 0.5),
        ("1e-5 rad short of a turn", 2.0 * PI - 1e-5, 0.5),
        ("1e-7 rad short of a turn", 2.0 * PI - 1e-7, 0.5),
        ("open by 10ε rad", 10.0 * eps, 0.5),
    ] {
        for got in told(turn, k, 0.01) {
            assert!(matches!(got, Outcome::Refuse(_)), "{what}: {got:?}");
        }
    }
    for got in told(2.0 * PI - 0.2, 0.5, 0.25) {
        assert!(matches!(got, Outcome::Split { .. }), "{got:?}");
    }
}

/// **What [`present_cut_corner`] does not cut it names**: a corner under a
/// straight angle, two lines, two arcs leaving along one ray, an edge of
/// the two off the cell. An edge near the corner that does not end at it is
/// no decline: this cell's quadrants refuse it, and a smaller cell cuts the
/// corner. Red if a decline is dropped, or the edge is counted as a wall.
#[test]
fn a_corner_not_cut_is_named() {
    let cut = |f: Face, half: f64, edges: Vec<usize>, crossed: bool| {
        let mut f = f.built((10, 11));
        if crossed {
            let p = |y: f64| origin() + Vec3::new(iv0(4e-3), iv0(y), iv0(0.0));
            f.1.edges.push(Rim {
                key: edge(30),
                arc: Some(run_edge(chord_segment(p(-1e-3), p(1e-3)))),
                ends: [vertex(300), vertex(301)],
                ..Rim::bare()
            });
        }
        let local = Local {
            edges,
            vertices: vec![vertex(1)],
        };
        let about = (-half, half);
        present_cut_corner(&cell_keyed(1, &f, &local, about, about), vertex(1), band()).err()
    };
    let corner = |turn: f64, k: f64| about_x(turn, k).0;
    let horn = Face {
        out: (0.0, -1.0),
        into: (0.0, 1.0),
        ..corner(PI, 0.5)
    };
    assert_eq!(cut(corner(4.0, 0.5), 0.01, vec![0, 1], false), None);
    for (face, edges, why) in [
        (corner(2.0, 0.5), vec![0, 1], Uncut::Convex),
        (corner(4.0, 0.0), vec![0, 1], Uncut::Lines),
        (horn, vec![0, 1], Uncut::OneRay),
        (corner(4.0, 0.5), vec![0], Uncut::Walls),
    ] {
        assert_eq!(cut(face, 0.01, edges, false), Some(why));
    }
    let crossed = |half, edges| cut(corner(4.0, 0.5), half, edges, true);
    assert!(matches!(
        crossed(0.01, vec![0, 1, 2]),
        Some(Uncut::Reach(_))
    ));
    assert_eq!(crossed(1e-3, vec![0, 1]), None);
    let wall = (
        cylinder_through_origin(),
        wall_through_vertex_1(Axis::V, [10, 11]),
    );
    let local = both_rims_and_vertex_1();
    let about = (-0.01, 0.01);
    let wall = cell_keyed(1, &wall, &local, (QUARTER - 0.01, QUARTER + 0.01), about);
    assert_eq!(
        present_cut_corner(&wall, vertex(1), band()).err(),
        Some(Uncut::Chart)
    );
}

/// **A corner at the end of the pair's one shared edge, a line, cut in two**
/// ([`present_cut_on_an_edge`]): two plane faces on the line leaving vertex 1
/// along [`X`], each with an arm of its own from there.
mod on_an_edge {
    use super::*;

    const Y: V = [0.0, 1.0, 0.0];
    const Z: V = [0.0, 0.0, 1.0];

    /// The two faces: the first in the plane of `X` and `Y`, the second in
    /// the plane turned `phi` about the line. Each arm leaves the vertex
    /// `angle` round from the line on its face's side, and has bent out of
    /// its face by `out·s²/2` at the distance `s`.
    fn hinged(first: (f64, f64), phi: f64, second: (f64, f64)) -> [Face; 2] {
        let m: V = core::array::from_fn(|k| phi.cos() * Y[k] + phi.sin() * Z[k]);
        let still = ([0.0; 3], [0.0; 2]);
        [
            Face {
                u: X,
                w: Y,
                out: (0.0, 0.0),
                into: first,
                shift: still.0,
                apart: still.1,
            },
            Face {
                u: X,
                w: m.map(|c| -c),
                out: (2.0 * PI - second.0, -second.1),
                into: (2.0 * PI, 0.0),
                shift: still.0,
                apart: still.1,
            },
        ]
    }

    /// `read` of the cells about the vertex, `half` across each way, and the
    /// shared edge's index in each face.
    fn asked<R>(
        [f, g]: &[Face; 2],
        half: f64,
        read: impl FnOnce(&Piece<'_>, &Piece<'_>, (usize, usize)) -> R,
    ) -> R {
        let (f, g) = (f.built((10, 50)), g.built((50, 21)));
        let local = both_rims_and_vertex_1();
        let about = (-half, half);
        read(
            &cell_keyed(1, &f, &local, about, about),
            &cell_keyed(2, &g, &local, about, about),
            (1, 0),
        )
    }

    fn near(e: (usize, usize)) -> Near {
        Near {
            edges: vec![e],
            vertices: vec![vertex(1)],
        }
    }

    /// Whether the pair is certified, each face first.
    fn certified(faces: &[Face; 2], half: f64) -> [bool; 2] {
        let none = FacePoses::default();
        asked(faces, half, |x, y, (i, j)| {
            [(x, y, (i, j)), (y, x, (j, i))].map(|(x, y, e)| {
                let told = departure(x, y, &near(e), band(), true, (&none, &none));
                matches!(told, Outcome::Certified { .. })
            })
        })
    }

    /// Whether the cut alone parts the pair ([`cut_apart`]), each face
    /// first: [`departure`] asks it only of a pair no reading before it
    /// parted, and one parts every pair here that the cut does but the azimuth
    /// split's own.
    fn cut(faces: &[Face; 2], half: f64) -> [bool; 2] {
        cut_told(faces, half).map(|told| told == Cut::Parted)
    }

    /// What the cut alone says ([`cut_apart`]), each face first.
    fn cut_told(faces: &[Face; 2], half: f64) -> [Cut; 2] {
        let none = FacePoses::default();
        let poses = Poses::of(&none);
        asked(faces, half, |x, y, (i, j)| {
            [(x, y, (i, j)), (y, x, (j, i))].map(|(x, y, e)| {
                let near = near(e);
                let read = |p, e| present(p, &[e], &near.vertices, band(), &poses);
                let read = (&read(x, e.0), &read(y, e.1));
                cut_apart(x, y, &near, read, band())
            })
        })
    }

    /// How far past the vertex, off the shared edge, the two faces have a
    /// point in common, zero where they have none. An arc tangent to the
    /// line crosses it at the vertex to a rounding over its bend, so
    /// `1e-14` m or less is none.
    fn past([f, g]: &[Face; 2], half: f64) -> f64 {
        let far = Pair { f, g, half }
            .common()
            .iter()
            .flat_map(|r| [-r.from[0], -r.to[0]])
            .fold(0.0, f64::max);
        if far > 1e-14 { far } else { 0.0 }
    }

    /// **A shared line that ends at an arc of the face's own is parted from a
    /// face that turns away there**, whichever way the arc bends: where it
    /// runs straight on into the arc, at a reflex corner and at a convex one.
    /// One reading of the whole corner
    /// carries its zero on along the arc, which no plane through the line
    /// holds. Red where the corner is read in one piece, by the cut's own
    /// answer: [`departure`] certifies every one of these from the line
    /// without it, and `the_refused_pair_of_the_azimuth_split_is_certified`
    /// is the pair it does not.
    #[test]
    fn a_shared_line_running_on_into_the_faces_own_arc_is_parted() {
        for angle in [FRAC_PI_2, 2.0, PI, PI - 1e-9, PI + 1e-9, 1.2 * PI, 1.5 * PI] {
            for bend in [-4.0, -0.5, 0.5, 4.0] {
                for phi in [0.5, FRAC_PI_2, 2.5, PI + 0.6, 1.5 * PI] {
                    for turned in [FRAC_PI_2, 0.3, 0.9 * PI] {
                        let faces = hinged((angle, bend), phi, (turned, 0.0));
                        let what = format!("{angle} {bend} {phi} {turned}");
                        assert!(past(&faces, 1e-3) == 0.0, "{what}: they meet past it");
                        assert_eq!(cut(&faces, 1e-3), [true; 2], "{what}");
                        assert_eq!(certified(&faces, 1e-3), [true; 2], "{what}");
                    }
                }
            }
        }
    }

    /// **Two arcs that bend over the line's continuation from both faces are
    /// never certified**: the faces then cross along it past the vertex, by
    /// an arc that has bent 0.3, 3 and 30 ε off it at the cell's side, and by
    /// one of 0.1 m radius. Nor where each arc starts a hair off the
    /// tangent, to the same side. Red where a piece at the vertex drops the
    /// continuation.
    #[test]
    fn two_arcs_bent_over_the_shared_lines_continuation_are_not_certified() {
        let (eps, half) = (Tol::witness().eps(), 1e-3);
        let bends = [0.3, 3.0, 30.0].map(|d| 2.0 * d * eps / (half * half));
        for bend in bends.into_iter().chain([10.0]) {
            for angle in [PI, PI + 1e-9] {
                for phi in [1e-2, 0.5, FRAC_PI_2, 2.5, PI - 1e-2] {
                    let faces = hinged((angle, bend), phi, (angle, bend));
                    let what = format!("{angle} {bend} {phi}");
                    assert!(past(&faces, half) > 0.5 * half, "{what}: they cross");
                    assert_eq!(cut(&faces, half), [false; 2], "{what}");
                    assert_eq!(certified(&faces, half), [false; 2], "{what}");
                }
            }
        }
    }

    /// **A partner that crosses the arc's piece past the line's end is not
    /// certified**: its own arm turns past a straight angle, so it holds the
    /// line's continuation, and so does the first face, straight on into an
    /// arc that bends out over it, or round a reflex corner. Red where the
    /// cut leaves the arc's piece out, or takes the partner to end at the
    /// line's continuation.
    #[test]
    fn a_partner_crossing_the_arcs_piece_past_the_lines_end_is_not_certified() {
        for first in [
            (PI, 4.0),
            (1.3 * PI, 4.0),
            (1.3 * PI, -4.0),
            (1.8 * PI, 0.5),
        ] {
            for turned in [1.05 * PI, 1.3 * PI, 1.7 * PI] {
                for phi in [1e-2, 0.5, FRAC_PI_2, 2.5, PI + 0.6] {
                    let faces = hinged(first, phi, (turned, 0.0));
                    let what = format!("{first:?} {phi} {turned}");
                    assert!(past(&faces, 1e-3) > 5e-4, "{what}: they cross");
                    assert_eq!(cut(&faces, 1e-3), [false; 2], "{what}");
                    assert_eq!(certified(&faces, 1e-3), [false; 2], "{what}");
                }
            }
        }
    }

    /// **A partner that turns back over the line in the face's own plane is not
    /// certified**: the two lie on one side of it and overlap. Turned off that
    /// plane by half of ε in a metre, or 3 ε, inside the band, the two meet on
    /// the line alone and are certified so. A body whose partner lies so over
    /// the face is refused by the ask that reads each edge and vertex of a face,
    /// off what the two share, against the other face, and names the part in the
    /// band (`near_run_bodies`'
    /// `a_lid_shallow_at_both_ends_of_its_edge_is_embedded_and_in_the_band_is_refused_by_name`).
    /// Red where the two pieces on the line are parted with no side read of the
    /// faces.
    #[test]
    fn a_partner_turned_back_in_the_faces_own_plane_is_not_certified() {
        let eps = Tol::witness().eps();
        for (phi, clear) in [
            (0.0, false),
            (0.5 * eps, true),
            (3.0 * eps, true),
            (0.1, true),
        ] {
            for first in [(PI, 0.5), (PI, -0.5), (0.7 * PI, 0.5), (1.3 * PI, 0.5)] {
                let faces = hinged(first, phi, (FRAC_PI_2, 0.0));
                let what = format!("{first:?}, {phi:e} off");
                assert_eq!(certified(&faces, 1e-3), [clear; 2], "{what}");
                // Inside the band the cut may miss the plane that parts two
                // pieces at the vertex ([`wedges_apart`]), and the line's own
                // reading tells the pair.
                if phi == 0.0 || phi == 0.1 {
                    assert_eq!(cut(&faces, 1e-3), [clear; 2], "{what}");
                }
            }
        }
    }

    /// **Drawn pairs are certified only where the faces meet on the shared
    /// edge alone**: arms at any angle from a tenth of a radian to one short
    /// of a full turn, a third of them straight on, bent either way by up to
    /// 10/m, on planes at any angle. Red where a certified pair has a point
    /// in common past the vertex; and where fewer than half of the pairs
    /// that meet there nowhere are parted by the cut.
    #[test]
    fn a_certified_pair_at_a_shared_lines_end_meets_on_the_line_alone() {
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut draw = |lo: f64, hi: f64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            #[expect(clippy::cast_precision_loss, reason = "a draw")]
            let t = (state >> 11) as f64 / (1_u64 << 53) as f64;
            t.mul_add(hi - lo, lo)
        };
        let (mut clear, mut parted, mut crossing) = (0, 0, 0);
        for _ in 0..240 {
            let mut arm = || {
                let angle = if draw(0.0, 3.0) < 1.0 {
                    PI
                } else {
                    draw(0.1, 2.0 * PI - 0.1)
                };
                (angle, draw(-10.0, 10.0))
            };
            let (first, second) = (arm(), arm());
            let faces = hinged(first, draw(0.05, 2.0 * PI - 0.05), second);
            let half = 1e-3;
            let met = past(&faces, half) > 0.0;
            let got = cut(&faces, half);
            let told = certified(&faces, half);
            assert!(
                !(met && (got.contains(&true) || told.contains(&true))),
                "{faces:?} meet past the vertex: {got:?}, {told:?}"
            );
            crossing += usize::from(met);
            clear += usize::from(!met);
            parted += usize::from(!met && got == [true; 2]);
        }
        assert!(crossing >= 20, "{crossing} drawn pairs cross");
        assert!(2 * parted >= clear, "{parted} of {clear} parted");
    }

    /// **Two arcs that start past the shared line's end are read within ε of
    /// it**: each starts on the line's continuation, both faces holding the
    /// stretch between, which is all they share past the vertex. Half of ε is
    /// certified, and 1.2 and 3 ε are not. A plane through the line sees
    /// nothing of the slide, so it is the pieces that refuse it, twice over:
    /// the corner's distance from the line's end is decided, and an arc that
    /// starts past ε from the corner it was moved back to has no quadrant
    /// ([`leaves_line`]). Red where both are left out; the first alone is
    /// `an_arc_starting_off_the_shared_lines_end_is_read_within_the_band`'s.
    #[test]
    fn arcs_starting_past_the_shared_lines_end_are_read_within_the_band() {
        let eps = Tol::witness().eps();
        for (slide, reads) in [(0.0, true), (0.5, true), (1.2, false), (3.0, false)] {
            let faces = hinged((0.7 * PI, 0.5), FRAC_PI_2, (0.7 * PI, 0.5));
            let faces = slipped(faces, [[-slide * eps, 0.0]; 2]);
            assert_eq!(cut(&faces, 1e-3), [reads; 2], "started {slide} ε past");
        }
    }

    /// Moves the arcs' ends `slides` off the shared line's end, each in its
    /// own face's chart.
    fn slipped([mut f, mut g]: [Face; 2], [a, b]: [[f64; 2]; 2]) -> [Face; 2] {
        f.apart = a;
        // The second face's arc is its `out` arm, which ends at `shift`, and
        // its line ends `apart` from there.
        g.shift = along(along([0.0; 3], g.u, b[0]), g.w, b[1]);
        g.apart = b.map(|c| -c);
        [f, g]
    }

    /// **Holds every point a certified pair shares past the line's end to
    /// what the corners along its curves grant** ([`present_cut_on_an_edge`]):
    /// it is in both faces' curve pieces, and under each plane that parts the
    /// two, through the line or through the vertex, as [`granted`] says; one
    /// no plane reads is in the triangles at the vertex, so within 2ε of it.
    /// How far past the end the farthest is, over ε.
    pub(super) fn held_to_the_grant(faces: &[Face; 2], half: f64) -> f64 {
        let eps = Tol::witness().eps();
        let [f, g] = faces;
        let shared: Vec<V> = Pair { f, g, half }
            .common()
            .iter()
            .flat_map(|r| [r.from, r.to])
            .filter(|p| p[0] < -1e-14)
            .collect();
        asked(faces, half, |x, y, e| {
            let v = vertex(1);
            let (near, alone) = (near(e), Near::alone(v));
            let [cx, cy] =
                [(x, e.0), (y, e.1)].map(|(p, i)| present_cut_on_an_edge(p, i, v, band()).unwrap());
            let mut farthest = 0.0_f64;
            for p in shared {
                let mut read = 0;
                for (qx, qy) in cx
                    .pieces()
                    .iter()
                    .flat_map(|qx| cy.pieces().into_iter().map(move |qy| (*qx, qy)))
                    .filter(|(qx, qy)| in_cone(qx, p) && in_cone(qy, p))
                {
                    assert!(
                        matches!((&qx.zero, &qy.zero), (Zero::Point(..), Zero::Point(..))),
                        "past the line's end, in a piece along it: {faces:?}"
                    );
                    for near in [&near, &alone] {
                        read += parting_grants((x, y), near, (qx, qy), p, faces);
                    }
                }
                let past = dot(p, p).sqrt() / eps;
                assert!(
                    read > 0 || past <= 2.0,
                    "{past} ε, read by nothing: {faces:?}"
                );
                farthest = farthest.max(past);
            }
            farthest
        })
    }

    /// **Slipped arcs share, past the shared line's end, only what is
    /// granted**: drawn pairs, both faces' arcs starting up to 1.3ε off the
    /// line's end, half of them straight on, on planes at any angle. The
    /// counts keep it from passing on pairs that share nothing past the end,
    /// or none past 5ε. Red where a piece is left out: a point past 2ε is then
    /// in none. It does not guard the corner's own distance from the line's
    /// end, without which no more is shared here
    /// (`an_arc_starting_off_the_shared_lines_end_is_read_within_the_band`
    /// does).
    #[test]
    fn slipped_arcs_share_past_the_shared_lines_end_only_what_is_granted() {
        let eps = Tol::witness().eps();
        let mut draw = Drawn(0x51ed_270b_9f3a_c46d);
        let (mut sharing, mut far) = (0, 0.0_f64);
        for k in 0..300 {
            let mut arm = || {
                let angle = if k % 2 == 0 {
                    PI
                } else {
                    draw.of(0.6 * PI, 1.4 * PI)
                };
                (angle, draw.of(-10.0, 10.0))
            };
            let arms = (arm(), arm());
            let faces = hinged(arms.0, draw.of(0.05, 2.0 * PI - 0.05), arms.1);
            let slides = [draw.slide(1.3 * eps), draw.slide(1.3 * eps)];
            let faces = slipped(faces, slides);
            if cut(&faces, 1e-3) == [true; 2] {
                let from = held_to_the_grant(&faces, 1e-3);
                sharing += usize::from(from > 0.0);
                far = far.max(from);
            }
        }
        assert!(sharing >= 20 && far > 5.0, "{sharing} share, to {far} ε");
    }

    /// **A corner this cell does not cut asks for a smaller one only where
    /// one cuts it** ([`cut_in_a_smaller`]): in a cell a half metre wide an arc
    /// bending at 4/m leaves its quadrant, and a smaller cell cuts it; a corner
    /// a hair short of a full turn, and an arc so wide that its end's
    /// enclosure is past ε, no cell cuts. Red where a smaller cell is always
    /// asked for, or never. This is the cut's own answer: [`departure`] heeds
    /// it only for a pair both of whose faces are stuck at the vertex, which
    /// is none of these.
    #[test]
    fn an_uncut_corner_at_a_shared_lines_end_asks_for_a_smaller_cell_where_one_cuts_it() {
        let eps = Tol::witness().eps();
        for (what, first, half, says) in [
            ("a wide cell", (PI, 4.0), 0.25, Cut::Smaller),
            ("a wide cell, reflex", (1.3 * PI, 4.0), 0.25, Cut::Smaller),
            (
                "1e-5 rad short of a turn",
                (2.0 * PI - 1e-5, 0.5),
                0.01,
                Cut::Unread,
            ),
            (
                "1e14·ε m in radius",
                (1.5 * PI, 1e-14 / eps),
                0.01,
                Cut::Unread,
            ),
        ] {
            for second in [(FRAC_PI_2, 0.5), (PI, 0.5), (1.2 * PI, 0.5)] {
                let faces = hinged(first, FRAC_PI_2, second);
                assert_eq!(cut_told(&faces, half), [says; 2], "{what}, {second:?}");
            }
        }
    }

    /// **An arc that starts off the shared line's end into its face is read
    /// within ε of it**, on planes a fifth of a radian apart, whose separator
    /// sees a tenth of the way: half of ε is read, and 3 ε is not. Red where
    /// the curve's piece takes its corner unread: the face about the line's
    /// end, short of the arc's, is then in neither piece.
    #[test]
    fn an_arc_starting_off_the_shared_lines_end_is_read_within_the_band() {
        let eps = Tol::witness().eps();
        for (off, reads) in [(0.0, true), (0.5, true), (3.0, false)] {
            let [mut f, g] = hinged((0.7 * PI, 0.5), 0.2, (FRAC_PI_2, 0.0));
            let (s, c) = (0.35 * PI).sin_cos();
            f.apart = [off * eps * c, off * eps * s];
            assert_eq!(cut(&[f, g], 1e-3), [reads; 2], "started {off} ε off");
        }
    }

    /// **The strip between the line's end and an arc that starts short of
    /// it is in the arc's piece**: an arc whose end stands `0.6ε` off the
    /// line's, across the ray that cuts the corner. Every point of a lattice
    /// about the vertex that the face holds is in one of the two pieces,
    /// but within `1.5ε` of the vertex. Red where the arc's corner is not
    /// moved back to the line's ray.
    #[test]
    fn the_strip_between_the_lines_end_and_the_arcs_is_in_the_arcs_piece() {
        let eps = Tol::witness().eps();
        for angle in [2.0, PI, 1.3 * PI] {
            for (dx, dy) in [(0.6, 0.0), (0.0, 0.6), (-0.6, 0.0), (0.0, -0.6), (0.4, 0.4)] {
                let [mut f, g] = hinged((angle, 0.0), FRAC_PI_2, (FRAC_PI_2, 0.0));
                // Flat over the lattice, and of a radius whose rounding is
                // far inside ε at every tolerance.
                f.into.1 = 0.1;
                f.apart = [dx * eps, dy * eps];
                asked(&[f, g], 1e-3, |x, _, (i, _)| {
                    let what = format!("{angle}, ({dx}, {dy}) ε");
                    let cut = present_cut_on_an_edge(x, i, vertex(1), band())
                        .unwrap_or_else(|e| panic!("{what}: {e:?}"));
                    let pieces = cut.pieces();
                    let ray = 0.5 * angle;
                    for n in 1..200_u32 {
                        for side in -20..=20_i32 {
                            let along = 2.0 * eps + f64::from(n) * 0.5 * eps;
                            let across = 0.05 * f64::from(side) * eps;
                            let p = [
                                along * ray.cos() - across * ray.sin(),
                                along * ray.sin() + across * ray.cos(),
                            ];
                            let held = pieces.iter().any(|q| {
                                let [a, b] = in_frame(q, p);
                                a >= -1e-9 * eps && b >= -1e-9 * eps
                            });
                            assert!(held, "{what}: {p:?} is in neither piece");
                        }
                    }
                });
            }
        }
    }

    /// **The azimuth split's two flat faces, as the body stores them** at
    /// their shared line's one end, the numbers copied off it: a cap of the
    /// ball cut a radian round, and the ball's flat end, on a line 2.2 cm
    /// long between arcs 437.5 and 350 m in radius, their corners 127° and
    /// 90°. The cells are the last the question asked before it gave up.
    fn as_the_body_stores_them() -> [(Surface<Interval>, Boundary); 2] {
        let v3 = |[x, y, z]: V| Vec3::new(iv0(x), iv0(y), iv0(z));
        let point = |p: V| origin() + v3(p);
        let frame = |o: V, axis: V, u: V| geom::Frame::new(point(o), v3(axis), v3(u));
        let (s, c) = 1.0_f64.sin_cos();
        let (v, far) = (
            [189.105_807_053_848_9, -175.0, -294.514_844_682_763_8],
            [189.093_963_532_621_5, -175.0, -294.496_399_491_317_1],
        );
        let arc = |o: V, axis: V, r: f64, u: V, end: f64| {
            let circle =
                Curve3::circle(point(o), v3(axis), geom_core::Size::fixture(iv0(r)), v3(u));
            (circle, (iv0(0.0), iv0(end)))
        };
        let face = |frame, arc: (Curve3<Interval>, _), key, up: bool, held| {
            let line = Rim {
                stated: None,
                key: edge(50),
                arc: Some(run_edge(chord_segment(point(v), point(far)))),
                ends: [vertex(1), vertex(150)],
                uses: vec![Use {
                    plus: up,
                    image: None,
                    iso: held,
                    curve: None,
                }],
                ..Rim::bare()
            };
            let start = arc.0.eval(iv0(0.0));
            let own = Rim {
                stated: None,
                key: edge(key),
                arc: Some(run_edge(arc)),
                ends: [vertex(key + 100), vertex(1)],
                uses: vec![Use {
                    plus: up,
                    image: None,
                    iso: None,
                    curve: None,
                }],
                ..Rim::bare()
            };
            let edges = if up { vec![own, line] } else { vec![line, own] };
            (
                Surface::Plane { frame },
                Boundary {
                    sense: geom_brep::FaceSense::of_same_sense(up),
                    edges,
                    vertices: BTreeMap::from([
                        (vertex(1), point(v)),
                        (vertex(150), point(far)),
                        (vertex(key + 100), start),
                    ]),
                    ..Boundary::default()
                }
                .with_tier_3_read()
                .with_class(
                    edge(50),
                    crate::EdgeClass::Crease(geom_brep::Convexity::Convex),
                ),
            )
        };
        let along_u = Iso {
            held: Axis::V,
            at: iv0(175.0),
            full: false,
        };
        let cap = arc(
            [0.0, 87.5, 0.0],
            [-s, 0.0, -c],
            437.5,
            [0.8 * c, 0.6, -0.8 * s],
            1.287_002_217_586_568_7,
        );
        let end = arc([0.0, -175.0, 0.0], [0.0, 1.0, 0.0], 350.0, X, 1.0);
        [
            face(
                frame([0.0; 3], [-s, 0.0, -c], [c, 0.0, -s]),
                cap,
                10,
                true,
                Some(along_u),
            ),
            face(
                frame([350.0, -175.0, 0.0], [0.0, 1.0, 0.0], X),
                end,
                21,
                false,
                None,
            ),
        ]
    }

    /// **The pair the question refused is certified, and is not without the
    /// cut**: the two faces of [`as_the_body_stores_them`], each corner of
    /// which is otherwise read whole, its zero run on past the vertex along
    /// its own arc. This is the row that holds [`departure`] to the cut: the
    /// smaller faces of the rows above are read from their line, and it
    /// certifies them without. At ε = 1e-6 it certifies this pair without too.
    ///
    /// At the least ε it is not certified, and the row holds it to why: the
    /// cap's arc, 437.5 m in radius, ends in the plane's chart in a box a few
    /// 1e-12 m across, too wide for two such ends to be told within ε of each
    /// other, so the cap's corner is not cut.
    #[test]
    fn the_refused_pair_of_the_azimuth_split_is_certified() {
        let [f, g] = as_the_body_stores_them();
        let local = both_rims_and_vertex_1();
        let none = FacePoses::default();
        let x = cell_keyed(
            1,
            &f,
            &local,
            (349.999_666_213_989_94, 350.000_083_446_503_37),
            (174.999_499_320_985_14, 175.000_000_000_001_28),
        );
        let y = cell_keyed(
            2,
            &g,
            &local,
            (-160.894_374_118_849_16, -160.894_067_214_940_5),
            (294.514_282_940_277_6, 294.514_844_682_763_96),
        );
        let arms = cut_arms(&x, vertex(1), band()).unwrap();
        let arc = arms.iter().find(|a| a.leg.is_some()).unwrap();
        let wide = |c: Interval| c.ends().map(|e| e.hi() - e.lo()).unwrap();
        // The width of the distance between two such ends.
        let told_within_eps = 2.0 * (wide(arc.corner[0]) + wide(arc.corner[1])) < band().zero();
        assert_eq!(
            present_cut_on_an_edge(&x, 1, vertex(1), band()).is_ok(),
            told_within_eps,
            "{:?}",
            arc.corner
        );
        for (x, y, e) in [(&x, &y, (1, 0)), (&y, &x, (0, 1))] {
            let told = departure(x, y, &near(e), band(), true, (&none, &none));
            let certified = matches!(told, Outcome::Certified { .. });
            assert_eq!(certified, told_within_eps, "{told:?}");
        }
    }
}
