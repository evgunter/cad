import sys
for s in sys.argv[1:]:
    h=[l.rstrip('\n').split('\t') for l in open(f'out/id_head{s}.tsv')]; b=[l.rstrip('\n').split('\t') for l in open(f'out/id_base{s}.tsv')]
    h={x[0]:x for x in h if len(x)==11}; b={x[0]:x for x in b if len(x)==11}
    ks=[k for k in b if k in h]; print('seed',s,'cases',len(ks), 'head only-ran',len(h),'base',len(b))
    for j,name in enumerate(['4096/128','256/128','64/128','24/32']):
        c={'both':0,'head':0,'main':0,'none':0}; lost=[]; th=tb=0; slow=[]
        for k in ks:
            p,q=h[k][1+2*j]!='-', b[k][1+2*j]!='-'
            c['both' if p and q else 'head' if p else 'main' if q else 'none']+=1
            if q and not p: lost.append((k,b[k][1+2*j],h[k][9][:260],h[k][10][:200],h[k][2+2*j],b[k][2+2*j]))
            th+=int(h[k][2+2*j]); tb+=int(b[k][2+2*j]); slow.append((int(h[k][2+2*j]),int(b[k][2+2*j]),k))
        print(name,c,'ms head',th,'main',tb,'slowest head',sorted(slow)[-3:], 'slowest main', sorted((y,x,k) for x,y,k in slow)[-2:])
        for l in lost[:3]: print('   LOST',l)
