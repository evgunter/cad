import json, math
want = {'Ltop e2 a13 d-1e-9 cube ∖ prism': ('FaceKey(2v1)','FaceKey(9v5)'),
        'Lbot e2 a9 d1e-9 prism ∪ cube': ('FaceKey(10v3)','FaceKey(13v3)'),
        'Lmirror e2 a9 d-1e-9 cube ∖ prism': ('FaceKey(2v1)','FaceKey(14v1)')}
def sub(a,b): return [a[i]-b[i] for i in range(3)]
def dot(a,b): return sum(a[i]*b[i] for i in range(3))
def cross(a,b): return [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
for line in open('review-a/probe_rule_on.out'):
    if not line.startswith('FACES '): continue
    b=json.loads(line[6:])
    if b['tag'] not in want: continue
    F={f['key']:f for f in b['faces']}
    pair=[F[k] for k in want[b['tag']]]
    vs=[{v['v'] for l in f['loops'] for v in l} for f in pair]
    for f in pair:
        n=f['normal']
        for loop in f['loops']:
            m=len(loop)
            for i in range(m):
                if loop[i]['v'] in vs[0]&vs[1]:
                    p=loop[i]['p']; a=loop[(i+1)%m]['p']; c=loop[i-1]['p']
                    out=sub(a,p); inn=sub(c,p)
                    # interior angle from outgoing round to incoming, CCW about n
                    ang=math.degrees(math.atan2(dot(cross(out,inn),n), dot(out,inn)))%360
                    print(b['tag'], f['key'], 'at', loop[i]['v'], 'interior angle %.6f°'%ang, 'edges', loop[i-1]['e'], loop[i]['e'])
