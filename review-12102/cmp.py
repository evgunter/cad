import re
P='/tmp/claude-0/s/671013510833/scratchpad/out/'
def rd(f):
    d={}
    for l in open(P+f):
        p=l.split(' | '); k=p[0].split()[0]
        o=re.search(r' (keep|pass|leaves|merge)',p[0]).group(1); c=re.search(r' c(\d+) ',p[0]).group(1)
        d[k]=(o,c,' '.join(p[1].split()[:2]),p[0])
    return d
for h,b in (('near3.txt','base-near3.txt'),('tr8.txt','base-tr8.txt'),('mix1.txt','base-mix1.txt'),('wide4.txt','base-wide4.txt')):
    try: H,B=rd(h),rd(b)
    except FileNotFoundError: continue
    ok=lambda x:x[2].startswith('OK')
    n=[k for k in B if k in H]
    print(h,'compared',len(n),'head ok',sum(ok(H[k]) for k in n),'base ok',sum(ok(B[k]) for k in n),'lost',[k for k in n if ok(B[k]) and not ok(H[k])],'gained',len([k for k in n if ok(H[k]) and not ok(B[k])]),'keep refused head',[(k,H[k][2]) for k in n if H[k][0]=='keep' and not ok(H[k])])
    print('  gained:',[(k,B[k][2]) for k in n if ok(H[k]) and not ok(B[k])])
    print('  not keep but OK:',[k for k in H if H[k][0]!='keep' and ok(H[k])], 'wrong/invalid', [k for k in H if 'WRONG' in H[k][2] or 'INVALID' in H[k][2] or 'PANIC' in H[k][2]], 'nobody',[k for k in H if 'NOBODY' in H[k][2]])
