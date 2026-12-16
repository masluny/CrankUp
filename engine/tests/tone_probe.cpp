#include "../dsp.hpp"
#include <fstream>
#include <iomanip>
#include <iostream>
#include <sstream>
#include <string>

using namespace crankup;
constexpr int sampleRate=48000;
constexpr double lastMute=5.7, duration=11.0;

void pluck(std::vector<float>& audio,double start,double length,double hz,double velocity,
           double decay,double pickLocation,double vibrato=0) {
    const int first=int(start*sampleRate),count=int(length*sampleRate);
    for(int k=1;k<=22 && k*hz<17000;k++){
        double frequency=hz*k;
        // Pluck and pickup positions set harmonic notches. Higher partials
        // damp faster; the string is muted at the end of its score duration.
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
    // Muted bass gallop, with an actual stop between bursts.
    for(int group=0;group<4;group++){
        for(int note=0;note<3;note++){
            double time=.16+.4*group+.09*note;
            pluck(signal,time,note==2?.105:.068,group%2?98:82.4069,note==0?.89:.68,.066,.15);
        }
    }
    // Soft fingerpicked arpeggio, then a louder strum of the same chord.
    const double chord[]={110.,164.8138,220.,261.6256,329.6276};
    for(int i=0;i<5;i++)pluck(signal,1.91+i*.083,.58,chord[i],.30,1.1,.24);
    for(int i=0;i<5;i++)pluck(signal,2.86+i*.009,.69,chord[i],.52,1.32,.19);
    // A short vocal-like line, followed by one held note with vibrato.
    pluck(signal,3.84,.16,329.6276,.8,1.05,.17);
    pluck(signal,4.04,.22,391.9954,.63,1.04,.18);
    pluck(signal,4.29,.15,440,.6,.85,.18);
    pluck(signal,4.48,lastMute-4.48,493.8833,.85,1.42,.17,.006);
    float peak=0;for(float x:signal)peak=std::max(peak,std::abs(x));
    for(float& x:signal)x/=peak;
    return signal;
}
double db(double v){return 20*std::log10(std::max(1e-9,v));}
struct Energy {
    double sum=0;unsigned count=0;
    void add(float l,float r){sum+=(l*l+r*r)*.5;++count;}
    double rms()const{return db(std::sqrt(sum/std::max(1u,count)));}
};
struct Measurement {double peak=0;Energy active,attack,palm,lead,tail,late;};
Measurement render(const std::vector<Spec>& recipe,float master,const std::vector<float>& signal,float inputPeak){
    Engine engine;engine.reset(sampleRate);engine.publish(recipe.data(),int(recipe.size()),0,master,false);
    Measurement m;float input[64],l[64],r[64];
    for(int b=0;b<int(signal.size());b+=64){
        int n=std::min(64,int(signal.size())-b);
        for(int j=0;j<n;j++)input[j]=signal[b+j]*inputPeak;
        engine.process(input,l,r,n);
        for(int j=0;j<n;j++){
            float a=l[j],c=r[j];if(!std::isfinite(a)||!std::isfinite(c))throw std::runtime_error("Non-finite audio");
            m.peak=std::max(m.peak,double(std::max(std::abs(a),std::abs(c))));
            double t=double(b+j)/sampleRate;
            if(t>=.16&&t<lastMute)m.active.add(a,c);
            if(t>=.16&&t<.18)m.attack.add(a,c);
            if(t>=.16&&t<1.68)m.palm.add(a,c);
            if(t>=3.84&&t<lastMute)m.lead.add(a,c);
            if(t>=lastMute+.06&&t<lastMute+.8)m.tail.add(a,c);
            if(t>=lastMute+2&&t<lastMute+3)m.late.add(a,c);
        }
    }return m;
}
int main(int argc,char** argv){
    if(argc!=3)return 2;
    std::ifstream config(argv[1]);std::ofstream out(argv[2]);
    if(!config||!out)return 2;
    flushDenormals();
    auto source=performance();int index,count,total=0;float master;
    out<<"index,normal_peak,hot_peak,normal_rms,attack_rms,muted_rms,lead_rms,tail_rms,late_rms,soft_rms\n";
    out<<std::fixed<<std::setprecision(2);
    // Each rig: "index master count", then one line per pedal: kind and four to eight values.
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
            if(validate(chain[j]))return 2;
        }
        if(count==0)continue;
        auto soft=render(chain,master,source,.09f),normal=render(chain,master,source,.32f),hot=render(chain,master,source,.85f);
        if(normal.peak<.001||normal.peak>=1||hot.peak>=1)return 3;
        // The expansion was level-matched against this exact modeled DI.
        // Older factory sounds retain their released gain settings.
        if(index>=13 && (db(hot.peak)>-3 || normal.active.rms() < -32 || normal.active.rms() > -22)){
            std::cerr<<"Preset "<<index<<" outside the expansion's hot-peak or normal-RMS budget.\n";return 4;
        }
        out<<index<<','<<db(normal.peak)<<','<<db(hot.peak)<<','<<normal.active.rms()<<','<<normal.attack.rms()<<','
            <<normal.palm.rms()<<','<<normal.lead.rms()<<','<<normal.tail.rms()<<','<<normal.late.rms()<<','<<soft.active.rms()<<'\n';
        ++total;
    }
    if(!total)return 2;
    std::cout<<total<<" factory rigs rendered at three DI levels, no invalid samples, measurements in "<<argv[2]<<"\n";
    return 0;
}
