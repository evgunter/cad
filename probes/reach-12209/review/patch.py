import re,sys
root=sys.argv[1]
def sub(path, pairs):
    p=f"{root}/{path}"; s=open(p).read()
    for a,b in pairs:
        assert s.count(a)==1,(path,a,s.count(a)); s=s.replace(a,b)
    open(p,"w").write(s)
sub("crates/geom-brep/src/pair_section.rs",[
("    Some(ball.widened(T::from_f64(1.25)))\n}",
"""    match rv("BALL").as_str() {
        "none" => None,
        "" => Some(ball.widened(T::from_f64(1.25))),
        by => Some(ball.widened(T::from_f64(1.25 * by.parse::<f64>().unwrap()))),
    }
}

/// Review switch.
pub fn rv(name: &str) -> String {
    std::env::var(format!("RV_{name}")).unwrap_or_default()
}"""),
])
sub("crates/topo/src/replace_face.rs",[
("                    of_loops: whole.is_some(),","                    of_loops: whole.is_some() && rv(\"LOOPS\").is_empty(),"),
("                MovedEdgeCause::OffItsReading | MovedEdgeCause::CutOpen => MayTurnOn::EndsOf(edge),",
 "                MovedEdgeCause::CutOpen if !rv(\"ENDS\").is_empty() => MayTurnOn::NoCut,\n                MovedEdgeCause::OffItsReading | MovedEdgeCause::CutOpen => MayTurnOn::EndsOf(edge),"),
("    if runs_forward(&plan.spec.carrier, ends, false, band)? {\n        return Ok(());\n    }\n    Err(cut())",
 "    if !rv(\"FORWARD\").is_empty() || runs_forward(&plan.spec.carrier, ends, false, band)? {\n        return Ok(());\n    }\n    Err(cut())"),
("            _ => Rung::Passes,\n        },\n        Over::Near(wide) => {",
 """            got => {
                if !rv("LOG").is_empty() {
                    match &got {
                        Ok(o) => eprintln!("RVLOG whole-fails {}", o.section.as_ref().err().map_or(String::new(), |e| format!("{e:?}").chars().take(300).collect())),
                        Err(e) => eprintln!("RVLOG whole-errs {}", format!("{e:?}").chars().take(300).collect::<String>()),
                    }
                }
                if rv("FINAL").is_empty() { Rung::Passes } else { Rung::Answers(got) }
            }
        },
        Over::Near(wide) => {
            if !rv("LOG").is_empty() { eprintln!("RVLOG near bounded={}", whole.is_some()); }"""),
("use crate::offset_derive::SectionVerdict as V;","use crate::offset_derive::SectionVerdict as V;"),
])
p=f"{root}/crates/topo/src/replace_face.rs"; s=open(p).read()
s=s.replace("    let cut_open = over_ball.cut_open();","    let cut_open = over_ball.cut_open();\n    if cut_open && !rv(\"LOG\").is_empty() { eprintln!(\"RVLOG cut-open {edge:?}\"); }",1)
i=s.index("/// **The section of the moved walls `(a, b)` for one edge")
s=s[:i]+"use geom_brep::pair_section::rv;\n\n"+s[i:]
open(p,"w").write(s)
