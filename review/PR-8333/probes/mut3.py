import subprocess,os,re
R='/home/user/head2/'
L=R+'crates/topo/src/link.rs'; D=R+'crates/topo/src/link/dir.rs'; P=R+'crates/topo/src/link/picture.rs'; S=R+'crates/topo/src/link/second_order.rs'; V=R+'crates/topo/src/cover.rs'; E=R+'crates/geom-brep/src/extent.rs'
def after(s,anchor,old,new):
    a=s.index(anchor); i=s.index(old,a); return s[:i]+new+s[i+len(old):]
M=[
 ('1 against reads its reaches from below at both sides',D,lambda s: s.replace('(Distance::of_dirs(self, across, x, side), rd)','{ let _ = side; (Distance::of_dirs(self, across, x, geom_brep::LeverSide::Below), rd) }')),
 ('2 clears reads from below at both sides',P,lambda s: s.replace('|side| (Distance::of_chord(self, w, side), rd),','|_| (Distance::of_chord(self, w, geom_brep::LeverSide::Below), rd),')),
 ('3 offset from above',P,lambda s: s.replace('Distance::of_dir(self, n, geom_brep::LeverSide::Below).metres_of()','Distance::of_dir(self, n, geom_brep::LeverSide::Above).metres_of()')),
 ('4 carried is the identity',P,lambda s: s.replace('Dir::carried_to(self.unit(), arc_extent(arc, q, self.arm()))','{ let _ = (q, arc); self }')),
 ('5 cut at the lesser reach (the withdrawn rule)',P,lambda s: s.replace('Dir::drawn(a, alpha / a.sum_norm(), b, beta / b.sum_norm())\n    }','{ let _ = (alpha, beta); Some(Dir::carried_to(self.unit(), self.arm().min(a.arm()).min(b.arm()))) }\n    }')),
 ('6 bisector reference is a second centroid',P,lambda s: s.replace('let bisector = Dir::drawn(self, T::one() / self.sum_norm(), b, T::one() / b.sum_norm());','let bisector = centroid;')),
 ('7 a probe weighted by the reaches from above',P,lambda s: after(s,'fn between(self, w: Self, t: T) -> Option<Self> {','let below = geom_brep::LeverSide::Below;','let below = geom_brep::LeverSide::Above;')),
 ('8 a chord first end from below at both sides',L,lambda s: s.replace('Self(super::to_segment(o, (far(q), far(w))))','Self(super::to_segment(o, (o + q.sum() / q.spread(geom_brep::LeverSide::Below), far(w))))')),
 ('9 direction picture has one parity reach',P,lambda s: after(s,'impl<T: Decide> Picture<T> for Dir<T>','&[ArcReach::Near, ArcReach::Out];','&[ArcReach::Near];')),
 ('10 the far reach is the near one',P,lambda s: s.replace('ArcReach::Out => q.arm().max(ray),','ArcReach::Out => { let _ = ray; q.arm() }')),
 ('11 an edgeless face stops at its lone vertex',V,lambda s: s.replace('return Ok(point_reach(far, pivot));','{ let _ = far; }')),
 ('12 a negative weight does not swap the bounds',E,lambda s: s.replace('most: self.least * w,\n                least: self.most * w,','most: self.most * w,\n                least: self.least * w,')),
 ('13 far_side does not ask the least sum positive',E,lambda s: s.replace('if !(positive(self.least) && positive(self.most) && positive(norm)) {','if !(positive(self.most) && positive(norm)) {')),
 ('14 parts arm not lowered to the bound',S,lambda s: s.replace('                    arm = arm.min(q.arm());\n','')),
 ('15 settle_at_sides reads below only whatever is exact',E,lambda s: s.replace('if of.iter().all(Bounded::is_exact) {','if true || of.iter().all(Bounded::is_exact) {')),
 ('16 kind at first end arm',S,lambda s: s.replace('.fold(ends[0].0.arm(), LeverBounds::min);','.fold(ends[0].0.arm(), |a, _| a);')),
]
out=open('/home/user/rv/mut3.log','a')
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
    out.write(f'## {name}: {summ} {err if not summ else ""}\n'+''.join('   RED '+x+'\n' for x in fails[:8])+(f'   (+{len(fails)-8} more)\n' if len(fails)>8 else '')); out.flush()
out.write('DONE\n'); out.close()
