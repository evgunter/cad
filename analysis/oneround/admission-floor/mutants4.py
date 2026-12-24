#!/usr/bin/env python3
"""The stored-extent door's mutants: apply each, run the door's rows at default and least eps, revert.

Name prefixes as arguments pick mutants. `WITH_SWEEP=1` adds sweep's rows, whose test binary relinks in
minutes: run it on what survives without. The tree is the one this file stands in; `MUTANTS_OUT` names where
the logs go (a new temporary directory otherwise), and cargo's own variables (`CARGO_TARGET_DIR`,
`CARGO_BUILD_JOBS`) are read as cargo reads them.
`MUTANTS_PACKAGES` narrows the crates built and run to those a mutant's row is in."""

import subprocess
import os
import sys
import json
import tempfile

ROOT = os.path.dirname(
    os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
)
OUT = os.environ.get("MUTANTS_OUT") or tempfile.mkdtemp(prefix="mutants-")
os.makedirs(OUT, exist_ok=True)
SB = "crates/geom-brep/src/session_box.rs"
CE = "crates/geom-brep/src/certify.rs"
TS = "crates/topo/src/session_box.rs"
SL = "crates/geom/src/cover/stored.rs"
CO = "crates/geom/src/curves/conic.rs"
TO = "crates/geom-core/src/tolerance.rs"
BOUND = (
    "    let bound = geom_core::tolerance::stored_extent_bound(band.zero(), band.k());"
)
CERT_ASK = """    if let Some(past) = crate::session_box::stored_past_reach(spec.carrier.stored_extent(), band) {
        return Err(CertifyError::PastRoundingReach { past });
    }
"""
CERT_BOX = """    use crate::session_box::BoxRefusal;
    crate::session_box::edge_in_box("""
SLIVER = "        Err(undecided) if geom_core::ladder::in_band(&undecided) => Against::Within,\n"
TOPO_BOX = """    let reads = unmoved_reads(body, edge_cover_where);
    if !within(&reads.cover, band) {
        past_its_carriers(body, reads.points, band)?;
    }
"""
M = [
    (
        "BASE clean tree",
        SB,
        "pub fn stored_past_reach<T: Decide>(",
        "pub fn stored_past_reach<T: Decide>(",
    ),
    ("D2a bound x1.4", SB, BOUND, BOUND.replace("band.k());", "band.k()) * 1.4;")),
    ("D2b bound x1.5", SB, BOUND, BOUND.replace("band.k());", "band.k()) * 1.5;")),
    (
        "D3 in-band refused",
        SB,
        SLIVER,
        "",
    ),
    (
        "N1 non-finite asked (filter dropped)",
        SB,
        "        .filter(|&(_, reach)| geom_core::is_finite_length(reach))\n",
        "",
    ),
    (
        "N2 straddle admitted",
        SB,
        "                Against::Within => None,\n                Against::Past(margin) | Against::Unshown(margin) => Some(past(what, margin)),",
        "                Against::Within | Against::Unshown(_) => None,\n                Against::Past(margin) => Some(past(what, margin)),",
    ),
    (
        "X1 each length alone (the old door)",
        SL,
        "        v.x.abs().max(v.y.abs()).max(v.z.abs()) + self.radii",
        "        v.norm().max(self.radii) * T::from_f64(1.0 / (2.0 * 1.732_050_807_568_877_2))",
    ),
    (
        "X2 radii one at a time",
        SL,
        "        v.x.abs().max(v.y.abs()).max(v.z.abs()) + self.radii",
        "        v.x.abs().max(v.y.abs()).max(v.z.abs()).max(self.radii)",
    ),
    ("O1 certify asks before the box", CE, CERT_BOX, CERT_ASK + CERT_BOX),
    ("O2 certify never asks", CE, CERT_ASK, ""),
    (
        "S1 spindle minor radius unread",
        SL,
        "                sheet.major_radius().abs() + sheet.minor_radius(),",
        "                sheet.major_radius().abs(),",
    ),
    (
        "S2 torus minor radius unread",
        SL,
        "            Self::Torus { frame, ring } => StoredExtent::one(\n                Centre,\n                frame.origin(),\n                ring.major_radius() + ring.minor_radius(),",
        "            Self::Torus { frame, ring } => StoredExtent::one(\n                Centre,\n                frame.origin(),\n                ring.major_radius(),",
    ),
    (
        "S3 spiric plane unread",
        SL,
        "                    (SpiricPlane, frame.origin() + normal * *offset, T::zero()),\n",
        "",
    ),
    (
        "S4 ellipse semi_v unread",
        CO,
        "                self.semi_u.get().max(self.semi_v.get()),",
        "                self.semi_u.get(),",
    ),
    (
        "C1 cone apex asked",
        SL,
        "            Self::Cone { .. } => StoredExtent::NONE,",
        "            Self::Cone { frame, .. } => StoredExtent::one(Centre, frame.origin(), T::zero()),",
    ),
    (
        "A1 arc-held ellipse asked its radii",
        CO,
        "            Held::Arc { .. } => crate::StoredExtent::one(Anchor, self.at.origin(), T::zero()),",
        "            Held::Arc { .. } => crate::StoredExtent::one(Anchor, self.at.origin(), self.semi_u.get()),",
    ),
    (
        "E3 eps_admitting_extent wrong",
        TO,
        "    (extent * ADMISSION_FLOOR / ((k - 1.0) * SESSION_BOX_EXTENT)).max(eps_min(k))",
        "    (extent * ADMISSION_FLOOR / ((k - 1.0) * SESSION_BOX_DIAGONAL)).max(eps_min(k))",
    ),
    (
        "E4 the named eps reads the margin's nearer end",
        SB,
        "map_or(f64::NAN, |(_, far)| far)",
        "map_or(f64::NAN, |(near, _)| near)",
    ),
    (
        "E5 the named eps reads the margin's sign the other way",
        SB,
        "eps_admitting_extent(bound + far, k)",
        "eps_admitting_extent(bound - far, k)",
    ),
    (
        "K1 certify classes it definite",
        CE,
        """            Self::PastRoundingReach { past } => Some(f(crate::recourse::End::Text(
                past.recourse().into(),
                Ok(geom_core::ladder::Refusal::Limit),""",
        """            Self::PastRoundingReach { past } => Some(f(crate::recourse::End::Text(
                past.recourse().into(),
                Err(geom_core::ladder::Aborts),""",
    ),
    (
        "K2 validation classes it definite",
        "crates/topo/src/validate.rs",
        """            | Self::SessionBoxUnshown { .. }
            | Self::PastRoundingReach { .. }
            | Self::CensusLaneUnsupported { .. } => Ok(Refusal::Limit),
            // Definite: a contradiction of what is stored, a broken
            // structure, or invalid input whose words name its lever
            // (row 1(a)).
            Self::OutsideSessionBox { .. }""",
        """            | Self::SessionBoxUnshown { .. }
            | Self::CensusLaneUnsupported { .. } => Ok(Refusal::Limit),
            // Definite: a contradiction of what is stored, a broken
            // structure, or invalid input whose words name its lever
            // (row 1(a)).
            Self::OutsideSessionBox { .. }
            | Self::PastRoundingReach { .. }""",
    ),
    (
        "K3 recourse loosens without the last resort",
        SB,
        """shorter radii; or loosen the \\
     tolerance, ",
    geom_core::kernel_limit_last_resort!()""",
        """shorter radii; or loosen the \\
     tolerance",
    """
        "",
    ),
    (
        "K4 one recourse for every kind",
        SB,
        "PlaneOrigin | LineOrigin | Anchor | SpiricPlane => STORED_POINT_RECOURSE,",
        "PlaneOrigin | LineOrigin | Anchor | SpiricPlane => STORED_REACH_RECOURSE,",
    ),
    (
        "Z1 z unread",
        SL,
        "v.x.abs().max(v.y.abs()).max(v.z.abs())",
        "v.x.abs().max(v.y.abs())",
    ),
    (
        "Z2 y unread",
        SL,
        "v.x.abs().max(v.y.abs()).max(v.z.abs())",
        "v.x.abs().max(v.z.abs())",
    ),
    (
        "T4 gate asks no face",
        TS,
        "    if past.is_empty() { Ok(()) } else { Err(past) }",
        """    let past: Vec<_> = past
        .into_iter()
        .filter(|e| matches!(e, ValidationError::PastRoundingReach { edge: Some(_), .. }))
        .collect();
    if past.is_empty() { Ok(()) } else { Err(past) }""",
    ),
    (
        "F3 ray clearance off by a millionth",
        "crates/topo/src/solid_contain.rs",
        "    let clearance = geom_brep::implicit_residual(surface, passage).abs();\n    let origin",
        "    let clearance = geom_brep::implicit_residual(surface, passage).abs() * T::from_f64(1.000001);\n    let origin",
    ),
    (
        "F4 circle foot miss off by tc e-9",
        "crates/profile/src/seg.rs",
        "    tc.min(line.len - tc)\n",
        "    tc.min(line.len - tc) + tc * T::from_f64(1e-9)\n",
    ),
    (
        "F5 circle-torus offset off by e-9",
        "crates/geom-brep/src/curve_face/circle_torus.rs",
        "        offset: w_perp.norm(),",
        "        offset: w_perp.norm() * T::from_f64(1.000000001),",
    ),
    (
        "F6 meridian tilt off by e-9",
        "crates/geom-brep/src/curve_face/circle_torus.rs",
        "    off_centre + (radius - r).abs() + tilt\n",
        "    off_centre + (radius - r).abs() + tilt * T::from_f64(1.000000001)\n",
    ),
    (
        "F7 discriminant off by e-9",
        "crates/geom-brep/src/pair_section/ruling.rs",
        "        (x.abs().from(self.r), x.times(cell.sin))",
        "        (x.abs().from(self.r * T::from_f64(1.000000001)), x.times(cell.sin))",
    ),
    (
        "T1 topo gate never asks",
        TS,
        "    if past.is_empty() { Ok(()) } else { Err(past) }",
        "    let _ = past;\n    Ok(())",
    ),
    (
        "T2 topo move never asks",
        TS,
        """    if past.is_empty() {
        Ok(())
    } else {""",
        """    if true {
        let _ = past;
        Ok(())
    } else {""",
    ),
    (
        "T3 topo reach before box",
        TS,
        TOPO_BOX,
        """    let early = faces_past_reach(body, |_| Ok::<_, core::convert::Infallible>(None), |_| Ok(None), band)
        .unwrap_or_else(|never| match never {});
    if !early.is_empty() {
        return Err(early);
    }
"""
        + TOPO_BOX,
    ),
    (
        "T3b topo move asks the reach before the box",
        TS,
        """    let reads = reads_at(body, motion).map_err(crate::MoveError::Map)?;\n""",
        """    let reads = reads_at(body, motion).map_err(crate::MoveError::Map)?;\n    {\n        let iso = crate::Isometry::Proper(*motion);\n        let early = faces_past_reach(body, |surface| crate::transform::surface_at(motion, surface).map(Some), |curve| placed_edge(&iso, curve).map(Some), band).map_err(crate::MoveError::Map)?;\n        if !early.is_empty() {\n            return Err(crate::MoveError::NotFinished(crate::NotFinished::new(early)));\n        }\n    }\n""",
    ),
    (
        "R2 move asks the stored surface",
        TS,
        """        |surface| crate::transform::surface_at(motion, surface).map(Some),
        |curve| placed_edge(&iso, curve).map(Some),""",
        """        |_| Ok(None),
        |curve| placed_edge(&iso, curve).map(Some),""",
    ),
    (
        "I4a move asks the stored edge",
        TS,
        """        |curve| placed_edge(&iso, curve).map(Some),
        band,""",
        """        |_| Ok(None),
        band,""",
    ),
    (
        "I4b edges never asked",
        TS,
        "    for view in body.edge_views() {\n        let Some(stored) = view.certified() else {\n            continue;\n        };\n        let moved = curve_of(stored)?;",
        "    for view in body.edge_views().take(0) {\n        let Some(stored) = view.certified() else {\n            continue;\n        };\n        let moved = curve_of(stored)?;",
    ),
]
FILTER = (
    "(default() & test(/session_box|tolerance::tests|review_m4_pr2_transform|tier3_tests|a_face_alone_past|extent|scaled_box|cones_apex|held_about_a_point|holds_its_reading_within_the_floor|round_piece|mirror_cap|slender_tank|seamless_frustum|samples|standing|past_the_reach/))"
    " | test(holds_its_reading_within_the_floor) | test(exact_pose) | test(recourse_names_radii)"
    " | test(a_round_piece_near_the_middle_is_asked_its_carriers_extent)"
)
only = sys.argv[1:]
env0 = dict(os.environ, CARGO_INCREMENTAL="0")
PACKAGES = os.environ.get(
    "MUTANTS_PACKAGES", "geom-core geom-brep topo geom profile"
).split()
res = []
for name, f, old, new in M:
    if only and not any(name.startswith(o) for o in only):
        continue
    p = os.path.join(ROOT, f)
    src = open(p).read()
    if src.count(old) != 1:
        res.append((name, "NOT APPLIED (count %d)" % src.count(old)))
        print(res[-1], flush=True)
        continue
    open(p, "w").write(src.replace(old, new))
    try:
        row = [name]
        for eps in ["default", "1.37e-12"]:
            env = dict(env0)
            if eps != "default":
                env["CAD_TOLERANCE_EPS"] = eps
            else:
                env.pop("CAD_TOLERANCE_EPS", None)
            r = subprocess.run(
                [
                    "cargo",
                    "nextest",
                    "run",
                    *(a for c in PACKAGES for a in ("-p", c)),
                    *(["-p", "sweep"] if os.environ.get("WITH_SWEEP") else []),
                    "--features",
                    "test-support",
                    "-P",
                    "ci",
                    "--ignore-default-filter",
                    "--no-fail-fast",
                    "--failure-output",
                    "never",
                    "--success-output",
                    "never",
                    "-E",
                    FILTER,
                ],
                cwd=ROOT,
                env=env,
                capture_output=True,
                text=True,
            )
            out = r.stdout + r.stderr
            fails = [
                line.split(") ", 1)[-1].strip()
                for line in out.splitlines()
                if line.strip().startswith("FAIL [")
            ]
            fails = sorted(set(fails))
            comp = "error[" in out and not fails
            row.append(
                (
                    eps,
                    "COMPILE ERROR"
                    if comp
                    else (
                        "red: %d: %s" % (len(fails), "; ".join(fails[:6]))
                        if fails
                        else "SURVIVES"
                    ),
                )
            )
            open(os.path.join(OUT, name.split()[0] + "-" + eps + ".log"), "w").write(
                out
            )
        res.append(tuple(row))
        print(res[-1], flush=True)
    finally:
        open(p, "w").write(src)
json.dump(
    res,
    open(os.path.join(OUT, "results2.json" if only else "results.json"), "w"),
    indent=1,
)
open(os.path.join(OUT, "done"), "w").write("ok")
