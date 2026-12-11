import subprocess,os,re
R='/home/user/head2/'
L=R+'crates/topo/src/link.rs'; D=R+'crates/topo/src/link/dir.rs'; P=R+'crates/topo/src/link/picture.rs'; S=R+'crates/topo/src/link/second_order.rs'; C=R+'crates/topo/src/census.rs'; V=R+'crates/topo/src/cover.rs'
def after(s,anchor,old,new):
    a=s.index(anchor); i=s.index(old,a); return s[:i]+new+s[i+len(old):]
M=[
 ('D2 departure fed its bound from above alone',D,lambda s: s.replace('..Self::one(d.dir(), d.reach().outside_the_arm())','..Self::one(d.dir(), geom_brep::LeverBounds::Exact(d.reach().outside_the_arm().above()))')),
 ('D1 departure fed its bound from below alone',D,lambda s: s.replace('..Self::one(d.dir(), d.reach().outside_the_arm())','..Self::one(d.dir(), geom_brep::LeverBounds::Exact(d.reach().outside_the_arm().below()))')),
 ('E1 face reach from above alone',C,lambda s: s.replace('Ok(geom_brep::LeverBounds::Between { below, above })','{ let _ = below; Ok(geom_brep::LeverBounds::Exact(above)) }')),
 ('E2 face reach from below alone',C,lambda s: s.replace('Ok(geom_brep::LeverBounds::Between { below, above })','{ let _ = above; Ok(geom_brep::LeverBounds::Exact(below)) }')),
 ('G cusp at d0 arm',S,lambda s: s.replace('let arm = d0.arm().min(d1.arm());','let arm = d0.arm();')),
 ('H kind at first end arm',S,lambda s: s.replace('.fold(ends[0].0.arm(), LeverBounds::min);','.fold(ends[0].0.arm(), |a, _| a);')),
 ('K thorns first horn arm',S,lambda s: s.replace('.fold(horns[start].ends[0].0.arm(), LeverBounds::min);','.fold(horns[start].ends[0].0.arm(), |a, _| a);')),
 ('N1 Dir::side reads below only',D,lambda s: after(s,'pub(crate) fn side(','metric::settle_at_sides(names, self.exact(),','metric::settle_at_sides(names, true,')),
 ('F2 against (turn/lead/side_along) reads below only',D,lambda s: after(s,'pub(super) fn against(','self.exact() && x.exact()','true')),
 ('N2 offset from above',P,lambda s: s.replace('Distance::of_dir(self, n, geom_brep::LeverSide::Below).metres_of()','Distance::of_dir(self, n, geom_brep::LeverSide::Above).metres_of()')),
 ('N4 carried is the identity',P,lambda s: s.replace('Dir::lesser_of(self.unit(), q, [])\n    }','self\n    }')),
 ('N5 clears reads below only',P,lambda s: s.replace('self.arm().is_exact() && w.arm().is_exact(),','true,')),
 ('N6 cut at the lesser reach of its wedge rays and itself',P,lambda s: s.replace('Dir::drawn(a, alpha / a.sum_norm(), b, beta / b.sum_norm())','{ let _ = (alpha, beta); Dir::lesser_of(self.unit(), self, [a, b]) }')),
 ('N8 lone vertex passed over',V,lambda s: s.replace('Some(Ok(geom_brep::ExtentBall::point(point).lever_from(pivot)))','{ let _ = point; None }')),
 ('N9 crosses never clears on the extrapolated point',L,lambda s: s.replace('None => t.place(p, c0.meet_to_clear(c1, o0, o1), rd).ok(),','None => None,')),
 #('N10',L,lambda s: s.replace('(vr.norm() / lesser).min(own)','{ let _ = vr; own }')),
 #('N11',D,lambda s: s.replace('self.weighted()\n            .fold(T::zero(), |s, (w, l)| s + w / l.at(side).length())','self.weighted().take(1)\n            .fold(T::zero(), |s, (w, l)| s + w / l.at(side).length())')),
]
out=open('/home/user/rv/mut2.log','a')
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
    fails=sorted(set(re.findall(r'FAIL \[[^\]]*\] \(\s*\d+/\d+\) topo\S* (\S+)',txt)))
    summ=re.findall(r'Summary.*',txt)
    err=re.findall(r'error(?:\[E\d+\])?: .*',txt)[:3]
    out.write(f'## {name}: {summ} {err if not summ else ""}\n'+''.join('   RED '+x+'\n' for x in fails)); out.flush()
out.write('DONE\n'); out.close()
