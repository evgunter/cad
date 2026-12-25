import re
r='/home/user/head/crates/topo/src/'
def sub(f,a,b,n=1):
    s=open(r+f).read(); assert s.count(a)>=1,(f,a,s.count(a)); 
    if n: assert s.count(a)==n,(f,a,s.count(a))
    open(r+f,'w').write(s.replace(a,b))
c='chart_region.rs'
s=open(r+c).read()
s=s.replace("geom_core::decisions! {","pub(crate) fn mutant(n: &str) -> bool { static M: std::sync::OnceLock<String> = std::sync::OnceLock::new(); M.get_or_init(|| std::env::var(\"REVIEW_MUT\").unwrap_or_default()) == n }\n\ngeom_core::decisions! {",1)
open(r+c,'w').write(s)
sub(c,"""            Ok(Some(NonzeroSign::Negative)) => {
                return Err(ChartRegionError::SenseInverted { face });
            }""","""            Ok(Some(NonzeroSign::Negative)) if mutant("nocheck") => true,
            Ok(Some(NonzeroSign::Negative)) if mutant("nocheckthin") => false,
            Ok(Some(NonzeroSign::Negative)) => {
                return Err(ChartRegionError::SenseInverted { face });
            }""")
sub(c,"            Ok(None) if closed_surface => {","            Ok(None) if closed_surface && !mutant(\"closedthin\") => {")
sub(c,"            Err(diag) if closed_surface => {","            Err(diag) if closed_surface && !mutant(\"closederr\") => {")
sub(c,"            Ok(None) | Err(_) => false,","            Ok(None) | Err(_) => mutant(\"thinccw\"),")
sub(c,"        if turn.is_ok() || closed_surface {","        if mutant(\"spliceall\") || (!mutant(\"dropall\") && (turn.is_ok() || closed_surface)) {")
sub(c,"if unshown.is_none() { rotations }","if unshown.is_none() || mutant(\"match\") { rotations }")
sub(c,"(Err(ended), Some(_)) if !matches!","(Err(ended), Some(_)) if !mutant(\"outlines\") && !matches!")
sub(c,"AreaReading::Walk if let Some(thin) = unshown => {","AreaReading::Walk if !mutant(\"walk\") && let Some(thin) = unshown => {")
sub(c,"(twice_area.abs(), perimeter)","(if mutant(\"ringabs\") { twice_area } else { twice_area.abs() }, perimeter)")
sub(c,"        Facing::Opposite => uv_a.sense.reversed(),","        Facing::Opposite if mutant(\"facing\") => uv_a.sense,\n        Facing::Opposite => uv_a.sense.reversed(),")
sub(c,"        sense: uv_b_own.sense,","        sense: if mutant(\"cylsense\") { uv_b_own.sense.reversed() } else { uv_b_own.sense },")
sub(c,"            sense: uv_b.sense,\n            outer: uv_b.outer.iter().map(fold)","            sense: if mutant(\"foldsense\") { uv_b.sense.reversed() } else { uv_b.sense },\n            outer: uv_b.outer.iter().map(fold)".replace("            sense","            sense",1))
k='census.rs'
sub(k,"                }) => Ok(Facing::Same),","                }) => Ok(if crate::chart_region::mutant(\"presence\") { Facing::Opposite } else { Facing::Same }),")
sub(k,"CarrierPremise::InBand(Facing::Same);","CarrierPremise::InBand(if crate::chart_region::mutant(\"inband\") { Facing::Opposite } else { Facing::Same });")
sub(k,"rest_door_one(body, face_a, face_b, band).map(|_| Facing::Opposite)","rest_door_one(body, face_a, face_b, band).map(|_| if crate::chart_region::mutant(\"record\") { Facing::Same } else { Facing::Opposite })")
sub(k,"    let premise = crate::chart_region::CarrierPremise::Decided(Facing::Opposite);\n    match lane","    let premise = crate::chart_region::CarrierPremise::Decided(if crate::chart_region::mutant(\"verified\") { Facing::Same } else { Facing::Opposite });\n    match lane")
sub(k,"""    let geo = snapshot(body);
    let mut declared = Declared::index(&geo, contacts);""","""    if crate::chart_region::mutant("log") && let Some(lane) = region {
        for (f, _) in body.faces() {
            let read = k_stats::unlogged("F71", || lane.chart_overlap(body, f, body, f, band));
            let kind = body.face_surface(f).map(|s| format!("{:?}", s.kind())).unwrap_or_default();
            let what = match read { Ok(o) => format!("{o:?}"), Err(e) => format!("{e:?}").chars().take_while(|c| c.is_alphanumeric()).collect() };
            use std::io::Write;
            let line = format!("{what} {kind} {}\\n", std::thread::current().name().unwrap_or("?"));
            let mut file = std::fs::OpenOptions::new().create(true).append(true).open("/home/user/sense.log").unwrap();
            file.write_all(line.as_bytes()).unwrap();
        }
    }
    let geo = snapshot(body);
    let mut declared = Declared::index(&geo, contacts);""")
