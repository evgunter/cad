import sys
p=sys.argv[1]+'/crates/topo/src/injective.rs'; s=open(p).read()
old="    match near.vertices.iter().find(|v| tied(v)) {\n        Some(&v) => Outcome::Refuse("
assert s.count(old)==1
s=s.replace(old,"    match near.vertices.iter().find(|v| tied(v) && false) {\n        Some(&v) => Outcome::Refuse(")
open(p,'w').write(s)
