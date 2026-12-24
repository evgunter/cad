p='crates/topo/src/injective.rs'; s=open(p).read()
a='''    let plane = |p: &Piece<'_>| matches!(p.surface, Surface::Plane { .. });
    if near.edges.len() < 2 || !plane(x) || !plane(y) {
        return None;
    }
    let unposed = FacePoses::default();'''
assert s.count(a)==1
s=s.replace(a,'''    #[cfg(test)]
    if r10663::is("off") {
        return None;
    }
    let plane = |p: &Piece<'_>| {
        #[cfg(test)]
        if r10663::is("curved") {
            return true;
        }
        matches!(p.surface, Surface::Plane { .. })
    };
    if near.edges.len() < 2 || !plane(x) || !plane(y) {
        return None;
    }
    #[cfg(test)]
    let _t = r10663::Timed::new();
    let unposed = FacePoses::default();''')
a='''        if !rim.ends.iter().all(one_point) {
            return None;
        }'''
assert s.count(a)==1
s=s.replace(a,'''        #[cfg(test)]
        let skip = r10663::is("noends")
            || (r10663::is("nearends")
                && rim
                    .ends
                    .iter()
                    .filter(|v| near.vertices.contains(v))
                    .all(one_point));
        #[cfg(not(test))]
        let skip = false;
        if !skip && !rim.ends.iter().all(one_point) {
            return None;
        }''')
a='''            let one = own(q)?;
            let theirs = present('''
assert s.count(a)==1
s=s.replace(a,'''            #[cfg(test)]
            if r10663::is("skip") && own(q).is_none() {
                return Some(false);
            }
            #[cfg(test)]
            if r10663::is("again") {
                let one = own(q)?;
                let theirs = if first { qys } else { qxs };
                return every_piece(theirs, |r| {
                    let (a, b) = if first { (q, r) } else { (r, q) };
                    pieces_parted(x, y, &one, a, b, extent, band)
                })
                .then(|| q.corner || theirs.iter().any(|r| r.corner));
            }
            let one = own(q)?;
            let theirs = present(''')
a='''    by_edge(Which::First).or_else(|| by_edge(Which::Second))
}
'''
assert s.count(a)==1
s=s.replace(a,'''    #[cfg(test)]
    {
        let got = by_edge(Which::First).or_else(|| {
            if r10663::is("first") {
                None
            } else {
                by_edge(Which::Second)
            }
        });
        if got.is_some() {
            r10663::FIRED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        return got;
    }
    #[cfg(not(test))]
    by_edge(Which::First).or_else(|| by_edge(Which::Second))
}

#[cfg(test)]
pub(crate) mod r10663 {
    use std::sync::RwLock;
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    pub(crate) static OVR: RwLock<Option<&'static str>> = RwLock::new(None);
    pub(crate) static FIRED: AtomicU64 = AtomicU64::new(0);
    pub(crate) static ASKED: AtomicU64 = AtomicU64::new(0);
    pub(crate) static NANOS: AtomicU64 = AtomicU64::new(0);
    static ENV: std::sync::LazyLock<String> =
        std::sync::LazyLock::new(|| std::env::var("R10663").unwrap_or_default());
    pub(crate) fn is(m: &str) -> bool {
        OVR.read().unwrap().map_or(ENV.as_str() == m, |o| o == m)
    }
    pub(crate) fn set(m: &'static str) {
        *OVR.write().unwrap() = Some(m);
    }
    pub(crate) fn take() -> (u64, u64, f64) {
        (
            ASKED.swap(0, Relaxed),
            FIRED.swap(0, Relaxed),
            NANOS.swap(0, Relaxed) as f64 * 1e-6,
        )
    }
    pub(crate) struct Timed(std::time::Instant);
    impl Timed {
        pub(crate) fn new() -> Self {
            Self(std::time::Instant::now())
        }
    }
    impl Drop for Timed {
        fn drop(&mut self) {
            ASKED.fetch_add(1, Relaxed);
            NANOS.fetch_add(self.0.elapsed().as_nanos() as u64, Relaxed);
        }
    }
}
''')
a='''    #[cfg(test)]
    mod filled_corner_rows;
'''
assert s.count(a)==1
s=s.replace(a,a+'''    #[cfg(test)]
    #[path = "../../../../../r10663-oracle.rs"]
    mod r10663_oracle;
''')
open(p,'w').write(s)
p='crates/topo/src/record_ties.rs'; s=open(p).read()
s+='''
#[path = "../../../r10663-bodies.rs"]
mod r10663_bodies;
'''
open(p,'w').write(s)
