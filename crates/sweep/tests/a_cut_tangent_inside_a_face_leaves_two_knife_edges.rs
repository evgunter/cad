//! **A cut tangent to a face from inside leaves two knife edges on the
//! line.** A plate less a rod that touches the plate's top from below,
//! the rod's own edge on the line: the material beside the line is a thin
//! wedge on each side, each bounded by an edge of its own, top | wall.
//! The two edges are a zero-area ring of the top where the line ends
//! inside it, a slit of its outline where one end reaches the outline,
//! and divide it where both do. A rod resting on the top from above
//! leaves the wedges void, and the two faces keep one record.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::two_knife_edges_on_a_tangent_line::{POSES, Pose, disc, tol};
use core::f64::consts::PI;
use sweep::test_support::at_rest;
use topo::{
    AtRestBody, Body, BooleanBody, BooleanError, BooleanResult, Cell, validate_pseudomanifold,
};

/// The plate `x ∈ [−2, 2]`, `y ∈ [−3, 0]`, `z ∈ [0, 4]`.
fn plate(pose: Pose) -> AtRestBody<f64> {
    let outline = [
        (-2.0, -3.0, 0.0),
        (2.0, -3.0, 0.0),
        (2.0, 0.0, 0.0),
        (-2.0, 0.0, 0.0),
    ];
    at_rest(&pose.prism(&outline, (0.0, 4.0)), tol())
}

/// The unit rod touching the plate's top from below, a vertex of its
/// outline on the line, over `z`.
fn rod(pose: Pose, z: (f64, f64)) -> AtRestBody<f64> {
    at_rest(&pose.prism(&disc(1.0), z), tol())
}

/// How often two edges, and a face and a face, are on `b`'s records.
fn recorded(b: &BooleanBody<f64>) -> (usize, usize) {
    let count = |want: fn(&[Cell; 2]) -> bool| {
        let rows = b.contacts().rows();
        rows.iter().filter(|r| want(&r.record.cells())).count()
    };
    (
        count(|c| matches!(c, [Cell::Edge(_), Cell::Edge(_)])),
        count(|c| matches!(c, [Cell::Face(_), Cell::Face(_)])),
    )
}

/// `got` at its closed form `want`, sound at tier 3′ and meshed
/// watertight.
fn sound(
    what: &str,
    got: Result<BooleanResult<f64>, BooleanError>,
    want: f64,
) -> Result<BooleanBody<f64>, String> {
    let b = match got {
        Ok(BooleanResult::Body(b)) => b,
        other => return Err(format!("{what}: {other:?}").chars().take(600).collect()),
    };
    let volume = topo::test_support::pinned_volume(what, &b.body, tol()).volume;
    if (volume - want).abs() > 1e-9 * want {
        return Err(format!("{what}: volume {volume}, want {want}"));
    }
    let body: &Body<f64> = &b.body;
    validate_pseudomanifold(body, b.contacts(), tol())
        .map_err(|e| format!("{what}: tier 3′ {e:?}"))?;
    let mesh = mesh::tessellate(&b.body, 5e-3 * want.cbrt(), tol())
        .map_err(|e| format!("{what}: mesh {e:?}"))?;
    mesh::validate::check_mesh(&mesh).map_err(|e| format!("{what}: mesh {e:?}"))?;
    Ok(b)
}

/// The three ways a line lies in the top, by the rod's reach: the length
/// of rod inside the plate.
const REACHES: [(&str, (f64, f64), f64); 3] = [
    ("a ring", (1.0, 3.0), 2.0),
    ("a slit", (-1.0, 2.0), 2.0),
    ("a division", (-1.0, 5.0), 4.0),
];

/// **Plate less rod is two edges and no face–face record**, at its closed
/// form, whichever way the line lies in the top, and holds under a second
/// cut away from the line.
#[test]
fn a_plate_less_a_rod_tangent_inside_its_top_is_two_knife_edges() {
    let mut failed = Vec::new();
    for pose in POSES {
        let cube = pose.scale.powi(3);
        for (reach, z, inside) in REACHES {
            let what = format!("{pose:?}, {reach}");
            let want = (48.0 - PI * inside) * cube;
            let cut = topo::subtract(&plate(pose), &rod(pose, z), tol());
            let b = match sound(&what, cut, want) {
                Ok(b) => b,
                Err(why) => {
                    failed.push(why);
                    continue;
                }
            };
            if recorded(&b) != (1, 0) {
                failed.push(format!("{what}: records {:?}", recorded(&b)));
            }
            let corner = [
                (1.5, -3.5, 0.0),
                (2.5, -3.5, 0.0),
                (2.5, -2.5, 0.0),
                (1.5, -2.5, 0.0),
            ];
            let bite = at_rest(&pose.prism(&corner, (-1.0, 5.0)), tol());
            let again = topo::subtract(&b.body, &bite, tol());
            failed.extend(sound(&format!("{what}, cut again"), again, want - cube).err());
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// **The same rod on the top from above leaves both faces whole**: their
/// union is one face–face record and no edge on the line, and each less
/// the other is itself.
#[test]
fn a_rod_resting_on_the_top_keeps_one_record() {
    let mut failed = Vec::new();
    for pose in POSES {
        let cube = pose.scale.powi(3);
        // Two half turns, counterclockwise about any centre.
        let above = disc(1.0).map(|(x, y, bulge)| (x, -y, bulge));
        for (reach, z, _) in REACHES {
            let what = format!("{pose:?}, {reach} from above");
            let rod = at_rest(&pose.prism(&above, z), tol());
            let whole = PI * (z.1 - z.0) * cube;
            let both = topo::union(&plate(pose), &rod, tol());
            match sound(&what, both, 48.0 * cube + whole) {
                Ok(b) if recorded(&b).0 == 0 => {}
                Ok(b) => failed.push(format!("{what}: records {:?}", recorded(&b))),
                Err(why) => failed.push(why),
            }
            let cut = topo::subtract(&plate(pose), &rod, tol());
            failed.extend(sound(&format!("{what}, plate less rod"), cut, 48.0 * cube).err());
            let cut = topo::subtract(&rod, &plate(pose), tol());
            failed.extend(sound(&format!("{what}, rod less plate"), cut, whole).err());
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
