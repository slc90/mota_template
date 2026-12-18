"""Integer pixel primitives. Coordinates are inclusive; None is clear."""
from pathlib import Path
from math import sqrt, sin, cos, pi
from struct import pack
from zlib import compress, crc32

OUT = Path(__file__).resolve().parents[1] / 'assets'
K, I, V, D, S, B, W = '16132b 302443 484061 596589 7b93ae b8d9dc fff5cd'.split()
G, Y, C, H, R, F, A = 'ffbe54 ffe882 c07744 844048 c0344c ff594e ff9780'.split()
T, M, N, L, P, Q = '276373 46b39f 92ffda 8257aa c48ad6 ffcef3'.split()


def mix(a,b,t):
    return ''.join('%02x'%round(i*(1-t)+j*t) for i,j in zip(bytes.fromhex(a),bytes.fromhex(b)))


def start(w,h,c=None):
    global grid
    grid=[[c]*w for _ in range(h)]
    offset()
    return grid


def offset(x=0,y=0):
    global ox,oy
    ox,oy=x,y


def rect(c,x,y,u,v):
    x,u=max(0,x+ox),min(len(grid[0]),u+1+ox)
    if x<u:
        for j in range(max(0,y+oy),min(len(grid),v+1+oy)):
            grid[j][x:u]=[c]*(u-x)


def oval(c,x,y,w,h=None):
    if h is None: h=w
    for j in range(-h,h+1):
        r=int((w+.45)*sqrt(1-(j/(h+.35))**2))
        rect(c,x-r,y+j,x+r,y+j)


def line(c,*points,n=1):
    for x,y,u,v in zip(points[::2],points[1::2],points[2::2],points[3::2]):
        d=max(abs(u-x),abs(v-y),1)
        for z in range(d+1):
            a,b=round(x+(u-x)*z/d)-n//2,round(y+(v-y)*z/d)-n//2
            rect(c,a,b,a+n-1,b+n-1)


def poly(c,*points):
    xy=list(zip(points[::2],points[1::2]))
    edges=list(zip(xy,xy[1:]+xy[:1]))
    for j in range(min(points[1::2]),max(points[1::2])+1):
        xs=sorted(round(x+(u-x)*(j-y)/(v-y)) for (x,y),(u,v) in edges if min(y,v)<=j<max(y,v))
        for x,u in zip(xs[::2],xs[1::2]): rect(c,x,j,u,j)
    line(c,*points,*points[:2])


def star(c,x,y,r):
    for i in range(-r,r+1):
        a=round((1-abs(i)/r)**3*r)
        rect(c,x-a,y+i,x+a,y+i)


def edge(c=K):
    old=[row[:] for row in grid]
    for y,row in enumerate(old):
        for x,p in enumerate(row):
            if p is None and ((x and row[x-1]) or (y and old[y-1][x]) or
                              (x+1<len(row) and row[x+1]) or (y+1<len(old) and old[y+1][x])):
                grid[y][x]=c


def paste(pic,x,y,s=1):
    for j,row in enumerate(pic):
        for i,p in enumerate(row):
            if p: rect(p,x+i*s,y+j*s,x+i*s+s-1,y+j*s+s-1)


def save(name):
    def chunk(tag,buf):
        return pack('>I',len(buf))+tag+buf+pack('>I',crc32(tag+buf))
    header=pack('>IIBBBBB',len(grid[0]),len(grid),8,6,0,0,0)
    buf=b''.join(b'\0'+b''.join(bytes.fromhex(p+'ff') if p else bytes(4) for p in row) for row in grid)
    (OUT/name).write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',header)+chunk(b'IDAT',compress(buf,9))+chunk(b'IEND',b''))
