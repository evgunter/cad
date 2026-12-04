import sys
p=sys.argv[1]+"/crates/topo/src/census.rs"
s=open(p).read()
old="""            let errors = crate::validate_pseudomanifold(&body, &records, tol).unwrap_err();
            let pair = [ea.key, eb.key];"""
assert s.count(old)==1, s.count(old)
new=old+"""
            {
                let mut kinds: Vec<String> = errors
                    .iter()
                    .map(|e| match e {
                        ValidationError::CensusEscalated { cause } => {
                            format!("CensusEscalated({:?})", cause.predicate)
                        }
                        other => {
                            let d = format!("{other:?}");
                            d.split(|c: char| !c.is_alphanumeric()).next().unwrap_or("").to_string()
                        }
                    })
                    .collect();
                kinds.sort();
                eprintln!("R2E2 f={f} errors: {kinds:?}");
            }"""
open(p,"w").write(s.replace(old,new))
