import pathlib, sys
p = pathlib.Path('/home/user/cad/crates/topo/src/injective.rs')
s = p.read_text()
R = [
("""    if !(rate.lo() <= 0.0 && 0.0 <= rate.hi()) {
        return None;
    }
    let bend = bend();""",
"""    if !(rate.lo() <= 0.0 && 0.0 <= rate.hi()) {
        return None;
    }
    if std::env::var_os("REVIEW_O2_OFF").is_some() {
        return None;
    }
    let bend = bend();"""),
("""    .map(|_| side)
}""",
"""    .inspect(|d| {
        if std::env::var_os("REVIEW_O2_LOG").is_some() {
            eprintln!("REVIEW_O2 read side={side:?} rate=[{:e},{:e}] least={least:e} depth=[{:e},{:e}] m/u={metres_per_unit}", rate.lo(), rate.hi(), d.lo(), d.hi());
        }
    })
    .map(|_| side)
}"""),
("""        straight && side_at_order_two(rate, bend, speed[held.index()], band) == Some(Sign::Positive)
    };""",
"""        let ok = straight && side_at_order_two(rate, bend, speed[held.index()], band) == Some(Sign::Positive);
        if ok && std::env::var_os("REVIEW_O2_LOG").is_some() { eprintln!("REVIEW_O2 LETTHROUGH leaves_line"); }
        ok
    };"""),
("""            && advances(ha * away)
    };""",
"""            && advances(ha * away)
            && { if std::env::var_os("REVIEW_O2_LOG").is_some() { eprintln!("REVIEW_O2 LETTHROUGH leaves_curve"); } true }
    };"""),
("""            ) =>
        {
            Leaves::Face
        }""",
"""            ) =>
        {
            if std::env::var_os("REVIEW_O2_LOG").is_some() { eprintln!("REVIEW_O2 LETTHROUGH leaving"); }
            Leaves::Face
        }"""),
]
for a, b in R:
    if sys.argv[1] == 'apply':
        assert s.count(a) == 1, a[:50]; s = s.replace(a, b)
    else:
        assert s.count(b) == 1, b[:50]; s = s.replace(b, a)
p.write_text(s); print('ok')
