"""C9: the reviewer's mutants of `carrier_distance.rs`, each run against
the unit's rows (cone_run_rows, end_rule_rows, line_run_rows)."""
import subprocess, sys, os, re
ROOT = '/home/user/cad'
F = ROOT + '/crates/geom-brep/src/curve_face/carrier_distance.rs'
pristine = open(sys.argv[1]).read()
M = [
 ("M1 the whole line's least never consulted (the `lowest` clause off)",
  "if monotone || (self.lowest)().is_some_and(|least| not_under(&run_point(least, band))) {",
  "if monotone {"),
 ("M2 the split's two sides climb the wrong way round",
  "let sides = (stretch(T::zero() - rate, lo, at), stretch(rate, at, hi));",
  "let sides = (stretch(rate, lo, at), stretch(T::zero() - rate, at, hi));"),
 ("M3 `lowest` adds the height's term in place of taking it off",
  "lowest: || Some(self.off_axis * turn / self.across - height * self.sin),",
  "lowest: || Some(self.off_axis * turn / self.across + height * self.sin),"),
 ("M4 a stretch too short to fall is not read (third tangent clause off)",
  "                || not_under(&run_piece(end_dist - (end - root).abs(), band))\n", ""),
 ("M5 the tangent from the root is not read (second tangent clause off)",
  "                || not_under(&tangent(root, root_dist, end))\n", ""),
 ("M6 one stretch's height at the nearest point is not turned to its nappe",
  "height: at_root.turn(self.height_at(self.nearest)),",
  "height: self.height_at(self.nearest),"),
 ("M7 a run across the apex's plane is read as one stretch (ends on unlike nappes not split)",
  "            && at_root == at_end\n", ""),
 ("M8 the cone's slope leaves out the climb's part",
  "out * self.cos - climb * self.sin", "out * self.cos"),
 ("M9 the least point is put on the wrong side of the nearest point",
  "let free = self.nearest + self.off_axis * climb * self.sin / (self.across * turn);",
  "let free = self.nearest - self.off_axis * climb * self.sin / (self.across * turn);"),
 ("M10 ends decided on opposite sides of the least point read as monotone",
  "(Ok(Sign::Positive), Ok(Sign::Positive)) | (Ok(Sign::Negative), Ok(Sign::Negative))",
  "(Ok(Sign::Positive | Sign::Negative), Ok(Sign::Positive | Sign::Negative))"),
 ("M11 the cylinder's slope has the wrong sign",
  "slope: |t| from_axis(t).normalize().dot(turned),",
  "slope: |t| T::zero() - from_axis(t).normalize().dot(turned),"),
 ("M12 the nappe is chosen on the least band, not the session's",
  'k_stats::choose_at("curve_face_end_run_apex", height, "F63", band)',
  'k_stats::choose_at("curve_face_end_run_apex", height, "F63", Band::least())'),
 ("M13 the least point's own reading within the zero is not enough: a decided-off least reads as the ends (Leaves lost)",
  "Ok(Sign::Positive | Sign::Negative) => return Between::Leaves,\n            Err(diag) => diag,\n        };\n        let side",
  "Ok(Sign::Positive | Sign::Negative) => return as_the_ends(open),\n            Err(diag) => diag,\n        };\n        let side"),
 ("M14 the sphere's slope has the wrong sign",
  "slope: |t| from(t).normalize().dot(line.dir.get()),",
  "slope: |t| T::zero() - from(t).normalize().dot(line.dir.get()),"),
 ("M15 the split's sides are not read at all (crossing alone)",
  "        match sides {\n            (Between::Leaves, _) | (_, Between::Leaves) => Between::Leaves,\n            (Between::Stays, other) | (other, _) => other,\n        }",
  "        let _ = sides;\n        as_the_ends(open)"),
 ("M16 the cone's free point leaves out sin α",
  "let free = self.nearest + self.off_axis * climb * self.sin / (self.across * turn);",
  "let free = self.nearest + self.off_axis * climb / (self.across * turn);"),
]
only = sys.argv[2:] 
env = dict(os.environ, CARGO_TARGET_DIR='/home/user/tgt-head')
for name, a, b in M:
    if only and name.split()[0] not in only: continue
    assert pristine.count(a) == 1, (name, pristine.count(a))
    open(F, 'w').write(pristine.replace(a, b))
    out = ''
    for eps in ['1e-9', '1e-12']:
        e = dict(env, CAD_TOLERANCE_EPS=eps)
        r = subprocess.run(['cargo', 'test', '-p', 'geom-brep', '--lib', '--', 'curve_face::cone_run_rows', 'curve_face::end_rule_rows', 'curve_face::line_run_rows', 'review_probe::probe_lowest_decides', '--nocapture'], cwd=ROOT, env=e, capture_output=True, text=True)
        t = r.stdout + r.stderr
        if 'error[' in t or 'could not compile' in t:
            out += f'  eps {eps}: DID NOT COMPILE\n' + '\n'.join(t.splitlines()[-15:]) + '\n'; break
        failed = sorted(set(re.findall(r'^test (\S+) \.\.\. FAILED', t, re.M)))
        tot = re.findall(r'^total .*', t, re.M)
        res = re.findall(r'test result: .*', t)
        out += f'  eps {eps}: {"RED: " + ", ".join(x.split("::")[-2] + "::" + x.split("::")[-1] for x in failed) if failed else "SURVIVES (all rows green)"} | lowest-probe {tot} \n'
    print(name + '\n' + out, flush=True)
open(F, 'w').write(pristine)
