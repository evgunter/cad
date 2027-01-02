//! **A groove from below that just reaches a pocket's floor** names alike in
//! every order of the members and of the cuts.
//!
//! The groove's tip lies in the floor and runs on past it, so it crosses the
//! floor's rim. A vertex of each operand stands there when the boolean reads
//! the two edges; its output stage joins both edges through that point, and
//! its parting of the floor along the tip divides them there again. The new
//! vertices say which ones they stand for
//! (`topo::BooleanNaming::restood`), so the point is still the touch of the
//! two edges, and not one at which the boolean read nothing.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_notch_that_touches_a_top_names_in_every_order::{alike, held_at, placed};
use crate::blocks::{block, failure, run};
use crate::fixture::{against, axes_at, insert, len, on_frame};

use editor_core::{LoopProgram, Node, ProfileDoc, RecipeNodeId};
use geom_core::Tol;

/// A turn of the whole scene, by its axes `u` and `v`.
type Turn = [[f64; 3]; 2];

const UPRIGHT: Turn = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];

/// `u × v` of `turn`.
fn third([u, v]: Turn) -> [f64; 3] {
    [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ]
}

/// The scene's vector `p` turned by `turn`.
fn by(turn: Turn, p: [f64; 3]) -> [f64; 3] {
    let w = third(turn);
    std::array::from_fn(|i| turn[0][i] * p[0] + turn[1][i] * p[1] + w[i] * p[2])
}

/// Members placed against one root that is none of them, so the whole scene
/// turns.
struct Scene {
    doc: ProfileDoc,
    root: RecipeNodeId,
    turn: Turn,
}

impl Scene {
    fn new(turn: Turn) -> Self {
        let doc = ProfileDoc::empty_derived("a groove to a pocket's floor", Tol::witness());
        let (doc, root) = block(doc, (30.0, 31.0), (30.0, 31.0), 1.0);
        Self { doc, root, turn }
    }

    fn node(&mut self, node: editor_core::AuthoredNode) -> RecipeNodeId {
        let (doc, id) = insert(self.doc.clone(), node);
        self.doc = doc;
        id
    }

    /// `profile` extruded by `h` and stood with its origin at `at`, its axes
    /// along `u` and `v`.
    fn stood(&mut self, profile: RecipeNodeId, h: f64, at: [f64; 3], [u, v]: Turn) -> RecipeNodeId {
        let body = self.node(Node::Extrude {
            profile: profile.into(),
            distance: len(h),
            slide: editor_core::straight(),
        });
        let turn = self.turn;
        let frame = axes_at(by(turn, at), by(turn, u), by(turn, v));
        let (doc, id) = against(self.doc.clone(), self.root, body, &frame);
        self.doc = doc;
        id
    }

    fn polygon(&mut self, points: &[(f64, f64)]) -> RecipeNodeId {
        let (doc, id) = on_frame(
            self.doc.clone(),
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            vec![points.to_vec()],
        );
        self.doc = doc;
        id
    }

    fn block(&mut self, x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> RecipeNodeId {
        let p = self.polygon(&[(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]);
        self.stood(p, z.1 - z.0, [0.0, 0.0, z.0], UPRIGHT)
    }

    /// `points` in x and z, from `y.0` to `y.1`, turned by `degrees` about
    /// the upright through `(3, 3)`.
    fn prism(&mut self, points: &[(f64, f64)], y: (f64, f64), degrees: f64) -> RecipeNodeId {
        let (s, c) = degrees.to_radians().sin_cos();
        let about: Vec<_> = points.iter().map(|&(x, z)| (x - 3.0, z)).collect();
        let p = self.polygon(&about);
        let up = y.1 - 3.0;
        let at = [3.0 - s * up, 3.0 + c * up, 0.0];
        self.stood(p, y.1 - y.0, at, [[c, s, 0.0], [0.0, 0.0, 1.0]])
    }

    /// A round post at `at`, its seams turned by `degrees`.
    fn post(&mut self, at: [f64; 3], r: f64, h: f64, degrees: f64) -> RecipeNodeId {
        let mut profile = crate::fixture::desc(vec![vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)]]);
        profile.loops = vec![
            LoopProgram::Circle {
                centre: [len(0.0), len(0.0)].into(),
                radius: len(r),
            }
            .into(),
        ];
        let p = self.node(Node::Profile(profile));
        let (s, c) = degrees.to_radians().sin_cos();
        self.stood(p, h, at, [[c, s, 0.0], [-s, c, 0.0]])
    }

    fn less(&mut self, from: RecipeNodeId, tool: RecipeNodeId) -> RecipeNodeId {
        self.node(Node::Subtract {
            from: from.into(),
            tool: tool.into(),
        })
    }
}

/// The groove's section, its tip at `(3, 1)`, `w.0` and `w.1` wide to its two
/// sides at `z = -1`.
fn groove(w: (f64, f64)) -> Vec<(f64, f64)> {
    vec![(3.0 - w.0, -1.0), (3.0 + w.1, -1.0), (3.0, 1.0)]
}

/// A block about everything, less the groove.
fn notched(w: (f64, f64)) -> Vec<(f64, f64)> {
    vec![
        (-9.0, -1.0),
        (3.0 - w.0, -1.0),
        (3.0, 1.0),
        (3.0 + w.1, -1.0),
        (15.0, -1.0),
        (15.0, 5.0),
        (-9.0, 5.0),
    ]
}

/// What cuts the pocket into the block `[0,8] × [0,6] × [0,3]`.
#[derive(Clone, Copy, Debug)]
enum Pocket {
    Square,
    /// Its middle's x, and the turn of its seams.
    Round(f64, f64),
}

impl Pocket {
    fn tool(self, s: &mut Scene) -> RecipeNodeId {
        match self {
            Self::Square => s.block((1.0, 7.0), (1.0, 5.0), (1.0, 4.0)),
            Self::Round(x, seams) => s.post([x, 3.0, 1.0], 1.5, 3.0, seams),
        }
    }
}

/// The pocketed block and the notched one, met in both orders.
fn met(s: &mut Scene, pocket: Pocket, w: (f64, f64), degrees: f64) -> [RecipeNodeId; 2] {
    let whole = s.block((0.0, 8.0), (0.0, 6.0), (0.0, 3.0));
    let hole = pocket.tool(s);
    let pocketed = s.less(whole, hole);
    let notched = s.prism(&notched(w), (-9.0, 15.0), degrees);
    [pocketed, notched]
}

/// The tip crosses the floor's rim at two points, each one touch of the two
/// edges. Where they lie on two edges of the rim they have names of their own.
/// Where one arc of it is crossed twice, both edges lie in the body on both
/// sides of either point, so nothing tells the two apart, and they are one tied
/// name (N4).
#[test]
fn a_groove_to_a_pockets_floor_names_in_both_orders() {
    for (label, pocket, rims, tied) in [
        ("a square pocket", Pocket::Square, [1.0, 5.0], false),
        ("a round pocket", Pocket::Round(3.0, 0.0), [1.5, 4.5], false),
        // The seams turned, so that the tip crosses one arc of the rim twice.
        (
            "one arc crossed twice",
            Pocket::Round(3.5, 90.0),
            [1.585786, 4.414214],
            true,
        ),
    ] {
        let mut s = Scene::new(UPRIGHT);
        let members = met(&mut s, pocket, (1.0, 1.0), 0.0);
        let table = alike(label, &s.doc, &members);
        for y in rims {
            assert_eq!(held_at(&table, [3.0, y, 1.0]), [1], "{label}: y = {y}");
        }
        let points = rims.map(|y| vec![format!("{:?}", [3.0, y, 1.0])]);
        let both = table
            .values()
            .any(|stands| points.iter().all(|p| stands.contains(p)));
        assert_eq!(both, tied, "{label}: one name for the two points");
    }
}

/// Slants that differ, a groove askew to the pocket, and the whole scene
/// turned.
#[test]
fn a_groove_to_a_pockets_floor_names_in_every_pose() {
    let turned = [[0.6, 0.0, 0.8], [0.48, 0.8, -0.36]];
    for (turn, w, degrees) in [
        (UPRIGHT, (0.4, 1.7), 0.0),
        (UPRIGHT, (1.0, 1.0), 20.0),
        (turned, (1.0, 1.0), 0.0),
        (turned, (0.7, 1.2), -35.0),
    ] {
        let mut s = Scene::new(turn);
        let members = met(&mut s, Pocket::Square, w, degrees);
        alike(&format!("{turn:?} {w:?} {degrees}"), &s.doc, &members);
    }
}

/// The pocket and the groove cut in either sequence: each names, and leaves as
/// many names.
#[test]
fn a_groove_cut_to_a_pockets_floor_names_in_either_sequence() {
    let mut s = Scene::new(UPRIGHT);
    let whole = s.block((0.0, 8.0), (0.0, 6.0), (0.0, 3.0));
    let hole = Pocket::Square.tool(&mut s);
    let v = s.prism(&groove((1.0, 1.0)), (-1.0, 7.0), 0.0);
    let mut counts = Vec::new();
    for [first, then] in [[hole, v], [v, hole]] {
        let once = s.less(whole, first);
        let twice = s.less(once, then);
        let ev = run(&s.doc);
        assert!(failure(&ev, twice).is_none(), "{:?}", failure(&ev, twice));
        counts.push(placed(&ev, twice).len());
    }
    assert_eq!(counts[0], counts[1], "one body, as many names");
}

/// A tip run the other way crosses one arc of the rim twice too, and each
/// crossing is a touch of the two edges.
#[test]
fn a_groove_run_the_other_way_names_in_both_orders() {
    let mut s = Scene::new(UPRIGHT);
    let members = met(&mut s, Pocket::Round(3.5, 90.0), (0.7, 1.2), 180.0);
    let table = alike("run the other way", &s.doc, &members);
    for y in [1.585786, 4.414214] {
        assert_eq!(held_at(&table, [3.0, y, 1.0]), [1], "y = {y}");
    }
}

/// **A tip that only just cuts a round floor** names alike in both orders
/// where it is past the band, its two crossings of the rim a hair apart, and
/// refuses at the boolean, with its own words, within it.
#[test]
fn a_tip_that_only_just_cuts_a_round_floor_names_or_refuses_in_true_words() {
    let eps = Tol::witness().eps();
    // The rim stands past the tip by `by`.
    let scene = |by: f64| {
        let mut s = Scene::new(UPRIGHT);
        let members = met(&mut s, Pocket::Round(4.5 - by, 90.0), (0.7, 1.2), 0.0);
        (s, members)
    };
    let (s, members) = scene(20.0 * eps);
    alike("past the band", &s.doc, &members);
    let (s, [p, q]) = scene(5.0 * eps);
    for order in [[p, q], [q, p]] {
        let (doc, n) = insert(
            s.doc.clone(),
            Node::Intersect {
                members: editor_core::Bodies::spelled(order.map(Into::into).to_vec()),
            },
        );
        let ev = run(&doc);
        let refused = failure(&ev, n).expect("within the band, the boolean refuses");
        let why = refused.to_string();
        assert!(
            why.starts_with("the Boolean op refused") && why.contains("ambiguity band"),
            "{why}"
        );
    }
}

/// With a third member that leaves the tip whole, in all six orders.
#[test]
fn a_third_member_beside_a_groove_names_in_every_order() {
    let mut s = Scene::new(UPRIGHT);
    let [p, q] = met(&mut s, Pocket::Square, (1.0, 1.0), 0.0);
    let third = s.block((-1.0, 5.0), (-1.0, 7.0), (-1.0, 4.0));
    let table = alike("three members", &s.doc, &[p, q, third]);
    for y in [1.0, 5.0] {
        assert_eq!(held_at(&table, [3.0, y, 1.0]), [1], "y = {y}");
    }
}
