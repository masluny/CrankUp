#pragma once
#include "convolution.hpp"
#include "effects.hpp"
#include "pro_effects.hpp"
#include "tools.hpp"
#include <atomic>
#include <cstdint>
#include <memory>
#include <stdexcept>
#include <unordered_map>
#if defined(_M_X64) || defined(__x86_64__)
#include <xmmintrin.h>
#endif

namespace crankup {
constexpr int maxPedals = 24, chunk = 32;
// Kinds are stored in presets: never reorder, only append.
enum Kind { Gate, Compressor, Drive, Amp, Cab, Equalizer, Chorus, Tremolo, Delay, Room,
            Fuzz, AutoWah, Phaser, Flanger, Vibe, Plate, Distortion, Harmony,
            TubeAmp, Parametric, Graphic, StudioComp, DigitalDelay, Hall, Spring, Rotary,
            PitchShift, Octaver, Crusher, Boost, WahPedal, Volume, Swell, KindCount };
constexpr int maxParams = 8;
// Up to eight parameters per effect. Effects with fewer leave the rest at zero.
struct Spec { int id, kind, enabled; float a,b,c,d,e,f,g,h; };
// Accepted ranges per kind for the eight parameters (UI limits; anything else is rejected).
// 0 valid, 1 unknown effect, 2 parameter out of range.
// Rows: Gate, Compressor, Overdrive, Amp, Cabinet (low cut, high cut, level, speaker, mic), EQ, Chorus, Tremolo, Echo, Room,
// Fuzz, Auto-Wah, Phaser, Flanger, Lamp Vibe, Plate, Distortion, Harmonizer (key, scale, voice, mix),
// Tube Amp (model, gain, bass, middle, treble, presence, master), Parametric EQ, Graphic EQ,
// Studio Compressor, Digital Delay (time, sync, feedback, mix, mode, tone, mod, spread), Hall Reverb,
// Spring Reverb, Rotary Speaker (speed, drive, balance, mix), Pitch Shifter, Octaver, Bit Crusher,
// Clean Boost, Wah Pedal, Volume Pedal, Auto Swell.
inline constexpr float rangeLo[][maxParams]={{-85,10,-80,0},{-48,1,-12,0},{0,350,-30,0},{0,500,-36,0},{20,1200,-24,0,0},{-18,-18,-18,0},{.05f,.2f,0,0},{.1f,0,0,0},{10,0,0,0},{.2f,0,0,0},
        {0,0,-12,-30},{0,100,0,0},{.05f,0,0,0},{.02f,0,-95,0},{.3f,0,0,0},{.4f,0,0,0},{0,40,1000,-30},{0,0,0,0},
        {0,0,0,0,0,0,-24,0},{20,-15,100,-15,800,-15,-15,2000},{-15,-15,-15,-15,-15,-15,-15,-15},{-50,1,.1f,10,0,-12,0,0},
        {10,0,0,0,0,800,0,0},{.3f,0,0,0,20,0,0,0},{0,.5f,0,0},{0,0,0,0},
        {-24,-50,0,0},{0,0,0,0,150},{1,500,1000,0},{0,-12,-12,0},{0,0,0,0},{0,0,0,0},{20,-70,0,0}};
inline constexpr float rangeHi[][maxParams]={{-15,1000,-12,0},{0,16,18,0},{40,10000,6,0},{48,12000,0,0},{350,18000,12,4,2},{18,18,18,0},{6,10,100,0},{16,100,0,0},{1200,92,100,0},{9,100,100,0},
        {100,100,12,6},{40,1500,100,100},{8,100,85,100},{5,100,95,100},{12,100,100,0},{12,100,200,100},{100,400,12000,6},{11,5,10,100},
        {6,10,10,10,10,10,12,0},{400,15,1500,15,8000,15,15,20000},{15,15,15,15,15,15,15,15},{0,20,100,2000,18,24,100,0},
        {2000,8,95,100,4,18000,100,100},{20,100,250,100,600,100,100,100},{100,5,100,100},{1,100,100,100},
        {24,50,100,0},{100,100,100,100,2000},{16,48000,20000,100},{24,12,12,0},{100,100,100,0},{100,0,0,0},{3000,-10,0,0}};
static_assert(sizeof(rangeLo)/sizeof(rangeLo[0])==KindCount && sizeof(rangeHi)/sizeof(rangeHi[0])==KindCount,"one range row per effect");
inline int validate(const Spec& s) noexcept {
    if(s.kind<0 || s.kind>=KindCount) return 1;
    const float v[]={s.a,s.b,s.c,s.d,s.e,s.f,s.g,s.h};
    for(int j=0;j<maxParams;++j) if(!std::isfinite(v[j]) || v[j]<rangeLo[s.kind][j] || v[j]>rangeHi[s.kind][j]) return 2;
    return 0;
}
struct Source { std::vector<float> ir; int rate, version; };
// Denormal floats are flushed to zero on the audio thread (SSE FTZ/DAZ or ARM FZ).
inline void flushDenormals() noexcept {
#if defined(_M_X64) || defined(__x86_64__)
    _mm_setcsr(_mm_getcsr()|0x8040);
#elif defined(__aarch64__)
    uint64_t fpcr; __asm__ volatile("mrs %0, fpcr":"=r"(fpcr)); __asm__ volatile("msr fpcr, %0"::"r"(fpcr|(uint64_t(1)<<24)));
#endif
}
inline float gain(float db) noexcept { return std::exp(db * .11512925465f); }
inline float pole(float hz,float sr) noexcept { return 1.f-std::exp(float(-2*pi)*hz/sr); }
inline float slew(float x,float& state,float k) noexcept { return state += k*(x-state); }
inline float saturate(float x) noexcept {
    x = std::clamp(x,-3.f,3.f);
    float xx=x*x;
    return x*(27+xx)/(27+9*xx);
}
struct HalfBand {
    float h[15]{};
    float tick(float x) noexcept {
        for (int k=14;k>0;--k) h[k]=h[k-1];
        h[0]=x;
        return .00575846f*(h[2]+h[12])-.04872098f*(h[4]+h[10])
             + .29296252f*(h[6]+h[8])+.5f*h[7];
    }
};
struct Channel { float low=0,high=0,dc=0,pre=0,body=0; HalfBand up,down; };
struct Ring {
    std::vector<float> buf; int pos=0;
    void init(int length) { buf.assign(std::max(length,4),0.f); pos=0; }
    float oldest() const noexcept { return buf[pos]; }
    float tap(float samples) const noexcept {
        int whole=int(samples);
        int i=pos-whole;
        if (i<0) i+=int(buf.size());
        int prev=i==0 ? int(buf.size())-1 : i-1;
        return buf[i]+(samples-whole)*(buf[prev]-buf[i]);
    }
    void put(float x) noexcept { buf[pos]=x; if (++pos==int(buf.size())) pos=0; }
    float diffuse(float x) noexcept {
        float delayed=oldest(), y=delayed-.55f*x;
        put(x+.55f*y); return y;
    }
};
// p[0..7] glide smoothly between blocks; p[8..15] hold stepped choices and switch at once.
using Params = std::array<float,16>;
inline Params prepare(const Spec& s,float sr) {
    Params p{};
    switch(s.kind) {
    case Gate: p[0]=gain(s.a); p[1]=1-std::exp(-1/(s.b*.001f*sr)); p[2]=gain(s.c); break;
    case Compressor: p[0]=gain(s.a); p[1]=1/s.b-1; p[2]=gain(s.c); break;
    case Drive: case Amp: p[0]=gain(s.a); p[1]=pole(s.b,sr); p[2]=gain(s.c); break;
    case Cab: p[0]=pole(s.a,sr); p[1]=pole(s.b,sr); p[2]=gain(s.c); break;
    case Equalizer: p[0]=gain(s.a); p[1]=gain(s.b); p[2]=gain(s.c); break;
    case Chorus: p[0]=s.a/sr; p[1]=s.b*.001f*sr; p[2]=s.c*.01f; break;
    case Tremolo: p[0]=s.a/sr; p[1]=s.b*.01f; break;
    case Delay: p[0]=s.a*.001f*sr; p[1]=s.b*.01f; p[2]=s.c*.01f; break;
    case Room: {
        const float times[]={.0297f,.0371f,.0411f,.0437f};
        for(int i=0;i<4;++i) p[i]=std::pow(.001f,times[i]/s.a);
        p[4]=pole(11000.f*std::pow(.075f,s.b*.01f),sr); p[5]=s.c*.01f; break;
    }
    // Level compensation below was fitted on a modelled guitar DI, so that
    // switching an effect on or turning its tone controls keeps loudness steady.
    case Fuzz: p[0]=gain(6+.36f*s.a); p[1]=s.b*.01f; p[2]=gain(s.c);
        p[3]=gain(s.d-6.2f*(1-std::exp(-s.a/30))-9.8f*(1-s.b*.01f)); break;
    case AutoWah: {
        float q=.75f*std::pow(13.f,s.c*.01f), m=s.d*.01f;
        p[0]=2.2f*gain(s.a); p[1]=s.b; p[2]=1/q;
        // Equal-power morph between resonant low-pass and band-pass.
        p[3]=std::cos(m*1.5707964f)*std::pow(q/.75f,-.2f); p[4]=std::sin(m*1.5707964f)*2.23f/q*std::pow(q/.75f,.47f); break;
    }
    case Phaser: {
        float fb=s.c*.01f, m=s.d*.01f;
        p[0]=s.a/sr; p[1]=1.9f*s.b*.01f; p[2]=fb; p[3]=m;
        p[4]=(1+1.64f*m*(1-m))*std::pow(10.f,-.21f*fb*fb*m); break;
    }
    case Flanger: {
        float fb=s.c*.01f, m=s.d*.01f;
        p[0]=s.a/sr; p[1]=5.5f*s.b*.01f; p[2]=fb; p[3]=m;
        p[4]=(1+1.48f*m*(1-m))*std::pow(10.f,.15f*fb*fb*m); break;
    }
    case Distortion: p[0]=gain(10+.42f*s.a); p[1]=s.b; p[2]=s.c;
        p[3]=gain(s.d-8.6f-8.5f*(1-std::exp(-s.a/26))+1.5f*std::log10(s.b/40)); break;
    case Vibe: {
        float m=s.c*.01f;
        p[0]=s.a/sr; p[1]=s.b*.01f; p[2]=m; p[3]=1+4*m*(1-m)*(.2f+.33f*std::sqrt(s.b*.01f)); break;
    }
    case Plate: {
        // Full figure-of-eight loop is 0.7254 s and passes the decay gain four times.
        p[0]=std::min(.985f,std::pow(10.f,-.544f/s.a)); p[1]=pole(15500.f*std::pow(1100.f/15500.f,s.b*.01f),sr);
        p[2]=s.c*.001f*sr; p[3]=s.d*.01f; break;
    }
    // Stepped choices go in p[8..15], which the pedal does not smooth.
    case Harmony: p[0]=s.d*.01f; p[8]=std::round(s.a); p[9]=std::round(s.b); p[10]=std::round(s.c); break;
    case TubeAmp: p[8]=std::round(s.a); p[0]=s.b; p[1]=s.c; p[2]=s.d; p[3]=s.e; p[4]=s.f; p[5]=gain(s.g); break;
    case Parametric: { const float v[]={s.a,s.b,s.c,s.d,s.e,s.f,s.g,s.h}; std::copy(v,v+8,p.begin()); break; }
    case Graphic: { const float v[]={s.a,s.b,s.c,s.d,s.e,s.f,s.g,s.h}; std::copy(v,v+8,p.begin()); break; }
    case StudioComp: p[0]=s.a; p[1]=s.b; p[2]=1-std::exp(-1/(s.c*.001f*sr)); p[3]=1-std::exp(-1/(s.d*.001f*sr));
        p[4]=s.e; p[5]=s.f; p[6]=s.g*.01f; break;
    // Sync (s.b) is resolved by the app, which sends the synced time in s.a.
    case DigitalDelay: p[0]=s.a*.001f*sr; p[1]=s.c*.01f; p[2]=s.d*.01f; p[8]=std::round(s.e); p[3]=s.f; p[4]=s.g*.01f; p[5]=s.h*.01f; break;
    case Hall: p[0]=s.a; p[1]=s.b*.01f; p[2]=s.c*.001f*sr; p[3]=s.d*.01f; p[4]=s.e; p[5]=s.f*.01f; p[6]=s.g*.01f; p[7]=s.h*.01f; break;
    case Spring: p[0]=s.a*.01f; p[1]=s.b; p[2]=s.c*.01f; p[3]=s.d*.01f; break;
    case Rotary: p[8]=std::round(s.a); p[0]=s.b*.01f; p[1]=s.c*.01f; p[2]=s.d*.01f; break;
    case PitchShift: p[0]=s.a; p[1]=s.b; p[2]=s.c*.01f; break;
    case Octaver: p[0]=s.a*.01f; p[1]=s.b*.01f; p[2]=s.c*.01f; p[3]=s.d*.01f; p[4]=s.e; break;
    case Crusher: p[0]=s.a; p[1]=s.b; p[2]=s.c; p[3]=s.d*.01f; break;
    case Boost: p[0]=gain(s.a); p[1]=s.b; p[2]=s.c; break;
    case WahPedal: p[0]=s.a*.01f; p[1]=s.b*.01f; p[2]=s.c*.01f; break;
    case Volume: { float t=s.a*.01f; p[0]=t*t*(.25f+.75f*t); break; }    // audio taper
    case Swell: p[0]=s.a*.001f*sr; p[1]=gain(s.b); break;
    }
    return p;
}
inline std::unique_ptr<fx::Unit> makeUnit(int kind,float sr) {
    switch(kind) {
    case Fuzz: return std::make_unique<fx::FuzzUnit>(sr);
    case AutoWah: return std::make_unique<fx::WahUnit>(sr);
    case Phaser: return std::make_unique<fx::PhaserUnit>(sr);
    case Flanger: return std::make_unique<fx::FlangerUnit>(sr);
    case Vibe: return std::make_unique<fx::VibeUnit>(sr);
    case Plate: return std::make_unique<fx::PlateUnit>(sr);
    case Distortion: return std::make_unique<fx::DistortionUnit>(sr);
    case Harmony: return std::make_unique<fx::HarmonyUnit>(sr);
    case TubeAmp: return std::make_unique<fx::TubeAmpUnit>(sr);
    case Parametric: return std::make_unique<fx::ParametricUnit>(sr);
    case Graphic: return std::make_unique<fx::GraphicUnit>(sr);
    case StudioComp: return std::make_unique<fx::StudioCompUnit>(sr);
    case DigitalDelay: return std::make_unique<fx::DelayUnit>(sr);
    case Hall: return std::make_unique<fx::HallUnit>(sr);
    case Spring: return std::make_unique<fx::SpringUnit>(sr);
    case Rotary: return std::make_unique<fx::RotaryUnit>(sr);
    case PitchShift: return std::make_unique<fx::PitchUnit>(sr);
    case Octaver: return std::make_unique<fx::OctaverUnit>(sr);
    case Crusher: return std::make_unique<fx::CrusherUnit>(sr);
    case Boost: return std::make_unique<fx::BoostUnit>(sr);
    case WahPedal: return std::make_unique<fx::WahPedalUnit>(sr);
    case Volume: return std::make_unique<fx::VolumeUnit>(sr);
    case Swell: return std::make_unique<fx::SwellUnit>(sr);
    default: return nullptr;
    }
}
inline float sinePhase(float phase) noexcept {
    if (phase >= 1) phase -= 1;
    float x=phase*2-1, y=4*x*(1-std::abs(x));
    return y+.225f*(y*std::abs(y)-y);
}
class Pedal {
    int type;
    float sr, smooth, env=0, gated=0, phase=0, wet=0, wetHalf=0, fade=0;
    float attack,release, gateAttack,dcPole,loBand,hiBand,prePole,bodyPole,echoTone;
    bool initialized=false, asleep=false;
    Params p{};
    std::unique_ptr<fx::Unit> unit;
    Channel ch[2]{};
    Ring lines[4], diffuser[4];
    float damping[4]{};
    std::unique_ptr<Kernel> kernel;
    Convolver conv[2];
    float distort(float x,Channel& st,bool amp) noexcept {
        float hp=x-slew(x,st.pre,prePole);
        auto shape=[&](float v) {
            v*=p[0];
            if (!amp) return saturate(v+.13f)-saturate(.13f);
            float first=saturate(v+.19f)-saturate(.19f);
            return saturate(1.75f*first+.07f)-saturate(.07f);
        };
        float even=st.up.tick(2*hp), odd=st.up.tick(0);
        float out=st.down.tick(shape(even));
        st.down.tick(shape(odd));
        out-=slew(out,st.dc,dcPole);
        float tone=slew(out,st.high,p[1]);
        return (amp ? tone+.16f*slew(tone,st.body,bodyPole) : tone) * p[2];
    }
    void runUnit(float* left,float* right,int n,bool enabled) noexcept {
        if(unit->trails()) {unit->runTrails(left,right,n,p.data(),enabled);return;}
        if(!enabled && wet<.00001f && wetHalf<.00001f) {wet=wetHalf=0;asleep=true;return;}
        // A unit that slept starts clean; the crossfade hides the restart.
        if(asleep) {unit->reset();asleep=false;}
        float a[chunk],b[chunk];
        std::copy(left,left+n,a);std::copy(right,right+n,b);
        unit->run(a,b,n,p.data());
        // Two cascaded poles give an S-shaped crossfade without a slope step.
        for(int i=0;i<n;++i) {
            slew(slew(enabled?1.f:0.f,wetHalf,fade),wet,fade);
            left[i]+=wet*(a[i]-left[i]);right[i]+=wet*(b[i]-right[i]);
        }
    }
public:
    // variant: the built-in cabinet's speaker * 8 + microphone; ignored by other effects.
    Pedal(int kind,float sampleRate,const Source* source,int variant=0) : type(kind),sr(sampleRate) {
        smooth=1-std::exp(-1/(.007f*sr)); fade=1-std::exp(-1/(.0035f*sr)); attack=1-std::exp(-1/(.004f*sr));
        release=1-std::exp(-1/(.090f*sr)); gateAttack=1-std::exp(-1/(.0012f*sr));
        dcPole=pole(18,sr); loBand=pole(220,sr); hiBand=pole(2200,sr);
        prePole=pole(kind==Amp ? 115.f:180.f,sr); bodyPole=pole(700,sr); echoTone=pole(4400,sr);
        if(type==Delay || type==Chorus)
            for (int k=0;k<2;++k) lines[k].init(int(sr*(type==Delay ? 1.25f : .05f))+4);
        if(type==Room) {
            const float time[]={.0297f,.0371f,.0411f,.0437f};
            const float scatter[]={.0047f,.0017f,.0053f,.0023f};
            for(int i=0;i<4;++i) { lines[i].init(int(sr*time[i])|1); diffuser[i].init(int(sr*scatter[i])|1); }
        }
        unit=makeUnit(kind,sr);
        if(type==Cab) {
            auto ir=source ? resampleIR(source->ir,source->rate,sr) : resampleIR(cabinetModel(variant/8,variant%8),48000,sr);
            kernel=std::make_unique<Kernel>(ir);
            for(auto& c:conv) c=Convolver(kernel->tail.size());
        }
    }
    void process(float* left,float* right,int n,const Params& target,bool enabled) noexcept {
        if(!initialized) { p=target; wet=wetHalf=enabled?1.f:0.f; initialized=true; }
        float k=1.f/(1.f+1.f/(smooth*n));
        for(size_t j=0;j<8;++j) p[j]+=k*(target[j]-p[j]);
        for(size_t j=8;j<p.size();++j) p[j]=target[j];   // stepped choices switch at once
        if(unit) {runUnit(left,right,n,enabled);return;}
        // Long effects keep their delay lines warm when bypassed.
        if(!enabled && wet<.00001f && type!=Delay && type!=Room && type!=Chorus) {wet=0; return;}
        for(int i=0;i<n;++i) {
            float l=left[i],r=right[i], a=l,b=r;
            switch(type) {
            case Gate: {
                float peak=std::max(std::abs(l),std::abs(r));
                env=std::max(peak,env*(1-release));
                float pass=env>=p[0] ? 1.f : p[2];
                slew(pass,gated,pass>gated ? gateAttack : p[1]); a*=gated; b*=gated; break;
            }
            case Compressor: {
                float peak=std::max(std::abs(l),std::abs(r));
                slew(peak,env,peak>env ? attack : release);
                float g=p[2]*(env>p[0] ? std::pow(env/p[0],p[1]) : 1.f); a*=g; b*=g; break;
            }
            case Drive: case Amp: a=distort(l,ch[0],type==Amp); b=distort(r,ch[1],type==Amp); break;
            case Cab: {
                auto cab=[&](float x,int j){float y=conv[j].tick(x,*kernel);
                    y-=slew(y,ch[j].low,p[0]); return p[2]*slew(y,ch[j].high,p[1]);};
                a=cab(l,0); b=cab(r,1); break;
            }
            case Equalizer: {
                auto eq=[&](float x,Channel& c){ float low=slew(x,c.low,loBand), high=x-slew(x,c.high,hiBand);
                    return low*p[0]+(x-low-high)*p[1]+high*p[2];};
                a=eq(l,ch[0]); b=eq(r,ch[1]); break;
            }
            case Chorus: {
                float base=.014f*sr;
                float dl=lines[0].tap(base+p[1]*sinePhase(phase)), dr=lines[1].tap(base+p[1]*sinePhase(phase+.25f));
                lines[0].put(l); lines[1].put(r); a=l+(dl-l)*p[2]; b=r+(dr-r)*p[2];
                phase+=p[0]; if(phase>=1) phase-=1; break;
            }
            case Tremolo: {
                float g=1-p[1]*(.5f+.5f*sinePhase(phase)); a*=g; b*=g;
                phase+=p[0]; if(phase>=1) phase-=1; break;
            }
            case Delay: {
                float dl=lines[0].tap(p[0]), dr=lines[1].tap(p[0]);
                lines[0].put(l+p[1]*slew(dl,ch[0].high,echoTone)); lines[1].put(r+p[1]*slew(dr,ch[1].high,echoTone));
                a=l+dl*p[2]; b=r+dr*p[2]; break;
            }
            case Room: {
                float x=diffuser[1].diffuse(diffuser[0].diffuse(l));
                float y=diffuser[3].diffuse(diffuser[2].diffuse(r));
                float v[4]; for(int j=0;j<4;++j) v[j]=slew(lines[j].oldest(),damping[j],p[4])*p[j];
                float u=v[0]+v[1],w=v[0]-v[1],m=v[2]+v[3],q=v[2]-v[3];
                lines[0].put(.5f*(x+u+m)); lines[1].put(.5f*(y+w+q));
                lines[2].put(.5f*(x+u-m)); lines[3].put(.5f*(-y+w-q));
                a=l+p[5]*(v[0]+v[2]); b=r+p[5]*(v[1]-v[3]); break;
            }}
            slew(enabled?1.f:0.f,wet,smooth);
            left[i]=l+wet*(a-l); right[i]=r+wet*(b-r);
        }
    }
};
struct Stage { int id,type,revision; bool enabled; Params params; std::shared_ptr<Pedal> pedal; };
struct Graph { std::vector<Stage> chain; float input=1,output=.5f; bool bypass=false; unsigned topology=0; };
struct Engine {
    // Only the publisher owns back, only the callback owns front. The tagged
    // middle slot transfers ownership without reclamation on the audio thread.
    Graph graphs[3];
    int front=0,back=2; std::atomic<int> middle{1};
    std::vector<Stage> previous;
    std::unordered_map<int,Source> impulses;
    unsigned generation=0,heard=0;
    float rate=48000,inLevel=1,outLevel=0,blend=1,transition=1,lastL=0,lastR=0,originL=0,originR=0;
    float levelStep=1.f/240, transitionStep=1.f/144;
    int revision=0;
    void reset(float hz) {
        rate=hz; previous.clear(); for(auto& g:graphs) g=Graph{};
        front=0;back=2;middle.store(1); generation=heard=0;
        outLevel=0;inLevel=blend=transition=muteGain=1;lastL=lastR=0;metronome.reset(hz);
        levelStep=1-std::exp(-1/(.005f*hz));transitionStep=1/(.003f*hz);
    }
    void setImpulse(int id,std::vector<float> ir,int hz) {
        if(ir.empty()) impulses.erase(id); else impulses[id]={std::move(ir),hz,++revision};
    }
    void publish(const Spec* specs,int count,float inputDb,float outputDb,bool bypass) {
        Graph g;
        g.input=gain(inputDb);g.output=gain(outputDb);g.bypass=bypass;
        bool changed=size_t(count)!=previous.size();
        for(int i=0;i<count;++i) {
            auto s=specs[i];auto it=impulses.find(s.id);
            const Source* source=(it==impulses.end()?nullptr:&it->second);
            // A built-in cabinet with another speaker or microphone needs a new kernel, and another amp
            // model other filters and stages, so each counts as a new pedal: the engine's short
            // transition then glides from the old sound to the new one without a click.
            int variant=s.kind==Cab ? int(std::lround(s.d))*8+int(std::lround(s.e)) : s.kind==TubeAmp ? int(std::lround(s.a)) : 0;
            int rev=source?source->version:-1-variant;
            auto old=std::find_if(previous.begin(),previous.end(),[&](const Stage& x){
                return x.id==s.id && x.type==s.kind && x.revision==rev;});
            auto instance=old==previous.end()?std::make_shared<Pedal>(s.kind,rate,source,variant):old->pedal;
            g.chain.push_back({s.id,s.kind,rev,s.enabled!=0,prepare(s,rate),std::move(instance)});
            if(!changed && previous[i].pedal!=g.chain.back().pedal) changed=true;
        }
        for(auto it=impulses.begin();it!=impulses.end();) {
            bool used=std::any_of(g.chain.begin(),g.chain.end(),[&](auto& s){return s.id==it->first;});
            if(!used) it=impulses.erase(it); else ++it;
        }
        g.topology=changed?++generation:generation;
        previous=g.chain;graphs[back]=std::move(g);
        back=middle.exchange(back|4,std::memory_order_acq_rel)&3;
    }
    // Player tools around the chain. The looper records the processed guitar
    // before the master volume, the click joins after it, the scope and the
    // recorder see the final output and the dry input.
    Looper looper; Metronome metronome; Scope scope; Capture capture;
    std::atomic<bool> mute{false}; float muteGain=1;
    void process(const float* input,float* l,float* r,int frames) noexcept {
        if(middle.load(std::memory_order_acquire)&4) front=middle.exchange(front,std::memory_order_acq_rel)&3;
        auto& g=graphs[front];
        if(heard!=g.topology) {heard=g.topology;originL=lastL;originR=lastR;transition=0;}
        const float silent=mute.load(std::memory_order_relaxed)?0.f:1.f;
        for(int offset=0;offset<frames; offset+=chunk) {
            int n=std::min(chunk,frames-offset);float clean[chunk];
            float* L=l+offset; float* R=r+offset;
            for(int i=0;i<n;++i) {float v=input[offset+i]*slew(g.input,inLevel,levelStep);
                clean[i]=L[i]=R[i]=v;}
            for(auto& s:g.chain) s.pedal->process(L,R,n,s.params,s.enabled);
            for(int i=0;i<n;++i) {
                float mix=slew(g.bypass?0.f:1.f,blend,levelStep);
                L[i]=clean[i]+mix*(L[i]-clean[i]); R[i]=clean[i]+mix*(R[i]-clean[i]);
            }
            looper.process(L,R,n);
            for(int i=0;i<n;++i) {float volume=slew(g.output,outLevel,levelStep); L[i]*=volume; R[i]*=volume;}
            metronome.process(L,R,n);
            for(int i=0;i<n;++i) {
                float quiet=slew(silent,muteGain,levelStep);
                auto finish=[&](float y,float origin) {
                    float a=std::abs(y);
                    if(a>.9f) y=std::copysign(.9f+.099f*(1-1/(1+10*(a-.9f))),y);
                    return origin+(y*quiet-origin)*transition;
                };
                transition=std::min(1.f,transition+transitionStep);
                lastL=L[i]=finish(L[i],originL);
                lastR=R[i]=finish(R[i],originR);
            }
            scope.write(clean,L,R,n);
            capture.push(clean,L,R,n);
        }
    }
};
} // namespace crankup
