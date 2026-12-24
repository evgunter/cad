//! **The connected classes of a set of links**: what the one-record pass
//! ([`crate::one_record`]) and the snap ([`crate::snap`]) both gather
//! before either moves anything.

/// Each node's class under `links`, named by the least node in it.
pub(crate) fn class_roots(
    nodes: usize,
    links: impl IntoIterator<Item = (usize, usize)>,
) -> Vec<usize> {
    let mut parent: Vec<usize> = (0..nodes).collect();
    fn root(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    for (a, b) in links {
        let (a, b) = (root(&mut parent, a), root(&mut parent, b));
        if a != b {
            parent[a.max(b)] = a.min(b);
        }
    }
    (0..nodes).map(|n| root(&mut parent, n)).collect()
}
