//! **A vertex shared alone that a face passes more than once, a curved wall
//! there** ([`read_visits`]): vertex 1, at the origin, with the partner a
//! face that passes it once. A plane face passed twice is several faces of
//! [`cut_corner_rows`] in one plane under one loop, so every certificate is
//! held to that module's closed-form common points, found visit by visit:
//! none where nothing is moved, and else none outside what one of the
//! pieces the certificate was read on grants ([`held`]).

use core::f64::consts::{FRAC_PI_2, PI};

use super::cut_corner_rows::{Arm, Drawn, Face, Pair, V, held};
use super::*;

const X: V = [1.0, 0.0, 0.0];
const Y: V = [0.0, 1.0, 0.0];
const Z: V = [0.0, 0.0, 1.0];

/// The visit of the floor `z = 0` from the arm `out` round to `into`,
/// headings in degrees.
fn visit((out, bent): Arm, (into, bends): Arm) -> Face {
    Face {
        u: X,
        w: Y,
        out: (out.to_radians(), bent),
        into: (into.to_radians(), bends),
        shift: [0.0; 3],
        apart: [0.0; 2],
    }
}

/// The wall standing on the floor's heading `deg`, its lower rim 10° under
/// the floor: it meets the floor along that heading.
fn wall(deg: f64) -> Face {
    let (s, c) = deg.to_radians().sin_cos();
    Face {
        u: [c, s, 0.0],
        w: Z,
        out: (-10.0_f64.to_radians(), 0.3),
        into: (FRAC_PI_2, -0.3),
        shift: [0.0; 3],
        apart: [0.0; 2],
    }
}

/// How the visits are told: by one loop, or each by a loop of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Loops {
    One,
    Each,
}

/// The face whose loops pass the vertex once a visit, its walls two a
/// visit in order.
fn passed(visits: &[Face], loops: Loops, key: u64) -> (Surface<Interval>, Boundary) {
    let built: Vec<_> = (key..)
        .step_by(20)
        .zip(visits)
        .map(|(k, f)| f.built((k, k + 1)))
        .collect();
    let surface = built[0].0.clone();
    let rows: Vec<Vec<Step>> = (0..visits.len())
        .map(|k| vec![(2 * k, false), (2 * k + 1, true)])
        .collect();
    let walk = match loops {
        Loops::One => Walk::ringless(rows.concat()),
        Loops::Each => Walk {
            outer: rows[0].clone(),
            rings: rows[1..].to_vec(),
            visit: None,
        },
    };
    let mut whole = Boundary {
        sense: geom_brep::FaceSense::ALONG,
        walk: Some(walk),
        ..Boundary::default()
    };
    for (_, b) in built {
        whole.edges.extend(b.edges);
        whole.vertices.extend(b.vertices);
    }
    (surface, with_facts(whole))
}

fn with_facts(b: Boundary) -> Boundary {
    b.with_tier_3_read()
}

fn walls_and_vertex_1(n: usize) -> Local {
    Local {
        edges: (0..n).collect(),
        vertices: vec![vertex(1)],
    }
}

fn alone() -> Near {
    Near {
        edges: Vec::new(),
        vertices: vec![vertex(1)],
    }
}

/// Whether the cells `±half` are certified, alike either face first.
fn told(
    f: &(Surface<Interval>, Boundary),
    g: &(Surface<Interval>, Boundary),
    (cu, cv): ((f64, f64), (f64, f64)),
    half: f64,
) -> bool {
    let about = (-half, half);
    let (lf, lg) = (
        walls_and_vertex_1(f.1.edges.len()),
        walls_and_vertex_1(g.1.edges.len()),
    );
    let (x, y) = (
        cell_keyed(1, f, &lf, cu, cv),
        cell_keyed(2, g, &lg, about, about),
    );
    let [a, b] = [(&x, &y), (&y, &x)].map(|(x, y)| {
        matches!(
            certify_pair(x, y, &alone(), band()),
            Outcome::Certified { .. }
        )
    });
    assert_eq!(a, b, "either face first");
    a
}

/// Whether some visit meets `g` within a cell of [`HALF`].
fn meet(visits: &[Face], g: &Face) -> bool {
    visits
        .iter()
        .any(|f| !Pair { f, g, half: HALF }.common().is_empty())
}

const HALF: f64 = 0.01;

/// Whether the pair is certified in cells `±HALF`. The points a certificate
/// leaves common, found visit by visit, are held to the pieces it was read
/// on ([`held`]).
fn certified_as(visits: &[Face], g: &Face, loops: Loops) -> bool {
    let about = (-HALF, HALF);
    let (f, h) = (passed(visits, loops, 10), g.built((500, 501)));
    let got = told(&f, &h, (about, about), HALF);
    let common: Vec<_> = visits
        .iter()
        .flat_map(|f| Pair { f, g, half: HALF }.common())
        .collect();
    if got && !common.is_empty() {
        let (lf, lg) = (walls_and_vertex_1(f.1.edges.len()), walls_and_vertex_1(2));
        let (x, y) = (
            cell_keyed(1, &f, &lf, about, about),
            cell_keyed(2, &h, &lg, about, about),
        );
        held(&(visits, g), &common, &x, &y, &alone());
    }
    got
}

/// [`certified_as`] of faces none of which is moved: a certificate leaves
/// no common point.
fn certified(visits: &[Face], g: &Face) -> bool {
    let got = certified_as(visits, g, Loops::One);
    assert_eq!(got, certified_as(visits, g, Loops::Each), "one loop or two");
    assert!(!(got && meet(visits, g)), "certified, and the faces meet");
    got
}

/// What the floor's cell `±half` is presented as.
fn presented(f: &(Surface<Interval>, Boundary), local: &Local, half: f64) -> Result<usize, Read> {
    presented_near(f, local, half, &[])
}

/// [`presented`], the walls `edges` shared.
fn presented_near(
    f: &(Surface<Interval>, Boundary),
    local: &Local,
    half: f64,
    edges: &[usize],
) -> Result<usize, Read> {
    let about = (-half, half);
    let piece = cell_keyed(1, f, local, about, about);
    match present(
        &piece,
        edges,
        &[vertex(1)],
        band(),
        &Poses::of(&FacePoses::default()),
    ) {
        Ok(p) => Ok(p.pieces().len()),
        Err(e) => Err(read(Err(e))),
    }
}

/// Two visits of 60°, an arc in each, with 60° between them.
fn two() -> [Face; 2] {
    [
        visit((0.0, 0.0), (60.0, 0.6)),
        visit((120.0, -0.8), (180.0, 0.5)),
    ]
}

/// **A partner off both visits is parted, one between them included, and
/// one that runs into either is not**, however the visits are looped. Red
/// if a visit is left out, or if the pair is asked for one separator of all.
#[test]
fn a_partner_is_parted_off_every_visit_and_refused_in_any() {
    for heading in [90.0, 210.0, 270.0, 330.0] {
        assert!(certified(&two(), &wall(heading)), "{heading}°");
    }
    for (heading, which) in [(20.0, 0), (45.0, 0), (135.0, 1), (165.0, 1)] {
        let hit = two().map(|f| meet(&[f], &wall(heading)));
        assert_eq!(hit, [which == 0, which == 1], "{heading}° meets one visit");
        assert!(!certified(&two(), &wall(heading)), "{heading}°");
    }
}

/// **A visit of two lines beside one with an arc, and a third visit.**
#[test]
fn a_visit_of_two_lines_and_a_third_visit_are_read() {
    let three = [
        visit((0.0, 0.0), (40.0, 0.0)),
        visit((100.0, 0.0), (140.0, 0.7)),
        visit((220.0, 0.4), (260.0, -0.4)),
    ];
    for heading in [70.0, 180.0, 310.0] {
        assert!(certified(&three, &wall(heading)), "{heading}°");
    }
    for heading in [20.0, 120.0, 240.0] {
        assert!(meet(&three, &wall(heading)), "{heading}° crosses");
        assert!(!certified(&three, &wall(heading)), "{heading}°");
    }
}

/// **A partner between two visits that meets a wall bending into it is not
/// parted.** At 46.5° it is off both visits at the vertex, and the first
/// visit's arc, leaving at 45°, reaches it 9 mm out. With that arc bending
/// away, a partner further round is parted.
#[test]
fn a_partner_between_two_visits_that_a_wall_bends_onto_is_refused() {
    let bent = |k: f64| {
        [
            visit((0.0, 0.0), (45.0, k)),
            visit((120.0, -0.8), (180.0, 0.5)),
        ]
    };
    assert!(!meet(&bent(0.0), &wall(46.5)), "off a straight wall");
    assert!(meet(&bent(6.0), &wall(46.5)), "the arc crosses the partner");
    assert!(!certified(&bent(6.0), &wall(46.5)));
    assert!(certified(&bent(-6.0), &wall(75.0)), "it bends away");
}

/// **A visit whose corner is reflex or undecided refuses the face**, and is
/// not left out. Beside a visit of two arcs, a line running on into a tangent
/// arc, or past it, is refused for good at every width: no cell reads that
/// corner. Beside a visit with a line the refusal is the walls' own together,
/// which a line beside an arc leaves to a smaller cell. Red at the straight
/// angle if a visit's own `Local` is taken for the cell's.
#[test]
fn a_visit_that_is_no_convex_corner_refuses_the_face() {
    let local = walls_and_vertex_1(4);
    let arcs = visit((250.0, 0.4), (300.0, 0.5));
    let lined = visit((250.0, 0.0), (300.0, 0.5));
    for half in [HALF, 1e-3 * HALF, 1e-6 * HALF] {
        let beside = |into: f64, other: Face| {
            let f = passed(&[visit((0.0, 0.0), (into, 0.5)), other], Loops::One, 10);
            presented(&f, &local, half)
        };
        for (other, refused) in [(arcs, Read::Structural), (lined, Read::Local)] {
            assert_eq!(beside(150.0, other), Ok(2), "both convex");
            for into in [180.0, 200.0] {
                assert_eq!(beside(into, other).as_ref(), Err(&refused), "{into}°");
            }
        }
    }
}

/// **Two lines at any angle are a visit read**, one past a straight angle
/// included, beside a visit with an arc: a partner in the reflex sector is
/// refused and one outside both is parted.
#[test]
fn a_reflex_visit_of_two_lines_is_read() {
    let visits = [
        visit((0.0, 0.0), (200.0, 0.0)),
        visit((250.0, 0.4), (300.0, 0.5)),
    ];
    for heading in [225.0, 330.0] {
        assert!(certified(&visits, &wall(heading)), "{heading}°");
    }
    for heading in [100.0, 190.0, 275.0] {
        assert!(!certified(&visits, &wall(heading)), "{heading}°");
    }
}

/// The cell `±half` as the walk makes it: its local boundary what its ball
/// reaches.
fn walked(f: &(Surface<Interval>, Boundary), half: f64) -> (Local, Ball) {
    let about = (-half, half);
    let ball = chart_ball(&f.0, about, about);
    (Local::of(&f.1, ball, band()), ball)
}

/// What a pair of cells `±half` is told, each as the walk makes it.
fn asked(
    f: &(Surface<Interval>, Boundary),
    g: &(Surface<Interval>, Boundary),
    half: f64,
) -> Outcome {
    let about = (-half, half);
    let ((lf, bf), (lg, bg)) = (walked(f, half), walked(g, half));
    let x = Piece {
        ball: bf,
        ..cell_keyed(1, f, &lf, about, about)
    };
    let y = Piece {
        ball: bg,
        ..cell_keyed(2, g, &lg, about, about)
    };
    certify_pair(&x, &y, &alone(), band())
}

/// **Two faces that both pass the vertex twice are split where a cell holds
/// their walls' far ends too, or a wall elsewhere, and certified in a smaller
/// one.** Where a visit of each is a straight angle no cell reads the vertex,
/// and the wide cell refuses for good. Red, with the wall elsewhere, if
/// [`unread_corners`] does not credit the visits; and red if it credits one no
/// cell reads.
#[test]
fn a_wide_cell_waits_for_the_visits_a_small_one_reads() {
    let upright = |visits: [Face; 2]| visits.map(|f| Face { u: Y, w: Z, ..f });
    // A rim of the face 0.35 m from the vertex, off both visits.
    let walled = |(surface, mut b): (Surface<Interval>, Boundary), key: u64| {
        let Surface::Plane { frame } = surface else {
            panic!("a plane");
        };
        let p = |u: f64, v: f64| {
            frame.origin() + frame.u_ref() * iv0(0.35 * u) + frame.v_ref() * iv0(0.35 * v)
        };
        let mut rim = b.edges[0].clone();
        rim.key = edge(key);
        rim.arc = Some(run_edge(chord_segment(p(-0.1, -1.0), p(0.1, -1.0))));
        rim.ends = [vertex(key), vertex(key + 1)];
        b.edges.push(rim);
        (surface, with_facts(b))
    };
    let floor = passed(&two(), Loops::One, 10);
    let across = passed(
        &upright([
            visit((60.0, 0.4), (120.0, 0.6)),
            visit((240.0, 0.5), (300.0, -0.4)),
        ]),
        Loops::One,
        500,
    );
    let walled_too = (walled(floor.clone(), 90), walled(across.clone(), 590));
    for (floor, across) in [&(floor, across), &walled_too] {
        for half in [0.6, 0.5, 0.4] {
            let got = asked(floor, across, half);
            assert!(matches!(got, Outcome::Split { .. }), "±{half}: {got:?}");
        }
        for half in [0.1, HALF] {
            let got = asked(floor, across, half);
            assert!(matches!(got, Outcome::Certified { .. }), "±{half}: {got:?}");
        }
    }
    let straight = |out: f64| {
        [
            visit((out, 0.4), (out + 180.0, 0.4)),
            visit((out + 220.0, 0.5), (out + 260.0, -0.4)),
        ]
    };
    let floor = walled(passed(&straight(0.0), Loops::One, 10), 90);
    let across = walled(passed(&upright(straight(10.0)), Loops::One, 500), 590);
    for half in [0.6, HALF] {
        let got = asked(&floor, &across, half);
        assert!(matches!(got, Outcome::Refuse(_)), "±{half}: {got:?}");
    }
}

/// **A wall that leaves its own visit's quadrant in the cell refuses it**,
/// and a smaller cell reads it: an arc turning 21° over the cell, past the
/// 14° its quadrant leans.
#[test]
fn a_wall_bending_out_of_its_visits_quadrant_waits_for_a_smaller_cell() {
    let local = walls_and_vertex_1(4);
    let f = passed(
        &[
            visit((0.0, 0.0), (60.0, 0.6)),
            visit((120.0, 0.5), (180.0, 6.0)),
        ],
        Loops::One,
        10,
    );
    assert_eq!(presented(&f, &local, 0.06), Err(Read::Local), "a wide cell");
    assert_eq!(presented(&f, &local, HALF), Ok(2), "a small one");
}

/// **A wall on no visit refuses**: one ending at the vertex that no loop
/// passes, a face whose loops were not kept, one near the vertex the cell
/// lists, and one it does not list but a visit's region reaches; and so
/// does a second vertex a region reaches. The same wall and vertex half a
/// metre off are not in reach.
#[test]
fn a_wall_on_no_visit_or_a_second_vertex_in_reach_refuses() {
    let four = walls_and_vertex_1(4);
    let five = walls_and_vertex_1(5);
    let f = || passed(&two(), Loops::One, 10);
    assert_eq!(presented(&f(), &four, HALF), Ok(2), "as it stands");

    let mut unlooped = f();
    unlooped.1.walk = None;
    assert_eq!(
        presented(&unlooped, &four, HALF),
        Err(Read::Structural),
        "no loops"
    );

    let mut stray = f();
    let one = visit((270.0, 0.0), (300.0, 0.0)).built((90, 91));
    stray.1.edges.push(one.1.edges[0].clone());
    assert_eq!(
        presented(&stray, &five, HALF),
        Err(Read::Structural),
        "at the vertex"
    );

    // Upright, 2% of the cell past its side.
    let beside = |x: f64| {
        let mut f = f();
        let mut rim = one.1.edges[0].clone();
        let p = |y: f64| Point3::new(iv0(x), iv0(y), iv0(0.0));
        rim.arc = Some(run_edge(chord_segment(p(-HALF), p(HALF))));
        rim.ends = [vertex(91), vertex(92)];
        f.1.edges.push(rim);
        f
    };
    assert_eq!(
        presented(&beside(0.0), &five, HALF),
        Err(Read::Local),
        "listed"
    );
    assert_eq!(
        presented(&beside(1.02 * HALF), &four, HALF),
        Err(Read::Local),
        "reached"
    );
    assert_eq!(presented(&beside(0.5), &four, HALF), Ok(2), "far off");

    let pricked = |x: f64| {
        let mut f = f();
        let p = Point3::new(iv0(x), iv0(0.0), iv0(0.0));
        f.1.vertices.insert(vertex(93), p);
        f
    };
    assert_eq!(
        presented(&pricked(1.02 * HALF), &four, HALF),
        Err(Read::Local),
        "a vertex reached"
    );
    assert_eq!(presented(&pricked(0.5), &four, HALF), Ok(2), "far off");
}

/// **A wall the pair shares is no visit's**: the vertex is not shared alone,
/// whichever of the four it is.
#[test]
fn a_shared_wall_at_the_vertex_is_not_read_by_visits() {
    let (f, four) = (passed(&two(), Loops::One, 10), walls_and_vertex_1(4));
    for shared in 0..4 {
        let got = presented_near(&f, &four, HALF, &[shared]);
        assert_eq!(got, Err(Read::Structural), "wall {shared}");
    }
}

/// **The visits are told only where each use of each wall is made by one of
/// them** ([`Boundary::visits_by`]). Each half of the count is red alone: a
/// use made twice, with every use made; and as many made as there are, with
/// one never made. So is a wall that ends elsewhere, and one with both its
/// ends at the vertex.
#[test]
fn visits_are_told_only_where_they_account_for_the_walls() {
    let four = [0, 1, 2, 3];
    let looped = |rows: &[Step]| {
        let mut b = passed(&two(), Loops::One, 10).1;
        b.walk = Some(Walk::ringless(rows.to_vec()));
        b
    };
    let told = |b: &Boundary, walls: &[usize]| b.visits_by(walls, vertex(1)).map(|v| v.len());
    let (first, second) = ([(0, false), (1, true)], [(2, false), (3, true)]);
    assert_eq!(told(&looped(&[first, second].concat()), &four), Some(2));
    let twice = looped(&[first, second, first].concat());
    assert_eq!(told(&twice, &four), None, "a visit made twice");
    let never = looped(&[first, first].concat());
    assert_eq!(told(&never, &four), None, "one made twice, one never");
    let run_back = looped(&[first, [(3, false), (2, true)]].concat());
    assert_eq!(told(&run_back, &four), None, "uses the walls do not make");

    let with = |ends: [VertexKey; 2]| {
        let mut b = looped(&[first, second].concat());
        let mut wall = b.edges[1].clone();
        (wall.key, wall.ends) = (edge(90), ends);
        b.edges.push(wall);
        b
    };
    let far = with([vertex(91), vertex(92)]);
    assert_eq!(
        told(&far, &[0, 1, 2, 3, 4]),
        None,
        "one that ends elsewhere"
    );
    let mut round = with([vertex(1), vertex(1)]);
    round.walk = Some(Walk {
        outer: [first, second].concat(),
        rings: vec![vec![(4, true)]],
        visit: None,
    });
    assert_eq!(told(&round, &[0, 1, 2, 3, 4]), None, "one closed there");
}

/// **Two visits whose sectors overlap within the band hide nothing**: the
/// second starts `0.5·Kε` short of the first's end over the cell, or a
/// degree short of it. A partner in the overlap, or in either sector, is
/// refused, and one off both is parted. That the face's walls cross is tier
/// 3's to refuse.
#[test]
fn visits_overlapping_within_the_band_part_no_partner_in_them() {
    let thin = (0.5 * band().escalate() / HALF).to_degrees();
    for over in [thin, 1.0] {
        let visits = [
            visit((0.0, 0.0), (60.0, 0.6)),
            visit((60.0 - over, 0.6), (120.0, 0.5)),
        ];
        for heading in [30.0, 60.0 - 0.5 * over, 90.0] {
            assert!(!certified(&visits, &wall(heading)), "{over}: {heading}°");
        }
        assert!(certified(&visits, &wall(200.0)), "{over}: off both");
    }
}

/// **A visit whose wall dips across another visit's wall is held where it
/// dips.** The second's arc leaves at 62° and crosses the first's line, at
/// 60°, 7 mm out. A partner standing at 61° is off both visits at the
/// vertex and in the second's from 3.5 mm on: refused. One off both is
/// parted.
#[test]
fn a_wall_dipping_across_another_visits_hides_no_partner() {
    let visits = [
        visit((0.0, 0.6), (60.0, 0.0)),
        visit((62.0, -10.0), (120.0, 0.5)),
    ];
    assert!(!meet(&visits[..1], &wall(61.0)), "off the first");
    assert!(meet(&visits, &wall(61.0)), "in the second's dip");
    assert!(!certified(&visits, &wall(61.0)));
    assert!(certified(&visits, &wall(200.0)), "off both");
}

/// **Each visit's corner is held within ε of the vertex on its own.** Slid
/// apart by `0.9ε` each, `1.8ε` between them, both are read and the
/// partner is parted, its common points inside one visit's grant; either
/// slid `1.2ε` is refused, the other at the vertex.
#[test]
fn each_visits_corner_is_held_within_eps_and_they_do_not_add() {
    let eps = Tol::witness().eps();
    let slid = |a: f64, b: f64| {
        let [f, g] = two();
        [f.posed([a * eps, 0.0], 0.0), g.posed([-b * eps, 0.0], 0.0)]
    };
    for heading in [90.0, 270.0] {
        let ask = |a, b| certified_as(&slid(a, b), &wall(heading), Loops::One);
        assert!(ask(0.9, 0.9), "{heading}°: 0.9ε each");
        assert!(ask(-0.9, -0.9), "{heading}°: toward one another");
        assert!(!ask(1.2, 0.0), "{heading}°: the first 1.2ε");
        assert!(!ask(0.0, 1.2), "{heading}°: the second 1.2ε");
    }
}

/// **Each visit's quadrant is read over the other visits' corners too**,
/// which stand apart by their slides: in a cell a thousandth of ε wide, each
/// visit's quadrant has a side running toward the other's corner, `1.8ε` off,
/// and reaches it. Red if the cell the quadrants are asked over does not hold
/// every corner.
#[test]
fn a_visits_quadrant_is_read_over_the_other_visits_corners() {
    let eps = Tol::witness().eps();
    let [f, g] = [
        visit((0.0, 0.4), (60.0, 0.6)),
        visit((120.0, -0.8), (180.0, 0.5)),
    ];
    let slid = [
        f.posed([-0.9 * eps, 0.0], 0.0),
        g.posed([0.9 * eps, 0.0], 0.0),
    ];
    let f = passed(&slid, Loops::One, 10);
    let (four, about) = (walls_and_vertex_1(4), (-1e-3 * eps, 1e-3 * eps));
    let x = cell_keyed(1, &f, &four, about, about);
    let none = FacePoses::default();
    let poses = Poses::of(&none);
    let got = present(&x, &[], &[vertex(1)], band(), &poses).unwrap();
    let pieces = got.pieces();
    assert_eq!(pieces.len(), 2);
    for q in pieces {
        let Map::Affine { a, b, .. } = q.map else {
            panic!("a quadrant");
        };
        let long = |w: [Interval; 2]| mid((w[0].powi(2) + w[1].powi(2)).sqrt());
        let widest = (q.x.1 * long(a)).max(q.y.1 * long(b));
        assert!(widest > 1.7 * eps, "{widest:e} m along an axis");
    }
}

/// **No certificate over drawn visits lets a common point past one visit's
/// grant**: two or three visits in sectors of their own, bends to 1/m, each
/// slid up to 1.3ε by itself, against a drawn convex face lifted and slid
/// as far. The seed is fixed since the counts are its witness: enough are
/// parted, and enough of those share points.
#[test]
fn drawn_visits_moved_within_eps_meet_only_inside_one_visits_grant() {
    let eps = Tol::witness().eps();
    let mut draw = Drawn(0x51ed_270b_9f3c_a6d5);
    let (mut parted, mut sharing) = (0, 0);
    for k in 0..60 {
        let (u, w) = draw.plane();
        let count = if k % 3 == 0 { 3 } else { 2 };
        #[allow(clippy::cast_precision_loss)]
        let slot = 2.0 * PI / count as f64;
        let turn = draw.of(0.0, 2.0 * PI);
        let visits: Vec<Face> = (0..count)
            .map(|i| {
                #[allow(clippy::cast_precision_loss)]
                let start = slot.mul_add(i as f64, turn) + draw.of(0.0, 0.3 * slot);
                Face {
                    u,
                    w,
                    out: (start, draw.of(-1.0, 1.0)),
                    into: (start + draw.of(0.1, 0.6 * slot), draw.of(-1.0, 1.0)),
                    shift: [0.0; 3],
                    apart: [0.0; 2],
                }
                .posed(draw.slide(1.3 * eps), 0.0)
            })
            .collect();
        let (u, w) = draw.plane();
        let start = draw.of(0.0, 2.0 * PI);
        let g = Face {
            u,
            w,
            out: (start, draw.of(-1.0, 1.0)),
            into: (start + draw.of(0.2, 2.0), draw.of(-1.0, 1.0)),
            shift: [0.0; 3],
            apart: [0.0; 2],
        }
        .posed(draw.slide(1.3 * eps), draw.of(-1.3, 1.3) * eps);
        if certified_as(&visits, &g, Loops::One) {
            parted += 1;
            sharing += usize::from(meet(&visits, &g));
        }
    }
    assert!(
        parted >= 8 && sharing >= 2,
        "{parted} parted, {sharing} meet"
    );
}

/// The cylinder's face passed twice at `(1, ½)`: up and left of it, and
/// down and right, each between the ruling and the parallel there.
fn passed_on_the_cylinder(visits: &[(bool, bool)]) -> (Surface<Interval>, Boundary) {
    passed_with_rows_turned(visits, 0.0)
}

/// [`passed_on_the_cylinder`], each parallel's row after the first visit's
/// stored `turns` whole turns further round.
fn passed_with_rows_turned(visits: &[(bool, bool)], turns: f64) -> (Surface<Interval>, Boundary) {
    let mut whole = Boundary {
        sense: geom_brep::FaceSense::ALONG,
        extent: Some([(0.0, 2.0), (0.0, 1.0)]),
        ..Boundary::default()
    };
    let mut rows = Vec::new();
    for (k, &(up, left)) in (0_u64..).zip(visits) {
        let b = vertex_quadrant(10 + 10 * k, up, left, geom_brep::FaceSense::ALONG, None);
        let keyed = |v: VertexKey| {
            let far = |n: u64| (v == vertex(n)).then(|| vertex(n + 10 * (k + 1)));
            far(2).or_else(|| far(3)).unwrap_or(v)
        };
        whole
            .vertices
            .extend(b.vertices.into_iter().map(|(v, p)| (keyed(v), p)));
        let first = whole.edges.len();
        for (i, mut rim) in b.edges.into_iter().enumerate() {
            rim.ends = rim.ends.map(keyed);
            if k > 0 && i == 1 {
                let (_, (t0, t1)) = rim.over().unwrap();
                let row = harmonic([turns * TURN, 0.5], 1.0, (0.0, 0.0, 0.0));
                rim.uses = harmonic_rim(0, [1, 3], row, (mid(*t0), mid(*t1))).uses;
            }
            // The parallel is run toward the vertex.
            rim.uses[0].plus = i == 0 || left;
            whole.edges.push(rim);
        }
        rows.extend([(first + 1, left), (first, true)]);
    }
    whole.walk = Some(Walk::ringless(rows));
    (cylinder(), with_facts(whole))
}

/// The plane face at `(1, ½)` holding the cylinder's outward normal and the
/// tangent `deg` from the parallel's way toward the ruling's, 60° either
/// side of that tangent: it meets the cylinder along that tangent's way.
fn fin(deg: f64) -> (Surface<Interval>, Boundary) {
    let (s1, c1) = 1.0_f64.sin_cos();
    let (s, c) = deg.to_radians().sin_cos();
    let (surface, mut b) = Face {
        u: [-s1 * c, c1 * c, s],
        w: [c1, s1, 0.0],
        out: (-PI / 3.0, 0.3),
        into: (PI / 3.0, -0.3),
        shift: [c1, s1, 0.5],
        apart: [0.0; 2],
    }
    .built((500, 501));
    b.vertices.insert(vertex(1), on_cyl(1.0, 0.5));
    (surface, with_facts(b))
}

/// **On a cylinder a fin off both visits is parted, one between them
/// included, and one along either is not.** The visits are up and left of
/// the vertex, and down and right; a face of the first alone is parted from
/// the fin along the second.
#[test]
fn a_cylinders_two_visits_part_a_fin_between_them_and_none_along_either() {
    let cell = ((0.98, 1.02), (0.48, 0.52));
    // `u` falls to the left: 135° is up and left, 315° down and right.
    // Red with a row stored a turn away if the visits' corners are not taken
    // on one copy.
    for turns in [0.0, 1.0, -1.0] {
        let two = passed_with_rows_turned(&[(true, true), (false, false)], turns);
        for deg in [45.0, 225.0] {
            assert!(told(&two, &fin(deg), cell, HALF), "{turns}: {deg}°");
        }
        for deg in [120.0, 135.0, 300.0, 315.0] {
            assert!(!told(&two, &fin(deg), cell, HALF), "{turns}: {deg}°");
        }
    }
    let one = passed_on_the_cylinder(&[(true, true)]);
    assert!(told(&one, &fin(315.0), cell, HALF), "the first visit alone");
    assert!(!told(&one, &fin(135.0), cell, HALF), "along it");
}
