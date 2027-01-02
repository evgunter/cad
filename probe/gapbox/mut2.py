p='/home/user/cad/crates/topo/src/chord_join.rs'; s=open(p).read()
o="    let asked = |()| match read().map(Option::transpose) {"
assert o in s
s=s.replace(o,'''    let read = || {
        let (got, left) = geom_core::k_stats::detached(&read);
        if std::env::var("RV_MUT").as_deref() != Ok("open") || got.is_err() { geom_core::k_stats::splice(left); }
        got
    };
'''+o); open(p,'w').write(s)
p='/home/user/cad/crates/topo/src/ring_path.rs'; s=open(p).read()
o="            Self::End(_) => Sign::Zero,"
assert s.count(o)==1
s=s.replace(o,'            Self::End(_) if std::env::var("RV_MUT").as_deref() == Ok("end") => Sign::Positive,\n'+o); open(p,'w').write(s)
