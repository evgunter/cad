import sys,re
root=sys.argv[1]
LOG='''
#[doc(hidden)]
pub fn rv_log(kind: &str, line: String) {
    use std::io::Write;
    let Ok(dir) = std::env::var("RVLOG") else { return };
    let name = std::thread::current().name().unwrap_or("?").to_string();
    let path = format!("{dir}/{}", std::process::id());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{name}\\t{kind}\\t{line}");
    }
}
'''
p=root+'/crates/topo/src/census.rs'
s=open(p).read()
a=s.index('fn self_touch_verdict<T: geom_brep::ScalarLanes>(')
b=s.index(') -> TouchVerdict {',a)
e=s.index('\n}\n',b)
body=s[b+len(') -> TouchVerdict {'):e]
new=s[:b]+') -> TouchVerdict {\n    let rv_out: TouchVerdict = (|| {'+body+'\n    })();\n    crate::link::rv_log("ST", format!("{at:?}\\t{rv_out:?}"));\n    rv_out'+s[e:]
open(p,'w').write(new)
p=root+'/crates/topo/src/link.rs'
s=open(p).read()
a=s.index('    pub(crate) fn reads_tied(')
b=s.index(') -> Result<Material, Unread<T>> {',a)
# find end of fn: next "\n    }\n"
e=s.index('\n    }\n',b)
body=s[b+len(') -> Result<Material, Unread<T>> {'):e]
new=s[:b]+') -> Result<Material, Unread<T>> {\n        let rv_p = self.p;\n        let rv_g = format!("{given:?}");\n        let rv_out: Result<Material, Unread<T>> = (|| {'+body+'\n        })();\n        rv_log("RT", format!("{rv_p:?}\\t{q:?}\\t{rv_g}\\t{:?}", rv_out.as_ref().ok()));\n        rv_out'+s[e:]
new=new+LOG
open(p,'w').write(new)
