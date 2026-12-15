import json, sys
sys.argv=['x']
exec(open('review-a/faces.py').read().split("for line in sys.stdin")[0])
want = {'Ltop e2 a13 d-1e-9 cube ∖ prism': ('FaceKey(2v1)','FaceKey(9v5)'),
        'Lbot e2 a9 d1e-9 prism ∪ cube': ('FaceKey(10v3)','FaceKey(13v3)'),
        'Lmirror e2 a9 d-1e-9 cube ∖ prism': ('FaceKey(2v1)','FaceKey(14v1)')}
for line in open('review-a/probe_rule_on.out'):
    if not line.startswith('FACES '): continue
    b=json.loads(line[6:])
    if b['tag'] not in want: continue
    F={f['key']:f for f in b['faces']}
    A,B=F[want[b['tag']][0]],F[want[b['tag']][1]]
    na, nb = unit(V(A['normal'])), unit(V(B['normal']))
    d=unit(cross(na,nb)); oa,ob=V(A['origin']),V(B['origin'])
    M = matrix([na, nb, d]); q=list(mp.lu_solve(M, matrix([dot(na,oa),dot(nb,ob),mpf(0)])))
    print(b['tag'], A['key'], B['key'], 'angle between planes (rad)', float(norm(cross(na,nb))))
    for f,n in ((A,na),(B,nb)):
        print('  ', f['key'], 'hits', [(float(x),float(y)) for x,y in line_hits(f,q,d,n)])
    va,vb=face_verts(A),face_verts(B)
    for k in set(va)&set(vb):
        p=va[k]; t=dot(sub(p,q),d); off=sub(p,add(q,mul(d,t)))
        print('   shared', k, 't', float(t), 'off L', float(norm(off)), 'dist to plane A', float(dot(sub(p,oa),na)), 'B', float(dot(sub(p,ob),nb)))
    print('   shared edges', face_edges(A)&face_edges(B))

print('--- distance of each meeting off the shared cell to the shared edge')
for line in open('review-a/probe_rule_on.out'):
    if not line.startswith('FACES '): continue
    b=json.loads(line[6:])
    res=check(b)
    F={f['key']:f for f in b['faces']}
    for r in res:
        if r[2]!='BAD': continue
        A,B=F[r[0]],F[r[1]]
        na, nb = unit(V(A['normal'])), unit(V(B['normal']))
        d=unit(cross(na,nb)); oa,ob=V(A['origin']),V(B['origin'])
        q=list(mp.lu_solve(matrix([na, nb, d]), matrix([dot(na,oa),dot(nb,ob),mpf(0)])))
        segs=[]
        for loop in B['loops']:
            n=len(loop)
            for i in range(n):
                if loop[i]['e'] in face_edges(A):
                    segs.append((V(loop[i]['p']),V(loop[(i+1)%n]['p'])))
        for lo,hi in r[3]:
            for t in (lo,hi):
                p=add(q,mul(d,mpf(t)))
                print(b['tag'], r[0], r[1], 't', t, 'to shared edge', float(min(segdist_pt(p,a,c) for a,c in segs)))
