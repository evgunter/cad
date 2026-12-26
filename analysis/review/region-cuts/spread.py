import sys
D=__import__('os').environ['D']
e=sys.argv[1]
for f in sys.argv[2:]:
    o={}
    for s in 'hb':
        for l in open(f'{D}/{f}.pad.{s}p.{e}.out'):
            n,r=l.split(' ',1)
            if r.startswith('OK'):
                p=[x.split(':',2) for x in r[3:].split()]; v=[float(q[2].split(',')[1]) for q in p if not q[2].startswith('ERR')]
                if v and min(v)>0: o.setdefault(n,{})[s]=(max(v)/min(v),max(v),min(v))
    q=[(v['h'][0]/v['b'][0],n,v['h'],v['b']) for n,v in o.items() if len(v)==2]; q.sort(reverse=True)
    print(f,e,'bodies',len(q),'spread over rotations >2: here',sum(x[2][0]>2 for x in q),'main',sum(x[3][0]>2 for x in q),'| widest spread here %.4g main %.4g'%(max(x[2][0] for x in q),max(x[3][0] for x in q)),'| made worse',[(x[1],'%.3g to %.3g'%(x[3][0],x[2][0])) for x in q if x[0]>1.5][:5])
