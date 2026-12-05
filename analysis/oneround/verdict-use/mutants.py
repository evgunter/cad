#!/usr/bin/env python3
"""The fix passes' mutants and the delta reviews', each planted alone:
python3 mutants.py <name>, run from anywhere inside the checkout it plants
into (the paths are relative to that checkout's root); `--list` names them.
The tree is restored with `git checkout -- crates/topo/src`. Not product code.

Names prefixed `r1-` and `r2-` are the two delta reviews' own definitions,
adapted only where the code they plant into was renamed by the second fix
pass (the glue's private enum `Glued` -> `Grounds`, the glue's `used_on` ->
its verdict's key check or `unread_use_on`, `given_unread` -> `given`)."""

import pathlib
import subprocess
import sys

top = subprocess.run(
    ["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True, check=True
).stdout.strip()
root = pathlib.Path(top) / "crates/topo/src"

V = "boolean/carrier_pair/verdict.rs"
KC = "(read(a, fa, &self.sides[0]) && read(b, fb, &self.sides[1])).then_some(CarrierUse {"
SETTLED = (
    "                    Some(verdict) => verdict.used_on((a, fa), (b, fb)),\n"
    "                    None => glue.unread_use_on((a, fa), (b, fb)),"
)
GLUED_USE = (
    "            Some(verdict) => verdict.used_on(a, b),\n"
    "            None => glue.unread_use_on(a, b),"
)
GIVEN = "Grounds::Given { aligned } => (a.get_face(fa).is_some() && b.get_face(fb).is_some())"
REGION = "            region: extent.reach,"
RE_READ_REGION = (
    "            region: match *over {\n"
    "                Over::Pair => extent.reach,\n"
    "                Over::Moved(..) => seated_extent((a, fa), (b, fb), band)\n"
    "                    .map_or(extent.reach, |pair| pair.reach),\n"
    "            },"
)
MOVED = "        sides[side.index()].faces.extend(moved.iter().copied());"
GRAZE = "                    .map_err(|diag| refuse(SectorReading::Escalated(diag)))?;"
M = {
    # The first fix pass's.
    "keycheck-always": (V, KC, "{ let _ = read; true }.then_some(CarrierUse {"),
    "keycheck-no-membership": (
        V,
        "            side.faces.contains(&face)\n                && body",
        "            true\n                && body",
    ),
    "keycheck-no-record": (
        V,
        "                    .is_some_and(|f| f.surface == side.record)",
        "                    .is_some()",
    ),
    "keycheck-first-seat-only": (
        V,
        KC,
        "(read(a, fa, &self.sides[0]) && (read(b, fb, &self.sides[1]) || true)).then_some(CarrierUse {",
    ),
    "region-not-the-read-one": (
        V,
        REGION,
        "            region: geom_brep::ExtentBall::point(extent.reach.center()),",
    ),
    "on-checks-nothing": (
        V,
        "        if self.faces != [fa, fb] {",
        "        if false && self.faces != [fa, fb] {",
    ),
    "fan-drops-on": (
        "boolean/fan.rs",
        "        verdict.on(fa, fb)\n",
        "        let _ = (fa, fb);\n        verdict\n",
    ),
    "recl-drops-on": (
        "boolean/recl.rs",
        "super::fan::Coincident::Glued(verdict) => verdict.on(sa.face, sb.face),",
        "super::fan::Coincident::Glued(verdict) => verdict,",
    ),
    "settled-restates": (
        "boolean/mod.rs",
        SETTLED,
        "                    Some(_) => Some(CarrierUse::from_aligned_for_mutant(glue.aligned(), fa, fb)),\n"
        "                    None => glue.unread_use_on((a, fa), (b, fb)),",
    ),
    "glued-use-restates": (
        "boolean/mod.rs",
        GLUED_USE,
        "            Some(_) => Some(CarrierUse::from_aligned_for_mutant(glue.aligned(), a.1, b.1)),\n"
        "            None => glue.unread_use_on(a, b),",
    ),
    "glued-use-none": (
        "boolean/mod.rs",
        "        Some(used.unwrap_or_else(|| {",
        "        return used;\n        Some(used.unwrap_or_else(|| {",
    ),
    "of-result-decided-only": (
        "boolean/ops.rs",
        "            Operand::B => ((a, fa), (b, f)),",
        "            Operand::B => { let _ = f; ((a, fa), (b, fb)) }",
    ),
    "mg-reread-forced": (
        "boolean/glue.rs",
        "if census.moved.len() == 1 && census.moved.contains(&census.decided_face((fa, fb))) {",
        "if true || census.moved.len() == 1 && census.moved.contains(&census.decided_face((fa, fb))) {",
    ),
    "run-retires-one": (
        "one_record.rs",
        "            .filter(|&&((k, _), _)| k != kept.0)",
        "            .filter(|&&((k, _), _)| k != kept.0)\n            .take(1)",
    ),
    # The second fix pass's, one for each check the delta reviews found
    # unpinned.
    "keycheck-first-seat-no-membership": (
        V,
        KC,
        "(a.get_face(fa).is_some_and(|f| f.surface == self.sides[0].record) && read(b, fb, &self.sides[1])).then_some(CarrierUse {",
    ),
    "moved-first-operand-decided-only": (
        "boolean/ops.rs",
        "            Operand::A => ((a, f), (b, fb)),",
        "            Operand::A => { let _ = f; ((a, fa), (b, fb)) }",
    ),
    "of-result-never-checks": (
        "boolean/ops.rs",
        "                    used_on_every_moved_face(&glue, (a, b), (pair.a, pair.b), &census);\n",
        "",
    ),
    "given-use-unresolved": (
        V,
        GIVEN,
        "Grounds::Given { aligned } => ({ let _ = (a, b); true })",
    ),
    "re-read-region-is-the-pairs": (V, REGION, RE_READ_REGION),
    "moved-on-both-seats": (
        V,
        MOVED,
        MOVED
        + "\n        sides[1 - side.index()].faces.extend(moved.iter().copied());",
    ),
    "given-class-flipped": (
        "boolean/mod.rs",
        "Origin::Given(_) => self.class().aligned().map(OneCarrierGlue::given),",
        "Origin::Given(_) => self.class().aligned().map(|x| OneCarrierGlue::given(!x)),",
    ),
    # Delta review 1's (`mutants-delta.py`, `region-of-a-re-read-mutant.patch`).
    "r1-kc-m0-r1": (
        V,
        KC,
        "(self.sides[0].faces.contains(&fa) && a.get_face(fa).is_some() && b.get_face(fb).is_some_and(|f| f.surface == self.sides[1].record) && { let _ = &read; true }).then_some(CarrierUse {",
    ),
    "r1-kc-r0-m1": (
        V,
        KC,
        "(a.get_face(fa).is_some_and(|f| f.surface == self.sides[0].record) && self.sides[1].faces.contains(&fb) && b.get_face(fb).is_some() && { let _ = &read; true }).then_some(CarrierUse {",
    ),
    "r1-shell-mixed-unseen": (
        "boolean/shell_witness.rs",
        "Some(first) if read.all(|x| x.aligned() == first.aligned()) => Ok(first),",
        "Some(first) if read.all(|x| { let _ = x; true }) => Ok(first),",
    ),
    "r1-shell-mutual-unseen": (
        "boolean/shell_witness.rs",
        "if partner == at_rest && theirs.aligned() == verdict.aligned()",
        "if partner == at_rest && { let _ = (theirs, verdict); true }",
    ),
    "r1-census-curved-opposed-kept": (
        "census.rs",
        "            if !verdict.aligned() {\n                continue;\n            }\n            let margin = verdict.margin();",
        "            let margin = verdict.margin();",
    ),
    "r1-wall-graze-escalation-arm": (
        "splitting/rules.rs",
        GRAZE + "\n                if material != side {",
        '                    .unwrap_or_else(|diag| { let _ = (&refuse, diag); unreachable!("MUTANT wall_graze arm") });\n'
        "                if material != side {",
    ),
    "r1-glued-use-order": (
        "boolean/mod.rs",
        "        let (a, b) = if o1 == Operand::A {\n            ((b1, f1), (b2, f2))",
        "        let (a, b) = if o1 == Operand::A || true {\n            ((b1, f1), (b2, f2))",
    ),
    "r1-given-arm-always": (
        V,
        GIVEN,
        "Grounds::Given { aligned } => ({ let _ = (a, b); true })",
    ),
    "r1-read-extends-wrong-seat": (
        V,
        MOVED,
        "        sides[1 - side.index()].faces.extend(moved.iter().copied());",
    ),
    "r1-kc-s0-membership-dropped": (
        V,
        KC,
        "(a.get_face(fa).is_some_and(|f| f.surface == self.sides[0].record) && read(b, fb, &self.sides[1])).then_some(CarrierUse {",
    ),
    "r1-kc-s1-membership-dropped": (
        V,
        KC,
        "(read(a, fa, &self.sides[0]) && b.get_face(fb).is_some_and(|f| f.surface == self.sides[1].record)).then_some(CarrierUse {",
    ),
    "r1-kc-s0-record-dropped": (
        V,
        KC,
        "(self.sides[0].faces.contains(&fa) && a.get_face(fa).is_some() && read(b, fb, &self.sides[1])).then_some(CarrierUse {",
    ),
    "r1-kc-s1-record-dropped": (
        V,
        KC,
        "(read(a, fa, &self.sides[0]) && self.sides[1].faces.contains(&fb) && b.get_face(fb).is_some()).then_some(CarrierUse {",
    ),
    "r1-region-of-a-re-read": (V, REGION, RE_READ_REGION),
    # Delta review 2's (`delta-mutants-*.patch`, `delta-mutants-apply.py`).
    "r2-D-A-of-result-never-calls-the-moved-face-check": (
        "boolean/ops.rs",
        "                    used_on_every_moved_face(&glue, (a, b), (pair.a, pair.b), &census);\n",
        "",
    ),
    "r2-D-B-glued-use-keeps-the-order-asked": (
        "boolean/mod.rs",
        "        let (a, b) = if o1 == Operand::A {\n            ((b1, f1), (b2, f2))\n        } else {\n"
        "            ((b2, f2), (b1, f1))\n        };\n        let used = match glue.verdict() {",
        "        let (a, b) = ((b1, f1), (b2, f2));\n        let _ = o1;\n        let used = match glue.verdict() {",
    ),
    "r2-D-C-moved-face-check-skips-a-moving-side-A": (
        "boolean/ops.rs",
        "            Operand::A => ((a, f), (b, fb)),",
        "            Operand::A => { let _ = f; ((a, fa), (b, fb)) }",
    ),
    "r2-D-D-key-check-second-seat-only": (
        V,
        KC,
        "((read(a, fa, &self.sides[0]) || true) && read(b, fb, &self.sides[1])).then_some(CarrierUse {",
    ),
    "r2-D-E-given-use-on-faces-that-do-not-resolve": (
        V,
        GIVEN,
        "Grounds::Given { aligned } => (a.get_face(fa).is_some() || b.get_face(fb).is_some() || true)",
    ),
    "r2-D-G-a-moved-readings-region-is-the-pairs-ball": (V, REGION, RE_READ_REGION),
    "r2-D-I-a-run-retires-every-moved-face-under-each-record": (
        "one_record.rs",
        "                    .filter(|&g| self.get_face(g).is_some_and(|face| face.surface == k))",
        "                    .filter(|&g| { let _ = k; self.get_face(g).is_some() })",
    ),
    "r2-D-J-moved-faces-recorded-on-both-seats": (
        V,
        MOVED,
        MOVED
        + "\n        sides[1 - side.index()].faces.extend(moved.iter().copied());",
    ),
    "r2-D-W-wall-graze-escalation-reads-as-a-graze-against-neighbours": (
        "splitting/rules.rs",
        GRAZE,
        "                    .map_err(|diag| refuse(SectorReading::GrazeAgainstNeighbours { margin: diag.margin }))?;",
    ),
}

if sys.argv[1] == "--list":
    print("\n".join(M))
    sys.exit(0)
f, old, new = M[sys.argv[1]]
p = root / f
s = p.read_text()
assert s.count(old) == 1, (sys.argv[1], s.count(old))
s = s.replace(old, new)
if "from_aligned_for_mutant" in new:
    v = root / V
    t = v.read_text()
    t = t.replace(
        "impl CarrierUse {",
        "impl CarrierUse {\n    pub(in crate::boolean) fn from_aligned_for_mutant(aligned: bool, a: FaceKey, b: FaceKey) -> Self { Self { aligned, faces: [a, b] } }",
        1,
    )
    v.write_text(t)
p.write_text(s)
