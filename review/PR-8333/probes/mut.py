import subprocess,sys,os,re
R='/home/user/cad/'
L=R+'crates/topo/src/link.rs'; P=R+'crates/topo/src/link/picture.rs'; S=R+'crates/topo/src/link/second_order.rs'; C=R+'crates/topo/src/census.rs'; E=R+'crates/geom-brep/src/extent.rs'
def nth(s,old,new,n=0):
    idx=-1
    for _ in range(n+1):
        idx=s.index(old,idx+1)
    return s[:idx]+new+s[idx+len(old):]
def after(s,anchor,old,new):
    a=s.index(anchor); i=s.index(old,a); return s[:i]+new+s[i+len(old):]
M=[
 ('A turn at first operand arm',L,lambda s: after(s,'pub(crate) fn turn(','self.arm.min(x.arm)','self.arm')),
 ('B drawn at second parent arm',L,lambda s: after(s,'pub(crate) fn drawn(','a.arm.min(b.arm)','b.arm')),
 ('C agreement drops upper bound',E,lambda s: s.replace('Ok(agreed(straddle_name, settle(below)?, settle(above)?, band)?)','{ let _ = (above, straddle_name, band); settle(below) }')),
 ('D departure arm bound-from-below only',L,lambda s: s.replace('arm: d.reach().outside_the_arm(),','arm: geom_brep::LeverBounds::Exact(d.reach().outside_the_arm().below()),')),
 ('E face reach from above only',C,lambda s: s.replace('Ok(geom_brep::LeverBounds::Between { below, above })','{ let _ = below; Ok(geom_brep::LeverBounds::Exact(above)) }')),
 ('F side_along at x arm',P,lambda s: after(s,'fn side_along(self, _: Point3<T>','self.arm().min(x.arm())','x.arm()')),
 ('G cusp at d0 arm',S,lambda s: after(s,'pub(super) fn cusp<','d0.arm().min(d1.arm())','d0.arm()')),
 ('H kind at first end arm',S,lambda s: after(s,'fn kind<','.fold(ends[0].0.arm(), LeverBounds::min)','.fold(ends[0].0.arm(), |a, _| a)')),
 ('I ahead at first operand arm',L,lambda s: after(s,'pub(crate) fn ahead(','self.arm.min(x.arm)','self.arm')),
 ('J Dir::side at half arm? side uses above only',L,lambda s: after(s,'pub(crate) fn side(','self.arm,','geom_brep::LeverBounds::Exact(self.arm.above()),')),
 ('K thorns cycle arm first horn only',S,lambda s: s.replace('.fold(horns[start].ends[0].0.arm(), LeverBounds::min);','.fold(horns[start].ends[0].0.arm(), |a, _| a);')),
 ('L nappe arm first lobe only',L,lambda s: s.replace('.fold(first.ends[0].0.arm(), geom_brep::LeverBounds::min);','.fold(first.ends[0].0.arm(), |a, _| a);')),
]
out=open('/home/user/rv/mut.log','a')
for name,f,fn in M:
    src=open(f).read()
    try: new=fn(src)
    except Exception as e:
        out.write(f'## {name}: NOT APPLIED {e}\n'); out.flush(); continue
    if new==src: out.write(f'## {name}: NO CHANGE\n'); out.flush(); continue
    open(f,'w').write(new)
    env=dict(os.environ,CARGO_TARGET_DIR='/home/user/review-target')
    r=subprocess.run(['cargo','nextest','run','-p','topo','--profile','ci','--no-fail-fast','-E','not test(/rv_|the_link_decides_only_through_its_doors/)'],cwd=R,env=env,capture_output=True,text=True)
    open(f,'w').write(src)
    txt=r.stdout+r.stderr
    fails=sorted(set(re.findall(r'FAIL \[[^\]]*\] \(\d+/\d+\) topo (\S+)',txt)))
    summ=re.findall(r'Summary.*',txt)
    err=re.findall(r'error(?:\[E\d+\])?: .*',txt)[:3]
    out.write(f'## {name}: {summ} {err if not summ else ""}\n'+''.join('   RED '+x+'\n' for x in fails)); out.flush()
out.write('DONE\n'); out.close()
