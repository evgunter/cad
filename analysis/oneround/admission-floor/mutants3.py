#!/usr/bin/env python3
"""Item 3/4/5 mutants: apply each, run the reach rows at default and least eps, revert."""

import subprocess
import os
import sys
import json

ROOT = "/home/user/cad"
OUT = os.path.expanduser("~/.local/share/cad-work/admission-floor/mut3")
SB = "crates/geom-brep/src/session_box.rs"
CE = "crates/geom-brep/src/certify.rs"
TS = "crates/topo/src/session_box.rs"
SL = "crates/geom/src/stored_lengths.rs"
CO = "crates/geom/src/curves/conic.rs"
TO = "crates/geom-core/src/tolerance.rs"
REACH = "    let reach = geom_core::tolerance::rounding_reach(band.zero(), band.k());\n    let past = |what, margin|"
CERT_ASK = """    if let Some(past) = crate::session_box::stored_past_reach(spec.carrier.stored_lengths(), band) {
        return Err(CertifyError::PastRoundingReach { past });
    }
"""
CERT_BOX = """    use crate::session_box::BoxRefusal;
    crate::session_box::edge_in_box("""
SLIVER = """            Err(sliver)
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
    ("D2a reach x1.4", SB, REACH, REACH.replace("band.k());", "band.k()) * 1.4;")),
    ("D2b reach x1.5", SB, REACH, REACH.replace("band.k());", "band.k()) * 1.5;")),
    (
        "D3 in-band refused",
        SB,
        SLIVER,
        """            Err(sliver)
                if sliver.margin.kind() == geom_core::MarginKind::Value
                    || sliver.terminal_sliver =>
            {
                Some(past(what, sliver.margin))
            }""",
    ),
    (
        "N1 non-finite asked (filter dropped)",
        SB,
        "        .filter(|&(_, length)| geom_core::is_finite_length(length))\n",
        "",
    ),
    (
        "BASE clean tree",
        SB,
        "pub fn stored_past_reach<T: Decide>(",
        "pub fn stored_past_reach<T: Decide>(",
    ),
    (
        "N2 straddle admitted",
        SB,
        "            Err(undecided) => Some(past(what, undecided.margin)),",
        "            Err(undecided) => undecided.margin.is_invalid().then(|| past(what, undecided.margin)),",
    ),
    (
        "O1 certify reach before box",
        CE,
        CERT_BOX,
        CERT_ASK.replace("    if let", "    if let", 1) + CERT_BOX,
    ),
    ("O2 certify never asks", CE, CERT_ASK, ""),
    (
        "S1 spindle minor radius unread",
        SL,
        "                (Radius, sheet.minor_radius()),\n",
        "",
    ),
    ("S3 spiric offset unread", SL, "                (Offset, offset.abs()),\n", ""),
    (
        "S4 ellipse semi_v unread",
        CO,
        "                (SemiAxis, self.semi_v.get()),\n",
        "",
    ),
    (
        "E3 eps_admitting_length wrong",
        TO,
        "    (length * ADMISSION_FLOOR / ((k - 1.0) * SESSION_BOX_DIAGONAL)).max(eps_min(k))",
        "    (length * 2.0 * ADMISSION_FLOOR / ((k - 1.0) * SESSION_BOX_DIAGONAL)).max(eps_min(k))",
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
FILTER = "test(/session_box|tolerance::tests|review_m4_pr2_transform|tier3_tests|eps_admitting|past_the_reach|rounding_reach/)"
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
