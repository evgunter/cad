import sys,collections
o='/tmp/claude-0/s/412461550215/scratchpad/m/'
def rd(f): return {tuple(l.split(' ',2)[:2]):l.rstrip().split(' ',2)[2] for l in open(f) if '/' in l.split(' ')[0]}
for a in sys.argv[2:]:
    f,m=a.split('.'); A,B=rd(o+f+'.none'),rd(o+f+'.'+m); c=collections.Counter(); ex={}
    for k in A.keys()&B.keys():
        x,y=A[k],B[k]
        if x!=y:
            g=lambda s:'BODY' if s[:4]=='BODY' else s[:95]
            kk=(g(x),g(y)); 
            if x[:4]==y[:4]=='BODY': kk=('BODY','BODY same counts/vol' if x.split()[2:6]==y.split()[2:6] else 'BODY OTHER')
            c[kk]+=1; ex.setdefault(kk,[]).append(' '.join(k)+' '+x[:70]+' / '+y[:70])
    vb=[l for l in open(o+a) if l.startswith('VOLBAD')]
    print('==',a,'common',len(A.keys()&B.keys()),'only',len(A.keys()^B.keys()),'volbad',len(vb))
    for k,n in c.most_common(12): print(n,*k,'|',ex[k][0] if 'OTHER' in k[1] else '')
