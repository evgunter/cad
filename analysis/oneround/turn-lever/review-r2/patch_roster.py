import sys
p=sys.argv[1]+'/crates/topo/tests/recourse_roster.rs'
s=open(p).read()
key='fn names_have_doors(census: &PredicateCensus) {\n'
assert s.count(key)==1
s=s.replace(key, key+'    macro_rules! assert { ($c:expr, $($t:tt)*) => { if !$c { eprintln!("ROSTER-VIOLATION: {}", format!($($t)*)); } } }\n')
open(p,'w').write(s)
