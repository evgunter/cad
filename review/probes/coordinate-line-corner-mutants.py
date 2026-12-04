import sys,subprocess,re,shutil
SRC='/home/user/cad/crates/topo/src/injective.rs'
BASE='/tmp/claude-0/s/266738907380/scratchpad/injective.probed.rs'
OUT='/tmp/claude-0/s/266738907380/scratchpad/mut'
M={
 'BASE':[],
 'M0':[('        if line(o) {\n            let regular','        if false && line(o) {\n            let regular')],
 'ML':[('    leaves_line(\n        c.vertex,\n        &walked,','    let walked_o = Presented { surface, map: Map::Chart, x: reach.x, y: reach.y, zero: Zero::None, corner: true, cache: Cache::default() };\n    leaves_line(\n        c.vertex,\n        &walked_o,')],
 'MD':[('        let (hx, hy) = hull_of((x, y), cell);','        let (hx, hy) = (x, y);')],
 'MR':[('wall_past(h, span, periodic, (wx, wy), side, line)','wall_past(h, span, periodic, (reach.x, reach.y), side, line)')],
 'MS':[('            lo > line.hi()\n        } else {\n            hi < line.lo()','            lo >= line.hi()\n        } else {\n            hi <= line.lo()')],
 'M1':[('        (held, sigma),\n        point(vm),\n        band,\n    )?;','        (held, sigma),\n        point(vm),\n        band,\n    ).or(Ok::<(), Unpresented>(()))?;')],
 'MU':[('            lo > line.hi()\n        } else {\n            hi < line.lo()','            lo > line.hi().next_down()\n        } else {\n            hi < line.lo().next_up()')],
 'MU2':[('            lo > line.hi()\n        } else {\n            hi < line.lo()','            lo > line.hi().next_up()\n        } else {\n            hi < line.lo().next_down()')],
 'MLR':None,
 'MF':[('corner_beside(piece, &reach, &[c.read, c.other], &[c.vertex, far_o], band)','corner_beside(piece, &reach, &[c.read, c.other], &[c.vertex], band)')],
}
for name in sys.argv[1:]:
    s=open(BASE).read()
    ms = M['ML']+M['MR'] if name=='MLR' else M[name]
    for a,b in ms:
        assert s.count(a)==1,(name,a,s.count(a))
        s=s.replace(a,b)
    open(SRC,'w').write(s)
    r=subprocess.run("cd /home/user/cad && cargo nextest run -p topo --no-fail-fast -E 'test(/^injective::/)' 2>&1",shell=True,capture_output=True,text=True)
    fails=sorted(set(re.findall(r'FAIL \[[^\]]*\] \([^)]*\) topo (\S+)',r.stdout)))
    summ=[l for l in r.stdout.splitlines() if 'Summary' in l or l.startswith('error')]
    r2=subprocess.run("cd /home/user/cad && cargo nextest run -p topo --no-capture -E 'test(review_probe_8159)' 2>&1",shell=True,capture_output=True,text=True)
    probes=[l for l in r2.stdout.splitlines() if l.startswith('PROBE')]
    with open(OUT+'.'+name,'w') as f:
        f.write('\n'.join(summ)+'\n'+'\n'.join('FAIL '+x for x in fails)+'\n'+'\n'.join(probes)+'\n')
    print(name,len(fails),flush=True)
shutil.copy(BASE,SRC)
print('DONE',flush=True)
