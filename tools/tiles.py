"""Twilight Bell Tower environment + prop sheet. Python 3, no dependencies.
Run python tools/tiles.py [--preview]. Coordinates and endpoints are inclusive.
Each biome has two 32px strips. Column order is defined by tile() below.
"""
from pathlib import Path
import struct, sys, zlib
from functools import lru_cache
from math import sin, cos, pi, sqrt
from random import Random

ROOT = Path(__file__).resolve().parents[1]
CLEAR = (0,0,0,0)
@lru_cache(None)
def color(v):
    if isinstance(v,tuple): return v
    return tuple(bytes.fromhex(v)) + ((255,) if len(v)==6 else ())

def palette(s): return tuple(map(color,s.split()))
def mix(a,b,t): return tuple(round(i+(j-i)*t) for i,j in zip(color(a),color(b)))

def over(a,b):
    if b[3]==255 or not a[3]: return b
    if not b[3]: return a
    x=b[3]*255; y=a[3]*(255-b[3]); n=x+y
    return tuple((a[i]*y+b[i]*x)//n for i in range(3)) + (n//255,)

class Image:
    def __init__(self,w=32,h=32):
        self.w,self.h=w,h
        self.p=[[CLEAR]*w for _ in range(h)]
    def paste(self,src,x=0,y=0):
        for v,row in enumerate(src.p,y):
            if 0<=v<self.h:
                for u,c in enumerate(row,x):
                    if c[3] and 0<=u<self.w: self.p[v][u]=over(self.p[v][u],c)
    def save(self,path,scale=1):
        def chunk(k,b): return struct.pack('>I',len(b))+k+b+struct.pack('>I',zlib.crc32(k+b))
        header=struct.pack('>2I5B',self.w*scale,self.h*scale,8,6,0,0,0)
        raw=b''.join((b'\0'+b''.join(bytes(c)*scale for c in row))*scale for row in self.p)
        path.write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',header)+chunk(b'IDAT',zlib.compress(raw,9))+chunk(b'IEND',b''))

def dot(x,y,c):
    if 0<=x<32 and 0<=y<32: img.p[y][x]=color(c)

def box(l,t,r,b,c):
    l=max(l,0);r=min(r,31)
    if l>r:return
    row=[color(c)]*(r-l+1)
    for y in range(max(0,t),min(32,b+1)):img.p[y][l:r+1]=row

def line(c,*coords):
    for x,y,a,b in zip(coords[::2],coords[1::2],coords[2::2],coords[3::2]):
        n=max(1,abs(a-x),abs(b-y))
        for i in range(n+1):dot(x+round((a-x)*i/n),y+round((b-y)*i/n),c)

def poly(c,*coords):
    pts=list(zip(coords[::2],coords[1::2]))
    for y in range(min(coords[1::2]),max(coords[1::2])+1):
        xs=sorted(x+(y-v)*(u-x)/(w-v) for (x,v),(u,w) in zip(pts,pts[1:]+pts[:1]) if min(v,w)<=y<max(v,w))
        for x,u in zip(xs[::2],xs[1::2]):box(round(x),y,round(u),y,c)
    line(c,*coords,*coords[:2])

def oval(l,t,r,b,c):
    for y in range(t,b+1):
        dx=(r-l+1)*.5*sqrt(max(0,1-((2*y-t-b)/(b-t+1))**2))
        box(round((l+r)/2-dx+.48),y,round((l+r)/2+dx-.48),y,c)

def gem(x,y,w,h,c):poly(c,x,y-h,x+w,y,x,y+h,x-w,y)

def glow(x,y,r,c,amt):
    for v in range(32):
        for u in range(32):
            t=1-((u-x)**2+(v-y)**2)/r**2
            if t>0:img.p[v][u]=over(img.p[v][u],color(c)[:3]+(int(amt*t*t),))

def outline(sprite,shadow=True):
    base=Image()
    if shadow:
        for y in range(25,30):
            for x in range(4,28):
                if (x-15.5)**2/132+(y-27)**2/6<1:base.p[y][x]=color('09071c95')
    for y,row in enumerate(sprite.p):
        for x,c in enumerate(row):
            if c[3]<200:continue
            for u,v in ((x-1,y),(x+1,y),(x,y-1),(x,y+1),(x,y+2)):
                if 0<=u<32 and 0<=v<32:base.p[v][u]=INK
    base.paste(sprite);return base

INK=color('100c21'); WHITE='fffbe0'
GOLD=palette('562543 9d4b2b d47b27 fbb637 ffe576 fffbd1')
BLUE=palette('192359 253ba7 2965e8 369eff 70e7ff ebffff')
RED=palette('601234 9e1742 da2439 ff483d ff9b6d ffeac0')
STEEL=palette('282242 474675 6877a1 95aeda c7e5ec f6ffff')
VIOLET=palette('3f225c 662e90 9b4ed1 c880ff ecb9ff fff3ff')
METALS=(GOLD,BLUE,RED,STEEL)
# floor seam, occlusion, body, bevels; masonry from inset shadow to top lip
FLOORS=[palette(s) for s in ('171729 1e1e33 25263e 2a2b45 33344d','0b1929 102335 152c3e 193344 203d4b','21152a 2b1a33 35213f 3b2645 472c4e')]
WALLS=[palette(s) for s in ('17142d 26213e 383350 484363 59567a 716d93 918cae','0a182b 13273c 1b3f51 23566a 316e7b 528b94 7db6b0','24152f 371d41 542a50 71365c 914464 b15e76 d48686')]
JEWELS=[VIOLET,palette('144261 10718a 0aadb3 3be9d4 95ffe6 e9fffa'),GOLD]

def floor(k):
    f=FLOORS[ch];rng=Random(92+k)
    box(0,0,31,31,f[0])
    for y in (0,16):
        for x in (0,16):
            c=mix(f[2],f[3],rng.choice((0,.1,.4,.65)))
            box(x+1,y+1,x+15,y+15,f[1]);box(x+1,y+1,x+14,y+14,c)
            box(x+2,y+1,x+13,y+1,f[3]);box(x+1,y+2,x+1,y+13,f[3]);dot(x+1,y+1,f[1]);dot(x+15,y+15,f[0])
            box(x+2,y+1,x+rng.randint(4,10),y+1,mix(f[4],f[3],.35))
            for _ in range(3):
                u=x+rng.randint(2,10);v=y+rng.randint(3,13)
                box(u,v,u+rng.randint(1,4),v,mix(c,f[rng.choice((1,4))],.3))
    if k==1:
        for dx,dy in ((0,0),(16,16)):
            line(f[1],dx+11,dy,dx+8,dy+3,dx+8,dy+5,dx+5,dy+8);line(f[3],dx+9,dy+5,dx+6,dy+8)
            dot(dx+5,dy+10,f[1]);line(f[1],dx+8,dy+5,dx+11,dy+7)
    if k==2:
        for x,y in ((0,0),(32,0),(32,32),(0,32)):
            gem(x,y,7,7,f[1]);gem(x,y,6,6,f[3]);gem(x,y,5,5,f[2]);gem(x,y,2,2,f[1])
        gem(16,16,4,4,f[0]);gem(16,16,3,3,f[4]);gem(16,16,2,2,f[1]);dot(16,16,f[3])
    if k==3:
        if ch==1:
            for x,y,w in [(3,8,14),(11,20,18),(-3,25,10)]:
                oval(x,y,x+w,y+3,'11273a');box(x+2+frame*2,y,x+6+frame*2,y,'285367');box(x+w-6-frame*3,y+3,x+w-3-frame*3,y+3,'22606b')
        else:
            for x,y in [(5,6),(9,10),(24,23),(21,26)]:
                line(f[1],x,y,x+3,y);line(f[4],x+1,y-1,x+2,y-1)
                if ch==2:
                    line('64334b',x,y-1,x+2,y-2);dot(x+1,y-2,'84444e')

def wall():
    rng=Random(204);w=WALLS[ch];box(0,0,31,31,w[0])
    for y,off in [(5,0),(13,-8),(21,0)]:
        for x in range(off,32,16):
            c=mix(w[3],w[4],rng.choice((.05,.18,.42)))
            box(x,y,x+14,y+6,w[1]);box(x,y+1,x+13,y+5,w[2]);box(x+1,y,x+13,y+4,c)
            box(x+1,y,x+12,y,w[4]);box(x+1,y,x+rng.randint(4,9),y,w[5]);box(x,y+1,x,y+3,w[4]);dot(x+13,y+4,w[2])
            for _ in range(2):
                u=x+rng.randint(2,9);v=y+rng.randint(2,4);box(u,v,u+rng.randint(0,3),v,mix(c,w[rng.choice((2,5))],.42))
    for x in (0,16):
        box(x,0,x+14,2,w[4]);box(x+1,0,x+13,0,w[5]);box(x+1,0,x+5,0,w[6]);dot(x+14,2,w[2]);dot(x,2,w[3])
        box(x,3,x+15,3,w[2]);box(x,5,x+14,5,w[2]);box(x,29,x+14,30,w[2]);box(x+1,29,x+13,29,w[4])
        if ch==2:
            box(x,2,x+14,2,'ac6352');box(x+1,2,x+7,2,'dfa260');box(x,29,x+14,29,'ac6352')
        elif ch==1:
            for u in (2,10):line(w[5],x+u,2,x+u+2,0,x+u+4,2)

def vines():
    a,b,c,d=palette(('172333 28504a 3a8061 7fac69','102439 146062 229577 6bd495','351939 712641 b94056 ee8961')[ch]);rng=Random(332)
    for x,yend in ((4,21),(13,10),(23,26),(28,13)):
        last=x
        for y in range(yend):
            x=last+rng.choice((-1,0,1));box(x,y,x+1,y+1,a);dot(x,y,b);last=x
            if y%3==1:
                s=1 if y%2 else -1
                poly(a,x,y,x+4*s,y,x+3*s,y+4,x+s,y+3);line(c,x+s,y,x+3*s,y+1,x+3*s,y+2);line(b,x+s,y+1,x+2*s,y+2);dot(x+s,y,d)
        dot(x,yend+2,b)
    for x,y in ((5,9),(12,6),(24,18),(20,4)):
        # Leaves catch the light. Flowers change species with each storey.
        poly(a,x,y,x+4,y+1,x+4,y+5,x+1,y+4);poly(c,x+1,y+1,x+3,y+1,x+4,y+4);line(d,x+1,y+1,x+3,y+2)
        if x!=20:
            fruit=('a373ac','56cab9','f0a04a')[ch];dot(x-1,y,fruit);dot(x-2,y+1,fruit);dot(x-1,y+2,b)
    for x in (1,9,17,25):
        line(a,x,0,x+3,3,x+7,0);line(c,x+1,0,x+3,2,x+6,0);dot(x+2,1,d)

def torch():
    w=WALLS[ch];f=frame
    gem(16,20,6,8,INK);gem(16,20,5,7,w[2]);gem(16,20,4,6,w[4]);gem(16,20,3,5,w[1])
    box(14,16,18,26,INK);box(15,18,17,25,GOLD[1]);box(15,19,15,24,GOLD[3]);box(14,24,18,24,GOLD[2]);dot(15,24,GOLD[4])
    glow(15,12,16,'ff6d20',119+24*f);glow(16,11,10,'ffad25',119)
    poly('f94a20',10,15,11,9,13,11,15,7,14+4*f,3,19,8,19,12,21,9+2*f,21,15,18,18,13,18)
    poly('ff9a22',11,14,13,12,13,14,16,7-f,18,11,18,14,20,12,19,16,16,18,13,17)
    poly('ffe653',13,16,14,12,15,13,16+f,9+f,18,14,17,17);oval(14,14,16,17,WHITE)
    poly(INK,8,16,23,16,19,21,12,21);box(9,16,22,17,GOLD[2]);box(10,16,20,16,GOLD[4]);box(11,16,15,16,WHITE);box(12,18,19,19,GOLD[0]);box(13,19,18,19,GOLD[2]);box(14,20,17,20,GOLD[1]);dot(14,19,GOLD[4])
    for x,y in ((10+f,6-2*f),(22-f,5+f),(8-f,12-2*f)):dot(x,y,GOLD[4])

def window():
    w=WALLS[ch]; j=JEWELS[ch]
    for i,c in enumerate((w[0],w[5],w[3],w[2],INK,j[1],j[2])):
        poly(c,15,1+i,16,1+i,23-i//2,6+i,26-i,12+i//2,26-i,27,5+i,27,5+i,12+i//2,8+i//2,6+i)
    for x in (7,23):
        box(x,12,x+1,26,w[4]);box(x,12,x,26,w[5]);box(x-1,12,x+2,13,w[2]);box(x-1,12,x+2,12,w[6])
    for x in (12,17):
        box(x,16,x+2,24,j[3]);box(x,18,x,23,j[4]);box(x,22,x+2,24,j[2]);line(INK,x-1,19,x+3,23);line(INK,x-1,23,x+3,19)
    box(15,14,16,26,INK);box(10,15,21,15,INK)
    for x in (15,16):
        gem(x,11,5,6,INK);gem(x,11,4,5,j[3]);gem(x,11,3,4,j[1]);gem(x,11,2,3,j[4]);dot(x,11,WHITE)
    if ch==2:
        # A tiny mechanical clock above the glowing nave.
        oval(8,4,23,19,INK);oval(9,5,22,18,GOLD[2]);oval(10,6,21,17,GOLD[4]);oval(11,7,20,16,w[1])
        for u,v in ((15,8),(19,11),(16,15),(12,12),(13,9),(18,14),(13,14),(18,9)):dot(u,v,GOLD[3])
        line(GOLD[5],13,10,15,12,19,8);dot(16,12,GOLD[2]);dot(15,12,GOLD[5]);line(GOLD[5],10,10,11,8,14,6)
        for x in (8,23):
            box(x,15,x,22,GOLD[1]);gem(x,22,1,2,GOLD[2]);dot(x,22,GOLD[4])
    elif ch==1:
        # Teal glass, with a foaming wave in the lower panes.
        for x in (11,17):
            line(j[4],x,22,x+1,21,x+3,22);line(j[3],x,24,x+1,23,x+3,24);dot(x+2,19,j[5]);dot(x,18,j[3])
    box(4,26,27,29,w[0]);box(4,26,27,26,w[6]);box(5,27,26,27,w[4]);box(6,28,25,28,w[2]);glow(16,14,14,j[3],56)

def cracked():
    w=WALLS[ch]
    for dx,c in ((1,w[5]),(0,INK)):
        for pts in [(19,0,14,7,17,11,11,17,16,21,12,26,13,29,10,31),(15,10,21,10,25,15,30,16),(12,17,7,16,4,12),(15,21,22,23,23,26,27,28)]:
            line(c,*(u+(dx if not i%2 else 0) for i,u in enumerate(pts)))
    poly(INK,16,9,18,11,13,17,15,20,10,17,14,13);box(13,6,14,9,INK);dot(9,19,w[1]);dot(21,20,w[5]);dot(14,26,w[1])

def door(k):
    m=(METALS+(JADE,VIOLET))[k];w=WALLS[ch]
    # Recessed rounded lintel with individual voussoirs.
    for i,c in enumerate((w[2],w[5],w[4],w[3],INK,m[0],m[1])):
        poly(c,2+i,29,2+i,12,4+i,7+i//2,9+i//2,3+i,13,2+i,18,2+i,22-i//2,3+i,27-i,7+i//2,29-i,12,29-i,29)
    for x,y,u,v in ((4,8,6,10),(9,4,11,6),(27,8,25,10),(22,4,20,6)):
        line(w[1],x,y,u,v);line(w[6],x,y+1,u,v+1)
    for x in (2,26):
        box(x,13,x+3,27,w[1]);box(x,14,x+2,26,w[4]);box(x,15,x,24,w[6]);box(x-1,12,x+4,14,w[1]);box(x-1,12,x+4,12,w[6]);box(x-1,13,x+4,13,w[3]);box(x-1,26,x+4,29,w[2]);box(x-1,26,x+4,26,w[5]);box(x,27,x+3,28,w[4])
    for x in (8,12,16,20):
        y=11 if x in (8,20) else 9
        box(x,y,x+2,27,m[2]);box(x,y,x,y+1,m[3]);box(x,y+2,x,26,m[3]);box(x+3,y,x+3,27,m[0]);box(x,27,x+2,28,m[1]);dot(x+1,y,m[3])
    box(15,8,16,28,m[0]);box(16,9,16,26,m[2])
    for x in (7,17):
        for y in (12,24):
            box(x,y,x+7,y+2,m[0]);box(x,y,x+7,y+1,m[2]);box(x,y,x+6,y,m[4]);dot(x+2,y+1,m[0]);dot(x+2,y,m[5]);dot(x+6,y+1,m[0])
    box(7,29,24,29,w[2]);box(8,29,23,29,w[4]);gem(15,5,3,3,INK);gem(16,5,3,3,INK)
    for x in (15,16):gem(x,5,2,2,m[3]);dot(x,4,m[5])
    if k==3:
        for x in (8,13,18,23):
            box(x-1,12,x+1,27,STEEL[0]);box(x,12,x+1,27,STEEL[2]);box(x,12,x,27,STEEL[4]);dot(x,15,STEEL[5]);dot(x,23,STEEL[5])
        gem(16,18,8,9,INK);gem(16,18,7,8,STEEL[3]);gem(16,18,6,7,STEEL[1]);gem(16,18,5,6,INK);gem(16,18,3,4,'6af9ff');gem(16,18,2,3,STEEL[1]);line('afffff',16,12,16,24);glow(16,18,9,'31b8ff',66)
    else:
        for x in (15,16):
            gem(x,18,6,6,INK);gem(x,18,5,5,m[4]);gem(x,18,4,4,m[3])
        oval(14,15,17,18,INK);box(15,18,16,20,INK);box(14,20,17,20,INK);box(14,21,17,21,m[5]);dot(13,16,m[5])

def stair(down):
    w=WALLS[ch];m=BLUE if down else GOLD
    poly(INK,2,27,2,21,7,12,24,12,29,21,29,27)
    if down:
        box(4,10,27,26,w[2]);box(6,11,25,25,INK);box(3,26,28,27,w[5]);box(3,28,28,28,w[2]);box(4,10,27,10,w[5])
    for i in range(4):
        x=4+i if down else 7-i; y=12+i*4
        shade=4-i if down else i+1
        box(x,y,31-x,y+3,w[0]);box(x,y,31-x,y,w[shade+2]);box(x+1,y+1,30-x,y+2,w[shade]);box(x+1,y+2,30-x,y+2,w[max(1,shade-1)])
        if not down:box(x+1,y,10,y,w[6])
        if not down and i>=2:box(x+1,y,30-x,y,mix(w[6],STEEL[4],.4));box(x+2,y+1,30-x,y+1,w[4])
    for side in (0,1):
        for i in range(4):
            x=(2+i if down else 5-i); x=29-x if side else x;y=10+i*4
            box(x,y,x+1,y+4,w[1]);box(x,y,x+1,y+2,w[4]);box(x,y,x+1,y,w[6]);dot(x,y,STEEL[4])
    def flip(y):return 21-y if down else y
    for i,c in ((2,INK),(1,m[1]),(0,m[4])):
        for y in range(2-i,10+i):
            h=min(6+i,y-2+i*2);box(15-h,flip(y),16+h,flip(y),c)
        a,b=sorted([flip(9),flip(16+i)]);box(14-i,a,17+i,b,c)
    a,b=sorted([flip(9),flip(16)]);box(16,a,17,b,m[3]);line(m[5],10,flip(8),15,flip(3),15,flip(15))

def star(x,y,c):
    line(c,x-2,y,x+2,y);line(c,x,y-2,x,y+2);dot(x,y,'ffffff')

def key(m):
    # Oversized faceted bow, notched bit and collar.
    poly(m[0],4,22,17,9,22,13,8,27,5,27,4,26)
    for x,y in ((6,24),(11,19)):
        poly(m[0],x-2,y+1,x+1,y-2,x+6,y+3,x+3,y+6)
        poly(m[2],x-1,y+1,x+1,y-1,x+5,y+3,x+3,y+5)
        line(m[4],x,y,x+4,y+4);dot(x+4,y+4,m[5])
    poly(m[3],5,23,17,11,20,13,7,26,5,26);line(m[5],5,23,17,11);line(m[2],7,26,20,13);line(m[4],5,24,5,25,6,25)
    for d,c in ((1,m[0]),(0,m[3]),(-1,m[5])):line(c,12+d,13,18+d,19)
    oval(13,3,28,18,m[0]);oval(14,3,27,16,m[2]);oval(15,3,26,14,m[3]);oval(16,4,25,13,m[4]);oval(17,6,24,13,m[0]);oval(18,7,23,12,CLEAR)
    line(m[4],17,13,19,14,23,14,25,12);line(m[5],15,8,15,7,18,4,22,4);box(16,5,18,6,m[5]);dot(26,9,m[5]);dot(15,11,m[4]);dot(20,16,m[3]);dot(12,14,m[5])

def potion(m):
    s=STEEL
    oval(7,11,24,27,s[1]);oval(8,11,23,26,s[4]);oval(9,12,22,25,s[2]);box(12,7,19,14,s[3]);box(13,9,18,15,s[1]);box(13,9,13,13,s[5]);box(17,9,18,14,s[2]);box(14,10,14,13,s[3]);box(18,10,19,12,s[4])
    oval(9,14,22,25,m[0]);oval(9,14,22,23,m[2]);oval(10,15,20,22,m[3]);oval(10,14,21,17,m[4]);box(12,14,18,14,m[5]);line(m[1],10,21,13,24,19,24,21,22);box(13,25,18,25,m[3]);dot(19,24,m[4]);box(17,21,18,22,m[4]);dot(20,19,m[5]);dot(14,20,m[4])
    box(11,7,20,9,s[1]);box(11,7,20,8,s[4]);box(12,7,14,8,s[5]);dot(19,8,s[5]);box(12,4,19,6,GOLD[0]);box(13,4,18,6,GOLD[2]);box(12,4,19,4,GOLD[4]);box(13,5,14,5,GOLD[3]);dot(17,6,GOLD[1]);line(s[5],8,19,8,17,11,14);box(10,16,11,18,s[5]);dot(11,20,s[5]);line(s[5],19,25,22,22);dot(22,17,s[5])

def crystal(m):
    poly(m[0],5,12,10,6,21,6,26,12,16,26,15,26)
    poly(m[1],6,12,15,24,12,12);poly(m[3],12,12,19,12,16,24,15,24);poly(m[2],19,12,25,12,17,23)
    poly(m[4],6,12,11,7,14,7,11,12);poly(m[3],12,11,15,7,20,7,19,11);poly(m[2],20,11,20,7,25,11)
    line(m[5],6,12,11,7,20,7);line(m[4],8,13,15,22);line(m[4],11,12,19,12,16,23);line(m[5],6,12,12,12,15,7);line(m[2],12,13,15,22);line(m[4],20,8,24,12,21,16);line(m[5],13,13,15,17);dot(20,12,m[5]);star(10,9,m[5]);star(24,20,m[5])

def sword():
    s=STEEL;g=GOLD
    poly(s[1],8,17,19,6,28,3,25,12,14,23)
    poly(s[5],10,17,20,7,27,4,13,20);poly(s[3],13,19,27,4,24,11,14,21)
    line(s[4],12,17,20,9,23,8);line(s[2],14,20,24,10);line(s[5],18,17,22,13);line(s[4],25,8,27,4)
    poly(g[0],3,25,10,18,13,21,6,28);line(g[2],4,25,10,19);line('b44344',6,26,12,20)
    for x in (6,8):line(g[4],x,29-x,x+2,31-x)
    gem(5,26,3,3,g[0]);gem(5,26,2,2,g[3]);dot(5,25,g[5]);dot(6,26,g[2]);dot(5,26,RED[2])
    poly(g[0],5,14,7,13,16,22,19,24,18,26,14,25,6,17);poly(g[3],6,14,8,15,16,23,18,24,17,25,15,24,7,16);line(g[5],6,14,8,14,17,23);gem(12,19,4,4,g[0]);gem(12,19,3,3,g[4]);gem(12,19,2,2,RED[2]);dot(12,18,g[5]);star(24,6,'ffffff')

def shield():
    g=GOLD;m=BLUE
    for i,c in enumerate((g[0],g[4],g[2],g[0],m[2])):
        poly(c,5+i,8+i,10,7+i,15,4+i,16,4+i,21,7+i,26-i,8+i,26-i,16,23-i,22-i//2,16,28-i,15,28-i,8+i,22-i//2,5+i,16)
    poly(m[1],16,8,22,12,21,18,16,24);line(m[3],9,12,15,9,15,22,11,18,10,14)
    for x in (15,16):
        gem(x,15,5,6,g[1]);gem(x,15,4,5,g[4]);gem(x,15,2,3,g[2]);dot(x,14,g[5])
    line(g[5],6,14,6,9,10,8,15,5);line(g[5],9,21,15,26);line(g[3],17,26,22,21,25,16)
    for x,y in ((7,10),(24,10),(10,20),(21,20),(15,25)):
        box(x,y,x+1,y+1,g[1]);dot(x,y,g[5])

def bell():
    g=GOLD;f=frame
    oval(12,3,19,10,g[1]);oval(13,3,18,9,g[4]);oval(14,5,17,8,CLEAR);dot(14,3,g[5]);x=14+3*f
    oval(x-3,21,x+3,27,g[1]);oval(x-2,22,x+2,26,g[3]);box(x-1,24,x,25,g[5]);
    poly(g[0],5,22,8,18,9,12,12,8,19,8,22,12,23,18,26,22,26,24,5,24)
    poly(g[2],7,21,9,18,10,12,13,9,18,9,21,12,22,18,24,21)
    poly(g[3],9,20,11,13,13,10,17,9,19,13,19,18,20,20);poly(g[4],10,19,12,13,15,10,14,18)
    line(g[5],11,17,12,13,14,11);line(g[1],9,18,22,18);line(g[4],10,19,21,19);box(6,21,25,23,g[3]);box(7,21,24,21,g[4]);box(8,21,13,21,g[5]);box(6,23,25,23,g[1]);box(13,7,18,8,g[3]);box(13,7,16,7,g[5]);gem(16,16,2,3,g[1]);gem(16,16,1,2,RED[3]);dot(16,15,g[5]);dot(21,14,g[4]);star(24-17*f,7+f,g[4])
    for y,row in enumerate(img.p):
        dx=round((y-8)*(.15 if f else -.15));img.p[y]=row[-dx:]+row[:-dx]

def lever():
    s=STEEL;g=GOLD
    poly(s[1],5,23,9,17,22,17,26,23,26,27,5,27);poly(s[3],6,23,10,18,21,18,25,23);box(6,24,25,26,s[2]);box(6,23,25,23,s[4]);box(9,21,22,22,INK);box(11,19,20,20,INK)
    for x in (7,22):box(x,24,x+2,26,g[2]);box(x,24,x+2,24,g[4])
    poly(s[0],12,21,19,8,23,10,17,21);line(s[3],14,20,20,9);line(s[5],15,20,21,9);line(s[2],16,20,22,9)
    oval(16,3,26,13,RED[0]);oval(17,3,25,11,RED[2]);oval(18,4,24,9,RED[3]);box(19,5,21,6,RED[5]);dot(18,7,RED[4]);oval(11,18,18,23,g[1]);oval(12,18,17,22,g[3]);oval(13,19,16,21,g[0]);dot(13,19,g[5])

def spikes():
    s=STEEL
    box(2,15,29,26,s[0]);box(3,16,28,25,s[1]);box(3,24,28,24,s[3]);box(3,25,28,25,s[2]);box(5,16,26,23,INK)
    for x in (5,12,19,26):line(RED[3],x-1,26,x+1,24)
    for x,y in ((8,16),(16,16),(24,16),(4,22),(12,22),(20,22),(28,22)):
        poly(s[0],x-3,y,x,y-12,x+3,y);poly(s[4],x-2,y-1,x,y-11,x+2,y-1);poly(s[2],x,y-8,x+2,y-1,x,y-1);line(s[5],x-1,y-4,x,y-11);line(RED[3],x,y-11,x,y-8);dot(x,y-11,RED[4])

def portal():
    j=JEWELS[ch]
    oval(1,10,30,28,'100e25d0');oval(2,10,29,26,j[1]);oval(3,11,28,25,j[4]);oval(4,12,27,24,j[0]);oval(6,13,25,23,j[2]);oval(7,14,24,22,j[0]);
    for t in range(8):
        a=(t+frame*.5)*pi/4;x=round(15.5+12*cos(a));y=round(18+7*sin(a));gem(x,y,2,2,j[1]);gem(x,y,1,1,j[4]);dot(x,y,j[5]);
    for h in (1,-1):line(j[3],16,18+5*h,8,18-3*h,23,18-3*h,16,18+5*h)
    gem(16,18,3,2,j[4]);dot(16,18,j[5]);glow(16,16,16,j[3],70)
    for x,y in ((9,8+frame*4),(15,4+frame*2),(22,10-frame*4)):
        line(j[2],x,y+1,x,y+4);gem(x,y,1,2,j[3]);dot(x,y,j[5])

def pick():
    s=STEEL;g=GOLD
    poly(g[0],3,25,22,6,25,9,6,28);line(g[3],4,25,22,7);line(g[2],5,26,23,8);line(g[1],6,27,24,9);line(g[4],12,17,19,10)
    poly(s[0],5,6,10,5,16,6,21,9,25,14,27,20,26,25,23,19,18,14,12,9)
    poly(s[3],6,6,12,6,18,8,23,13,25,17,26,23,22,16,15,10)
    line(s[5],7,6,13,6,18,8,23,13,25,17,26,22);line(s[2],11,7,16,9,22,15,25,21)
    gem(19,11,5,5,g[0]);gem(19,11,4,4,g[3]);gem(19,11,2,2,g[1]);dot(19,10,g[5]);line(g[5],16,10,19,7);line(g[4],5,24,7,26)

def bread():
    g=palette('6c2a2c a34427 cf692d eb943d ffc65c ffeeac')
    poly(g[0],3,18,7,12,16,7,23,7,28,12,28,17,25,21,18,25,10,26,5,24,3,21)
    poly(g[1],4,18,8,12,16,8,23,8,27,12,27,17,23,21,16,24,9,25,5,23,4,21)
    poly(g[3],4,18,8,12,16,8,23,8,26,12,26,15,22,19,13,23,7,23,4,21)
    poly(g[4],5,18,9,12,17,8,22,8,25,11,25,13,20,16,12,20,6,21)
    for x,y in ((7,14),(12,11),(18,8)):
        poly(g[2],x,y,x+3,y-1,x+6,y+2,x+6,y+5,x+3,y+2);line(g[5],x,y,x+3,y+2,x+5,y+5);line(g[1],x+3,y,x+5,y+2)
    line(g[5],5,18,7,16);line(g[5],21,8,23,9);dot(7,20,g[5]);dot(17,19,g[2]);dot(19,18,g[2]);dot(12,21,g[5]);dot(14,21,g[2]);line(g[3],17,23,23,20)

def coins():
    g=GOLD
    for x,y in ((4,22),(4,18),(4,14),(4,10),(14,24),(15,20)):
        oval(x,y-3,x+13,y+4,g[0]);box(x,y-1,x+13,y+2,g[1]);box(x+1,y,x+10,y+2,g[2]);box(x+3,y,x+5,y+2,g[4]);dot(x+11,y+1,g[4]);oval(x,y-4,x+13,y+1,g[4]);oval(x+2,y-3,x+11,y,g[2]);box(x+4,y-2,x+9,y-1,g[3]);box(x+2,y-3,x+5,y-3,g[5]);dot(x+8,y+1,g[5])
    for i,c in enumerate((g[0],g[4],g[3],g[1],g[2])):oval(14+i,5+i,27-i,19-i,c)
    gem(21,12,2,4,g[4]);dot(21,10,g[5]);line(g[5],15,11,16,8,19,6);star(26,7,g[5])

def chest():
    g=GOLD;wood=palette('4c2234 7b2a2a ab3a27 d8512b f48040 fbc070')
    poly(wood[0],3,12,6,7,25,7,28,12,28,26,3,26)
    for y,c in enumerate((3,4,3,3,2,2,1),8):box(5,y,26,y,wood[c]);
    for y in (18,21):box(5,y,26,y+1,wood[2]);box(6,y,25,y,wood[3]);box(9,y,12,y,wood[4]);
    for x in (4,23):
        box(x,11,x+3,25,g[1]);box(x+1,9,x+3,24,g[3]);box(x+1,10,x+1,24,g[4]);box(x+1,10,x+2,11,g[5]);dot(x+2,13,g[1]);dot(x+2,21,g[1]);
    for y in (7,15,24):
        box(4 if y>7 else 6,y,27 if y>7 else 25,y+1,g[2]);box(5 if y>7 else 7,y,26 if y>7 else 24,y,g[4]);box(6 if y>7 else 8,y,12,y,g[5]);
    box(11,13,20,21,INK);box(12,13,19,20,g[2]);box(12,13,19,19,g[3]);box(13,13,18,14,g[4]);box(13,13,15,13,g[5]);oval(14,15,17,17,INK);box(15,17,16,19,INK);dot(18,18,g[5]);dot(24,16,g[5])

# Extra relics, architecture and townsfolk, slots 32..63.
JADE=palette('123644 106349 12a450 48e859 b9ff74 f6ffcf')
AQUA=palette('153362 146595 129dc2 3ae0eb 91ffff edffff')
ROSE=palette('631244 9b2065 db2888 ff50a4 ff9fcd fff0ea')
TIMBER=palette('371932 73312b ad4c25 d87830 ffad4d ffe498')

def glyph(x,y,rows,m,s=GOLD,mirror=False):
    p=dict(zip('012345abcdef',m+s));p['#']=INK
    for j,row in enumerate(rows.split()):
        for i,c in enumerate(row):
            if c!='.':
                dot(x+i,y+j,p[c])
                if mirror:dot(31-x-i,y+j,p[c])

def relic(k):
    t=frame
    if k<34:
        p=(ROSE,AQUA)[k-32]
        # Six triangular facets, gilt claws and a luminous central rune.
        gem(15,15,10,13,p[0]);gem(16,15,10,13,p[0])
        for l,r in [(15,6),(16,25)]:
            a=12 if l==15 else 19
            poly(p[4 if l==15 else 3],l,3,r,15,a,12)
            poly(p[2 if l==15 else 1],r,15,l,27,a,18)
            poly(p[3],r,15,a,12,a,18)
            line(p[5],l,3,a,12,r,15);line(p[4],a,18,l,26)
        poly(p[1],12,12,15,5,16,5,19,12,19,18,16,25,15,25,12,18)
        glyph(12,10,'...55 ..5555 ..5555 ..5555 ..5555 ..5555 .555555 ...55 ...55 ..5555' if k==32 else '...55 .555555 55....55 55....55 55....55 55....55 .55..55 ..5555 ...55',p)
        glyph(4,12,'...4 ..43 .432 5431 .432 ..43 ...4',GOLD,mirror=True)
        star(12+8*t,7,p[5]);star(21-11*t,23,p[4])
    elif k==34:
        potion(JADE)
        glyph(12,15,'..1111 ..1551 11155111 15555551 15555551 11155111 ..1551 ..1111',JADE)
        glyph(12,3,'..3443 .455543 23333332 11111111 .343442',GOLD)
        star(22,10-t,JADE[4]);dot(7,12+t,JADE[5])
    elif k==35:
        poly(AQUA[1],7,22,9,14,13,9,17,6,27,3,25,12,21,18,16,22,10,24)
        poly(AQUA[4],7,21,10,13,15,8,26,3,22,13,14,21)
        poly(AQUA[3],10,23,26,4,23,15,18,20)
        for i in range(4):
            x=11+i*4;y=21-i*4
            line(AQUA[5],x-3,y,x-1,y-6);line(AQUA[4],x,y,x+4,y-1)
            line(CLEAR,x+1,y+2,x+7,y);line(CLEAR,x-4,y-3,x-3,y-6)
        line(GOLD[2],5,28,21,11);line(GOLD[4],4,27,22,9);line(AQUA[5],9,21,25,5)
        star(7,10-t,AQUA[5]);star(23,20+t,AQUA[4])
    elif k==36:key(JADE)
    elif k==37:
        key(GOLD)
        for x,y,p in ((14,8,RED),(22,3,BLUE),(27,12,JADE)):
            gem(x,y,3,3,GOLD[1]);gem(x,y,2,2,p[3]);dot(x-1,y,p[5]);dot(x,y-1,p[4])
        gem(21,10,4,4,GOLD[5]);gem(21,10,3,3,VIOLET[3]);star(20+t,9,VIOLET[5])
    elif k==38:
        glyph(7,3,'5432 4321 .5432 .4321 ..5432 ..4321 ...5432 ...4321 ....5432 ....4321 .....5432',RED,mirror=True)
        for d,a in enumerate((0,2,4,1,3)):oval(6+d,10+d,25-d,29-d,GOLD[a])
        glyph(10,15,'.111...1..1 ....1..1..1 ....1...11 ..11....11 .1.....1..1 .1111..1..1',GOLD)
        star(9+t,14,GOLD[5]);star(22-t,25,GOLD[5])
    else:
        line(JADE[2],15,15,17,24,23,28);line(JADE[4],15,15,17,23,23,27)
        for a in (-1,1):
            for b in (-1,1):
                for i,row in enumerate('...3443 ..455442 .3454433 34543332 35433332 34333221 2333221 .22211'.split()):
                    for j,c in enumerate(row):
                        if c!='.':dot(15+a*(8-j),15+b*(8-i),JADE[int(c)])
                line(JADE[4],15+a,15+b,15+a*5,15+b*5)
        gem(15,15,3,3,GOLD[2]);star(15,15,GOLD[5]);star(7+16*t,6,JADE[5])
def masonry(k):
    tones=(palette('122333 213547 304c53 506859 788765 a5bf70'),
           palette('100e23 272441 363856 525573 717a9a a7b3d0'),
           palette('31132d 591e34 853238 b54c40 ed7447 ffb968'),
           palette('133052 215482 347bb2 50afce 7ce8ee d3ffff'))[k-40]
    p=[mix(v,WALLS[ch][j],.15) for j,v in enumerate(tones)]
    rng=Random(k);box(0,0,31,31,p[0])
    for j in range(4):
        y=j*8
        for x in range(-8*(j%2),32,16):
            box(x,y,x+14,y+6,p[1]);box(x+1,y,x+13,y+5,p[2]);box(x+1,y+1,x+12,y+4,p[3]);box(x,y+1,x,y+4,p[4]);box(x+1,y,x+13,y,p[4]);box(x+1,y,x+5,y,p[5])
            dot(x+1,y+5,p[3]);dot(x+13,y+1,p[3]);dot(x+12,y+4,p[2]);dot(x+13,y+5,p[1])
            if k==40:
                for u in range(x+1,x+10):
                    d=rng.randrange(5);box(u,y,u,y+d,'224939');box(u,y,u,y+d-1,'4d8234');dot(u,y,rng.choice(('a5d255','75ab40')))
            elif k==41:
                for u in (x+2,x+11):
                    box(u,y+2,u+2,y+4,p[1]);box(u,y+2,u+1,y+3,p[3]);dot(u,y+2,p[5]);dot(u+1,y+2,p[4])
            elif k==42:
                u=x+rng.randrange(3,9);line(p[1],u,y+6,u+2,y+4,u+1,y+3,u+3,y+1);line(p[4],u+1,y+6,u+3,y+4);dot(u+4,y+2,p[4])
            else:
                for u in (x+2,x+3,x+6):line(p[4],u,y+5,u+5,y)
                dot(x+4,y+4,p[5]);dot(x+8,y+3,p[5])
    if k==43:star(6+18*frame,11+8*frame,p[5])

def surface(k):
    p=FLOORS[ch];w=WALLS[ch]
    if k==44:
        for y in (0,16):
            for x in (0,16):
                box(x,y,x+15,y+15,p[0]);box(x,y,x+14,y+14,w[3] if x==y else p[2]);line(w[4] if x==y else p[4],x,y+13,x,y,x+13,y);dot(x+1,y+1,w[5] if x==y else w[2]);line(w[2] if x==y else p[1],x+1,y+14,x+14,y+14,x+14,y+1)
    elif k==45:
        floor(0)
        for a in (0,2,5):gem(16,16,15-a,15-a,w[2] if a==2 else p[1])
        glyph(6,6,'.........2 .........3 ........23 .2......23 ..32...233 ...332.233 ....232343 ....233454 ...2344554 2333455555',p,mirror=True)
        for y in range(16,26):img.p[y]=img.p[31-y][:]
    else:
        lava=k==46
        m=(palette('62142a 982228 cc3120 ef591c ffa42b ffed74') if lava else palette('10224e 153b6a 185680 1484a5 29bdce 9aedff'))
        for y in range(32):
            for x in range(32):
                a=pi*x/16;b=pi*y/16
                n=sin(a*2+sin(3*b))+.6*cos(3*b+sin(a*2)+frame*.55)+.3*sin(6*b+a*3)
                h=int((n+1.9)*1.4) if not lava else int(5-abs(n)*3)
                dot(x,y,m[max(0,min(5,h))])
        for x,y in ((4,5),(17,10),(25,25),(6,21)):
            y-=2*frame
            if lava:oval(x-1,y-1,x+1,y+1,m[2]);dot(x,y-1,m[5])
            else:line(m[5],x-1,y,x+2,y);dot(x+3,y-1,m[4])

def mechanism(k):
    t=frame;s=STEEL;g=GOLD;p=JEWELS[ch]
    if k==48:
        door(4);star(15+t,5,JADE[5])
    elif k==49:
        door(3);box(8,10,23,28,INK);box(10,8,21,10,INK)
        for x in (9,13,17,21):
            box(x,9,x+2,25,s[1]);box(x,10,x,25,s[4]);box(x+1,9,x+1,25,s[2]);dot(x,12,s[5]);line(s[3],x,25,x+1,27,x+2,25)
        for y in (11,20):
            box(7,y,24,y+2,s[1]);box(7,y,24,y,s[4]);box(7,y+1,24,y+1,s[2]);
            for x in (9,13,17,21):dot(x,y+1,s[0]);dot(x,y,s[5])
    elif k==50:
        door(5)
        for i in range(2):
            for j in range(10):
                x=6+j*2;y=9+j*2 if i else 27-j*2
                gem(x,y,3,3,INK);gem(x,y,2,2,s[3]);dot(x,y,s[0]);dot(x-1,y,s[5]);dot(x+1,y+1,s[1])
        for d,c in enumerate((INK,g[4],g[1],VIOLET[3],VIOLET[0])):gem(15,18,8-d,8-d,c)
        glyph(12,15,'...4 ..454 .43.34 43.5.34 .43.34 ..454 ...4',VIOLET);glow(15,18,11,VIOLET[3],65+t*52)
    elif k==51:
        for i,c in enumerate((p[1],p[4],p[0],p[2],p[1])):oval(2,12-i,29,29-i,c)
        for j in range(8):
            a=(j+t*.5)*pi/4;gem(16+round(11*cos(a)),16+round(6*sin(a)),1,1,p[4])
        for d in range(3):
            y=7+5*d-2*t;line(p[3],10,y+4,16,y,22,y+4);line(p[5],10,y+5,16,y+1,22,y+5)
        glow(16,16,15,p[3],85);star(6+20*t,9,p[5])
    elif k in (52,53):
        for d,c in enumerate((s[0],s[2],s[4],s[1],INK)):box(2+d,10+d,29-d,28-d,c)
        if k==52:
            for y in (15,23):
                for x in (7,16,25):
                    h=11-4*t
                    poly(s[0],x-4,y,x,y-h,x+4,y);poly(s[3],x-3,y-1,x,y-h,x+3,y-1);poly(s[1],x,y-h+2,x+2,y-1,x,y-1);line(s[5],x-1,y-4,x,y-h);dot(x,y-h,RED[3]);dot(x,y-h+1,RED[4])
        else:
            box(6,12,25,22,g[1]);box(6,10,25,20,g[4]);box(7,11,24,19,g[3]);box(9,12,22,18,g[2]);box(9,13,22,18,g[3]);gem(16,15,5,3,g[1]);gem(16,15,3,2,g[4]);dot(16,15,g[5]);box(12,25,19,26,INK);box(13,25,18,25,RED[3+t])
    elif k==54:
        lever();img.p=[row[::-1] for row in img.p]
        for row in img.p:
            for i,c in enumerate(row):
                if c in RED:row[i]=AQUA[RED.index(c)]
        star(10,6+t,AQUA[5])
    elif k==55:
        glyph(4,16,'555544444444 433333333333 143223223223 .13223223223 ..1122222222 ...111111111 ......123332 ......233322 .....3433322 ....34333322 ...544444444 ..2222222222',s,mirror=True)
        glyph(4,15,'455555544444 333333333332 111111111111',g,mirror=True)
        for i,x in enumerate((9,16,22)):
            y=(6,2,7)[i]+(2 if i==1 else -2)*t
            for a,c in enumerate((RED[2],RED[3],g[3],g[5])):
                poly(c,x-4+a,14,x-4+a,11,x+2-t*4,y+2*a,x+3-a,11,x+4-a,14)
        glow(16,11,15,g[3],98);dot(8+t,4,RED[4]);dot(22+t,3,g[4])
def equipment(k):
    t=frame;g=GOLD;s=STEEL
    if k in (56,57):
        p,h=(TIMBER,s) if k==56 else (GOLD,GOLD)
        for d,c in enumerate((p[0],p[2],p[3])):
            poly(c,3+d,12,7+d,7+d,24-d,7+d,28-d,12,28-d,26-d,3+d,26-d)
        for y in (10,13,17,20,23):
            box(5,y,26,y,p[2]);box(5,y+1,26,y+1,p[4]);box(11,y+1,16,y+1,p[3]);dot(21,y,p[3]);dot(8,y+2,p[2])
        for y in (14,24):box(3,y,28,y+2,h[1]);box(3,y,28,y+1,h[3]);box(3,y,28,y,h[4])
        glyph(4,8,'..443 .4543 45432 54321 43221 43221 44221 43221 21111 43221 43221 41221 43221 43221 43221 43221 45432 43221',h,mirror=True)
        if k==57:
            glyph(10,5,'.....5 5...54 54.543 455444 344333 222222',g,mirror=True)
            for i,c in enumerate((g[0],g[5],g[2],RED[2],RED[3])):gem(16,16,6-i,7-i,c)
            star(15,15,RED[5]);star(7+17*t,9,g[5])
        else:
            box(12,14,19,20,INK);box(13,14,18,19,h[3]);box(13,14,18,14,h[5]);box(15,16,16,19,INK);box(14,16,17,17,INK)
    elif k==58:
        pick();img.p=[row[::-1] for row in img.p]
        glyph(3,6,'........54 .......4543 ......454332 .....45433221 ....45433221 .....433221 ......3221 .......21',g)
        gem(12,10,3,3,RED[1]);gem(12,10,2,2,RED[3]);dot(11,9,RED[5]);star(22,6+t,s[5])
    elif k==59:
        p=AQUA
        for d,c in enumerate((g[1],g[3],g[5],g[2])):line(c,4+d,25,13+d,16)
        poly(p[0],8,16,21,4,28,2,26,10,15,22)
        poly(p[4],9,16,22,5,27,3,14,20);poly(p[2],14,20,27,3,25,10,15,21)
        line(p[5],9,16,22,5,27,3,12,18);line(p[3],14,20,25,9)
        glyph(5,13,'54 454 4544 344454 ...4544 ....4544 .....444344 ...4433244444 ..543322.444 ...43221 ..43221 ..3221 .321 22',s)
        gem(12,19,4,4,g[1]);gem(12,19,3,3,g[4]);gem(12,19,2,2,BLUE[3]);gem(5,26,3,3,g[2]);gem(5,26,2,2,g[4]);star(11,18,p[5]);star(22+t,6,p[5])
    elif k==60:
        for d,c in enumerate((g[0],g[4],g[2],g[3],RED[0],RED[2])):
            poly(c,4+d,7+d,15,3+d,16,3+d,27-d,7+d,26-d,20-d//2,16,29-d,15,29-d,5+d,20-d//2)
        glyph(9,8,'..4..45 .455454 5433343 4432233 3345454 2343333 1231133 .23#4#3 2233223 1233434 .12344# ..12333 .1232## ..12334 ...1233 ....122',g,mirror=True)
        star(7+17*t,9,g[5])
    elif k==61:
        for d,c in enumerate((g[1],g[4],g[3],g[2])):line(c,4+d,26,20+d,10)
        gem(6,26,3,3,g[2]);gem(6,26,2,2,g[4]);dot(6,26,VIOLET[3]);
        glyph(12,2,'....54 ...543 ..5432 .54321 .4321 54321 43221 43221 43221 43221.3 24332133......45 .24332133...4543 ..2433333345432 ...12333333221 .....112221 .....3221 ....4321',g)
        for i,c in enumerate((VIOLET[0],VIOLET[2],VIOLET[3],VIOLET[4])):oval(17+i,3+i,27-i,13-i,c)
        star(20+t,6,VIOLET[5]);star(27,16+t,VIOLET[4]);star(9,10-t,g[5])

def visitor(k):
    t=frame;s=STEEL;skin=palette('562039 924442 db7158 fca675 ffd59b fff3d5');g=GOLD
    if k==62:
        glyph(2,9,'..222222 .344443332 3443333332 4433222221 4322111111 4322333331 4322333321 4322333321 4322333321 4322333321 4322333321 4322333321 4322333321 4322333321 4322333321 4322333321 2322211111 .11111',TIMBER)
        glyph(2,13,'544444443 222222221 111111111',g)
        glyph(6,17,'....444332 ...4433222 ..44333221 .443322211 .432211eee .432211cdd 4321111111 3211dddddd 2111cbcccc ...ccbb... ..dddcc... .bbbbb....',JADE,TIMBER,True)
        glyph(7,4+t,'...333333 ..3334444 .34444444 334444444 334444444 233444444 233444444 23344##44 .2344##44 .2334##44 ..2333332 ...111111',skin,mirror=True)
        glyph(6,3+t,'......4544 ....454333 ..45433322 .454333222 4543333222 4322222222 5554444444 4433333333 2111111111',TIMBER,mirror=True)
        glyph(8,13+t,'..bbbbb. .bb...bb .b..4..b ..bbbbbb ..323224 .3421111 34433111 .11.3211 .....321 ......21',TIMBER,mirror=True)
        glyph(6,18+t,'..3333 .344443 2344432 .23332',skin)
        glyph(20,17+t,'..cdddc .3444443 .2323322 .1111111 234454332 343443332 332343322 232343322 .2222221 ..11111',g,skin)
        glyph(10,12+t,'..3333 .34444 334##4 234##4 223344 .21111',skin,mirror=True)
        gem(16,8+t,2,3,g[3]);gem(16,8+t,1,2,JADE[4])
    else:
        glyph(5,15,'......55443 .....554443 ....5544332 ...5544332e ..5544332ed ..544332ed3 .544332ed34 .544332ed44 .44332ed344 .4332ed3444 .332ed34444 432ed344445 32ed3444455 .ed34444555 ..222222222',STEEL,g,True)
        glyph(6,2+t,'.......555 .....55555 ....555554 ...5544444 ..55444444 .554444eee .5444eeddd 544eddd222 54ed223333 54d2333444 54d2334444 54d2344##4 54d2344##4 43d2334##4 43d2233444 43d2223333 32c2112222 32c1...111',s,g,True)
        glyph(10,10+t,'.233444 2334444 3344444 3344##4 3344##4 3344##4 2334444 .223444 ...2222',skin,mirror=True)
        glyph(13,3+t,'..44 ..44 444444 ..44 ..44',AQUA);gem(16,20+t,3,3,g[2]);gem(16,20+t,2,2,AQUA[3]);dot(15,19+t,AQUA[5]);
        glyph(7,19+t,'..4333 .543443 5432332 4321111 321 21',s,skin)
        glyph(19,19+t,'..333 .344432 2333234 1111234 .....12',skin,s)
        star(4,14+t,AQUA[4]);star(26,9-t,g[4])

def expansion(k):
    if k<40:relic(k)
    elif k<44:masonry(k)
    elif k<48:surface(k)
    elif k<56:mechanism(k)
    elif k<62:equipment(k)
    else:visitor(k)
    return img if 40<=k<48 else outline(img,k<40 or k>=54)


def tile(k,biome,phase):
    global img,ch,frame
    img=Image();ch=biome;frame=phase
    if k>=32:return expansion(k)
    if k<4:floor(k)
    elif k<8 or k==26:
        wall()
        if k>4:{5:vines,6:torch,7:window,26:cracked}[k]()
    elif k<12:door(k-8)
    elif k<14:stair(k==13)
    elif k<17:key(METALS[k-14])
    elif k<19:potion((RED,BLUE)[k-17])
    elif k<21:crystal((RED,BLUE)[k-19])
    else:{21:sword,22:shield,23:bell,24:lever,25:spikes,27:portal,28:pick,29:bread,30:coins,31:chest}[k]()
    return outline(img,14<=k<=24 or k>=28) if k>=8 and k not in (26,27) else img

def main():
    atlas=Image(2048,192);tiles=[]
    for row in range(6):
        strip=[tile(k,row//2,row%2) for k in range(64)];tiles.append(strip)
        for k,im in enumerate(strip):atlas.paste(im,32*k,32*row)
    atlas.save(ROOT/'assets'/'tiles.png')
    if '--preview' in sys.argv:
        folder=ROOT/'.work'/'retro';folder.mkdir(exist_ok=True,parents=True)
        grid=Image(32*8,32*24)
        for biome in range(3):
            strip=tiles[biome*2]
            for k,im in enumerate(strip):
                x=k%8*32;y=(biome*8+k//8)*32
                grid.paste(strip[0],x,y);grid.paste(im,x,y)
        grid.save(folder/'grid.png',4)
        layout=[[4,5,4,7,4,6,4,7,4,5,4],[4,12,0,0,0,10,0,0,17,23,4],[4,0,4,4,0,4,0,4,4,4,4],[5,14,9,0,0,6,0,8,21,22,5],[4,0,4,26,0,4,25,4,4,4,4],[4,27,4,18,0,11,0,0,0,13,4],[4,4,4,4,4,4,4,4,4,4,4]]
        demo=Image(352,672);rng=Random(42)
        for b in range(3):
            strip=tiles[b*2+1]
            for y,row in enumerate(layout):
                for x,k in enumerate(row):
                    u,v=x*32,b*224+y*32;demo.paste(strip[rng.choice([0,0,0,1,2,3])],u,v)
                    if k:demo.paste(strip[k],u,v)
        demo.save(folder/'rooms.png',2)
if __name__=='__main__':main()
