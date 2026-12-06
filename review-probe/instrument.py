import sys
p=sys.argv[1]
s=open(p).read()
old="pub(super) fn gate<T: Decide + Bounds + AtRestPolicy>(\n    body: Body<T>,\n    held: &Held<'_>,\n    band: Band,\n    tol: Tol,\n) -> Result<T::Finished, BooleanError> {\n"
assert s.count(old)==1
new=old+"""    let out = gate_inner(body, held, band, tol);
    if let Ok(dir) = std::env::var("GATE_LOG") {
        use std::io::Write as _;
        let name = std::env::args().skip(1).find(|a| !a.starts_with('-')).unwrap_or_default();
        let tag = match &out {
            Ok(_) => "B".to_string(),
            Err(BooleanError::ResultInvalid { findings }) => {
                let mut v: Vec<String> = findings
                    .as_slice()
                    .iter()
                    .map(|f| {
                        let d = format!("{f:?}");
                        d.split(|c: char| c == ' ' || c == '{' || c == '(').next().unwrap_or("").to_string()
                    })
                    .collect();
                v.sort();
                format!("R:{}", v.join(","))
            }
            Err(e) => {
                let d = format!("{e:?}");
                format!("E:{}", d.split(|c: char| c == ' ' || c == '{' || c == '(').next().unwrap_or(""))
            }
        };
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(format!("{dir}/{}", std::process::id())) {
            let _ = writeln!(f, "{name}\\t{tag}");
        }
    }
    out
}

fn gate_inner<T: Decide + Bounds + AtRestPolicy>(
    body: Body<T>,
    held: &Held<'_>,
    band: Band,
    tol: Tol,
) -> Result<T::Finished, BooleanError> {
"""
s=s.replace(old,new)
open(p,'w').write(s)
