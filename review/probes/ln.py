import struct,sys
h=lambda s: struct.unpack('>d',bytes.fromhex(s))[0]
T={l.split()[0]:[float(x) for x in l.split()[4:]] for l in open('l.truth')}
N=['ratio','distance','leans by itself','section leans','raised alone']
for l in open(sys.argv[1]):
    p=l.split(); k=int(p[1]); t=T[p[0]]
    if p[2]!='ok': print(p); continue
    v=[h(x) for x in p[3:]]; print(p[0],N[k],'area rate %.9g [%.9g, %.9g] wide %.1e | flux rate %.9g wide %.1e'%(t[2+k],v[4],v[5],v[5]-v[4],t[7+k],v[7]-v[6]), '' if v[4]<=t[2+k]<=v[5] else 'MISS')
