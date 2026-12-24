//! **A corner of one plane face filled by another in its plane**
//! ([`parted_edge_by_edge`]): two sectors about vertex 1 that together
//! turn once round it, sharing both their edges there.

use super::*;

type Sector = (Surface<Interval>, Boundary);

/// The shared edges of [`filled`], as each face indexes its rims.
const SHARED: [(usize, usize); 2] = [(1, 0), (0, 1)];

/// The sector from `turn` degrees on round to `+x`, and the one from `+x`
/// up to `turn + over`: the second fills the first's corner, but for `over`
/// degrees of it lying on the first. Edge 1 is named along `turn` by both,
/// and edge 2 along `+x`.
fn filled(turn: f64, over: f64) -> [Sector; 2] {
    let sector = |d1, d2, keys| {
        let (s, b) = sector_at_vertex_1(PZ, d1, d2, keys);
        (s, b.with_vertex_runs(&[vertex(1)]))
    };
    [
        sector(heading(turn), PX, (1, 2)),
        sector(PX, heading(turn + over), (2, 1)),
    ]
}

/// The degrees that part two rims' far ends by `eps` bands' zero.
fn over_by(eps: f64) -> f64 {
    (eps * Tol::witness().eps() / 4.0).asin().to_degrees()
}

/// `read` of the two sectors' cells about the vertex, the vertex inside
/// each and off its middle, near both edges. A sector nearly all the way
/// round is presented only in cells small beside its edges.
fn asked<R>([f, g]: &[Sector; 2], read: impl FnOnce(&Piece<'_>, &Piece<'_>, &Near) -> R) -> R {
    let local = both_rims_and_vertex_1();
    let near = Near {
        edges: SHARED.to_vec(),
        vertices: vec![vertex(1)],
    };
    read(
        &cell_keyed(1, f, &local, (-0.031, 0.022), (-0.017, 0.04)),
        &cell_keyed(2, g, &local, (-0.01, 0.035), (-0.027, 0.019)),
        &near,
    )
}

/// Whether the question certifies the pair, alike either face first.
fn certified(pair: &[Sector; 2]) -> bool {
    let none = FacePoses::default();
    let told = asked(pair, |x, y, near| {
        let turned = Near {
            edges: near.edges.iter().map(|&(i, j)| (j, i)).collect(),
            vertices: near.vertices.clone(),
        };
        [(x, y, near), (y, x, &turned)].map(|(x, y, near)| {
            let told = departure(x, y, near, band(), true, (&none, &none));
            matches!(told, Outcome::Certified { .. })
        })
    });
    assert_eq!(told[0], told[1], "either face first");
    told[0]
}

/// **A filled corner is read at every turn, and one with the filler over
/// the other face is not.** Turns from a sliver to nearly all the way
/// round, the filler convex, straight to a rounding and reflex. Over the
/// other face by half an ε at the edge's far end, the two edges are one as
/// a record holds them, and the pair is certified; by 3ε, 30ε and a degree
/// they are not. A sector laid on the first, on the same edges, is not
/// certified either.
///
/// Red where the reading is left out, or where an edge the two faces name
/// alike is read as one wherever each face's own lies.
#[test]
fn a_filled_corner_is_parted_at_every_turn_and_an_overlap_at_none() {
    for turn in [8.0, 30.0, 90.0, 123.0, 179.0, 200.0, 270.0, 352.0] {
        assert!(certified(&filled(turn, 0.0)), "filled at {turn}°");
        assert!(certified(&filled(turn, over_by(0.5))), "ε/2 at {turn}°");
        for over in [over_by(3.0), over_by(30.0), 1.0] {
            assert!(
                !certified(&filled(turn, over)),
                "over by {over:e}° at {turn}°"
            );
        }
        let [f, _] = filled(turn, 0.0);
        let laid = sector_at_vertex_1(PZ, PX, heading(turn), (2, 1));
        let laid = (
            laid.0,
            Boundary {
                sense: geom_brep::FaceSense::of_same_sense(false),
                ..laid.1.with_vertex_runs(&[vertex(1)])
            },
        );
        assert!(!certified(&[f, laid]), "laid on the face at {turn}°");
    }
}

/// What [`parted_edge_by_edge`] reads of the faces
/// `as_asked`, handed `pair`'s pieces as presented against `against` of the
/// shared edges.
fn edge_by_edge(pair: &[Sector; 2], as_asked: &[Sector; 2], against: &[usize]) -> Option<bool> {
    asked(pair, |px, py, near| {
        let edges = |second| -> Vec<usize> {
            let shared = near.side(second);
            against.iter().map(|&k| shared[k]).collect()
        };
        let qx = present_plane(px, &edges(false), &near.vertices, band());
        let qy = present_plane(py, &edges(true), &near.vertices, band());
        let (Ok(qx), Ok(qy)) = (qx, qy) else {
            panic!("each sector is presented");
        };
        let extent = extent_of(px, py, near);
        asked(as_asked, |x, y, near| {
            parted_edge_by_edge(x, y, near, (&qx.pieces(), &qy.pieces()), extent, band())
        })
    })
}

/// **Planes alone, and every piece on one shared edge.** The filled corner
/// at 200°, both faces in two pieces, is parted. The same pieces are not
/// where either face is a cylinder's; nor where each face is read against
/// one of the two edges, so that its other piece rests on the vertex alone.
///
/// Red where a curved face is let in, where a piece that rests on no shared
/// edge is passed over, or where one is read at the vertex.
#[test]
fn a_filled_corner_is_read_on_planes_with_every_piece_on_one_shared_edge() {
    let pair = filled(200.0, 0.0);
    assert_eq!(edge_by_edge(&pair, &pair, &[0, 1]), Some(false));
    for curved in [0, 1] {
        let mut on_a_cylinder = pair.clone();
        on_a_cylinder[curved].0 = cylinder();
        assert_eq!(
            edge_by_edge(&pair, &on_a_cylinder, &[0, 1]),
            None,
            "face {curved} a cylinder's"
        );
    }
    for one in [0, 1] {
        assert_eq!(edge_by_edge(&pair, &pair, &[one]), None, "edge {one} alone");
    }
}
