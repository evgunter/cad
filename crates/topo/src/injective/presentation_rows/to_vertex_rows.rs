//! **A pair beside a vertex its two plane faces share alone, asked on cells
//! grown to the vertex** ([`to_vertex`]). Each face is a polygon with a
//! corner at vertex 1, the origin; every answer is held to the points the
//! two polygons share, read off their planes' common line.

use super::*;

test_utils::gated_to![
    "crates/topo/src/injective.rs",
    "crates/topo/src/injective/presentation_rows/to_vertex_rows.rs",
];

type V = [f64; 3];

fn dot(a: V, b: V) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn cross([a, b, c]: V, [d, e, f]: V) -> V {
    [b * f - c * e, c * d - a * f, a * e - b * d]
}

fn along(p: V, d: V, t: f64) -> V {
    core::array::from_fn(|k| t.mul_add(d[k], p[k]))
}

/// A face of the plane through the origin with the unit axes `u` and `w`,
/// lifted off it by `lift` along its normal: its corners in the chart with
/// their keys, counter-clockwise, and a vertex tier 3 kept a tie at.
#[derive(Clone, Debug)]
struct Face {
    u: V,
    w: V,
    lift: f64,
    corners: Vec<(u64, (f64, f64))>,
    tied: Option<u64>,
    /// The edge out of the vertex is an arc of this radius bowed out of the
    /// face, not a chord.
    bowed: Option<f64>,
}

impl Face {
    /// The triangle from the vertex over the headings `from` to `to`, a
    /// metre long, in `z = 0` turned by `tilt` about the line at the heading
    /// `about`; past a straight angle, the two triangles over its halves.
    /// `keys` are its far corners', the third the one between them.
    fn fan(tilt: f64, about: f64, (from, to): (f64, f64), keys: [u64; 3]) -> Self {
        let (s, c) = about.sin_cos();
        let (line, left) = ([c, s, 0.0], [-s * tilt.cos(), c * tilt.cos(), tilt.sin()]);
        let far = |a: f64| (a - about).sin_cos();
        let corner = |(s, c): (f64, f64)| (c, s);
        let mut corners = vec![(1, (0.0, 0.0)), (keys[0], corner(far(from)))];
        if to - from > 3.0 {
            corners.push((keys[2], corner(far(0.5 * (from + to)))));
        }
        corners.push((keys[1], corner(far(to))));
        Self {
            u: line,
            w: left,
            lift: 0.0,
            corners,
            tied: None,
            bowed: None,
        }
    }

    /// The arc of radius `r` from `a` to `b`, points of the face's plane,
    /// bowed to its right: the face is on its left.
    fn bow(&self, a: V, b: V, r: f64) -> RunEdge<Interval> {
        let v3 = |[x, y, z]: V| Vec3::new(iv0(x), iv0(y), iv0(z));
        let ab = along(b, a, -1.0);
        let long = dot(ab, ab).sqrt();
        let left = cross(self.normal(), ab).map(|x| x / long);
        let c = along(along(a, ab, 0.5), left, (r * r - 0.25 * long * long).sqrt());
        RunEdge::new(
            Curve3::circle(
                origin() + v3(c),
                v3(self.normal()),
                geom_core::Size::fixture(iv0(r)),
                v3(along(a, c, -1.0).map(|x| x / r)),
            ),
            (iv0(0.0), iv0(2.0 * (0.5 * long / r).asin())),
        )
    }

    /// The convex triangles it is the union of.
    fn triangles(&self) -> Vec<Self> {
        let [v, rest @ ..] = self.corners.as_slice() else {
            panic!("a face has corners")
        };
        rest.windows(2)
            .map(|w| Self {
                corners: vec![*v, w[0], w[1]],
                ..self.clone()
            })
            .collect()
    }

    fn normal(&self) -> V {
        cross(self.u, self.w)
    }

    fn at(&self, (x, y): (f64, f64)) -> V {
        let foot = self.normal().map(|n| self.lift * n);
        along(along(foot, self.u, x), self.w, y)
    }

    fn built(&self) -> (Surface<Interval>, Boundary) {
        let v3 = |[x, y, z]: V| Vec3::new(iv0(x), iv0(y), iv0(z));
        let point = |p: V| origin() + v3(p);
        let n = self.corners.len();
        let place = |(k, c): (u64, (f64, f64))| if k == 1 { [0.0; 3] } else { self.at(c) };
        let edges = (0..n)
            .map(|i| {
                let (a, b) = (self.corners[i], self.corners[(i + 1) % n]);
                Rim {
                    key: edge(1000 * a.0.min(b.0) + a.0.max(b.0)),
                    arc: Some(match self.bowed.filter(|_| i == 0) {
                        Some(r) => self.bow(self.at(a.1), self.at(b.1), r),
                        None => run_edge(chord_segment(point(self.at(a.1)), point(self.at(b.1)))),
                    }),
                    ends: [vertex(a.0), vertex(b.0)],
                    uses: vec![Use {
                        plus: true,
                        image: None,
                        iso: None,
                        curve: None,
                    }],
                    ..Rim::bare()
                }
            })
            .collect();
        let vertices = self.corners.iter().map(|&c| (vertex(c.0), point(place(c))));
        let keys: Vec<VertexKey> = self.corners.iter().map(|&(k, _)| vertex(k)).collect();
        let tied = |b: Boundary| match self.tied {
            Some(k) => b.with_read_tie(vertex(k)),
            None => b,
        };
        (
            Surface::Plane {
                frame: geom::Frame::new(point(self.at((0.0, 0.0))), v3(self.normal()), v3(self.u)),
            },
            tied(
                Boundary {
                    sense: geom_brep::FaceSense::ALONG,
                    edges,
                    vertices: vertices.collect(),
                    walk: Some(Walk::ringless((0..n).map(|i| (i, true)).collect())),
                    ..Boundary::default()
                }
                .with_runs()
                .with_vertex_runs(&keys),
            ),
        )
    }

    /// The span of the line `p + t·d` inside the face, a convex one, `d` in
    /// its plane.
    fn span(&self, p: V, d: V) -> Option<(f64, f64)> {
        let chart = |q: V| (dot(q, self.u), dot(q, self.w));
        let ((px, py), (dx, dy)) = (chart(p), chart(d));
        let n = self.corners.len();
        (0..n).try_fold((-10.0_f64, 10.0_f64), |(lo, hi), i| {
            let ((_, a), (_, b)) = (self.corners[i], self.corners[(i + 1) % n]);
            let e = (b.0 - a.0, b.1 - a.1);
            // Inside is on the left of every side.
            let (at, by) = (e.0 * (py - a.1) - e.1 * (px - a.0), e.0 * dy - e.1 * dx);
            let (lo, hi) = match by.partial_cmp(&0.0) {
                Some(core::cmp::Ordering::Greater) => (lo.max(-at / by), hi),
                Some(core::cmp::Ordering::Less) => (lo, hi.min(-at / by)),
                _ if at >= 0.0 => (lo, hi),
                _ => return None,
            };
            (lo < hi).then_some((lo, hi))
        })
    }

    /// The cell about the chart point `c`, `half` either way.
    fn cell(c: (f64, f64), half: f64) -> ChartRect {
        ((c.0 - half, c.0 + half), (c.1 - half, c.1 + half))
    }

    /// The chart point under the space point `p`.
    fn under(&self, p: V) -> (f64, f64) {
        (dot(p, self.u), dot(p, self.w))
    }
}

/// The longest run of points the two faces share.
fn common(f: &Face, g: &Face) -> Option<(V, V)> {
    let long = |(a, b): &(V, V)| dot(along(*b, *a, -1.0), along(*b, *a, -1.0));
    let (f, g) = (f.triangles(), g.triangles());
    f.iter()
        .flat_map(|f| g.iter().filter_map(move |g| common_of(f, g)))
        .max_by(|a, b| long(a).total_cmp(&long(b)))
}

/// The run two triangles share, off their planes' common line.
fn common_of(f: &Face, g: &Face) -> Option<(V, V)> {
    let (n, m) = (f.normal(), g.normal());
    let line = cross(n, m);
    let sine2 = dot(line, line);
    let d = line.map(|x| x / sine2.sqrt());
    let cosine = dot(n, m);
    let p = along(
        n.map(|x| x * (f.lift - g.lift * cosine) / sine2),
        m,
        (g.lift - f.lift * cosine) / sine2,
    );
    let ((a, b), (c, e)) = (f.span(p, d)?, g.span(p, d)?);
    let (lo, hi) = (a.max(c), b.min(e));
    (lo < hi).then(|| (along(p, d, lo), along(p, d, hi)))
}

/// What the pair's own cells answer, and what they answer grown to the
/// vertex; the two faces in either order are asked, and answer alike.
fn asked(f: &Face, g: &Face, cells: (ChartRect, ChartRect)) -> (Outcome, Option<Outcome>) {
    let (a, b) = (f.built(), g.built());
    let (own, grown, _) = asked_of(&a, &b, cells);
    let (_, turned, _) = asked_of(&b, &a, (cells.1, cells.0));
    assert_eq!(grown.is_some(), turned.is_some(), "either face first");
    (own, grown)
}

/// [`asked`] of the two faces as built, one way round, and whether the pair
/// is certified grown to the vertex with the corner alone not asked first.
fn asked_of(
    x: &(Surface<Interval>, Boundary),
    y: &(Surface<Interval>, Boundary),
    (rx, ry): (ChartRect, ChartRect),
) -> (Outcome, Option<Outcome>, bool) {
    let fresh = (FacePoses::default(), FacePoses::default());
    let ball = |s, (u, v): ChartRect| chart_ball(s, u, v);
    let (bx, by) = (ball(&x.0, rx), ball(&y.0, ry));
    let (lx, ly) = (Local::of(&x.1, bx, band()), Local::of(&y.1, by, band()));
    let piece = |n, (surface, boundary), (u, v): ChartRect, local, ball| Piece {
        toward: None,
        face: face(n),
        surface,
        whole: false,
        boundary,
        u,
        v,
        local,
        ball,
    };
    let (px, py) = (
        piece(1, (&x.0, &x.1), rx, &lx, bx),
        piece(2, (&y.0, &y.1), ry, &ly, by),
    );
    let shared = Shared::of(&x.1, &y.1, false);
    let near = shared.as_near();
    let faces = (&fresh.0, &fresh.1);
    let grown = |p: &Piece<'_>| {
        let at = vertex_rect(p, vertex(1), band().escalate());
        at.expect("a plane's vertex").rect
    };
    let rects = (grown(&px), grown(&py));
    let certified = rects != (rx, ry)
        && certified_holding(&px, &py, &shared, vertex(1), rects, band(), faces).is_some();
    (
        certify_pair_in(&px, &py, &near, band(), faces),
        to_vertex(&px, &py, &shared, band(), faces, &mut Corners::default()),
        certified,
    )
}

/// **A pair beside its vertex is parted as one that holds it**: two faces a
/// shallow angle apart, one over the other, in cells within the band of each
/// other, a fiftieth as wide as they are far from the vertex; and the same
/// with the lower face reflex at the vertex. Their own cells split; grown to
/// the vertex they are certified. Red where the cells are not grown.
#[test]
fn a_pair_beside_its_vertex_is_parted_as_one_that_holds_it() {
    // The planes' common line runs across the upper sector's middle, and the
    // reflex face runs on past it on one side.
    let about = core::f64::consts::FRAC_PI_2;
    for (below, angle) in [(-0.7, 0.6), (-2.2, 1.4)]
        .into_iter()
        .flat_map(|below| [300.0, 1e5].map(|k| (below, k * band().zero())))
    {
        let f = Face::fan(0.0, about, below, [2, 3, 20]);
        let g = Face::fan(-angle, about, (-0.5, 0.8), [4, 5, 40]);
        assert_eq!(common(&f, &g), None, "they meet at the vertex alone");
        let out = 0.5 * band().escalate() / angle;
        for turn in [-0.45_f64, 0.0, 0.55] {
            let p = [out * turn.cos(), out * turn.sin(), 0.0];
            let cells = [&f, &g].map(|face| Face::cell(face.under(p), out / 50.0));
            let (own, grown) = asked(&f, &g, (cells[0], cells[1]));
            let what = format!("over {below:?}, {angle:e} apart, at {turn}");
            assert!(matches!(own, Outcome::Split { .. }), "{what}: {own:?}");
            assert!(
                matches!(grown, Some(Outcome::Certified { .. })),
                "{what}: {grown:?}"
            );
        }
    }
}

/// What two faces share besides vertex 1.
#[derive(Clone, Copy, Debug)]
enum Second {
    Vertex,
    /// A vertex tier 3 kept a tie at.
    Tied,
    Edge,
}

/// **A grown pair that takes in a second thing the faces share is not
/// asked**: two faces with vertex 1 in common and, `apart` along their
/// planes' common line, vertex 6, vertex 6 tied, or the edge from there to
/// vertex 9; and each a slit between the two, in cells beside them. Beside
/// vertex 1 alone the two faces part, so a pair asked there with the rest
/// unread is certified over the second. Red where what growing takes in is
/// not read afresh, each grown piece's boundary kept to vertex 1's own
/// edges; the edge's leg where that and [`to_vertex`]'s own check, that the
/// faces share no edge, are both gone. That a grown pair near two shared
/// vertices is declined before it is read shows in no answer: neither
/// reading of a plane's corner takes two.
#[test]
fn a_grown_pair_that_takes_in_a_second_shared_thing_is_not_asked() {
    for second in [Second::Vertex, Second::Tied, Second::Edge] {
        for apart in [3.0, 30.0].map(|k| k * Tol::witness().eps()) {
            let about = core::f64::consts::FRAC_PI_2;
            let mut f = Face::fan(0.0, about, (-0.7, 0.6), [2, 3, 20]);
            let mut g = Face::fan(-0.3, about, (-0.5, 0.8), [4, 5, 40]);
            // The chart's first axis is the common line; the faces lie on
            // its right, and run back to vertex 1 round the slit's end.
            for (face, own, deep) in [(&mut f, 7, 0.3), (&mut g, 8, 0.4)] {
                if let Second::Edge = second {
                    face.corners.push((9, (2.0 * apart, 0.0)));
                }
                face.corners.push((6, (apart, 0.0)));
                face.corners.push((own, (0.5 * apart, -deep)));
                if let Second::Tied = second {
                    face.tied = Some(6);
                }
            }
            let p = [20.0 * apart, 0.5 * apart, 0.0];
            for half in [2.0 * apart, 0.2 * apart] {
                let cells = [&f, &g].map(|face| Face::cell(face.under(p), half));
                let (_, grown) = asked(&f, &g, (cells[0], cells[1]));
                assert!(
                    grown.is_none(),
                    "{second:?}, {apart:e}, {half:e}: {grown:?}"
                );
            }
        }
    }
}

/// **Two faces that part at the vertex and come back**: one is lifted off
/// the vertex to the far side, so the planes meet across the faces a way
/// out. Cells there that both hold a point of the crossing are never
/// certified, at 3ε and 30ε of lift. Red where a corner's lift off the
/// vertex is not read on the grown cells.
#[test]
fn faces_that_part_at_the_vertex_and_come_back_are_never_certified_there() {
    let about = core::f64::consts::FRAC_PI_2;
    let eps = Tol::witness().eps();
    for angle in [300.0, 1e5].map(|k| k * band().zero()) {
        for lift in [3.0 * eps, 30.0 * eps] {
            let f = Face::fan(0.0, about, (-0.7, 0.6), [2, 3, 20]);
            let g = Face {
                lift: -lift,
                ..Face::fan(-angle, about, (-0.5, 0.8), [4, 5, 40])
            };
            let (a, b) = common(&f, &g).expect("they cross");
            for t in [0.2, 0.5, 0.9] {
                let p = along(a, along(b, a, -1.0), t);
                let far = dot(p, p).sqrt();
                for half in [far / 50.0, far / 3.0, 2.0 * far] {
                    let cells = [&f, &g].map(|face| Face::cell(face.under(p), half));
                    let (_, grown) = asked(&f, &g, (cells[0], cells[1]));
                    assert!(grown.is_none(), "{angle}, {lift:e}, {half:e}: {grown:?}");
                }
            }
        }
    }
}

/// **No pair that shares a run of points is certified in cells that both
/// hold one**, so none that a smaller pair of cells would show to cross.
/// Drawn faces and cells: sectors of every width, a third of them reflex at
/// the vertex, where the least rectangle takes in ground outside the face;
/// planes up to 1.5 rad apart about a line at any heading; cells about a
/// point of the run, at any distance from the vertex and of any width. Red
/// where a grown pair is certified unread.
#[test]
fn no_pair_that_shares_a_run_is_certified_where_its_cells_hold_it() {
    let mut rng = test_utils::fuzz::start("to_vertex");
    for _ in 0..test_utils::fuzz::scaled(200) {
        let tilt = rng.log_uniform(1e-6, 1.5);
        let about = rng.range(0.0, core::f64::consts::TAU);
        let mut sector = |mid: f64| {
            let half = if rng.unit() < 0.33 {
                rng.range(1.65, 2.9)
            } else {
                rng.range(0.05, 1.4)
            };
            (mid - half, mid + half)
        };
        let f = Face::fan(0.0, about, sector(0.0), [2, 3, 20]);
        let g = Face::fan(tilt, about, sector(0.3), [4, 5, 40]);
        let (out, wide) = (rng.log_uniform(1e-7, 0.3), rng.log_uniform(1e-2, 1.0));
        let Some((a, b)) = common(&f, &g) else {
            continue;
        };
        let far = if dot(a, a) > dot(b, b) { a } else { b };
        let p = far.map(|x| x * out);
        let cells = [&f, &g].map(|face| Face::cell(face.under(p), out * wide));
        let (_, grown) = asked(&f, &g, (cells[0], cells[1]));
        assert!(
            grown.is_none(),
            "{f:?} {g:?} share {a:?} to {b:?}, asked about {p:?}: {grown:?}; {}",
            test_utils::fuzz::replay()
        );
    }
}

/// **Asking the corner alone first loses no certificate** ([`Corners`]):
/// cells of drawn faces, about the vertex at every heading, distance and
/// width, are certified grown to it as they are with the corner not asked.
/// Faces that cross along a run out of the vertex and part on its other
/// sides are among them, and faces with more of their boundary in the cell
/// than the corner. Red where the corner is asked in all four quarters
/// whatever the cell reaches into.
#[test]
fn the_corner_alone_answers_for_every_cell_that_holds_it() {
    let mut rng = test_utils::fuzz::start("to_vertex_corner");
    for _ in 0..test_utils::fuzz::scaled(30) {
        let tilt = rng.log_uniform(1e-6, 1.5);
        let about = rng.range(0.0, core::f64::consts::TAU);
        let mut sector = |mid: f64| {
            let half = rng.range(0.05, 2.9);
            (mid - half, mid + half)
        };
        let f = Face::fan(0.0, about, sector(0.0), [2, 3, 20]);
        let g = Face::fan(tilt, about, sector(0.3), [4, 5, 40]);
        let (a, b) = (f.built(), g.built());
        for _ in 0..16 {
            let (out, turn) = (rng.log_uniform(1e-7, 0.9), rng.range(-3.0, 3.0));
            let p = [out * turn.cos(), out * turn.sin(), 0.0];
            let wide = rng.log_uniform(1e-2, 3.0);
            let cells = [&f, &g].map(|face| Face::cell(face.under(p), out * wide));
            let (_, grown, certified) = asked_of(&a, &b, (cells[0], cells[1]));
            assert_eq!(
                grown.is_some(),
                certified,
                "{f:?} {g:?} about {p:?}, {wide} wide; {}",
                test_utils::fuzz::replay()
            );
        }
    }
}

/// **A corner with a curved edge is read grown to its vertex as one of two
/// lines is**: the pair of [`a_pair_beside_its_vertex_is_parted_as_one_that_holds_it`],
/// one edge of either face at the vertex, or of both, bowed out by a tenth of
/// its length. Red where the cells are not grown, or where a vertex with a
/// curved edge is not grown to.
#[test]
fn a_corner_with_a_curved_edge_is_parted_beside_its_vertex() {
    let about = core::f64::consts::FRAC_PI_2;
    let angle = 1e5 * band().zero();
    for bows in [(Some(1.5), None), (None, Some(1.5)), (Some(1.5), Some(1.5))] {
        let f = Face {
            bowed: bows.0,
            ..Face::fan(0.0, about, (-0.7, 0.6), [2, 3, 20])
        };
        let g = Face {
            bowed: bows.1,
            ..Face::fan(-angle, about, (-0.5, 0.8), [4, 5, 40])
        };
        let out = 0.5 * band().escalate() / angle;
        for turn in [-0.45_f64, 0.0, 0.55] {
            let p = [out * turn.cos(), out * turn.sin(), 0.0];
            let cells = [&f, &g].map(|face| Face::cell(face.under(p), out / 50.0));
            let (own, grown) = asked(&f, &g, (cells[0], cells[1]));
            assert!(
                matches!(own, Outcome::Split { .. })
                    && matches!(grown, Some(Outcome::Certified { .. })),
                "{bows:?} at {turn}: {own:?}, {grown:?}"
            );
        }
    }
}
