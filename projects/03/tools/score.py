"""Offline audio renderer. python tools/score.py [a b c d fx]; requires NumPy."""
from pathlib import Path
import sys, wave
ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT.parents[1] / '.work/sound'))
import numpy as np
from numpy import sin, exp, pi, sqrt

OUT = ROOT/'assets/audio'
SR = 22050
W = 2*pi

def time(seconds):
    return np.arange(round(SR*seconds))/SR

def env(t, rise, fall):
    return np.minimum(1,t/rise)*np.minimum(1,(t[-1]-t)/fall)**2

def hz(p):
    return 440*2**((p-69)/12)

def midi(s):
    return 12*(int(s[-1])+1) + [0,2,4,5,7,9,11]['CDEFGAB'.index(s[0])] + s.count('#') - s.count('b')

def write(tag, y, level):
    if y.ndim==1:
        y = y[:,None]
    if level<0:
        y -= y.mean(axis=0)
        y *= 10**(level/20)/sqrt(np.mean(y*y))
        y = .8*np.tanh(y/.8)
    else:
        y *= level/np.max(abs(y))
    pcm = np.rint(32767*y).astype('<i2')
    with wave.open(str(OUT/f'{tag}.wav'),'wb') as f:
        f.setparams((y.shape[1],2,SR,0,'NONE','PCM'))
        f.writeframes(pcm.tobytes())
    print(f'{tag:8} {len(y)/SR:6.3f}s  {20*np.log10(sqrt(np.mean(y*y))):5.1f} dBFS rms  {20*np.log10(abs(y).max()):5.1f} dBFS peak',flush=True)

class Studio:
    def __init__(self,seconds,seed):
        self.rng = np.random.default_rng(seed)
        self.mix = np.zeros((round(seconds*SR),2))
        self.send = np.zeros(len(self.mix))

    def put(self,at,y,gain,pan=0,send=0):
        n=len(self.mix)
        k=round(at*SR)%n
        g=gain*sqrt(np.array([1-pan,1+pan]))
        while len(y):
            m=min(n-k,len(y))
            self.mix[k:k+m] += y[:m,None]*g
            if send: self.send[k:k+m] += send*gain*y[:m]
            y=y[m:]
            k=0

    def finish(self,tag,level,delay,rt):
        # Linear convolution folded once at the musical boundary; taps also wrap.
        n=len(self.mix)
        t=time(rt)
        size=1<<(n+len(t)).bit_length()
        src=np.fft.rfft(self.send,size)
        for ch in range(2):
            ir=self.rng.normal(size=len(t))*exp(-6.9*t/rt)*np.minimum(t/.095,1)
            ir=np.convolve(ir,[.25,.5,.25],mode='same')
            ir/=sqrt(np.sum(ir*ir))
            wet=np.fft.irfft(src*np.fft.rfft(ir,size),size)
            wet[:len(t)] += wet[n:n+len(t)]
            self.mix[:,ch] += .21*np.roll(wet[:n],round(SR*(.02+.005*ch)))
            for i in range(1,4):
                self.mix[:,ch] += (.22**i)*np.roll(self.send,round(SR*delay*i*(1+.5*ch)))
        write(tag,self.mix,level)

def glide(start,end,duration,slope=22,decay=5,edge=.08):
    t=time(duration)
    p=W*(end*t + (start-end)*(1-exp(-slope*t))/slope)
    return (sin(p)+edge*sin(2*p))*exp(-decay*t/duration)*env(t,.0018,.025)

def noise(rng,seconds,width,rate=5):
    t=time(seconds)
    raw=rng.normal(size=len(t))
    f=np.hanning(width+2)[1:-1]
    a=np.convolve(raw,f/sqrt(np.sum(f*f)),mode='same')
    return a*exp(-rate*t/seconds)*env(t,.002,.018)

def tone(inst,pitch,gate,vel=1):
    f=hz(pitch)
    rise,release = {'low':(.007,.105),'pad':(.25,.48),'mallet':(.003,.32),
                    'reed':(.047,.105),'air':(.029,.115),'wire':(.004,.21),'key':(.009,.38),
                    'pulse':(.013,.069),'halo':(.006,.52)}[inst]
    t=time(gate+release)
    p=W*f*t
    if inst=='low':
        p+=.35*(1-exp(-40*t))
        s=(sin(p)+(.32+.25*exp(-14*t))*sin(2*p)+.16*sin(3*p))*exp(-1.3*t)
    elif inst=='pad':
        q=p+.09*sin(29*t)
        s=(sin(q*.997)+sin(p*1.003)+.38*sin(2*p)+.2*sin(3.004*q))*.54
        s*=.87-.13*np.cos(5*t)
    elif inst=='mallet':
        s=(sin(p)+.22*sin(3.94*p)*exp(-23*t)+.09*sin(6.14*p)*exp(-63*t))*exp(-6*t)
    elif inst=='air':
        q=p+.15*sin(31*t)*np.minimum(1,t/.28)+.26*exp(-38*t)
        s=(sin(q)+.16*sin(2*q)+.095*sin(3*q)+.044*sin(5*q))*(.9+.07*sin(25*t)+.1*exp(-11*t))
    elif inst=='reed':
        q=p+.105*sin(33*t)*np.minimum(1,t/.34)+.14*exp(-41*t)
        s=(sin(q)+.29*sin(2*q)+.197*sin(3*q)+.07*sin(4*q)+.043*sin(5*q))
        s*=.87+.08*sin(11*t)-.1*exp(-17*t)
    elif inst=='wire':
        q=p+.52*exp(-29*t)*sin(2*p)
        s=(sin(q)+.43*sin(2.002*p)*exp(-7*t)+.18*sin(4.01*p)*exp(-14*t))*exp(-4.5*t)
    elif inst=='key':
        s=(.65*sin(p)+.35*sin(1.002*p)+.26*sin(2.001*p)*exp(-2*t)+.16*sin(3.004*p)*exp(-7*t)+.083*sin(5.01*p)*exp(-10*t))*exp(-2.15*t)
    elif inst=='pulse':
        q=p+.11*sin(32*t)
        s=(sin(q)+.23*sin(3*q)+.1*sin(5*q)+.22*sin(2*p)*exp(-6*t))*exp(-.55*t)
    elif inst=='halo':
        s=(sin(p+.53*vel*sin(2.01*p)*exp(-12*t))+.17*sin(p*2.007))*exp(-3.4*t)
    return s*env(t,rise,release)*vel

def effects():
    rng=np.random.default_rng(67896)
    def perform(tag,peak,*events):
        out=np.zeros(max(round(SR*at)+len(sample) for at,sample,g in events))
        for at,sample,g in events:
            j=round(SR*at)
            out[j:j+len(sample)] += sample*g
        write(tag,out,peak)
    def n(at,d,w,g,rate=5):
        return at,noise(rng,d,w,rate),g
    def g(at,start,end,d,level,*params):
        return at,glide(start,end,d,*params),level
    def m(at,voice,note,d,gain=1):
        return at,tone(voice,midi(note),d),gain
    perform('step',.20,n(0,.045,11,.22),g(0,218,102,.071,.76,69,4),
            n(.021,.06,27,.16),g(.023,390,194,.043,.19,44,4))
    perform('hit',.66,n(0,.057,3,.32),g(.002,1110,108,.079,.55,71,3,.33),
            g(.011,303,59,.228,1.25,43,4,.26),n(.018,.2,20,.41),
            g(.034,612,238,.118,.22,30,4),n(.049,.115,6,.16))
    perform('door',.50,g(.002,807,531,.067,.32),n(.005,.103,7,.27),
            g(.061,420,318,.072,.28),n(.064,.24,44,.4,2),
            g(.08,164,80,.284,.48,10,2,.35),n(.241,.122,9,.31),
            g(.243,184,61,.188,.84,30,4),g(.258,382,271,.168,.15))
    perform('pick',.43,m(0,'mallet','D5',.085),m(.055,'mallet','A5',.075,.76),
            m(.069,'halo','A5',.068,.21),n(0,.03,3,.105))
    perform('switch',.43,g(0,673,305,.074,.65),n(.008,.056,4,.27),
            g(.067,256,130,.114,.91),m(.074,'wire','D5',.09,.79))
    perform('equip',.49,n(0,.064,3,.18),m(.005,'wire','D4',.22),
            m(.035,'wire','A4',.21),m(.105,'halo','E5',.18,.79),
            g(.107,226,111,.143,.75),n(.099,.04,5,.23))
    perform('travel',.42,n(0,.54,18,.16,3),m(0,'key','A3',.21,.82),
            m(.065,'wire','D4',.24),m(.142,'wire','F4',.22,.93),
            m(.213,'wire','A4',.18,.81),m(.285,'air','D5',.24,.55),
            m(.35,'halo','E5',.21,.36))
    perform('choice',.35,m(0,'mallet','A4',.04),m(.066,'mallet','Bb4',.062,.85),
            m(.16,'wire','E4',.096,.59))
    perform('ok',.34,g(.002,534,672,.06,.39),m(.02,'mallet','A4',.051),
            m(.081,'mallet','D5',.06,.79))
    perform('error',.34,g(0,286,218,.096,.88,22,2,.34),
            g(.095,218,141,.153,.91,20,3,.28),n(.083,.054,10,.14))
    perform('win',.56,m(0,'wire','D4',.3),m(.124,'wire','A4',.4),
            m(.256,'wire','Bb4',.28),m(.384,'key','E4',.32),
            m(.515,'halo','A4',.21,.64),m(.66,'air','D5',.49,.79),
            m(.66,'key','D3',.84,.93),m(.69,'key','A3',.84,.76),
            m(.74,'key','F4',.79,.68),m(.803,'halo','D5',.62,.63))

# Bass | four inner voices | solo events in eighths. Lowercase = octave 4,
# caps = octave 5. A final decimal digit changes duration, dash = breath.
SCORES={
'a':(60,8,-21.1,'''
D2 A2 D3 F3 A3 | d2 a2 bb e2 -
Bb2 F3 A3 D4 F4 | f3 e d2 -2
G2 D3 G3 Bb3 D4 | - d g2 a bb2 a
A2 E3 A3 C#4 E4 | e4 -4
F2 C3 F3 A3 E4 | d2 a bb2 e f2
C3 G3 C4 D4 E4 | g3 e c2 - g
G2 D3 G3 Bb3 F4 | a2 - g f2 d2
A2 E3 A3 D4 E4 | e3 -5
Bb2 F3 Bb3 D4 A4 | - a D2 C2 a2
G2 D3 G3 Bb3 F4 | bb3 a g2 f e
A2 E3 A3 C#4 G4 | e2 - a c#2 e2
D2 A2 D3 E3 A3 | d4 -4
'''),
'b':(84,6,-20.5,'''
D2 A2 F3 A3 E4 | - d a bb e2
C3 G3 C4 E4 G4 | g2 e c2 -
Bb2 F3 A3 D4 F4 | - f a D2 C
A2 E3 A3 C#4 E4 | a3 -3
G2 D3 Bb3 D4 F4 | - d g bb2 a
D2 A2 F3 A3 D4 | f2 e d2 -
E2 Bb2 E3 G3 D4 | g2 f e2 d
A2 E3 G3 A3 C#4 | c#2 e -3
F2 C3 A3 C4 E4 | C3 a2 g
C3 G3 C4 E4 G4 | e2 g C2 -
G2 D3 Bb3 D4 F4 | bb2 a g d f
D2 A2 F3 A3 D4 | a3 -3
Bb2 F3 A3 D4 F4 | D2 C a2 f
C3 G3 Bb3 E4 G4 | g e c - e g
A2 E3 A3 C#4 E4 | a2 g e2 c#
D2 A2 D3 F3 A3 | d3 -3
G2 D3 Bb3 D4 F4 | d2 a bb2 e
Bb2 F3 A3 D4 F4 | f2 a D2 -
A2 E3 A3 C#4 E4 | C#2 a e2 c#
D2 A2 D3 A3 E4 | d3 -3
'''),
'c':(96,8,-19.6,'''
D2 A2 D3 F3 A3 | d2 a bb2 e -2
Eb2 Bb2 Eb3 G3 D4 | g2 f eb3 d2
Bb2 F3 Bb3 D4 F4 | f a D2 C2 a2
A2 E3 A3 C#4 E4 | e3 c#2 -3
D2 A2 D3 F3 C4 | d a2 bb e2 f2
C3 G3 C4 E4 Bb4 | g2 - C2 bb g2
G2 D3 G3 Bb3 D4 | d2 g a2 bb D2
A2 E3 A3 C#4 G4 | C#2 a e2 -3
Bb2 F3 A3 D4 F4 | D3 C2 a f2
C3 G3 Bb3 E4 G4 | g2 C E2 D C2
F2 C3 A3 C4 E4 | a2 g f2 a C2
D2 A2 D3 F3 A3 | D4 -4
G2 D3 G3 Bb3 F4 | D2 bb g3 d2
Eb2 Bb2 Eb3 G3 D4 | eb2 g bb2 D C2
E2 Bb2 E3 G3 D4 | bb3 g2 e d2
A2 E3 G3 A3 C#4 | c#2 e a2 -3
D2 A2 D3 F3 A3 | d2 a bb2 e f2
Bb2 F3 A3 D4 F4 | D2 C a2 f d2
G2 D3 G3 Bb3 F4 | g2 a bb2 a g2
A2 E3 A3 C#4 E4 | e3 c#2 -3
'''),
'd':(68,8,-21.4,'''
D2 A2 D3 F3 A3 | d - a2 -4
Bb2 F3 A3 D4 F4 | -2 bb2 e2 -2
F2 C3 F3 A3 E4 | f2 a - g2 e2
C3 G3 C4 D4 E4 | d3 -5
G2 D3 G3 Bb3 F4 | - d g2 a3 -
Bb2 F3 A3 D4 F4 | bb2 a f2 e d2
A2 E3 A3 C#4 E4 | e3 a2 c# -2
D2 A2 D3 F3 A3 | d4 -4
F2 C3 F3 A3 E4 | a2 C2 D2 a2
Bb2 F3 A3 D4 F4 | bb3 f d2 -2
A2 E3 A3 D4 E4 | d2 a2 bb e3
D2 A2 D3 F3 A3 | d4 -4
''')}


def render(tag):
    bpm,meter,db,score=SCORES[tag]
    bars=score.strip().splitlines()
    tick=30/bpm
    st=Studio(len(bars)*meter*tick,987+bpm)
    rng=st.rng
    a,b,c,d=(tag==k for k in 'abcd')
    for bar,row in enumerate(bars):
        h,solo=row.split('|')
        bass,*chord=map(midi,h.split())
        quiet=bar%4==3
        last=bar==len(bars)-1
        mid=8<=bar<16
        def put(t,y,g,p=0,r=.2):
            st.put((bar*meter+t)*tick+rng.normal(0,.005),y,g,p,r)
        def play(t,i,p,dur,g,pan=0,r=.5):
            put(t,tone(i,p,dur*tick,rng.uniform(.944,1.048)),g,pan,r)
        # Counterweights in the low register, including anacrusis into the next bar.
        if c:
            for j,nt,dur,g in [(0,bass,2.74,.64),(3,bass+12,1.65,.39),(6,bass,1.68,.5)]:
                if quiet and j>0:continue
                play(j,'low',nt,dur,g,0,.05)
                put(j,glide(165,58,.25,32,4),.51 if j==0 else .32,0,.06)
                put(j,noise(rng,.089,10),.072,-.18,.18)
            for j in (1,2,4,5,7):
                if quiet and j>=5:continue
                put(j,noise(rng,.13,4),.043 if j!=5 else .084,.39,.24)
            if quiet:
                put(4,glide(284,111,.29),.24,.19,.22)
        else:
            play(0,'low',bass,2.1 if b else 3.64,.49,0,.07)
            if not last and (not quiet or a):
                play(3 if b else 4,'low',chord[0],1.85 if b else 2.66,.31,.02,.11)
            if b and not quiet:
                for j in (0,3):
                    put(j,noise(rng,.155,15),.089,.31,.3)
                    put(j,glide(425,175,.086,50,4),.13,-.34,.2)
            if d and bar in (0,1,3,7):
                play(1.5,'mallet',bass+12,.54,.26,-.08,.19)
        # Voicing opens in the middle, then thins at the end of each phrase.
        if not (d and bar<2):
            for k in (1,2,3):
                if k==3 and (quiet or not mid):continue
                play(.05*k,'pad',chord[k],meter-(2.35 if quiet else .91),
                     (.099 if b else .127 if c else .116),(-.42,.47,-.27)[k-1],.62)
        if b:
            pattern=[0,1,2,1,3,2] if bar%2==0 else [0,2,1,3,2,1]
        elif c:
            pattern=[0,1,2,3,1,2,0,2] if not mid else [1,2,3,0,1,3,2,3]
        elif d:
            pattern=[0,None,1,None,2,3,None,2]
        else:
            pattern=[0,None,2,1,None,3,2,None] if bar%2==0 else [0,1,None,3,2,None,1,2]
        for j,k in enumerate(pattern):
            if k is None or (quiet and j>meter-4) or (last and j>=3):continue
            if d and bar<2 and j>1:continue
            attack=j in (0,3,6) if c or b else j%2==0
            g=(.29 if attack else .185)*(.83 if a else 1)
            play(j,'wire' if not d else 'key',chord[k],1.27 if b or c else 1.8,g,
                 -.39 if k in (0,2) else .37,.57)
            if b and j in (1,4):
                play(j+.042,'mallet',chord[k]+12,.9,.108,.44,.68)
            if c and attack and not quiet:
                play(j,'reed',chord[1],1.68,.154,-.32,.36)
                play(j+.035,'reed',chord[2],1.53,.118,.35,.39)
        # The melody occasionally changes hands halfway through a phrase.
        cursor=0
        for token in solo.split():
            dur=int(token[-1]) if token[-1].isdigit() else 1
            sym=token.rstrip('0123456789')
            if sym!='-':
                p=midi(sym[0].upper()+sym[1:]+('5' if sym[0].isupper() else '4'))
                if a:voice='air' if bar<4 or mid else 'key'
                elif b:voice='reed' if not mid else 'air'
                elif c:voice='pulse' if mid else 'reed'
                else:voice='reed' if bar<4 or bar>=10 else 'air'
                level=(.392 if b else .462 if c else .411)*(.89 if dur==1 else 1)
                if voice=='key':level*=1.46
                if p>71:level*=.86
                play(cursor,voice,p,dur*(.83 if c else .92),level,.064,.79)
                if (a and bar<4) or (d and bar>=8) or (c and bar>=16):
                    play(cursor+.022,'key',p,1.19,.177,-.21,.57)
                if c and mid and dur>1:
                    play(cursor,'air',p-12,dur*.84,.21,-.17,.35)
            cursor+=dur
        if cursor!=meter:raise ValueError((tag,bar,cursor))
        if quiet and not last:
            for j,k in enumerate((2,3)):
                play(meter-2+j,'halo' if b else 'key',chord[k],1.27,.154,.36,.83)
    st.finish(tag,db,tick*1.5,1.17 if c else 1.86)

if __name__=='__main__':
    OUT.mkdir(parents=True,exist_ok=True)
    for tag in sys.argv[1:] or [*SCORES,'fx']:
        if tag=='fx':effects()
        else:render(tag)
