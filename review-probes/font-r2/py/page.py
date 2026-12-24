# Decoder and encoder written from CALL.md alone.
import struct
def record(fs): return b''.join(struct.pack('<II',t,len(b))+b for t,b in fs)
def encode(font,text): return record([(1,font),(2,text.encode())])
def fields(b):
    o={};i=0;last=-1
    while i<len(b):
        t,n=struct.unpack_from('<II',b,i);i+=8
        assert t>last and i+n<=len(b);o[t]=b[i:i+n];i+=n;last=t
    return o
def decode(b):
    f=fields(b)
    if 1 in f: return ('refusal',struct.unpack(f'<{len(f[1])//4}I',f[1]))
    k=struct.unpack('<I',f[4])[0]; num=lambda n:n/2**k
    g=f[5];i=4;out=[]
    def u():
        nonlocal i;v=struct.unpack_from('<I',g,i)[0];i+=4;return v
    def n():
        nonlocal i;v=struct.unpack_from('<q',g,i)[0];i+=8;return num(v)
    for _ in range(struct.unpack_from('<I',g)[0]):
        a=[u(),[u(),u()],[n(),n()],[n(),n()]];cs=[]
        for _ in range(u()):
            s=[n(),n()];cs.append([s,[[[n(),n()] for _ in range(u())] for _ in range(u())]])
        out.append(a+[cs])
    assert i==len(g)
    return dict(upem=struct.unpack('<I',f[2])[0],cap=num(struct.unpack('<q',f[3])[0]) if 3 in f else None,glyphs=out)
