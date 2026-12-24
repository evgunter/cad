import subprocess,os,re,sys
R='/home/user/mut-g8/crates/profile/src/'
M=[
('no landing/ends','round_leg.rs',"""    let off = (arc.off_carrier(leg.a).abs())
        .max(arc.off_carrier(leg.b).abs())
        .max(arc.landing(leg.a).distance(leg.b))
        .max(apart + apart + turn);""","""    let off = apart + apart + turn;"""),
('no landing','round_leg.rs',"        .max(arc.landing(leg.a).distance(leg.b))\n",""),
('no off_carrier','round_leg.rs',"""(arc.off_carrier(leg.a).abs())
        .max(arc.off_carrier(leg.b).abs())
        .max(arc.landing""","""(T::zero())
        .max(arc.landing"""),
('g not 2g','round_leg.rs','.max(apart + apart + turn)','.max(apart + turn)'),
('3g not 2g','round_leg.rs','.max(apart + apart + turn)','.max(apart + apart + apart + turn)'),
('radius semi_u','round_leg.rs','(ellipse.semi_u + ellipse.semi_v) * T::from_f64(0.5)','ellipse.semi_u'),
('t dropped','round_leg.rs','.max(apart + apart + turn)','.max(apart + apart)'),
('t at the joint arm','round_leg.rs','j.turn() * ellipse.semi_max()','j.margin()'),
('t at semi_min','round_leg.rs','j.turn() * ellipse.semi_max()','j.turn() * ellipse.semi_min()'),
('taken 1g','round_leg.rs','T::from_f64(3.0)','T::from_f64(1.0)'),
('taken 2g','round_leg.rs','T::from_f64(3.0)','T::from_f64(2.0)'),
('corner undecided circle','round_leg.rs','band)? != Sign::Positive {','band)? == Sign::Negative {'),
('near full escalates out','round_leg.rs','Ok(_) | Err(_) => Ok(None),','Ok(_) => Ok(None), Err(_) => panic!("reached"),'),
('as_circle escalation dropped','round_leg.rs','Err(ShapeIssue::Escalated(source)) => Err(source),','Err(ShapeIssue::Escalated(_)) => panic!("reached"),'),
('non-arc reached','round_leg.rs','Ok(_) | Err(_) => Ok(None),','Err(_) => Ok(None), Ok(_) => panic!("reached"),'),
('one joint only','validate.rs','[k, (k + 1) % n].map(at_joint).into()','[k, k].map(at_joint).into()'),
('recorded ellipse asked','validate.rs',"""            _ => {
                round.push(None);
                continue;
            }
        };
        let site""","""            _ => {
                round.push(circle_for(leg, &beside, band).unwrap_or(None));
                continue;
            }
        };
        let site"""),
('record index not reversed','validate.rs','let canonical = if rec.reversed { n - 1 - k } else { k };\n        let was','let canonical = k;\n        let was'),
('recorded turn not reversed','validate.rs','let turn = if rec.reversed {\n                    ellipse.turn.reversed()','let turn = if rec.reversed {\n                    ellipse.turn'),
('joint carriers not updated','validate.rs','joint.carriers = JointCarriers::Same;\n        }\n    }\n    Ok(took)','let _ = joint;\n        }\n    }\n    Ok(took)'),
('canonical form not reversed','validate.rs','if rounded[if reversed { n - 1 - k } else { k }]','if rounded[k]'),
('path takes no joints','path/open.rs','circle_for(own, &joints, band)','circle_for(own, &joints[..0], band)'),
('path reads corners smooth','path/open.rs','.map(|joint| !matches!(joint.kind, JointKind::Corner { .. }))','.map(|_| true)'),
]
env=dict(os.environ,CARGO_INCREMENTAL='0',CARGO_TARGET_DIR='/home/user/target-mut')
out=open('/tmp/claude-0/s/mut.txt','a')
sel=sys.argv[1:]
for name,f,a,b in M:
    p=R+f; s=open(p).read()
    if s.count(a)!=1: print('BAD',name,s.count(a),file=out,flush=True); continue
    open(p,'w').write(s.replace(a,b))
    r=subprocess.run('cargo nextest run --offline --profile ci -p profile --no-fail-fast 2>&1',shell=True,cwd='/home/user/mut-g8',env=env,capture_output=True,text=True).stdout
    fails=sorted(set(re.findall(r'^\s+(?:FAIL|SIGABRT|TIMEOUT).*?profile\S*\s+(.*)$',r,re.M)))
    summ=[l for l in r.splitlines() if 'Summary' in l or l.startswith('error')][:2]
    print(name,'|',summ,'|',fails[:6],file=out,flush=True)
    open(p,'w').write(s)
print('DONE',file=out,flush=True)
