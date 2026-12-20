// Measures presets on the real engine with the modelled guitar DI of tone_probe.cpp, for the
// preset tool in skills/crankup-presets. Same input as tone_probe: per rig a line
// "index master count", then one line per pedal: kind and four to eight values.
// Writes one CSV row per rig: levels at three picking strengths, how the level follows the
// picking (touch), the tail after the last note, stereo width, the hiss left when nothing is
// played, and the tone as the level of seven bands relative to the whole.
#include "../dsp.hpp"
#include <complex>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <sstream>
#include <string>

using namespace crankup;
constexpr int sampleRate=48000;
constexpr double lastMute=5.7, duration=11.0;

// The DI performance of tone_probe.cpp, unchanged, so the numbers compare with its CSV.
void pluck(std::vector<float>& audio,double start,double length,double hz,double velocity,
           double decay,double pickLocation,double vibrato=0) {
    const int first=int(start*sampleRate),count=int(length*sampleRate);
    for(int k=1;k<=22 && k*hz<17000;k++){
        double frequency=hz*k;
        double amp=velocity*std::sin(pi*k*pickLocation)*std::sin(pi*k*.22)/std::pow(k,1.5);
        double phase=.13*k,step=2*pi*frequency/sampleRate;
        for(int i=0;i<count;i++){
            double t=double(i)/sampleRate;
            double attack=std::min(1.,t/.0015),release=std::min(1.,(length-t)/.012);
            double envelope=attack*release*std::exp(-t*(1+.14*k)/decay);
            double bend=vibrato*std::min(1.,t/.22)*std::sin(2*pi*5.2*t);
            audio[first+i]+=float(amp*envelope*std::sin(phase));
            phase+=step*(1+bend);
        }
    }
}
std::vector<float> performance() {
    std::vector<float> signal(int(sampleRate*duration),0.f);
    for(int group=0;group<4;group++){
        for(int note=0;note<3;note++){
            double time=.16+.4*group+.09*note;
            pluck(signal,time,note==2?.105:.068,group%2?98:82.4069,note==0?.89:.68,.066,.15);
        }
    }
    const double chord[]={110.,164.8138,220.,261.6256,329.6276};
    for(int i=0;i<5;i++)pluck(signal,1.91+i*.083,.58,chord[i],.30,1.1,.24);
    for(int i=0;i<5;i++)pluck(signal,2.86+i*.009,.69,chord[i],.52,1.32,.19);
    pluck(signal,3.84,.16,329.6276,.8,1.05,.17);
    pluck(signal,4.04,.22,391.9954,.63,1.04,.18);
    pluck(signal,4.29,.15,440,.6,.85,.18);
    pluck(signal,4.48,lastMute-4.48,493.8833,.85,1.42,.17,.006);
    float peak=0;for(float x:signal)peak=std::max(peak,std::abs(x));
    for(float& x:signal)x/=peak;
    return signal;
}
// Two seconds of pickup hiss at about −72 dBFS RMS: what a gate and the gain have to deal with.
std::vector<float> hiss() {
    std::vector<float> out(sampleRate*2);uint32_t seed=12345;float low=0,high=0;
    for(float& x:out){
        seed=seed*1664525u+1013904223u;float white=float(seed>>8)/float(1u<<24)*2-1;
        low+=.45f*(white-low);high+=.002f*(low-high);x=(low-high)*.0008f;
    }
    return out;
}
double db(double v){return 20*std::log10(std::max(1e-9,v));}
struct Energy {
    double sum=0;unsigned count=0;
    void add(double e){sum+=e;++count;}
    double rms()const{return db(std::sqrt(sum/std::max(1u,count)));}
};
constexpr int spectrumSize=4096;
constexpr double bandEdges[]={40,100,250,600,1500,3500,7000,14000};
constexpr int bandCount=7;
void transform(std::vector<std::complex<double>>& a){
    const int n=int(a.size());
    for(int i=1,j=0;i<n;i++){int bit=n>>1;for(;j&bit;bit>>=1)j^=bit;j^=bit;if(i<j)std::swap(a[i],a[j]);}
    for(int len=2;len<=n;len<<=1){
        std::complex<double> w(std::cos(-2*pi/len),std::sin(-2*pi/len));
        for(int i=0;i<n;i+=len){std::complex<double> u(1);for(int k=0;k<len/2;k++){
            auto x=a[i+k],y=a[i+k+len/2]*u;a[i+k]=x+y;a[i+k+len/2]=x-y;u*=w;}}
    }
}
struct Measurement {
    double peak=0;Energy active,attack,palm,lead,tail,late,mid,side;
    std::vector<float> mono;
};
Measurement render(const std::vector<Spec>& recipe,float master,const std::vector<float>& signal,float inputPeak,bool keep){
    Engine engine;engine.reset(sampleRate);engine.publish(recipe.data(),int(recipe.size()),0,master,false);
    Measurement m;float input[64],l[64],r[64];
    for(int b=0;b<int(signal.size());b+=64){
        int n=std::min(64,int(signal.size())-b);
        for(int j=0;j<n;j++)input[j]=signal[b+j]*inputPeak;
        engine.process(input,l,r,n);
        for(int j=0;j<n;j++){
            float a=l[j],c=r[j];if(!std::isfinite(a)||!std::isfinite(c))throw std::runtime_error("Non-finite audio");
            m.peak=std::max(m.peak,double(std::max(std::abs(a),std::abs(c))));
            double t=double(b+j)/sampleRate,e=(double(a)*a+double(c)*c)*.5;
            if(t>=.16&&t<lastMute){m.active.add(e);m.mid.add(.25*(a+c)*(a+c));m.side.add(.25*(a-c)*(a-c));if(keep)m.mono.push_back(.5f*(a+c));}
            if(t>=.16&&t<.18)m.attack.add(e);
            if(t>=.16&&t<1.68)m.palm.add(e);
            if(t>=3.84&&t<lastMute)m.lead.add(e);
            if(t>=lastMute+.06&&t<lastMute+.8)m.tail.add(e);
            if(t>=lastMute+2&&t<lastMute+3)m.late.add(e);
        }
    }return m;
}
// Hiss through the chain with nothing played, over its second half (a gate has closed by then).
double idle(const std::vector<Spec>& recipe,float master,const std::vector<float>& noise){
    Engine engine;engine.reset(sampleRate);engine.publish(recipe.data(),int(recipe.size()),0,master,false);
    Energy e;float l[64],r[64];
    for(int b=0;b<int(noise.size());b+=64){
        int n=std::min(64,int(noise.size())-b);engine.process(noise.data()+b,l,r,n);
        if(b>=int(noise.size())/2)for(int j=0;j<n;j++)e.add((double(l[j])*l[j]+double(r[j])*r[j])*.5);
    }return e.rms();
}
// The average spectrum of the played part, as each band's level relative to all of them.
std::vector<double> bands(const std::vector<float>& x){
    std::vector<double> power(spectrumSize/2,0.);int frames=0;
    std::vector<std::complex<double>> a(spectrumSize);
    for(size_t start=0;start+spectrumSize<=x.size();start+=spectrumSize/2,++frames){
        for(int i=0;i<spectrumSize;i++){double w=.5-.5*std::cos(2*pi*i/(spectrumSize-1));a[i]={x[start+i]*w,0.};}
        transform(a);for(int i=0;i<spectrumSize/2;i++)power[i]+=std::norm(a[i]);
    }
    std::vector<double> band(bandCount,1e-30);double total=1e-30;
    for(int i=1;i<spectrumSize/2;i++){
        double hz=double(i)*sampleRate/spectrumSize;
        for(int k=0;k<bandCount;k++)if(hz>=bandEdges[k]&&hz<bandEdges[k+1]){band[k]+=power[i];total+=power[i];}
    }
    for(double& b:band)b=10*std::log10(b/total);
    return band;
}
int main(int argc,char** argv){
    if(argc!=3){std::cerr<<"usage: preset_probe rigs.txt levels.csv\n";return 2;}
    std::ifstream config(argv[1]);std::ofstream out(argv[2]);
    if(!config||!out)return 2;
    flushDenormals();
    auto source=performance();auto noise=hiss();int index,count,total=0;float master;
    out<<"index,normal_peak,hot_peak,normal_rms,soft_rms,hot_rms,attack_rms,muted_rms,lead_rms,tail_rms,late_rms,width,idle_noise,"
         "b40,b100,b250,b600,b1k5,b3k5,b7k\n";
    out<<std::fixed<<std::setprecision(2);
    std::string line;
    while(std::getline(config,line)){
        if(line.find_first_not_of(" \r\t")==std::string::npos)continue;
        std::istringstream head(line);
        if(!(head>>index>>master>>count))return 2;
        if(count<0||count>maxPedals)return 2;
        std::vector<Spec> chain(count);
        for(int j=0;j<count;j++){
            if(!std::getline(config,line))return 2;
            std::istringstream row(line);float v[maxParams]={};int k=0;
            if(!(row>>chain[j].kind))return 2;
            while(k<maxParams&&row>>v[k])++k;
            if(k<4)return 2;
            chain[j].id=j+1;chain[j].enabled=1;
            chain[j].a=v[0];chain[j].b=v[1];chain[j].c=v[2];chain[j].d=v[3];chain[j].e=v[4];chain[j].f=v[5];chain[j].g=v[6];chain[j].h=v[7];
            if(int bad=validate(chain[j])){std::cerr<<"Rig "<<index<<", pedal "<<j+1<<": "<<(bad==1?"unknown effect":"value out of range")<<"\n";return 2;}
        }
        auto soft=render(chain,master,source,.09f,false),normal=render(chain,master,source,.32f,true),hot=render(chain,master,source,.85f,false);
        double width=normal.side.sum<1e-20?-99.:db(std::sqrt(normal.side.sum/std::max(1e-30,normal.mid.sum)));
        auto b=bands(normal.mono);
        out<<index<<','<<db(normal.peak)<<','<<db(hot.peak)<<','<<normal.active.rms()<<','<<soft.active.rms()<<','<<hot.active.rms()<<','
           <<normal.attack.rms()<<','<<normal.palm.rms()<<','<<normal.lead.rms()<<','<<normal.tail.rms()<<','<<normal.late.rms()<<','
           <<std::max(-99.,width)<<','<<idle(chain,master,noise);
        for(double x:b)out<<','<<x;
        out<<'\n';
        ++total;
    }
    if(!total)return 2;
    std::cout<<total<<" rigs measured\n";
    return 0;
}
