//! REVIEW PROBES (PR 9666, R1): the corner's provenance as `present_plane` sets it, and
//! the read reached through `present_plane` and `planes_through`. Not for merge as they stand.

use super::*;

fn kind(z: &Zero) -> &'static str {
    match z {
        Zero::Point(..) => "Point",
        Zero::Side(..) => "Side",
        Zero::Corner(..) => "Corner",
        Zero::None => "None",
        _ => "other",
    }
}

/// The floor sector from +x round to 170 degrees, its rim 0 (key 2) starting `gap` up the
/// chart's v from the origin: the two edges' ends at vertex 1 then differ by `gap`.
fn floor(gap: f64) -> (Surface<Interval>, Boundary) {
    let mut f = sector_at_vertex_1(PZ, PX, heading(170.0), (1, 2));
    if gap != 0.0 {
        let d = heading(170.0);
        let start = origin() + Vec3::new(iv0(0.0), iv0(gap), iv0(0.0));
        let far = origin() + Vec3::new(iv0(4.0 * d[0]), iv0(4.0 * d[1]), iv0(0.0));
        f.1.edges[0].arc = Some(chord_segment(start, far));
    }
    let facts = f.1.facts.as_mut().expect("the fixture's runs");
    facts.on_plane.insert(edge(1));
    facts.on_plane.insert(edge(2));
    f
}

/// **The edge a corner piece names is the edge its origin was read from.** With the two
/// edges' ends at the vertex 1e-3 apart, each piece's origin is one edge's chart end; the
/// provenance must name that edge.
#[test]
fn review_the_corner_names_the_edge_its_origin_is_the_end_of() {
    let gap = 1e-3;
    let f = floor(gap);
    let local = both_rims_and_vertex_1();
    let about = (-0.5, 0.5);
    let x = cell_keyed(1, &f, &local, about, about);
    let mut seen = 0;
    for (near_edges, near_vertices) in [
        (&[0usize][..], &[][..]),
        (&[1usize][..], &[][..]),
        (&[][..], &[vertex(1)][..]),
    ] {
        let read = present_plane(&x, near_edges, near_vertices, band());
        let Ok(read) = read else {
            println!("REVIEW-PRESENT near {near_edges:?}: unpresented");
            continue;
        };
        for p in read.pieces() {
            let Map::Affine { o, .. } = p.map else {
                continue;
            };
            println!(
                "REVIEW-PRESENT near {near_edges:?}/{}: zero {} corner_edge {:?} o=({:?},{:?})",
                near_vertices.len(),
                kind(&p.zero),
                p.corner_edge,
                (o[0].lo(), o[0].hi()),
                (o[1].lo(), o[1].hi())
            );
            let Some(from) = p.corner_edge else { continue };
            seen += 1;
            assert!(from.on_plane, "the fixture's facts hold both edges");
            // Rim 1 (key 1) starts at the origin; rim 0 (key 2) at v = gap.
            let want = if from.edge == edge(1) { 0.0 } else { gap };
            assert!(
                o[1].lo() <= want && want <= o[1].hi() && o[1].hi() - o[1].lo() < 1e-9,
                "the piece names {:?}, whose end is at v = {want}, and its origin is at v = {:?}",
                from.edge,
                o[1]
            );
        }
    }
    assert!(seen > 0, "no piece carried a corner edge");
}

/// **The read is reached from `present_plane` and `planes_through`.** The floor's sector
/// against a face folded off one of its rims: the piece off the shared rim has its zero at
/// the vertex, the plane is built through the shared rim, and the corner is read.
#[test]
fn review_the_read_is_reached_through_the_presentation() {
    let mut fired = Vec::new();
    for shared in [0usize, 1] {
        let key = [2, 1][shared];
        let d = [heading(170.0), PX][shared];
        let phi = 0.5_f64;
        let w = [-d[1] * phi.cos(), d[0] * phi.cos(), phi.sin()];
        let n = [d[1] * phi.sin(), -d[0] * phi.sin(), phi.cos()];
        let f = floor(0.0);
        let g = sector_at_vertex_1(n, d, w, (key, 9));
        let local = both_rims_and_vertex_1();
        let about = (-0.5, 0.5);
        let (x, y) = (
            cell_keyed(1, &f, &local, about, about),
            cell_keyed(2, &g, &local, about, about),
        );
        let near = Near {
            edges: vec![(shared, 1)],
            vertices: Vec::new(),
        };
        let (Ok(px), Ok(py)) = (
            present_plane(&x, &[shared], &[], band()),
            present_plane(&y, &[1], &[], band()),
        ) else {
            panic!("shared {shared}: both present");
        };
        for p in px.pieces() {
            for q in py.pieces() {
                let planes = planes_through(&x, &y, &near, p, q);
                for (psi, on) in &planes {
                    let before = review::counts();
                    let got = sign_on(psi, Some(on), p, Some(q), band());
                    let after = review::counts();
                    let delta: Vec<usize> = (0..4).map(|i| after[i] - before[i]).collect();
                    println!(
                        "REVIEW-REACH shared {shared}: piece zero {} corner_edge {:?} built {:?} signed {} [both, parts_only, value_only, neither]={delta:?}",
                        kind(&p.zero),
                        p.corner_edge,
                        on.built,
                        got.is_some()
                    );
                    if matches!(p.zero, Zero::Point(..)) {
                        fired.push((shared, delta[0] + delta[1]));
                    }
                }
            }
        }
    }
    println!("REVIEW-REACH fired {fired:?}");
    assert!(
        fired.iter().any(|&(_, n)| n > 0),
        "the read in parts was never true through the presentation: {fired:?}"
    );
    assert!(
        fired.iter().any(|&(_, n)| n == 0),
        "the read in parts was true with either rim shared: {fired:?}"
    );
}
