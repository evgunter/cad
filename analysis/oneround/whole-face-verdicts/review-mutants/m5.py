# M5: the pair's ball shrunk to one face (boolean mint)
p='/home/user/cad/crates/topo/src/boolean/carrier_pair/verdict.rs'
s=open(p).read()
a="        Over::Pair => seated_extent((a, fa), (b, fb), band),"; assert a in s
b="        Over::Moved(side, moved) => glue_extent(a.body(), fa, b.body(), fb, (side, moved), band),"; assert b in s
s=s.replace(a,"        Over::Pair => seated_extent((a, fa), (a, fa), band),").replace(b,"        Over::Moved(..) => seated_extent((a, fa), (a, fa), band),")
open(p,'w').write(s)
