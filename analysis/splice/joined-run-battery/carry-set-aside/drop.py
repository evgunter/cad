# plants the lost landing: RV_DROP=first|last treats that landing read of each record as unread; tells what the next finish on the thread says
import sys,re
r=sys.argv[1]
p=r+'/crates/topo/src/boolean/records.rs'; s=open(p).read()
old="""                            _ => match confirm.meets(pair, &beside[s]) {
                                Ok(true) => {}
"""
assert old in s
s=s.replace(old,"""                            _ => match confirm.meets(pair, &beside[s]) {
                                Ok(true) => {
                                    rv_reads += 1;
                                    if Some(rv_reads) == crate::rv_drop::nth() {
                                        crate::rv_drop::note(body, pair, confirm.census_asks(pair));
                                        rv_lost = true;
                                        set_aside.get_or_insert_with(unread_pair);
                                        continue;
                                    }
                                }
""",1)
s=s.replace("        let mut set_aside: Option<CarryRefusal> = None;\n","        let mut set_aside: Option<CarryRefusal> = None;\n        let mut rv_reads = 0_usize;\n        let mut rv_lost = false;\n",1)
s=s.replace("        if landed || on_structure {\n            continue;\n        }\n","        if landed || on_structure {\n            if rv_lost { crate::rv_drop::settled(); }\n            continue;\n        }\n        if rv_lost { crate::rv_drop::refused(); }\n",1)
open(p,'w').write(s)
p=r+'/crates/topo/src/props.rs'; s=open(p).read()
old="        crate::finish::with_refusals(Self::finish_completed(completed, records, tol), refused)\n    }\n\n    /// **The verdict of a completed body**"
assert old in s
s=s.replace(old,"        let rv_held = records.clone();\n        let rv = crate::finish::with_refusals(Self::finish_completed(completed, records, tol), refused);\n        crate::rv_drop::finished(&rv_held, rv.as_ref().err().map(|e| e.as_slice()));\n        rv\n    }\n\n    /// **The verdict of a completed body**",1)
open(p,'w').write(s)
p=r+'/crates/topo/src/lib.rs'; s=open(p).read()
s+="\nmod rv_drop;\n"; open(p,'w').write(s)
open(r+'/crates/topo/src/rv_drop.rs','w').write('''//! plant
use std::cell::RefCell;
use std::io::Write;
thread_local! { static LOST: RefCell<(Vec<(crate::Contact, String)>, Vec<(crate::Contact, String)>)> = const { RefCell::new((Vec::new(), Vec::new())) }; }
fn out(s: &str) {
    let Ok(p) = std::env::var("RV_DROP_LOG") else { return };
    let t = std::thread::current();
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(p).unwrap();
    f.write_all(format!("{} | {s}\\n", t.name().unwrap_or("?")).as_bytes()).unwrap();
}
pub(crate) fn nth() -> Option<usize> { std::env::var("RV_DROP").ok()?.parse().ok() }
pub(crate) fn note<T: geom_core::Real>(body: &crate::Body<T>, pair: crate::Contact, asks: bool) {
    let k = |c: crate::Cell| match c {
        crate::Cell::Vertex(_) => "V".to_owned(),
        crate::Cell::Edge(_) => "E".to_owned(),
        crate::Cell::Face(f) => format!("F{}", body.face_views().find(|v| v.key() == f).map_or("?".into(), |v| format!("{:?}", v.expect_described().kind()))),
    };
    let s = format!("{} asks={asks} {:?}", pair.cells().map(k).join("+"), pair.cells());
    LOST.with(|l| l.borrow_mut().0.push((pair, s)));
}
pub(crate) fn settled() { LOST.with(|l| { let mut l = l.borrow_mut(); let x = l.0.pop().unwrap(); l.1.push(x); }); }
pub(crate) fn refused() { LOST.with(|l| { let x = l.borrow_mut().0.pop().unwrap(); out(&format!("only landing, refused: {}", x.1)); }); }
pub(crate) fn finished(held: &crate::ContactRecords, err: Option<&[crate::validate::ValidationError]>) {
    LOST.with(|l| {
        for (pair, x) in l.borrow_mut().1.drain(..) { let again = held.rows().iter().any(|r| r.record == pair);
            out(&format!("{}: {x} | {}", if again { "landed by another row" } else if err.is_none() { "SILENT" } else { "loud" }, err.map_or(String::new(), |e| format!("{e:?}").chars().take(400).collect())));
        }
    });
}
''')

