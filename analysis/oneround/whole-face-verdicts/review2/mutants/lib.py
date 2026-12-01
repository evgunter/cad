import sys
W = sys.argv[1]
def sub(rel, a, b, count=1):
    p = f'{W}/{rel}'; s = open(p).read()
    assert s.count(a) >= 1, (rel, a)
    open(p, 'w').write(s.replace(a, b, count))
PF = 'crates/topo/src/splitting/parallel_face.rs'
RU = 'crates/topo/src/splitting/rules.rs'
CV = 'crates/topo/src/cover.rs'
VD = 'crates/topo/src/boolean/carrier_pair/verdict.rs'
BM = 'crates/topo/src/boolean/mod.rs'
GL = 'crates/topo/src/boolean/glue.rs'
