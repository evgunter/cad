#!/usr/bin/env python3
"""The stored-extent door's mutants: apply each, run the door's rows at default and least eps, revert.

Name prefixes as arguments pick mutants. `WITH_SWEEP=1` adds sweep's rows, whose test binary relinks in
minutes: run it on what survives without."""

import subprocess
import os
import sys
import json

ROOT = "/home/user/cad"
OUT = os.path.expanduser("~/.local/share/cad-work/admission-floor/mut4")
SB = "crates/geom-brep/src/session_box.rs"
CE = "crates/geom-brep/src/certify.rs"
TS = "crates/topo/src/session_box.rs"
SL = "crates/geom/src/stored_extent.rs"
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
SLIVER = """                Err(sliver)
                    if sliver.margin.kind() == geom_core::MarginKind::Value
                        || sliver.terminal_sliver =>
                {
                    None
                }"""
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
        SLIVER.replace(
            "                    None\n",
            "                    Some(past(what, sliver.margin))\n",
        ),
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
        "                Err(undecided) => Some(past(what, undecided.margin)),",
        "                Err(undecided) => undecided.margin.is_invalid().then(|| past(what, undecided.margin)),",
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
        "K1 certify classes it definite",
        CE,
        """            Self::PastRoundingReach { .. } => Some(f(crate::recourse::End::Text(
                crate::session_box::STORED_REACH_RECOURSE.into(),
                Ok(geom_core::ladder::Refusal::Limit),""",
        """            Self::PastRoundingReach { .. } => Some(f(crate::recourse::End::Text(
                crate::session_box::STORED_REACH_RECOURSE.into(),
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
        """     tolerance, ",
    geom_core::kernel_limit_last_resort!()""",
        """     tolerance",
    """
        "",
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
    "(default() & test(/session_box|tolerance::tests|review_m4_pr2_transform|tier3_tests|extent|scaled_box|cones_apex|held_about_a_point|holds_its_reading_within_the_floor|round_piece|mirror_cap|slender_tank|seamless_frustum|samples|standing|past_the_reach/))"
    " | test(holds_its_reading_within_the_floor)"
    " | test(a_round_piece_near_the_middle_is_asked_its_carriers_extent)"
)
only = sys.argv[1:]
env0 = dict(
    os.environ,
    CARGO_TARGET_DIR="/home/user/admission-floor-target",
    CARGO_BUILD_JOBS="2",
    CARGO_INCREMENTAL="0",
)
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
                    "-p",
                    "geom-core",
                    "-p",
                    "geom-brep",
                    "-p",
                    "topo",
                    "-p",
                    "geom",
                    "-p",
                    "profile",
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
