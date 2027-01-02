//! Claim 4: a refusal after the join, and whose vertex it names. An edge is *torn* where the split
//! reads it on one side at its one end and on the other at its other: the cause of a lone crossing.
use crate::common::*;
use crate::own::*;
use geom_core::{Band, Point3};
use topo::splitting::{SplitError, SplitReduceError};
pub fn tell(id: &str, b: &topo::AtRestBody<f64>, s: &[Vec<P>], o: P, n: P, show: bool) {
    let plane = topo::test_support::split_plane(Point3::new(o.x, o.y, o.z), n.normalize(), tol());
    let Ok(Err(e)) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::split(b, &plane, tol()))) else { return };
    let SplitError::Reduce(SplitReduceError::SliverSector { vertex, face, .. }) = &e else { println!("{id} other {}", short(format!("{e:?}"))); return };
    let Ok((sides, on)) = topo::vertex_sides(b, &plane, tol()) else { println!("{id} sides"); return };
    let band = Band::linear(tol()).unwrap(); let mut class = std::collections::HashMap::new();
    for &v in &on { let Ok(Ok(r)) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::classify_neighborhood(b, &plane, &sides, v, band))) else { println!("{id} vertex"); return };
        for e in r { if e.real { class.insert(e.he, e.class); } } }
    let at = |v| { let p = b.get_point(b.get_vertex(v).unwrap().point).unwrap(); (p.x, p.y, p.z) };
    let (mut torn, mut held) = (Vec::new(), 0);
    for (_, e) in b.edges() { if let (Some(x), Some(y)) = (class.get(&e.he_plus), class.get(&e.he_minus)) { held += 1; if x != y { torn.push([e.he_plus, e.he_minus].map(|h| b.get_half_edge(h).unwrap().start)) } } }
    let named = torn.iter().any(|t| t.contains(vertex));
    println!("{id} join held {held} torn {} named {}", torn.len(), if torn.is_empty() { "none-torn" } else if named { "torn" } else { "NOT-TORN" });
    if show || !named { println!("   {} names {:?} face {face:?} ; torn {:?} ; held {:?} ; o {o:?} n {n:?} ; {:?}", short(format!("{e:?}")), at(*vertex), torn.iter().map(|t| t.map(|v| at(v))).collect::<Vec<_>>(), on.iter().map(|&v| at(v)).collect::<Vec<_>>(), s.iter().map(|f| f.iter().map(|p| (p.x, p.y, p.z)).collect::<Vec<_>>()).collect::<Vec<_>>()); }
}
