#!/usr/bin/env python3
"""Review r2 confirming mutants on a31780dc0f."""
import sys
root, name = sys.argv[1], sys.argv[2]
def sub(path, old, new):
    p = f"{root}/{path}"; s = open(p).read()
    assert s.count(old) == 1, (name, path, old[:70], s.count(old))
    open(p, "w").write(s.replace(old, new))
EXT="crates/geom-brep/src/extent.rs"; SS="crates/geom-brep/src/sector_shape.rs"
COR="crates/topo/src/star/corner.rs"; VAL="crates/topo/src/validate.rs"; COV="crates/topo/src/cover.rs"
GAP="        (!same_point(a, b)).then(|| points_lever_from(a, [b]).length())"
if name == "summed":      # the old rule: each side's own shift, summed
    sub(EXT, GAP, "        let _ = (a, b);\n        let own = |o: Self| match o { Self::Placed { mint, at } if !same_point(mint, at) => Some(points_lever_from(at, [mint]).length()), _ => None };\n        match (own(self), own(other)) { (Some(g), Some(h)) => Some(g + h), (g, h) => g.or(h) }")
elif name == "gap_dropped":
    sub(EXT, GAP, "        let _ = (a, b);\n        None")
elif name == "cusp_inside":
    sub(VAL, "            Sign::Zero | Sign::Positive => Ok(false),", "            Sign::Positive => after_a,\n            Sign::Zero => Ok(false),")
elif name == "halves_whole":
    sub(COV, "        piece_reach(carrier, (t, t1), (p, at_t1), p),\n        piece_reach(carrier, (t, t0), (p, at_t0), p),", "        { let _ = t; piece_reach(carrier, (t0, t1), (at_t0, at_t1), p) },\n        piece_reach(carrier, (t0, t1), (at_t0, at_t1), p),")
elif name == "middle_chord_a":
    sub(EXT, "geom_core::Margin::levered(x * chord * b / (a + b), la)", "{ let _ = (a, b); geom_core::Margin::levered(x * chord, la) }")
elif name == "middle_doubled":
    sub(EXT, "geom_core::Margin::levered(x * chord * b / (a + b), la)", "geom_core::Margin::levered(x * chord * b / (a + b) * T::from_f64(2.0), la)")
elif name == "no_pivot_assert":
    sub(SS, "            matches!((p, q), (Some(p), Some(q)) if crate::extent::same_point(p, q)),", "            matches!((p, q), (Some(p), Some(q)) if crate::extent::same_point(p, q)) || true,")
else:
    raise SystemExit(f"unknown mutant {name}")
