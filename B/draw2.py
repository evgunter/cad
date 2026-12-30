# rows: square to the wall (first proposal), square to the opening; columns as in `cases`; grey line: the opened face
import numpy as np,zlib,struct
import sec; from sec import X,Y,mat,h,t
from straight import wall,sect,A
def rnd(r):
    q=(X<r)&(Y>-r); R=np.hypot(X-r,Y+r); B=(X>=0)&~(q&(R>r)); m=B&(X<=1)|B&q&(r-R<=1); return m
cases=[('chamfer 0.4 t',mat(0,.4,'V'),wall(0,.4)),('chamfer 0.7 t',mat(0,.7,'V'),wall(0,.7)),('chamfer 1.2 t',mat(0,1.2,'V'),wall(0,1.2)),('round 0.4 t',rnd(.4),rnd(.4)),('round 1.3 t',rnd(1.3)&((X<=1.3)|(Y<-1.3)),rnd(1.3)&((X<=1.3)|(Y<-1.3))),('side leans in 15°',mat(15,0,'V'),wall(15,0)),('side leans out 15°',mat(-15,0,'V'),wall(-15,0))]

k=6; I=np.where((X[0]>-.8)&(X[0]<2.3))[0][::k]; J=np.where(Y[:,0]>-2.6)[0][::-1][::k]
rows=[]
for r in(1,2):
    tiles=[]
    for c in cases:
        m=c[r][np.ix_(J,I)]; im=np.full(m.shape+(3,),255,np.uint8); im[m]=(111,159,200)
        im=np.concatenate([np.full((14,)+im.shape[1:],255,np.uint8),np.full((1,)+im.shape[1:],150,np.uint8),im,np.full((14,)+im.shape[1:],255,np.uint8)]); tiles.append(im)
    rows.append(np.concatenate(tiles,1))
im=np.concatenate(rows); H,W,_=im.shape
ck=lambda t,d:struct.pack('>I',len(d))+t+d+struct.pack('>I',zlib.crc32(t+d))
open('ends.png','wb').write(b'\x89PNG\r\n\x1a\n'+ck(b'IHDR',struct.pack('>IIBBBBB',W,H,8,2,0,0,0))+ck(b'IDAT',zlib.compress(b''.join(b'\0'+x.tobytes() for x in im)))+ck(b'IEND',b''))
