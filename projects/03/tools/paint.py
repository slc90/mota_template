"""Repaint all artwork via python tools/paint.py. Python 3, no dependencies."""
from pathlib import Path
import struct,zlib,random,math
from functools import lru_cache
from math import sin,cos,pi,sqrt
assets=Path(__file__).resolve().parents[1]/'assets'
assets.mkdir(exist_ok=True)
@lru_cache(None)
def rgb(c): return bytes.fromhex(c) + (b'\xff' if len(c)==6 else b'')
def mix(a,b,t):
    t=min(1,max(t,0))
    return bytes(round(i+(j-i)*t) for i,j in zip(rgb(a)[:3],rgb(b)[:3])).hex()
def save(fn,pixels,scale=1):
    def chunk(k,d):return struct.pack('>I',len(d))+k+d+struct.pack('>I',zlib.crc32(k+d))
    d=b''.join((b'\0'+b''.join(rgb(c or '00000000')*scale for c in row))*scale for row in pixels)
    hdr=struct.pack('>IIBBBBB',len(pixels[0])*scale,len(pixels)*scale,8,6,0,0,0)
    Path(fn).write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',hdr)+chunk(b'IDAT',zlib.compress(d,9))+chunk(b'IEND',b''))
def init(w=32,h=32):
    global W,H,img
    W,H=w,h;img=[[None]*w for _ in range(h)]
def p(x,y,c):
    x,y=round(x),round(y)
    if 0<=x<W and 0<=y<H:img[y][x]=c
def box(c,x,y,u,v):
    x,y,u,v=map(round,(x,y,u,v))
    for j in range(max(y,0),min(v+1,H)):
        if x<=u and x<W and u>=0:img[j][max(0,x):min(u+1,W)]=[c]*(min(u+1,W)-max(0,x))
def line(c,*xy):
    for i in range(0,len(xy)-2,2):
        x,y,u,v=xy[i:i+4];n=max(1,round(max(abs(x-u),abs(y-v))))
        for j in range(n+1):p(x+(u-x)*j/n,y+(v-y)*j/n,c)
def poly(c,*xy):
    pairs=list(zip(xy[::2],xy[1::2])); edges=list(zip(pairs,pairs[1:]+pairs[:1]))
    for j in range(max(0,int(min(xy[1::2]))),min(H,1+int(max(xy[1::2])))):
        xs=sorted(a+(x-a)*(j-b)/(y-b) for (a,b),(x,y) in edges if min(b,y)<=j<max(b,y))
        for l,r in zip(xs[::2],xs[1::2]):box(c,l,j,r,j)
    line(c,*xy,*xy[:2])
def ell(c,x,y,a,b=None):
    if b is None:b=a
    for j in range(max(0,math.ceil(y-b)),min(H,math.floor(y+b)+1)):
        r=a*sqrt(max(0,1-((j-y)/(b or 1))**2));box(c,x-r,j,x+r,j)
def border(c,diagonal=False):
    points=[]
    for y,row in enumerate(img):
        for x,v in enumerate(row):
            if not v and any(0<=x+i<W and 0<=y+j<H and img[y+j][x+i] for i,j in ([(1,0),(-1,0),(0,1),(0,-1)]+([(1,1),(-1,-1),(1,-1),(-1,1)] if diagonal else []))):points.append((x,y))
    for x,y in points:p(x,y,c)
def star(c,x,y,r):
    line(c,x-r,y,x+r,y);line(c,x,y-r,x,y+r)
    if r>=3:ell(c,x,y,r//2)
def glyph(x,y,rows,A,B,mirror=False):
    pal=dict(zip('123456789@#!',A+B+[ink,white]))
    for j,row in enumerate(rows.split()):
        for i,ch in enumerate(row):
            if ch!='.':
                p(x+i,y+j,pal[ch]);
                if mirror:p(31-x-i,y+j,pal[ch])

def diamond(x,y,r,A):
    poly(A[1],x-r,y,x,y-r,x+r,y,x,y+r)
    poly(A[3],x-r,y,x,y-r,x+r,y)
    poly(A[2],x,y,x+r,y,x,y+r)
    line(A[4],x-r,y,x,y-r);star(A[4],x-1,y-1,1)
def ring(x,y,r,A):
    ell(A[0],x,y+1,r);ell(A[2],x,y,r)
    ell(A[3],x-1,y-1,r-1);ell(A[1],x,y,r-2);ell(ink,x,y+1,r-3)
    star(A[4],x-r+2,y-r+2,1)
def item(n,t):
    a=t; y=15-a
    if n in [18,19]:
        A=gold if n==18 else blue
        line(A[0],7,y+10,19,y-2);line(A[2],6,y+9,19,y-4);line(A[4],6,y+8,19,y-5)
        for k in [0,4]:
            line(A[1],7+k,y+9-k,10+k,y+12-k);line(A[3],8+k,y+8-k,11+k,y+11-k)
        ring(20,y-4,6,A);diamond(20,y-4,2,A)
    if n==20:
        ell(ice[2],15,y+4,8,7);box(ice[3],12,y-6,18,y+2)
        ell(red[1],15,y+4,7,6);ell(red[2],15,y+3,6,5);ell(red[3],15,y,5,2)
        box(gold[0],13,y-10,17,y-6);box(gold[2],13,y-10,17,y-9);box(gold[1],11,y-7,19,y-5);box(gold[4],11,y-7,19,y-7)
        line(white,10,y,9,y+3);line(red[4],12,y,14,y);star(white,18,y+4,2);p(11,y+6,red[4]);p(14,y-4,white)
    if n in (21,22):
        A=red if n==21 else blue
        poly(A[1],6,y-2,11,y-8,20,y-8,25,y-2,16,y+10)
        poly(A[3],6,y-2,11,y-8,20,y-8,25,y-2);poly(A[2],12,y-2,16,y-8,20,y-2,16,y+10)
        poly(A[4],6,y-2,11,y-8,12,y-2);poly(A[0],20,y-2,25,y-2,16,y+10)
        line(A[4],6,y-2,25,y-2);line(A[3],12,y-1,16,y+9);star(white,11+8*t,y-5,2)
    if n==23:
        for x,b in [(18,y+7),(18,y+4),(18,y+1),(18,y-2),(11,y+4),(11,y+1)]:
            ell(gold[0],x,b+1,7,3);ell(gold[2],x,b,7,3);ell(gold[4],x,b-1,7,2);ell(gold[2],x,b-1,4,1);line(gold[4],x-4,b,x-4,b+2)
        star(white,19+3*t,y-5,2)
    if n==25:
        for i,c in enumerate([gold[4],gold[2],gold[0]]):line(c,5+i,y+10,21+i,y-6)
        poly(ice[1],7,y-9,15,y-10,20,y-8,25,y-3,27,y+4,21,y-2,16,y-6)
        line(ice[4],7,y-9,14,y-10,20,y-8,25,y-3,27,y+4);line(ice[2],10,y-9,16,y-9,21,y-6,25,y-1)
        diamond(19,y-6,3,gold)
    if n in [27,28]:
        A,B=(ice,gold) if n==27 else (gold,mint)
        for k in range(4):
            line(B[3-k],5+k,y+8,14+k,y-1);line(A[3-k],11+k,y+12,18+k,y)
        poly(A[1],9,y-1,16,y-8,22,y-9,14,y-1,19,y+4,26,y-4,25,y+3,18,y+9)
        poly(A[3],9,y-2,16,y-9,22,y-10,14,y-2,19,y+3,26,y-5,25,y,18,y+7)
        line(A[4],9,y-2,16,y-9,22,y-10);line(A[4],19,y+3,26,y-5)
        if n==28:
            line(B[3],11,y-2,17,y-8);line(B[3],19,y+5,25,y-1);diamond(15,y+1,5,A)
        diamond(15,y+1,3,B);star(white,21+t*4,y-9+5*t,2)
    if n in [29,30]:
        A,B=(ice,blue) if n==29 else (gold,mint)
        glyph(4,y-9,'''
        ...34432....
        ..34444321..
        .34533223311
        345333322233
        343333223322
        33322211#222
        222111#44222
        .11##2433398
        ....14332289
        ....14322278
        ....#3221127
        ....#3221111
        ....12221122
        ....12222233
        ...132211122
        ...243322111
        ..2433222111
        ..1111..1111''',A,B,True)
        if n==30:
            for x,i in [(5,1),(26,-1)]:
                poly(A[3],x,y-12,x+2*i,y-5,x+6*i,y-3,x+4*i,y-8)
                line(A[4],x,y-12,x+4*i,y-8)
            diamond(15,y-1,4,B)
        star(white,8+14*t,y-6,1)

    if n==24:
        box(gold[1],6,y-5,25,y+8);box(gold[3],6,y-6,25,y+3);box(gold[0],6,y+2,25,y+3)
        for x in [8,21]:box(bone[3],x,y-6,x+2,y+8);box(bone[1],x,y+3,x+2,y+4)
        box(red[2],12,y-5,19,y+2);box(white,15,y-4,16,y+1);box(white,13,y-2,18,y-1)
        line(bone[3],12,y-7,12,y-9,19,y-9,19,y-7)
    if n==26:
        glyph(2,y-9-t,'''
        5
        455
        3455554
        .3445555554
        .22333444455
        ...554433344
        ...345554433
        ....23344554
        ......334444
        ........2234''',bone,gold,True)
        ring(15,y-5,4,gold);box(gold[2],14,y-1,16,y+8);line(gold[4],14,y-1,14,y+7)
        for x in [8,22]:
            poly(gold[2],x,y+2,x,y+7,15,y+11,15,y+8,x+(3 if x==8 else -3),y+6)
            star(white,x,y+4,1)
    if n==31:
        ring(15,y-2,9,gold);ell(None,15,y-2,6);diamond(15,y+3,7,mint);diamond(15,y+3,4,blue);star(white,13+t*4,y+1,2)

ink='0a1424';white='fff7df';cut='f34a32'
sea='101c2c 162e40 305568 368b99 9de1d4'.split()
ice='173144 305568 568596 98c4c2 e7ffed'.split()
gold='62362c 9d5c35 ce9653 ffd470 fff7cf'.split()
blue='163562 255b91 298ddd 56c5ff c9ffff'.split()
red='65213e 9d2944 cd3854 ff7572 ffe5bd'.split()
mint='153444 235961 368b99 62cdbd bfffee'.split()
bone='273648 59727b 9cafaa f0e5cd fff7df'.split()
hair='502d58 86578f b381b6 e8bedc ffe3e6'.split()
skin='6d3843 b46160 e49273 ffc593 ffe3b8'.split()
def pin(x,y):
    box(gold[1],x-1,y-1,x+1,y+1);box(gold[3],x-1,y-1,x,y);p(x-1,y-1,white)
def architecture(n,t):
    D,S,K,A,L=sea
    if n in (0,2,4):
        box(D,0,0,31,31)
        for y in (0,16):
            for x in ([0] if not y else [-16,16]):
                box('223f50',x+1,y+1,x+31,y+15);box('1b3548',x+1,y+3,x+31,y+15)
                line('28485b',x+2,y+2,x+12,y+2);line(S,x+27,y+4,x+22,y+9)
                p(x+4,y+5,'305063');p(x+5,y+5,'305063');p(x+26,y+12,'101c2c')
        if n==2:
            for y in (3,23):
                box(D,0,y,31,y+5);box(K,0,y,31,y+3);box('507785',0,y,31,y)
                for x in (4,14,24):box(D,x,y+1,x+2,y+3);box(ice[2],x,y+1,x+1,y+2)
        if n==4:
            for y in [8,19]:
                box(ink,2,y,29,y+5);box(gold[0],2,y,29,y+1)
                for x in [6,15,24]:
                    poly(bone[1],x-3,y+4,x,y-4-3*t,x+3,y+4);line(white,x-3,y+4,x,y-4-3*t);line(cut,x-2,y+4,x+2,y+4)
        return
    if n in [1,3,6]:
        dark,side,mid,top,lit=(ink,S,K,'477484','658c90') if n!=3 else (S,K,'748b8e','b2bbb2','dedac1')
        box(dark,0,0,31,31);box(side,0,3,31,29);box(mid,1,2,30,26);box(side,3,9,28,25)
        for x in (1,26):
            box(mid,x,8,x+4,27);box(top,x,10,x+1,26);box(dark,x,10,x+4,11);box(lit,x,12,x+1,12)
        for y in [1,26]:
            box(top,0,y,31,y+3);box(lit,0,y,31,y);line(mid,0,y+3,31,y+3)
            for x in (3,27):box(side,x,y+1,x+1,y+2);p(x,y+1,lit)
        box(top,1,2,30,8);box(mid,1,7,30,8);line(side,15,2,15,8);line(lit,16,2,16,6)
        line(lit,1,2,9,2);line(mid,22,4,27,4)
        if n==6:
            box(K,6,9,25,25)
            for x,y in [(18,0),(16,1)]:
                line(dark,x,y,x-5,9,x+1,14,x-6,21,x-4,23,x-10,31)
            line(dark,17,14,22,13,28,7);line(dark,10,20,8,16,4,15)
            line(lit,20,1,15,9,20,14);line(lit,18,16,12,21,14,23,9,31);line(lit,20,15,24,13,28,9)
        else:
            for x in [11,20]:
                for col,w,h in [(top,5,7),(dark,4,9),(S,3,11),(A,2,13)]:
                    poly(col,x-w,24,x-w,h+5,x,h,x+w,h+5,x+w,24)
                box('67adaf',x-1,16,x,22);line(dark,x,14,x,24);line(dark,x-2,19,x+2,19)
        return
    if n==5:
        box('0c2239',0,0,31,31)
        for x,w in [(0,6),(11,3),(20,8)]:
            box('123754',x,0,x+w,31);box('185174',x,0,x+1,31)
            for y in range(-8,40,16):
                u=(x*5)%11+y+t*2;line(A,x,u,x,u+5);line(K,x+1,u+6,x+5,u+6)
        for x,y in [(8,21),(10,15),(28,9)]:
            ell(A,x,y-2*t,1);p(x,y-2*t,D);p(x,y-1-2*t,L)
        line(A,1,3+t,8,3+t);line(L,13,25-t,16,25-t)
        return
    if n in (16,17):
        B=gold if n==16 else blue
        poly(ink,1,30,1,10,7,4,15,0,24,4,30,10,30,30)
        for w,col in [(13,B[2]),(12,B[3]),(11,B[0]),(9,B[1])]:
            poly(col,15-w,29,15-w,20-w//2,15,15-w,16+w,20-w//2,16+w,29)
        for x in [6,11,16,21,26]:line(B[0],x,15-abs(x-16)//4,x,29)
        for x in [2,25]:
            box(B[2],x,12,x+4,29);box(B[4],x,12,x+1,29)
            for y in [11,24,28]:box(B[0],x-1,y,x+5,y+1);line(B[3],x-1,y,x+5,y)
        line(ink,15,7,15,29);line(B[2],16,7,16,29)
        box(B[0],7,16,24,19);box(B[2],7,16,24,17)
        diamond(15,17,7,B);ell(ink,15,16,2);box(ink,14,17,16,20);p(12,14,white);star(B[4],8+t*16,7,1)
    if n in (11,12):
        up=n==11
        box(ink,3,4,28,29)
        for i in range(6):
            x=4+(5-i if up else i);y=6+i*4
            box(K,x,y,31-x,y+2);box(bone[2],x,y,31-x,y);line(bone[3],x,y,x+4,y)
        for x in (3,27):box(gold[2],x,5,x+1,28);pin(x,5);pin(x,28)
        a=9-t if up else 21+t; b=1 if up else -1
        for j,c in [(3,D),(2,gold[1]),(1,gold[3]),(0,white)]:
            line(c,9,a+b*(6+j),15,a+b*j,16,a+b*j,22,a+b*(6+j))
    if n==7:
        box(ice[1],4,5,27,28);box(ice[2],5,3,26,26);box(ice[3],5,3,26,6);box(ice[0],7,9,24,24)
        for k in range(3):
            line(ice[k+1],7+k,9,22+k,24);line(ice[k+1],22+k,9,7+k,24)
        for x in (6,25):
            for y in (7,25):pin(x,y)
        box(gold[2],11,14,20,17);box(white,12,14,19,14);line(ink,13,16,18,16)
    if n==8:
        for j,col in enumerate([S,gold[2],gold[0],K]):box(col,3+j,10+j,28-j,26-j)
        for x in [5,26]:pin(x,12);pin(x,24)
        for k in [0,4]:line(gold[3],10,14+k+t,15,17+k+t,16,17+k+t,21,14+k+t)
    if n in [9,46,47]:
        B=gold if n==9 else mint
        box(K,9,14,22,26);box(ice[2],6,25,25,28);line(white,7,25,24,25)
        ring(15,14,10,B)
        for i in range(6 if n!=47 else 4):
            a=2*pi*i/(6 if n!=47 else 4)+t*.18
            x=15+12*cos(a);y=14+12*sin(a)
            line(B[2],15,14,x,y);line(B[3],16,14,x+1,y);pin(round(x),round(y))
        diamond(15,14,5,gold);star(white,15,13,2)
        if n==47:
            for x,i in [(2,1),(29,-1)]:poly(bone[3],x,14,x+6*i,9,x+6*i,19);line(cut,x,14,x+6*i,14)
    if n==10:
        ell(ice[1],15,24,13,5);ell(mint[3],15,23,12,4);ell(S,15,23,10,3);ell(mint[2],15,23,7,2)
        for x in (4,24):
            box(K,x,9,x+2,22);box(mint[3],x,9,x,22);pin(x+1,9)
            line(mint[3],x+1,9,15,2)
        diamond(15,14-2*t,6,mint);star(white,15,14-2*t,2);line(mint[4],9,16+4*t,9,20+4*t)
    if n==45:
        for x in [3,10,17,24]:
            box(K,x,4,x+3,27);line(ice[3],x,3,x,27);pin(x+1,5)
        for y in [8,21]:box(ice[2],1,y,30,y+3);box(ice[0],1,y+2,30,y+3)
        line(cut,1,15,30,15);diamond(15,15,4,gold)
    if n==14:
        box(S,5,11,26,27);box(gold[1],4,20,27,28);box(gold[3],4,20,27,21)
        for x in [5,24]:box(gold[2],x,9,x+2,20);pin(x+1,23)
        for i in range(5):
            x=3+5*i;B=mint if i%2==0 else bone
            poly(B[3],x,11,x+2,5,x+6,5,x+4,11);ell(B[2],x+2,11,2,2)
        ell(gold[3],15,16,4);ell(gold[2],15,16,3);star(white,15,16,1+t)
        line(white,12,24,19,24);line(gold[3],13,26,18,26)

def actor(n,t):
    y=t
    if n==13:
        # Tall boots & coat, then an independent shoulder and arm pose.
        glyph(8,16,'''
        ..223442
        ..223331
        ..122221
        ..132211
        ..123322
        .1222222
        .1232211
        .1222211
        12321111
        11111111
        ..1111..
        ..1221..
        ..1331..
        .12221..''',ice,bone,True)
        box(gold[1],12,21,19,21);box(gold[3],15,21,16,21)
        poly(bone[3],18,16+y,23,16+y,27,22+y,21,22+y,19,20+y)
        line(white,20,16+y,23,16+y,26,20+y);line(cut,20,21+y,26,21+y)
        ell(hair[1],16,10+y,10,8);ell(hair[3],16,9+y,9,7)
        ell(skin[2],15,12+y,7,5);ell(skin[4],15,13+y,6,4)
        glyph(5,1+y,'''
        ..........33....33
        .......3444433333
        .....344455544443
        ...3445554444444433
        ...44544444445544443
        ..3444444444455544433
        .34444434443444444443
        .344443344334434444433
        .344433443..3443444443
        33444324.....3433444433
        .3443.2.......33.34443
        .343.............34333
        3343.............343332
        .232.............332332
        .232.............32322
        2212............2232222
        .11..............211.1''',hair,bone)
        for x in [10,16]:
            line(hair[0],x,11+y,x+3,11+y);box(ink,x+1,12+y,x+2,13+y);line(gold[2],x+1,14+y,x+2,14+y);p(x+1,12+y,white);p(x+1,14+y,gold[3])
        line(mint[1],21,10+y,25,9+y);line(mint[3],21,9+y,25,8+y)
        diamond(21,6+y,3,gold);star(gold[4],21,6+y,2)
        line(ink,13,18+y,16,19+y,19,17+y);p(16,19+y,white)
        box(gold[1],1,20+y,29,21+y);line(gold[3],1,20+y,29,20+y)
        for x in range(2,30,3):p(x,21+y,ink)
        line(gold[2],2,22+y,2,25+y);diamond(2,26+y,1,gold)
        box(bone[2],8,19+y,11,22+y);box(white,8,19+y,10,21+y);p(11,20+y,white)
    if n==15:
        # Oversized U clamp carried behind right shoulder
        glyph(19,4+y,'''
        .....45..45
        ....345..34
        ....345..34
        ....345..34
        ....234..23
        ....2344432
        ....1233321
        ...7891111
        ..78978
        .78978
        78978
        8978''',gold,ice)
        glyph(7,18,'''
        ..3222222
        ..3322222
        ..2332222
        ..1116611
        ..3331222
        ..2332222
        ..2232211
        ..223221.
        ..122221.
        ..176661.
        .1222211.
        .1332211.''',ice,gold,True)
        poly(gold[1],11,14+y,21,14+y,27,24,22,22,18,23,14,21,5,24)
        poly(gold[3],11,15+y,20,16+y,24,20,17,19,12,20,7,22)
        line(gold[4],6,22,11,16+y,14,16+y);line(gold[0],13,19+y,16,21+y,20,18+y);pin(16,20+y)
        ell(gold[0],15,10+y,9,7);ell(skin[2],15,11+y,8,6);ell(skin[3],15,12+y,7,5)
        glyph(5,1+y,'''
        .......122..31
        .....122332232211
        ...21233323332221
        ...2233322232332222
        ..223222211122222211
        .12222211.1112222221
        .111221.....11222221
        111221.......11121111
        .1221...........1211
        .121.............121
        .11..............121
        .11..............11''',gold,skin)
        for x in [10,17]:
            line(gold[0],x,11+y,x+3,11+y);box(ink,x+1,12+y,x+2,14+y);p(x+1,12+y,white);p(x-1,14+y,skin[1])
        line(skin[1],14,16+y,16,16+y)
        # Warm bright hem against cold masonry.
        line(gold[4],6,23,11,21,13,21);line(gold[4],19,21,25,23)
        box(ink,6,7+y,24,8+y);box(gold[2],6,7+y,24,7+y)
        ring(16,7+y,4,gold);ell(mint[2],16,7+y,2);line(mint[4],14,7+y,16,5+y);p(17,8+y,white)
        for x in [7,23]:
            ell(gold[0],x,23+y,2,2);ell(gold[2],x,22+y,2,1);line(white,x-1,21+y,x+1,21+y)
    if n==44:
        glyph(8,16,'''
        ...22211
        .3322222
        .3422222
        23432211
        23332221
        .2232221
        ..122221
        ..122222
        .1233222
        .1233222
        12233222
        12222222
        .11111..
        .23322..''',ice,mint,True)
        ell(bone[2],16,5+y,5,4);ell(bone[3],15,4+y,4,2)
        ell(bone[1],15,10+y,9,7);ell(bone[3],15,9+y,8,6);ell(skin[2],15,12+y,7,5);ell(skin[3],14,13+y,6,4)
        for x in [10,16]:
            line(bone[1],x,10+y,x+3,10+y);line(ink,x,12+y,x+3,12+y);p(x+1,13+y,gold[1]);p(x,14+y,skin[1])
        for k in range(4):
            x=22+(k%2);b=13+y+k*3;ell(bone[1],x,b,2,3);line(bone[3],x-2,b-1,x+1,b+1)
        line(mint[3],7,17+y,8,16+y,15,17+y,20,15+y);box(mint[1],8,17+y,20,20+y)
        line(mint[2],8,17+y,13,19+y,19,17+y);line(mint[3],11,17+y,14,18+y)
        for k in range(3):
            box(bone[1],8+k,19+y+k*2,16+k,23+y+k*2);box(bone[4],8+k,19+y+k*2,16+k,21+y+k*2);line(mint[2],10+k,20+y+k*2,13+k,20+y+k*2)
        ell(skin[2],9,23+y,2,2);ell(skin[3],18,24+y,2,2)

# Machinery. All faces are shutters or gauge windows.
def lens(x,y,r,A,t):
    ell(ink,x,y,r+1);ell(A[1],x,y,r);ell(A[3],x,y,r-1)
    if r>=3:ell(A[2],x,y-1,r-2);box(ink,x-1+t,y-r+1,x+t,y+r-1)
    p(x-1,y-1,white);p(x,y-1,white)
def mirrorpart(fn):
    def paired(c,*xy):
        fn(c,*xy);fn(c,*[31-x if j%2==0 else x for j,x in enumerate(xy)])
    return paired
both=mirrorpart(poly);biline=mirrorpart(line)
def monster(n,t):
    y=15-t;D,S,K,A,L=sea
    if n==32:
        for k in [0,4,8]:
            biline(K,11+k//2,y+4,5+k,y+7,4+k+t,y+12)
            biline(gold[2],5+k+t,y+8,5+k+t,y+12,4+k+t,y+13)
            biline(bone[3],11+k//2,y+3,5+k,y+6,4+k+t,y+10)
        both(gold[2],3,y+6,1,y+1,2,y-3-2*t,4,y,7,y-2,6,y+4)
        biline(gold[4],2,y-2-2*t,4,y,6,y-1)
        glyph(7,y-5,'''
        ......344
        ....34555
        ..3455444
        .34544444
        .34444433
        344443332
        333222211
        2211####1
        .11#998#1
        ..1#88##1
        ...111222
        ....12233
        .....1111''',bone,gold,True)
        for x in [10,21]:p(x,y,ice[1]);p(x,y-1,white)
    if n==33:
        poly(mint[2],8,y,12,y-8,19,y-10,17,y-2);line(mint[4],10,y-5,18,y-9)
        poly(bone[2],20,y,29,y-7-t,27,y,29,y+8+t);line(white,21,y,29,y-7-t)
        poly(mint[1],2,y+2,8,y-5,16,y-6,24,y,16,y+7,7,y+6)
        poly(mint[3],2,y+2,8,y-5,15,y-6,21,y-1,14,y+3);line(mint[4],2,y+2,8,y-5,14,y-6)
        for x in [15,18]:line(ink,x,y-4,x+2,y,x,y+4)
        line(white,6,y+4,10,y+5,15,y+5);lens(9,y-1,3,gold,t);line(gold[2],3,y+2,7,y+2)
        poly(mint[2],12,y+3,19,y+10,19,y+5);line(mint[4],12,y+3,18,y+5)
    if n in (34,40):
        for x in [14,19]:
            k=3 if x==14 and t==1 else 0
            line(gold[1],x,y+1,x-2,y+7,x,28-k,x-5,28-k);line(gold[3],x+1,y+1,x-1,y+7,x+1,27-k,x-4,27-k);pin(x-1,y+7)
        if n==40:
            for i in range(4):
                k=3*i;z=3+t*3+i*4
                both(bone[1],1+i,z,6+i,z+7,14,y+4,14,y-3)
                both(bone[3],1+i,z,7+i,z+6,13,y+2,13,y-3)
                biline(white,1+i,z,6+i,z+3,13,y-4);biline(gold[2],7+i,z+6,12,y+2)
            ell(gold[1],16,y,6,7);ell(gold[3],16,y,5,6);box(gold[2],10,y+4,22,y+5);lens(16,y+1,3,mint,t)
        else:
            poly(ice[1],10,y,14,y-4,20,y-5,28,y-4,24,y+2,16,y+4,11,y+2)
            poly(bone[3],13,y-2,18,y-5,28,y-6,23,y,16,y+2)
            for j in (0,3,6):line(bone[1],17+j,y-1,21+j,y-4)
            line(white,14,y-3,19,y-5,28,y-6);pin(16,y)
        line(gold[2],11,y+1,9,y-3,13,y-9);line(bone[3],12,y+1,10,y-3,14,y-9)
        ell(bone[2],12,y-9,4,3);ell(bone[3],12,y-10,4,2);lens(11,y-9,1,mint,t)
        poly(gold[2],1,y-5,8,y-9,9,y-7);line(gold[4],1,y-5,8,y-9)
        line(gold[3],14,y-11,19,y-13)
        if n==40:
            for x in (14,19):
                line(bone[3],x+2,y+6,x+2,26-(3 if x==14 and t else 0))
    if n in (35,41):
        B=gold if n==35 else ice
        for x in [10,18]:
            box(ice[1],x,20,x+4,28);box(B[2],x,24,x+4,26);box(B[3],x-1,27,x+5,28);box(ink,x-1,29,x+5,29)
        box(S,8,y-1,23,y+7);box(K,9,y,22,y+4);box(ink,9,y+5,22,y+6);pin(15,y+5)
        for x in [6,25]:
            ell(B[0],x,y+2,3,4);ell(B[2],x,y+1,3,3);line(B[4],x-2,y,x,y-2,x+1,y-2)
            ell(S,x,y+7,3,3);box(B[2],x-3,y+4,x+3,y+6);line(B[4],x-2,y+4,x+2,y+4)
        ell(B[1],15,y-4,8,9);ell(B[2],15,y-5,8,8);ell(B[3],14,y-7,6,5)
        line(B[4],8,y-7,12,y-11,15,y-11);box(B[0],7,y+1,23,y+2);box(B[3],7,y,23,y)
        if n==35:
            lens(15,y-5,5,mint,t);line(mint[4],12,y-4,17,y-9);line(ink,11,y-4,19,y-4);line(ink,15,y-9,15,y-1)
            for x in (8,22):pin(x,y-5)
        else:
            box(ink,9,y-7,21,y-4);box(gold[2],11,y-6,19,y-5);line(gold[4],13+3*t,y-6,15+3*t,y-6)
            box(gold[2],4,5,6,27);box(gold[4],5,5,5,27)
            for z in [3+3*t,15+3*t]:
                box(bone[2],1,z,10,z+4);box(bone[3],1,z,10,z+2);line(white,1,z,10,z)
            box(K,2,8+3*t,9,15+3*t);box(ice[2],3,8+3*t,5,15+3*t);pin(6,11+3*t)
            poly(gold[2],2,23,9,23,6,29);line(gold[4],2,23,6,29)
    if n==36:
        for j in [0,1,2]:
            x=2+j*4;z=5+t*2+j*3
            biline(ice[1],14,y,x+3,z,x,23+j*2,x+2,26+j*2)
            biline(ice[3],14,y-1,x+2,z-1,x-1,23+j*2)
            for u in [x+3,28-x]:pin(u,z)
        ell(ink,15,y-1,7,6);ell(mint[2],15,y+4,6,7);ell(mint[3],14,y+3,5,6);ell(mint[1],15,y+2,5,4)
        line(mint[4],10,y+4,11,y+7,13,y+8);p(16,y+7,white);line(A,12,y+4,18,y+4)
        box(ice[1],9,y-4,21,y);box(ice[3],10,y-5,20,y-4);lens(15,y-2,3,gold,t)
    if n==37:
        biline(gold[2],14,y+2,13-2*t,y+10,10-t,y+13);biline(gold[4],13,y+3,12-2*t,y+10)
        both(ice[1],1,y-10+5*t,9,y-4,14,y-5,15,y+7,7,y+4)
        both(mint[2],1,y-10+5*t,10,y-2,14,y-3,13,y+4,6,y+1)
        both(bone[3],1,y-10+5*t,12,y-5,10,y-1,6,y+2)
        biline(white,1,y-10+5*t,10,y-5);biline(S,5,y-4+3*t,8,y-3,11,y-3)
        ell(ice[0],15,y,5,8);ell(ice[2],15,y,4,7);lens(15,y-2,3,gold,t);diamond(15,y+4,2,mint)
    if n==38:
        glyph(10,y-13,'''
        .....4
        ....34
        ...344
        .33343
        344433
        333322
        222211
        11####
        1#9@@9
        11####
        .13343
        .12232
        ..1122
        ..1111
        ..1222
        ..1222
        ..1222
        ..1111
        ..1122
        ..1222
        ..1221
        ..1221
        ..1221
        .11221
        122221
        133321
        122221''',ice,gold,True)
        both(bone[1],2,y-4,8,y-7,13,y-4,13,y+10,8,y+14,2,y+10)
        both(bone[3],2,y-5,8,y-8,13,y-5,13,y+8,8,y+12,2,y+8)
        both(bone[2],8,y-7,13,y-5,13,y+8,8,y+12)
        biline(white,2,y+8,2,y-5,8,y-8,13,y-5);biline(gold[2],8,y-7,8,y+10)
        for x in (8,23):diamond(x,y+1,4,gold);pin(x,y+1)
    if n==39:
        for x in [10,16]:
            box(K,x,y-10,x+3,y-4);box(gold[2],x-1,y-11,x+4,y-9);p(x+2,y-13,L)
        poly(mint[2],21,y,29,y-9-t,28,y-2,30,y+3,23,y+4);line(L,23,y-1,29,y-9-t)
        ell(K,13,y+1,11,8);ell(ice[2],12,y,10,7);ell(ice[3],11,y-2,8,5)
        poly(ink,2,y+1,21,y+2,14,y+10,4,y+8);box(gold[2],2,y+2,16,y+3)
        for x in [4,7,10,13]:box(gold[4],x,y+3,x+1,y+5)
        poly(gold[2],3,y+6+t,15,y+6+t,22,y+1,17,y+9,7,y+11);line(gold[4],3,y+6+t,15,y+6+t,22,y+1)
        lens(8,y-2,3,mint,t);pin(18,y-1)
    if n in [42,43]:
        for x in (3,18):
            box(S,x,23,x+10,29);box(K,x,24,x+10,27)
            for u in [x+1,x+4,x+7]:line(ice[2],u,24,u+1,27)
        box(S,5,9,26,25);box(ink,7,11,24,22)
        if n==42:
            glyph(2,y-13,'''
            ....5
            ...454
            ...443
            ..34432
            .3444332
            345443322
            112222211
            .5444332
            .5431332
            .5411132
            .54#9#32
            .54#9#32
            .54#8#32
            .54#7#32
            .54###32
            334444432
            122222221
            .4544332
            .4443332
            .5431232
            .5411132
            .54#8#32
            .54#8#32
            344444432''',bone,gold,True)
            ring(15,y+1,8,gold);lens(15,y+1,5,mint,t);biline(gold[3],3,y+10,10,y+10,15,y+7)
        else:
            for i in range(4):
                x=10-t;j=6+i*5
                box(gold[1],x,j,x+5,j+3);box(gold[3],x,j,x+5,j+1);line(gold[4],x,j,x+4,j)
                x=15+t;box(gold[1],x,j+2,x+5,j+5);box(gold[2],x,j+2,x+5,j+3);line(gold[4],x+1,j+2,x+5,j+2)
            both(bone[1],1,9,11-t,1,12-t,26,1,23)
            both(bone[3],1,8,11-t,1,11-t,24,1,22)
            both(bone[2],1,11,6,8,6,22,1,22)
            biline(white,1,8,11-t,1,11-t,24);biline(K,4,19,4,11,8,7,8,20,4,19)
            both(S,5,18,5,11,7,9,7,19);biline(mint[3],6,11,6,17)
            for j in (9,19):
                for x in [2,29]:pin(x,j)
            biline(gold[2],1,22,11-t,24);line(cut,1,15,30,15)

def atlas():
    out=[[None]*(32*48) for _ in range(64)]
    for n in range(48):
        for t in [0,1]:
            init()
            if 18<=n<=31:item(n,t)
            elif 32<=n<=43:monster(n,t)
            elif n in (13,15,44):actor(n,t)
            else:architecture(n,t)
            # Locked masonry only catches faint reflections. Never scroll
            # the seams: adjacent tiles have to remain aligned on both ticks.
            if n==0:
                line('29495b',5+2*t,2,8+2*t,2);line('28485b',21+t,18,23+t,18)
            if n in (1,3):
                for x in [10,19]:
                    line('74b9b9',x,16+4*t,x,17+4*t)
            if n==2:line(ice[2],7+t*3,23,9+t*3,23)
            if n==6:line(ice[2],18-t,3+2*t,17-t,5+2*t)
            if n==7:star(white,12+7*t,14,1)
            if n==45:
                box(gold[0],13,14,17,16);line(gold[3],13,14,17,14);star(white,14+2*t,14,1)
            if n>6:border(ink)
            assert any(any(row) for row in img)
            for j,row in enumerate(img):out[j+32*t][32*n:32*n+32]=row
    save(assets/'atlas.png',out)
    return out


# Lateral lighting. Shared construction, alternate wind, angle and gaze.
def head(wind):
    init(158,119)
    I='2a203a';Q='48304e';R='71436c';P='98618f';M='bf85ab';F='e8bedc';T='ffdce0';U='fff4df'
    C='783d50';D='b96365';E='e9937e';G='ffbb97';H='ffdbb2';J='fff0c9'
    # Nape and back curls
    poly(I,23,34,37,20,72,19,97,41,98,68,109,81,97,80,103,91,91,89,98,98,77,94,71,100,69,96,54,105,51,96,33,102,39,96,22,99,28,94,13,93,21,88,15,86,20,75,14,75,20,66,15,62,21,53,17,42)
    poly(R,24,37,74,24,95,46,95,64,105,79,94,75,101,89,87,83,95,96,73,88,64,97,67,87,55,95,35,98,43,90,26,96,28,91,16,92,25,86,18,85,22,74,17,74,23,64,17,61,24,54,19,45)
    poly(P,24,46,35,34,29,67,21,84,25,73,19,71,24,62,20,61)
    line(T,14,92,21,87,15,85,19,75,15,74,19,67);line(M,17,94,25,93,30,90)
    poly(Q,34,73,53,74,68,65,88,85,69,85,61,94,57,88,47,98,49,94,36,96,43,91,30,93)
    if wind:
        poly(Q,73,41,103,52,119,50,112,55,144,51,136,56,113,61,138,63,130,67,112,67,124,75,139,76,130,80,114,79,127,86,108,84,86,73)
        poly(P,86,49,122,53,111,59,133,63,107,63,116,67,103,66,112,76,125,79,107,76,115,82,96,76)
        line(F,98,49,116,52,132,49,150,39);line(R,98,68,119,72,137,70);line(M,109,82,128,89,151,83)
    # Neck and face shadow
    poly(C,42,75,73,67,70,94,77,101,49,112,46,98)
    poly(D,48,86,68,76,69,97,54,108,47,100)
    poly(G,48,94,61,90,50,103)
    poly(C,21,47,36,29,72,31,82,53,75,74,67,81,50,92,43,94,37,92,26,82,22,74,22,66,20,62)
    poly(E,22,46,40,30,72,34,78,60,69,77,63,82,47,92,42,93,37,91,27,82,23,74,23,63)
    poly(G,23,51,38,40,64,43,71,66,66,76,61,82,47,91,42,92,37,90,27,81,24,73)
    poly(H,23,55,35,50,32,57,45,50,41,57,52,52,61,55,65,65,58,76,54,84,45,91,41,91,37,89,27,81,24,73)
    poly(J,24,65,31,66,33,74,29,81,26,78,24,73);poly(J,36,76,48,74,49,81,43,87,37,86,34,81)
    poly(E,27,54,34,47,37,51,35,56,44,47,43,53,52,48,50,52,60,49,64,59,56,54,43,57,38,56,35,59)
    # Narrow amber eyes, copper lower rim
    for x,y,w in [(24,61,11),(44,61,19)]:
        u=x+w
        poly(E,x-1,y,x+4,y-4,u-2,y-4,u+1,y,x+6,y+5)
        poly('ffefd6',x,y+1,x+3,y-1,u-2,y-1,u-1,y+3,u-5,y+8,x+3,y+8)
        poly('c98a8a',x+1,y+1,x+4,y-1,u,y-1,u-3,y+3,x+2,y+3)
        b=x+(4 if x==24 else 7)-(1 if wind else 0);r=3 if x==24 else 5
        ell('522237',b,y+3,r,5);ell('8f3730',b,y+3,r-1,4);ell('ce5c2f',b,y+5,r-1,3)
        ell('ffb34e',b,y+6,r-1,2);box('441c35',b-1,y+1,b+1,y+4+wind);line('ffdf72',b-1,y+7,b+1,y+7)
        p(b+2,y+5,'ffedc0');box('fffaf1',b-2,y+1,b-1,y+2);p(b-3,y+2,'ffefce')
        if x==24:
            line(Q,x-2,y-3,x+1,y-1,u-3,y-1,u,y+1);line(I,x-1,y-1,x+2,y,u-2,y,u,y+1)
            line(C,x,y+8,x+4,y+9);line(R,x,y-7,x+4,y-8,u,y-7)
        else:
            poly(I,x-1,y+1,x+4,y-2,u-4,y-2,u+2,y-5,u,y-1,u+3,y-2,u-1,y+2,u-3,y+3,u-3,y,x+4,y,x-1,y+2)
            line(C,x+5,y+9,x+11,y+9,x+14,y+8);p(u-2,y+6,Q);line(D,x,y-3,x+6,y-5,u-7,y-5)
            line(R,x-1,y-8,x+6,y-10,u-4,y-10,u,y-8);line(C,x+1,y-8,x+6,y-9,u-5,y-9)
    line(E,36,69,34,74,36,75);p(35,74,C);p(36,73,white)
    for x in [26,29,53,56,59]:line('f9ab8b',x,72,x-1,74)
    line(D,36,81,40,80,45,80);line(C,38,80,42,80);line(E,39,83,42,83);line(U,40,90,43,91,47,90)
    # Side curls
    poly(I,60,38,86,42,96,59,94,71,101,76,89,76,95,85,77,82,76,89,72,94,63,97,68,90,68,80,62,86,54,85,61,81,65,74,66,59)
    poly(P,63,43,86,45,95,57,92,72,98,75,85,73,91,83,75,78,73,89,66,95,70,88,68,77,62,85,57,85,64,80,67,72,67,58)
    poly(M,66,44,83,44,92,57,88,66,94,72,82,69,85,78,76,73,72,86,71,69,67,79,69,64)
    poly(F,65,49,79,44,87,54,85,64,80,62,79,72,74,66,72,80,68,57)
    line(T,64,49,69,62,69,74,66,80);line(R,74,59,77,71,76,79);line(Q,82,63,85,71,90,76)
    poly(Q,78,82,84,84,91,92,85,91,80,88,73,96,77,89)
    # Crown with layered pointed locks
    poly(Q,17,47,12,48,17,43,14,43,20,34,21,28,27,22,30,17,43,10,55,9,52,6,61,9,68,8,79,12,89,20,95,23,99,32,104,37,101,39,108,46,102,45,108,55,102,54,105,63,112,68,100,67,92,61,91,67,83,57,80,60,73,54,75,64,63,53,59,46,58,51,48,45,42,52,36,56,40,46,31,54,26,54,24,61,19,66,17,59,14,59)
    poly(M,18,46,15,47,20,41,16,42,21,35,23,28,31,20,32,17,44,11,56,10,62,11,68,9,78,13,89,21,94,24,98,32,102,37,99,37,105,44,100,43,106,53,99,51,103,62,108,66,100,65,90,58,90,64,84,55,81,58,70,50,73,61,64,52,58,42,57,49,47,43,42,50,38,53,42,43,32,52,25,53,23,60,20,64,18,55,16,57)
    poly(F,18,43,25,30,30,24,30,22,40,15,54,12,62,13,69,11,76,14,86,21,92,29,86,26,98,39,90,36,96,44,87,42,94,54,86,50,88,59,78,48,77,53,68,44,70,53,63,46,57,36,56,45,47,39,41,49,44,39,35,46,31,49,26,50,21,57,20,46)
    poly(T,16,42,22,33,23,28,35,18,46,13,56,12,52,15,69,12,80,17,87,24,72,18,67,19,60,17,44,19,35,24,38,19,28,30,27,35)
    poly(T,20,48,28,37,27,42,37,29,35,36,40,31,33,43,26,47,25,45,21,53)
    poly(T,40,26,47,20,51,21,49,24,61,20,67,24,78,28,72,28,78,31,62,29,65,33,52,28,46,30,49,26,39,35)
    line(U,15,46,21,36,23,28,32,20,39,15,50,11,58,11);line(U,24,39,30,32,29,36);line(U,32,30,38,25,36,29);line(U,44,28,49,23,48,26);line(U,50,24,56,22)
    box(U,32,33,34,34);p(38,30,U);p(42,27,U);line(M,51,14,43,18,40,22);line(M,49,31,45,40,40,48);line(M,55,31,59,39,66,47);line(M,64,34,72,43,81,48)
    line(Q,21,31,19,24,23,17,33,14);line(T,22,30,21,23,25,17,34,15)
    line(P,47,10,51,5,59,3,67,5,70,9);line(T,49,10,54,5,61,4,67,6,71,10)
    line(R,90,24,102,28,109,34,114,35);line(M,91,24,101,26,110,32,116,33)
    if wind:
        poly(M,90,34,110,43,123,42,137,35,127,43,116,47,105,46,115,53,100,49)
        line(F,89,32,107,40,120,40,130,37);line(T,81,16,99,20,114,18,128,12)
    # Caliper clip with enamelled scale
    for i,c in enumerate([Q,Q,'24666a','53baab','adffe2',Q]):line(c,74,46+i,94,39+i)
    for i in range(4):line('19606a',82+i*3,44-i,82+i*3,45-i)
    p(94,43,white)
    for r,c in [(12,I),(11,'a35c2e'),(10,'ffbb42')]:poly(c,75,33-r,78,30,75+r,33,78,36,75,33+r,72,36,75-r,33,72,30)
    poly('ffe673',65,33,73,31,75,23,75,33);poly('ffe673',75,33,85,33,77,35,75,43);star('fffad9',75,33,4)
    return img

def paste(source,dx,dy,angle=0,pivot=(0,0)):
    ca,sa=cos(angle),sin(angle);u,v=pivot
    for j,row in enumerate(img):
        for i in range(W):
            x=round(u+(i-dx-u)*ca+(j-dy-v)*sa);y=round(v-(i-dx-u)*sa+(j-dy-v)*ca)
            if 0<=y<len(source) and 0<=x<len(source[0]) and source[y][x]:row[i]=source[y][x]

def upper(wind):
    face=head(wind)
    init(170 if wind else 120,200 if wind else 144)
    a,b,c,d,e='090f20 102034 19324a 305568 548290'.split()
    # Standing collar and belted tunic
    poly(a,23,102,29,97,30,84,59,79,79,79,85,99,100,107,122,134,121,169,107,157,99,178,117,199,21,199,30,162,14,136,5,151,1,123,12,111)
    poly(c,17,109,33,102,30,89,79,81,81,95,67,114,55,135,47,177,31,177,32,162,23,150,15,124,5,132)
    poly(b,23,113,40,109,50,122,44,155,36,161,41,163,30,167,37,157,28,147,27,134)
    poly(b,51,131,82,101,102,111,110,152,95,149,89,171,50,175)
    poly(d,26,106,30,102,37,101,33,110,19,116,15,126,9,124,15,113)
    line(e,4,126,16,111,32,103,30,85,44,83);line(bone[2],5,124,16,110,29,104)
    line(a,30,94,39,105,50,110,79,87);line(d,32,92,40,103,50,108,80,84)
    poly(a,38,100,48,107,75,94,61,113,45,117,39,110)
    poly(d,42,104,49,109,67,99,59,109,48,115);line(gold[2],40,103,48,112,71,96)
    line(gold[1],48,115,44,153,41,173);line(d,50,115,46,154,43,174)
    for i in range(4):
        x=49-i*2;y=119+i*13;box(a,x,y,x+11,y+5);box(c,x,y,x+10,y+3);pin(x+2,y+2);pin(x+9,y+2)
    for y in [169,181]:line(gold[1],31,y,51,y+3,94,y-2)
    box(gold[2],36,172,52,183);box(a,38,174,50,181);line(gold[4],37,172,52,172);line(gold[3],36,177,44,177)
    # Right shoulder cape, narrow piping
    i,j,k,l,m='21354a 678287 aab6ae f0e5cd fff7df'.split()
    if wind:
        poly(i,70,109,105,107,130,120,153,120,169,114,165,150,146,147,125,155,92,136)
        poly(k,73,107,107,109,129,121,152,123,169,116,166,143,138,142,100,131)
        poly(l,76,105,103,106,132,118,153,119,169,113,165,128,137,134,110,123)
        line(cut,108,125,132,136,152,133,169,126)
    poly(i,51,114,75,94,86,97,101,106,113,123,129,139,112,138,89,133,72,126,58,121)
    poly(j,53,114,76,96,85,98,101,108,112,124,125,137,108,135,77,126,59,120)
    poly(k,53,113,78,95,88,99,101,108,112,125,123,135,98,130,77,120,89,128,67,121)
    poly(l,54,113,75,94,87,98,103,108,109,121,100,115,112,128,85,119,73,112,78,118,65,116)
    poly(m,57,111,75,95,88,99,97,105,79,102,69,107,68,111)
    line(cut,55,116,71,121,86,127,106,132,126,136);line(m,75,96,91,101,102,109)
    line(j,62,112,76,105,92,107);line(m,68,111,79,108,88,108)
    diamond(58,114,7,gold);diamond(58,114,4,mint);star(white,57,113,1)
    for u in range(8):
        x=60+u*3;y=119+round(8*sin(u*.35));p(x,y,ink);p(x,y-1,gold[3]);p(x+1,y,gold[1])
    if wind:
        poly(ink,111,139,125,155,141,169,165,172,166,199,78,199,83,158,93,137)
        poly(c,109,139,126,164,151,175,114,174,99,167,88,181,100,154,91,160,95,143)
        line(d,111,140,126,160,140,167);line(e,108,139,121,152)
        line(gold[2],102,140,94,155,88,175);line(b,101,140,93,155,87,175)
    else:
        # Gloved fingertips clasping the collar
        poly(a,2,143,11,131,20,123,26,114,29,110,33,112,30,118,39,112,43,114,41,118,45,118,45,122,42,124,44,126,40,133,31,141,30,143)
        poly(k,5,143,12,132,21,123,28,113,31,112,27,121,39,113,42,114,38,119,44,119,38,125,43,125,39,132,29,141,26,143)
        poly(l,11,134,22,122,29,112,30,113,26,122,39,113,40,114,31,123,41,120,33,127,40,125,36,131,27,136,22,141)
        line(m,12,132,22,122,28,113);line(j,24,124,27,121,30,120);line(j,29,125,37,119);line(j,33,128,39,124)
        poly(b,0,143,11,130,27,143);line(gold[2],7,135,12,132,24,143);pin(11,138)
    paste(face,0,0,-.123 if wind else 0,(52,86))
    border(a)
    return img


# Cover painted at double sprite pitch. Waterline is fixed at row 120.
def cover():
    figure=upper(True)
    init(320,200)
    rng=random.Random(8217);ri=rng.randint
    # Strata of windlit clouds
    sky=['508897','8ec3c0','d6e0c5','fff1cc','ffdcaa']
    for y in range(120):
        t=min(3.99,y/32);a=int(t)
        box(mix(sky[a],sky[a+1],round((t-a)*8)/8),0,y,319,y)
    for _ in range(92):
        x,y=ri(-20,345),ri(4,90);w=ri(10,50);h=ri(2,10)
        color=mix(img[y][x%320],'fff5d3',ri(2,6)/10)
        poly(color,x-w,y,x-w//3,y-h//3,x+w//4,y-h,x+w//3,y-h//2,x+w,y-2,x+w//4,y)
        line(color,x-7,y+2,x+ri(2,26),y+2)
    for _ in range(36):
        x,y=ri(0,320),ri(3,99);line('fff3d1',x,y,x+ri(1,16),y-1)
    # Repeating pointed windows are half-offset in reflection
    def lancet(x,y,w,h,A,B):
        poly(A,x-w,y+h,x-w,y+w+1,x,y,x+w,y+w+1,x+w,y+h)
        if w>=2:
            line(B,x-w+1,y+h,x-w+1,y+w+2,x,y+2);line(B,x,y+3,x,y+h);line(B,x-w,y+h-2,x+w,y+h-2)
    def roof(x,y,w,h,D,B,C):
        poly(D,x-w,y,x,y-h,x+w,y);poly(B,x,y-h,x+w,y,x,y)
        line(C,x,y-h,x+w,y);line(D,x,y-h-4,x,y-h)
        if w>4:
            line(C,x+1,y-h+5,x+1,y-1);line(D,x-2,y-h,x+2,y-h)
            for j in range(y-5,y-h+2,-6):
                z=round(w*(1-(y-j)/h));line(D,x-z,j,x+z,j)
    def tower(x,y,w,h,pal):
        D,S,B,C=pal
        box(S,x-w,y,x+w,119);box(B,x+1,y,x+w,119)
        roof(x,y,w,h,D,B,C)
        for j in range(y,120,18):
            box(D,x-w-1,j,x+w+1,j+2);line(C,x-w,j,x+w+1,j)
            for i in [x-w,x,x+w]:
                box(D,i,j+3,i+1,j+17);line(C,i+1,j+3,i+1,j+17)
            if w>=5:
                for dx in [-w//2,(w+1)//2]:lancet(x+dx,j+4,(w-2)//2,12,D,S)
            else:lancet(x,j+3,1,12,D,B)
    far='769b9b 94b2a8 c2cdb6 fbe9c5'.split()
    mid='395e6c 507986 87a6a3 e6dcbc'.split()
    near='183248 264a5d 527582 c6c7aa'.split()
    for x in range(-5,325,8):tower(x,ri(78,111),ri(3,7),ri(12,30),far)
    for x,y,w,h in [(13,48,8,32),(23,69,5,21),(75,67,6,22),(93,73,4,22),(118,51,8,30),(127,62,5,23),(137,74,4,12),(154,74,6,24),(177,63,6,30),(190,79,6,23),(215,65,8,18),(307,31,6,22)]:tower(x,y,w,h,far)
    for x in [35,98,150,205,261]:
        for i in [0,1]:
            y=38+i*3
            for n in range(66):
                j=y+int(23*sin(pi*n/65));p(x+n,j,far[0]);
                if not i and n%8==0:line(far[0],x+n,j,x+n,j+6)
    for x,y,w,h in [(8,36,10,30),(44,62,8,28),(74,82,9,27),(104,60,7,28),(99,80,7,22),(138,73,7,35),(148,87,5,27),(164,52,8,36),(173,77,6,33),(206,89,4,16),(277,42,9,22),(290,53,6,21),(314,64,10,30)]:tower(x,y,w,h,mid)
    # Nave, buttresses and skyway
    for x in [17,75,125,177,276]:
        for k in [x,x+20]:
            poly(mid[0],k-8,116,k-8,92,k,83,k+8,92,k+8,118,k+6,118,k+6,94,k,86,k-6,94,k-6,116)
            for i in range(6):line(mid[1],k-8+i*3,81,k-8+i*3,85+abs(3-i)*2)
        box(mid[0],x-11,80,x+31,83);line(mid[3],x-11,80,x+31,80)
    for x,y,w,h in [(8,48,15,37),(37,87,8,29),(65,102,6,25),(95,82,7,28),(123,65,9,37),(133,93,6,30),(155,93,6,24),(201,91,5,27),(311,73,9,28)]:tower(x,y,w,h,near)
    for x in range(1,320,12):
        y=ri(98,114);box(near[1],x,y,x+12,119);roof(x+6,y,6,ri(6,14),near[0],near[2],near[3])
        for i in [2,6,10]:lancet(x+i,y+2,1,6,near[0],near[1])
    for x in range(0,320,3):line(sea[0],x,114,x,118)
    box(near[0],0,117,319,119);line(near[2],0,114,319,114)
    # Mirrored city, darkening as the water deepens
    for y in range(120,200):
        k=y-120;off=4+(ri(-2,4) if k%5==1 else 0)
        for x in range(320):
            a=img[119-k][(x+off)%320];b=mix(mix(a,sea[3],.45),sea[0],.25+.62*k/80)
            img[y][x]=b
    for _ in range(200):
        x=ri(0,319);y=ri(121,199);w=ri(1,16)
        line(mix(img[y][x],rng.choice([mint[3],ice[4],ink]),ri(1,4)/10),x,y,x+w,y)
    for x in (17,53,107,131,149,183,210,303):
        y=ri(135,165)
        for j in range(8):
            u=x+ri(-3,3);v=y+ri(-8,26)
            if j==1:
                ell(mint[2],u,v,2);ell(sea[1],u,v,1);p(u-1,v-1,mint[4])
            else:p(u,v,mint[3])
    # Deep framing truss at the edge, two taut stays
    for x in [3,23,77]:
        line(ink,x,0,x+81,119);line(near[1],x+1,0,x+82,119)
    for x in [14,52]:
        line(sea[0],x,-1,x,119);box(ink,x-1,31,x+1,50);box(near[1],x-2,38,x+2,42)
    poly(ink,0,0,139,0,84,6,60,16,40,34,20,70,12,118,0,119)
    line(near[1],9,118,16,73,39,30,59,14,97,1)
    for j in range(6):line(near[0],0,14+j*14,45-7*j,14+j*14)
    # Preserve the dark quiet area behind the game's type
    for y in range(200):
        for x in range(320):
            k=min(1,max(0,(x-71+9*sin(y*.031))/123));f=k*k*(3-2*k)
            v=.93-.92*f
            if y>166:v=min(.94,v+(y-166)*.014)
            img[y][x]=mix(img[y][x],sea[0],round(v*55)/55)
    for x,y in [(180,40),(193,52),(201,38),(185,44),(149,26),(175,46)]:
        line(near[0],x-3,y-1,x,y,x+3,y-2)
    # Wisps against the deep arch
    for x,y in [(22,164),(81,25),(111,44),(120,140),(63,181),(30,32),(16,21),(102,166),(97,18),(138,28),(147,58),(46,151)]:
        line(near[2],x,y,x+ri(0,2),y-1)
    paste(figure,188,7)
    # Bright edge on the windward side, reflected water under the sleeve.
    line('75b5b0',216,156,220,166,219,174)
    line('497f88',221,166,220,174,223,181)
    line('3c6876',221,190,224,197,224,199)
    line('416c76',291,151,285,163,284,170)
    line('72999a',299,151,308,163,317,168)
    line('486d7a',274,191,266,196,258,199)
    line('638c92',276,190,268,194,260,197)
    # White glove and foreshortened sleeve
    a,b,c,d,e='090f20 102034 19324a 305568 548290'.split()
    poly(a,230,128,221,138,208,143,187,117,173,126,185,157,196,173,205,178,217,176,229,166,237,147)
    poly(c,226,134,212,148,208,146,191,124,177,128,193,162,203,172,213,172,222,164,229,148)
    poly(b,224,141,212,154,208,149,210,158,203,151,190,143,195,158,204,169,212,171,221,162)
    poly(d,187,122,202,139,206,149,199,142,191,140,186,136)
    line(e,190,122,206,141);line(d,227,133,218,145,214,149);line(a,215,155,207,166,209,159,204,157)
    poly(a,171,125,188,113,199,128,180,142)
    poly(d,173,125,188,116,196,128,181,139);poly(b,179,124,188,118,194,126,182,136)
    line(gold[2],181,137,196,126);line(gold[4],191,124,195,126);pin(187,128)
    line('539593',180,143,189,160,198,172,205,177)
    line('386578',191,162,200,172,209,175,215,174)
    # Hand, back of palm
    i,j,k,l,m='26374b 678287 aab6ae f0e5cd fff7df'.split()
    poly(i,155,119,159,114,171,109,179,110,188,119,188,124,177,131,166,128)
    poly(l,156,119,160,114,171,110,179,111,187,119,186,124,177,130,166,126)
    poly(k,167,121,187,119,186,124,177,130,167,126)
    line(m,157,118,162,114,172,110,179,111,186,118)
    # Plumb bob and ruler
    line(ink,97,124,97,158);line(gold[2],96,124,96,158)
    box(gold[1],95,155,98,158);poly(ink,92,162,96,156,100,162,96,171)
    poly(gold[1],93,162,96,157,99,162,96,169);poly(gold[3],93,162,96,157,96,168)
    line(gold[4],93,162,96,157);p(96,169,white)
    box(ink,92,119,292,126);box(gold[1],93,120,291,125);box(gold[2],93,120,291,124);line(gold[3],93,121,291,121)
    for n in range(66):
        x=95+3*n;line(gold[0],x,124-(2 if n%5==0 else n%2),x,124)
    for x in [95,285]:pin(x,123)
    line(cut,0,120,294,120)
    # Articulated fingers gripping from behind
    for x,y,w in [(174,114,5),(168,112,5),(162,113,5),(157,115,4)]:
        poly(i,x-2,121,x+1,y+2,x+w+2,y-1,x+w+1,y+6,x+w-2,124,x-1,124)
        poly(l,x-1,121,x+2,y+2,x+w+2,y,x+w,y+5,x+w-2,123,x,123)
        poly(k,x,123,x+w-1,119,x+w-2,123);line(m,x-1,121,x+2,y+2,x+w+2,y)
    line(j,173,127,180,127,187,122);line(m,174,127,179,127,186,122)
    # Wet glints and the last notch
    line(gold[4],97,121,119,121);line(gold[4],256,121,263,121)
    p(99,123,white);line('fff3c3',281,123,282,123)
    line('ca7042',96,132,96,137);line('fbe5a8',96,139,96,145)
    line('ffefb5',95,158,93,162);p(95,163,white)
    # Accents of spray
    for x,y in [(135,153),(107,177),(150,138),(178,173),(120,185),(162,189),(136,182),(171,156),(41,132),(65,140),(86,157),(184,182),(179,187),(156,153)]:
        p(x,y,ice[3]);p(x+1,y-1,ice[2])
    assert all(all(row) for row in img)
    save(assets/'cover.png',img,2)
if __name__=='__main__':
    atlas()
    save(assets/'portrait.png',upper(False))
    cover()
