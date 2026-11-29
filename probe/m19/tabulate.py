import sys,re,collections
def load(f):
    D={};L=[];A=collections.defaultdict(list);diffs={};empty=[]
    lb=collections.Counter()
    for l in open(f,errors='replace'):
        p=l.rstrip('\n').split('\t')
        if p[0]=='NOTE' and len(p)>2 and p[1]=='DRIVE':
            kv=dict(x.split('=',1) for x in p[4:] if '=' in x and not x.startswith('{'))
            cls=next((x for x in p[4:] if x.startswith('{')),'{}')
            D[(p[2],p[3])]=dict(cert=int(kv.get('certified',0)),ref=int(kv.get('refused',0)),splits=int(kv.get('splits',0)),classes=cls,meq=int(kv.get('members_equal',-1)),mdf=int(kv.get('members_differ',-1)),listed=p[-1] if 'members_differ' in l else '')
        elif p[0]=='NOTE' and len(p)>5 and p[1]=='LEAF':
            m=re.match(r'(.*)\|d(\d+)\|l(\d+)$',p[2])
            L.append(dict(ctx=p[2],name=m.group(1) if m else '?',d='d'+(m.group(2) if m else '?'),box=p[3],ms=float(p[4]),verdict=p[5],first=p[6] if len(p)>6 else ''))
        elif p[0]=='NOTE' and len(p)>3 and p[1]=='DIFF': diffs[p[2]]=p[3]
        elif p[0]=='ASK2' and len(p)>=13:
            if p[3]!='undecided': 
                if 'EMPTY' in p[10]: empty.append(p[:8])
                continue
            cells={c.split('|')[0]:c.split('|') for c in p[10].split(';')}
            c=cells.get('7')
            if not c: continue
            if c[1]=='EMPTY': empty.append(p[:8]+[c[3],c[4]])
            bz=float(p[6]); dec=c[1] in('Positive','Negative','Zero')
            node=p[13] if len(p)>13 else ''
            A[p[1]].append((node,p[2],dec,c[1]))
            if bz<1e-300:
                lb['asked']+=1
                if dec:
                    lb['decided']+=1
                    lo,hi=float(c[3]),float(c[4])
                    if c[1]!='Zero' and min(abs(lo),abs(hi))>1e-9: lb['macroscopic']+=1; lb['macro:'+p[2]]+=1
                    else: lb['tiny:'+p[2]]+=1
    return D,L,A,diffs,empty,lb
def cat(v):
    return v.split()[0] if not v.startswith('REFUSED') else 'REFUSED:'+(v.split()[1] if len(v.split())>1 else '')
def main(off,on,title):
    Do,Lo,Ao,_,Eo,lbo=load(off); Dn,Ln,An,diffs,En,lbn=load(on)
    keys=sorted(set(Do)&set(Dn))
    same=[k for k in keys if (Do[k]['cert'],Do[k]['ref'],Do[k]['splits'])==(Dn[k]['cert'],Dn[k]['ref'],Dn[k]['splits'])]
    tot=lambda D,f: sum(D[k][f] for k in keys)
    print('==',title,': drives in both runs',len(keys),'(only off',len(set(Do)-set(Dn)),', only on',len(set(Dn)-set(Do)),'); identical',len(same))
    print('   OFF certified %d refused %d splits %d | ON certified %d refused %d splits %d'%(tot(Do,'cert'),tot(Do,'ref'),tot(Do,'splits'),tot(Dn,'cert'),tot(Dn,'ref'),tot(Dn,'splits')))
    print('   leaf time OFF %.1f s (%d leaves) | ON %.1f s (%d leaves)'%(sum(l['ms'] for l in Lo)/1e3,len(Lo),sum(l['ms'] for l in Ln)/1e3,len(Ln)))
    for k in keys:
        if k in same: continue
        o,n=Do[k],Dn[k]
        print('   DRIVE DIFFERS %s %s: OFF %d/%d/%d %s | ON %d/%d/%d %s'%(k[0][-70:],k[1],o['cert'],o['ref'],o['splits'],o['classes'],n['cert'],n['ref'],n['splits'],n['classes']))
    meq=sum(Dn[k]['meq'] for k in Dn if Dn[k]['meq']>=0); mdf=sum(Dn[k]['mdf'] for k in Dn if Dn[k]['mdf']>=0)
    print('   ON-certified leaves replayed at f64 members: equal %d, differ %d'%(meq,mdf))
    for k in Dn:
        if Dn[k]['mdf']>0: print('     MEMBER DIFFERS',k,Dn[k]['listed'][:300])
    bo={(l['name'],l['d'],l['box']):l for l in Lo}; bn={(l['name'],l['d'],l['box']):l for l in Ln}
    ch=collections.Counter(); ex=collections.defaultdict(list)
    for k in set(bo)&set(bn):
        a,b=cat(bo[k]['verdict']),cat(bn[k]['verdict'])
        if a!=b:
            node=(re.search(r'deciding=(\S+)',bo[k]['first']) or re.search(r'deciding=(\S+)',bn[k]['first']))
            node=node.group(1) if node else ''
            src=Ao[bo[k]['ctx']] if a=='BISECT' else An[bn[k]['ctx']]
            preds=[x[1] for x in src if x[0]==node and not x[2]]
            pred=preds[-1] if preds else (diffs.get(bn[k]['ctx'],'')[-150:] if b.startswith('REFUSED') else '-')
            ch[(a,b)]+=1; ex[(a,b)].append((k[0][-60:],k[1],k[2][:80],node,pred))
    print('   leaves present in both with a different verdict:',dict(ch),'| boxes only OFF',len(set(bo)-set(bn)),'only ON',len(set(bn)-set(bo)))
    for k,v in ex.items():
        byp=collections.Counter((x[0],x[4]) for x in v)
        for (name,pred),n in byp.most_common(8): print('     %s -> %s  x%d  %s | %s'%(k[0],k[1],n,name,pred))
    newly=[k for k in set(bn) if cat(bn[k]['verdict'])=='CERTIFIED' and not (k in bo and cat(bo[k]['verdict'])=='CERTIFIED')]
    lost=[k for k in set(bo) if cat(bo[k]['verdict'])=='CERTIFIED' and k in bn and cat(bn[k]['verdict'])!='CERTIFIED']
    print('   leaves certified ON and not (as that box) OFF: %d; certified OFF and not ON (same box): %d'%(len(newly),len(lost)))
    print('   EMPTY intersections: OFF',len(Eo),'ON',len(En))
    for e in (Eo+En)[:10]: print('     EMPTY',e)
    for name,lb in (('OFF',lbo),('ON',lbn)):
        print('   least band (%s run): asked undecided %d; the form reading decides %d; of those macroscopic %d'%(name,lb['asked'],lb['decided'],lb['macroscopic']),{k:v for k,v in lb.items() if ':' in k})
main(sys.argv[1],sys.argv[2],sys.argv[3])
