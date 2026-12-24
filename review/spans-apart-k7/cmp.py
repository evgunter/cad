import sys,collections,re
S='/tmp/claude-0/s/916472194214/scratchpad/'
def load(f):
    d={}
    for l in open(f):
        p=l.rstrip('\n').split('|'); d[int(p[0])]=p[1:]
    return d
for tag in sys.argv[1:]:
    h,b=load(S+'H'+tag),load(S+'B'+tag)
    st=collections.Counter(); ex=collections.defaultdict(list)
    for i in sorted(h.keys()&b.keys()):
        H,B=h[i],b[i]
        if len(H)<5 or len(B)<5 or not H[4] or not B[4]: st['died']+=1; continue
        cls=H[0]; m=re.match(r'k(\d)(\d) shape(\d) gap(\d) slid(\d)',cls)
        meets=m[4] in '01' and m[5]=='0'
        for w in range(1,5):
            hs,hc,hl=H[w].split(' ',2); bs,bc,bl=B[w].split(' ',2)
            st['reads']+=1
            hc='clear%d'%(hl.count('SpanClearPositive')+hl.count('SpanClearZero')+hl.count('SpanClearNegative')+hl.count('!geom_brep::EdgePairPose::SpanClear'))
            ans=hc!='clear0'
            if ans: st['stage answers']+=1
            if hc not in('clear0','clear1'): st['LOGGED '+hc]+=1; ex['multi'].append((i,w,hc))
            k=lambda s: s if s[:3]=='err' or s=='PANIC' else s.rsplit(':',1)[0]
            if ans: st['stage: was '+('err' if bs[:3]=='err' else k(bs))+' now '+k(hs)]+=1
            elif hs!=bs: st['CHANGED w/o stage']+=1; ex['chg'].append((i,w,cls,hs,bs))
            if not ans and hl!=bl:
                st['log differs, stage silent']+=1; ex['log'].append((i,w,cls,hs,hl,bl))
            if m[1]=='0' and m[2]=='0' and (hs!=bs or hl!=bl): st['LINE-LINE CHANGED']+=1
            if meets and hs.startswith('ok:0:0'): st['MEET READ APART head']+=1; ex['bad'].append((i,w,cls,ans,bs))
            if meets and bs.startswith('ok:0:0'): st['MEET READ APART base']+=1
        s=[H[w].split(' ')[0] for w in range(1,5)]
        kind=lambda x:'err' if x[:3]=='err' else x.rsplit(':',1)[0]
        for x,y,n in((0,1,'order f64'),(2,3,'order ivl'),(0,2,'lane ab'),(1,3,'lane ba')):
            if kind(s[x])!=kind(s[y]):
                both='err' not in(kind(s[x]),kind(s[y]))
                st[n+(' both decided DIFFER' if both else ' one refuses')]+=1
                if both: ex['dif'].append((i,n,cls,s[x],s[y]))
    print('=====',tag); [print(' ',k,v) for k,v in sorted(st.items())]
    for k in ex:
        print('--',k,len(ex[k]))
        for e in ex[k][:4]:
            if k=='log':
                a,c=e[4].strip('[]').split(','),e[5].strip('[]').split(',')
                ca,cb=collections.Counter(a),collections.Counter(c)
                print(e[:4],'head extra',dict(ca-cb),'base extra',dict(cb-ca))
            else: print(e)
