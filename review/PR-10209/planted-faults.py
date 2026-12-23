import sys, subprocess, re, os
F = "crates/step-import/src/one_record.rs"
B = "crates/step-import/src/build.rs"
plants = {
 # greedy: an in-band pair met while forming sets refuses, as the old walk did
 "F1a_inband_pair_refuses": [(F,
  """            if linked(solid, &regions, a, b, file) {
                links.push((i, j));
            }""",
  """            if linked(solid, &regions, a, b, file) {
                links.push((i, j));
            } else if let Some(agree) = charts_agree(solid, a.record, b.record) {
                let _ = agree;
                let g = farthest(solid, &regions, &a.faces, b.record)
                    .zip(farthest(solid, &regions, &b.faces, a.record))
                    .map(|(x, y)| x.max(y));
                if let Some(g) = g
                    && file.read(Reading::OneRecord, g) == Read::InBand
                    && solid.faces[a.faces[0]].sense == (solid.faces[b.faces[0]].sense == agree)
                {
                    return Err(file.refused(b.record, file.ambiguous(Reading::OneRecord, g)));
                }
            }""")],
 # greedy: a record already joined links nothing more (a kept group's faces never grow)
 "F1b_joined_records_link_nothing": [(F,
  """    let mut links = Vec::new();
    for (i, a) in worn.iter().enumerate() {
        for (j, b) in worn.iter().enumerate().skip(i + 1) {
            if linked(solid, &regions, a, b, file) {
                links.push((i, j));
            }
        }
    }""",
  """    let mut links = Vec::new();
    let mut gone = std::collections::BTreeSet::new();
    for (j, b) in worn.iter().enumerate() {
        for (i, a) in worn.iter().enumerate().take(j) {
            if !gone.contains(&i) && linked(solid, &regions, a, b, file) {
                links.push((i, j));
                gone.insert(j);
                break;
            }
        }
    }""")],
 "F2_one_way_reading": [(F, """            .into_iter()
            .all(|(faces, on)| {""", """            .into_iter()
            .any(|(faces, on)| {""")],
 "F3_other_facing_unread": [(F,
  """        for &face in &w.faces {
            let gap = gap(solid, regions[face].as_ref(), face, kept).filter(|_| faces);""",
  """        for &face in &w.faces {
            if solid.faces[face].sense != solid.faces[w.faces[0]].sense {
                continue;
            }
            let gap = gap(solid, regions[face].as_ref(), face, kept).filter(|_| faces);""")],
 "F4_keep_first_regardless": [(F,
  """        let k = topo::first_that_holds(set.len(), |k| unheld(solid, &regions, set, k, file))
            .map_err(|off| refusal(solid, &off, file))?;""",
  """        let k = 0;
        let _ = (&unheld, &refusal);"""),
  (F, """            let moved_by = farthest(solid, &regions, &joined.faces, kept)
                .unwrap_or_else(|| unreachable!("a record that holds its set read each face"));""",
      """            let moved_by = farthest(solid, &regions, &joined.faces, kept).unwrap_or(0.0);""")],
 "F5_own_plane_unread": [(F,
  "    farthest(m, height(to)).max(farthest(m - n * cosine, height(to) - height(own) * cosine))",
  "    let _ = (n, cosine, height(own));\n    farthest(m, height(to))")],
 "F6_unheld_set_left_unjoined": [(F,
  """        let k = topo::first_that_holds(set.len(), |k| unheld(solid, &regions, set, k, file))
            .map_err(|off| refusal(solid, &off, file))?;""",
  """        let Ok(k) = topo::first_that_holds(set.len(), |k| unheld(solid, &regions, set, k, file))
            .map_err(|off| refusal(solid, &off, file)) else { continue };""")],
 "F7_undecided_never": [(B,
  """    analytic_pair(id, spec, (sa, sb), &region, extent, (file, eps_band)).map_err(|unbuilt| {
        crate::one_record::undecided(solid, (plus, minus), file).unwrap_or(unbuilt)
    })""",
  """    analytic_pair(id, spec, (sa, sb), &region, extent, (file, eps_band))""")],
 "F8_sense_not_restated": [(F, "            face.sense = face.sense == agree;", "            let _ = agree;")],
 "F9_last_that_holds": [(F,
  """        let k = topo::first_that_holds(set.len(), |k| unheld(solid, &regions, set, k, file))
            .map_err(|off| refusal(solid, &off, file))?;""",
  """        let k = topo::first_that_holds(set.len(), |k| unheld(solid, &regions, set, set.len() - 1 - k, file))
            .map(|k| set.len() - 1 - k)
            .map_err(|off| refusal(solid, &off, file))?;""")],
 "F10_refusal_reports_last_tried": [(F, "            if k > 0 {\n                return Some(Unheld { face, gap });\n            }\n", "")],
 "F11_link_one_facing_only": [(F, "    [true, false].into_iter().any(|sense| {", "    [true].into_iter().any(|sense| {")],
 "F12_undecided_ignores_facing": [(F, "    if (a.sense == b.sense) != agree {\n        return None;\n    }\n", "    let _ = agree;\n")],
 "F13_refusal_names_first_unheld_face": [(F, "            if k > 0 {\n                return Some(Unheld { face, gap });\n            }\n", "            if k < usize::MAX {\n                return Some(Unheld { face, gap });\n            }\n")],
 "F15_undecided_names_earlier": [(F, "std::cmp::max_by_key(a.record, b.record", "std::cmp::min_by_key(a.record, b.record")],
 "F16_round_gap_swapped": [(F, "        _ => round_gap(to, own, region)?,", "        _ => round_gap(own, to, region)?,")],
 "F17_moves_only_same_facing_faces": [(F, "        for &fi in &joined.faces {\n            let face = &mut solid.faces[fi];", "        for &fi in &joined.faces {\n            if solid.faces[fi].sense != solid.faces[joined.faces[0]].sense { continue; }\n            let face = &mut solid.faces[fi];")],
}
only = sys.argv[1:]
env = dict(os.environ, CARGO_TARGET_DIR="/home/user/review-target")
for name, edits in plants.items():
    if only and name not in only: continue
    subprocess.run(["git", "checkout", "--", F, B], check=True)
    ok = True
    for path, old, new in edits:
        s = open(path).read()
        if s.count(old) != 1:
            print(f"## {name}: PLANT DID NOT APPLY ({s.count(old)} matches) in {path}"); ok = False; break
        open(path, "w").write(s.replace(old, new))
    if not ok: continue
    out = ""
    for cmd in (["cargo","test","-p","step-import","--lib","--","one_record","a_crease"],
                ["cargo","test","-p","step-import","--test","all","--","one_record","two_records_of_one_round","records_follow_the_file","a_relation_the_file_band"]):
        r = subprocess.run(cmd, env=env, capture_output=True, text=True)
        out += r.stdout + r.stderr
    if "error[" in out or "error:" in out and "could not compile" in out:
        errs = [l for l in out.splitlines() if l.startswith("error")][:5]
        print(f"## {name}: DOES NOT COMPILE {errs}")
        continue
    failed = sorted(set(re.findall(r"^test (\S+) \.\.\. FAILED", out, re.M)))
    res = re.findall(r"test result: .*", out)
    print(f"## {name}: {len(failed)} red: {failed}\n   {res}")
subprocess.run(["git", "checkout", "--", F, B], check=True)
