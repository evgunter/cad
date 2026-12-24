F='/tmp/t/mut/crates/geom-brep/src/locus_certificate.rs'
o=open(F).read()
def r(a,b):
    global o
    assert o.count(a)==1,a; o=o.replace(a,b)
r('let inside = p0 <= lo && hi <= p1;','let inside = (mutant("low") || p0 <= lo) && (mutant("high") || hi <= p1);')
r('self.0.band == band\n','(mutant("band") || self.0.band == band)\n')
r('(same(h1, s1) && same(h2, s2) || same(h1, s2) && same(h2, s1))','(mutant("pair") || same(h1, s1) && same(h2, s2) || !mutant("order") && same(h1, s2) && same(h2, s1))')
r('&& !self.reads_both_nappes()','&& (mutant("cone") || !self.reads_both_nappes())')
r('&& self.proved_over((-hi, -lo))','&& !mutant("norun") && self.proved_over(if mutant("noneg") { (lo, hi) } else if mutant("noswap") { (-lo, -hi) } else { (-hi, -lo) })')
r('inside || whole && w0 <= lo && hi <= w1','inside || whole && (mutant("window") || w0 <= lo && hi <= w1)')
r('let whole = p0 <= o0 && o1 <= p1;','let whole = mutant("part") || p0 <= o0 && o1 <= p1;')
r('inside && on_the_base_turn','inside && (mutant("exact") || on_the_base_turn)')
r('        k_stats::relog(&here);\n        Ok(held.clone())','        if !mutant("relog") { k_stats::relog(&here); }\n        Ok(held.clone())')
r('            .filter(|c| c.covers(carrier, params, pair, band))','            .filter(|c| mutant("all") || !mutant("none") && c.covers(carrier, params, pair, band))')
o+='\nfn mutant(name: &str) -> bool {\n    std::env::var("MUTANT").is_ok_and(|m| m == name)\n}\n'
open(F,'w').write(o)
