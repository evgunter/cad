import subprocess,re
F='/tmp/t/mut/crates/geom-brep/src/locus_certificate.rs'
o=open(F).read()
M=[("low end",'let inside = p0 <= lo && hi <= p1;','let inside = hi <= p1;'),
("high end",'let inside = p0 <= lo && hi <= p1;','let inside = p0 <= lo;'),
("any band",'self.0.band == band','(self.0.band == band || true)'),
("one order",'|| same(h1, s2) && same(h2, s1))',')'),
("cone read",'&& !self.reads_both_nappes()',''),
("not negated",'&& self.proved_over((-hi, -lo))','&& self.proved_over((lo, hi))'),
("window unbounded",'inside || whole && w0 <= lo && hi <= w1','inside || whole'),
("part turn",'let whole = p0 <= o0 && o1 <= p1;','let whole = true; let _ = (o0, o1);'),
("exact off base turn",'inside && on_the_base_turn','{ let _ = on_the_base_turn; inside }'),
("no relog",'        k_stats::relog(&here);\n        Ok(held.clone())','        Ok(held.clone())'),
]
for n,a,b in M: print(n,o.count(a))
import sys
if len(sys.argv)>1:
    for n,a,b in M:
        assert o.count(a)==1,n
        open(F,'w').write(o.replace(a,b))
        r=subprocess.run('cargo test -p geom-brep --lib locus_certificate 2>&1',shell=True,cwd='/tmp/t/mut',env={**__import__('os').environ,'CARGO_TARGET_DIR':'/tmp/t/tgt-mut','CARGO_PROFILE_TEST_DEBUG':'0'},capture_output=True,text=True).stdout
        print('##',n,re.findall(r'test result.*?;.*?failed',r),sorted(set(re.findall(r'test (\S+) \.\.\. FAILED',r))),re.findall(r'^error.*',r,re.M)[:2],flush=True)
        open(F,'w').write(o)
