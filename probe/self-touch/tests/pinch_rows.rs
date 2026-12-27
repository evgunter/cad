//! Rows of review A of PR 11877. Each of the first three pins an entry of
//! `boolean::pinch` that `a_boolean_where_a_face_touches_itself` leaves free.
use hunt::{NAMES, cases, round, six, tol};

fn answers(fam: &str, seed: u64) -> [String; 6] {
    let (a, b) = cases::case(fam, seed).unwrap();
    let (x, y) = (a.body().unwrap(), b.body().unwrap());
    six(&x, &y, (a.vol(), b.vol(), a.meet(&b)))
}
fn hold(fam: &str, seed: u64, ops: &[usize]) {
    let got = answers(fam, seed);
    for &k in ops { assert_eq!(got[k], "ok", "{fam} {seed} {}", NAMES[k]); }
}
/// Red where `crossing` keeps a ray along an arc's leaving edge at whichever vertex.
#[test]
fn a_ray_along_an_edge_is_its_own_vertexs() { hold("cone", 24, &[0, 1, 2, 3, 5]); }
/// Red where `Overlap::inside` is not used to name the kept piece.
#[test]
fn a_corner_is_named_by_a_direction_that_both_faces_hold() { hold("cone", 187, &[5]); hold("pair", 16, &[3]); }
/// Red where an opposed face's arc is not turned round.
#[test]
fn an_opposed_faces_arc_runs_the_other_way_about_the_normal() { hold("pair", 7, &[5]); hold("pair", 16, &[5]); }
/// **Red at the head**: the face's two arcs at the point are a horn between
/// two tangent edges and a corner; `Pinched::of` reads the horn as a full
/// turn, the arcs read `Twice`, and the union loses its names.
#[test]
fn a_union_beside_a_horn_keeps_its_names() {
    for seed in [51, 94, 112] {
        let (a, b, parts, what) = round::case("horn", seed).unwrap();
        let meet = parts.iter().map(|p| round::bod(topo::intersect(p, &b, tol())).unwrap().map_or(0., |r| round::vol(&r))).sum::<f64>();
        assert_eq!(six(&a, &b, (round::vol(&a), round::vol(&b), meet))[0], "ok", "{seed}: {what}");
    }
}
