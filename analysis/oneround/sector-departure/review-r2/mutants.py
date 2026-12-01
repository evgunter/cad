#!/usr/bin/env python3
"""Review r2 mutants: apply one by name in the worktree given."""
import sys
root, name = sys.argv[1], sys.argv[2]
def sub(path, old, new, count=1):
    p = f"{root}/{path}"; s = open(p).read()
    assert s.count(old) >= count, (name, path, old[:60], s.count(old))
    s = s.replace(old, new) if count != 1 else s.replace(old, new, 1)
    open(p, "w").write(s)
EXT = "crates/geom-brep/src/extent.rs"; SS = "crates/geom-brep/src/sector_shape.rs"
COR = "crates/topo/src/star/corner.rs"; VAL = "crates/topo/src/validate.rs"
if name == "greater":
    sub(SS, "            bounds: a.min(b),\n            finite: a.is_finite() && b.is_finite(),\n            from: own,",
        "            bounds: { let _ = b; a },\n            finite: a.is_finite() && b.is_finite(),\n            from: own,")
elif name == "below":
    sub(EXT, "            let upper = decide_reported(names.0, margin(above), band)?;", "            let _ = above;\n            let upper = lower;")
elif name == "above":
    sub(EXT, "            let lower = decide_reported(names.0, margin(below), band)?;\n            let upper = decide_reported(names.0, margin(above), band)?;",
        "            let _ = below;\n            let upper = decide_reported(names.0, margin(above), band)?;\n            let lower = upper;")
elif name == "nopivot":
    sub(SS, "            own.read_from_one_point(next),", "            own.read_from_one_point(next) || true,")
    sub(SS, "            bound.read_from_one_point(divider.from),", "            bound.read_from_one_point(divider.from) || true,")
elif name == "unwidened":
    sub(EXT, "        let moved = points_lever_from(at, [self.from]);", "        let moved = points_lever_from(at, [at]);")
elif name == "wedge_no_bend":
    sub(VAL, "    Ok(\n        crate::star::corner::corner_holds(names, d, (a, b), || Ok(false), |e| e, n, band)?",
        "    let (a, b, d) = (\n        Leaving { bend: None, ..a },\n        Leaving { bend: None, ..b },\n        crate::star::corner::Aim { bend: None, ..d },\n    );\n    Ok(\n        crate::star::corner::corner_holds(names, d, (a, b), || Ok(false), |e| e, n, band)?")
elif name == "divider_bound_alone":
    sub(SS, "            bounds: b.min(divider.bounds),", "            bounds: b,")
elif name == "eager":
    sub(COR, "    let holds = match sign(names.turn(), n.dot(od.cross(bd)), arm)? {",
        "    let (s1, s2) = (Ok::<Sign, E>(s1?), Ok::<Sign, E>(s2?));\n    let holds = match sign(names.turn(), n.dot(od.cross(bd)), arm)? {")
elif name == "slit_straddle_zero":
    sub(SS, "            } if diag.margin.rejected_sign() == Some(along)", "            } if diag.margin.rejected_sign() == Some(along) || diag.margin.rejected_sign().is_none()")
elif name == "no_placed_at":
    sub(COR, "                AimReach::Edge(r) => AimReach::Edge(r.read_from(at)),", "                AimReach::Edge(r) => AimReach::Edge({ let _ = at; r }),")
elif name == "census_q_dir_only":
    # the census's side: keep the vertex's own reach (the pre-fix reading)
    sub("crates/topo/src/census.rs", "                d.map(|d| crate::star::corner::Leaving { reach, ..d })", "                let _ = reach;\n                d")
else:
    raise SystemExit(f"unknown mutant {name}")
