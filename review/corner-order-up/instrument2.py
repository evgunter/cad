import pathlib, sys
p = pathlib.Path('/home/user/cad/crates/topo/src/injective.rs')
s = p.read_text()
R = [
("""    band: Band,
) -> bool {
    if enclosure_sign_as(rate, SELF_INTERSECTION_CORNER_DEPARTS).is_some() {""",
"""    band: Band,
) -> bool {
    if std::env::var_os("REVIEW_O2_OFF").is_some() {
        return false;
    }
    if enclosure_sign_as(rate, SELF_INTERSECTION_CORNER_DEPARTS).is_some() {"""),
("""    .is_some()
}

/// **A corner's other edge leaves along""",
"""    .is_some_and(|d| {
        if std::env::var_os("REVIEW_O2_LOG").is_some() {
            eprintln!("REVIEW_O2 LETTHROUGH m/u={metres_per_unit} least={:e} depth={:e}", bend.lo(), d.hi());
        }
        true
    })
}

/// **A corner's other edge leaves along"""),
]
for a, b in R:
    if sys.argv[1] == 'apply':
        assert s.count(a) == 1, a[:50]; s = s.replace(a, b)
    else:
        assert s.count(b) == 1, b[:50]; s = s.replace(b, a)
p.write_text(s); print('ok')
