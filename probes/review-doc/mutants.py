import subprocess, os, re, sys
R=os.path.expanduser("~/.local/share/cad-work/review-doc/cad/")
S=""
W=R+"crates/editor-core/src/eval/wire.rs"; E=R+"crates/editor-core/src/eval/mod.rs"
C=R+"crates/editor-core/src/coincide.rs"; T=R+"crates/editor-core/src/take_over.rs"
P=R+"crates/editor-core/src/checks/pieces.rs"; D=R+"crates/editor-core/src/verbs/draft.rs"
M=[
("neutral normal := pull (a tilted neutral plane is lost)",W,"                origin: PoseValue::plane_foot(normal, offset),\n                normal,","                origin: PoseValue::plane_foot(normal, offset),\n                normal: along,"),
("pull := the plane's normal",W,"            pull: along,\n","            pull: normal,\n"),
("angle's sign dropped",W,"            angle: slot_angle(vals, crate::verbs::draft::DRAFT_SLOTS.size_slot),","            angle: { let a = slot_angle(vals, crate::verbs::draft::DRAFT_SLOTS.size_slot); let r = a.get(); geom_core::Angle::radians(r.abs()) },"),
("a wall dropped",W,"    faces.sort_unstable();\n    let built = verbs::Draft {","    faces.sort_unstable();\n    if faces.len() > 1 { faces.pop(); }\n    let built = verbs::Draft {"),
("walls not in the content key",E,"                selected(selections, *walls),\n                crate::verbs::draft::DRAFT_SLOTS,","                { let _ = walls; &[] },\n                crate::verbs::draft::DRAFT_SLOTS,"),
("neutral's datum lever dropped",W,"            carries_datums(doc, &neutral_view, *neutral, to_plane, true, tol)?;\n            let pull_view","            let _ = to_plane;\n            let pull_view"),
("pull's datum lever dropped",W,"            carries_datums(doc, &pull_view, *pull, body_reach, true, tol)?;\n            wire_draft","            let _ = body_reach;\n            wire_draft"),
("a delete of a copy does not follow a draft (take_over)",T,"doc.selection(read).map_or(read, |select| select.body.read)","read"),
("a turned wall reads as the source's own",C,"select.names.contains(&name)","false"),
("an unselected face reads as the draft's",C,"if name.kind != crate::names::EntityKind::Face || select.names.contains(&name)","if true"),
("an edge reads as the source's own",C,"if name.kind != crate::names::EntityKind::Face || select.names.contains(&name)","if select.names.contains(&name)"),
("a refused carry is not ContactCarry",W,"                topo::DraftError::Carry { refusal } => NodeErrorKind::ContactCarry { refusal },\n",""),
("refusal site not read",W,"                        site: super::Site::of(site),\n                    }","                        site: { let _ = site; super::Site::of(Vec::new()) },\n                    }"),
("pull not read into the operand's frame",W,"    let pull = pull.read_into(operand.frame(), b)?;\n    let Some(along)","    let pull = pull.in_its_space(b)?;\n    let Some(along)"),
("neutral not read into the operand's frame",W,"    let neutral = neutral.read_into(operand.frame(), b)?;\n    let PoseValue::Plane { normal, offset } = neutral else {\n        unreachable!(\n            \"the door admits a plane alone at a draft's","    let neutral = neutral.in_its_space(b)?;\n    let PoseValue::Plane { normal, offset } = neutral else {\n        unreachable!(\n            \"the door admits a plane alone at a draft's"),
]
sel=[int(x) for x in sys.argv[1:]] or range(len(M))
env=dict(os.environ)
for i in sel:
    name,f,a,b=M[i]
    src=open(f).read()
    if src.count(a)!=1: print(f"[{i}] {name}: PATTERN x{src.count(a)}",flush=True); continue
    open(f,"w").write(src.replace(a,b))
    try:
        r=subprocess.run(["cargo","test","-p","editor-core","--test","probe_doc","--","a_draft_is","--skip","probes::","--test-threads=3"],cwd=R,env=env,capture_output=True,text=True)
        out=r.stdout+r.stderr
        open(S+f"mut{i}.log","w").write(out)
        if "test result" not in out: print(f"[{i}] {name}: DID NOT BUILD: "+" / ".join(re.findall(r"^error.*",out,re.M)[:3]),flush=True)
        else:
            bad=re.findall(r"^test (\S+) \.\.\. FAILED",out,re.M)
            print(f"[{i}] {name}: "+("SURVIVES" if not bad else "killed by "+", ".join(x.split("::")[-1] for x in bad)),flush=True)
    finally: open(f,"w").write(src)
