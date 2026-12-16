#define NTDDI_VERSION 0x0A00000A
#include "../src/asio_host.cpp"
#include <thread>
#include <chrono>
#include <iostream>
#include <random>
#include <iomanip>
#include <cstdlib>
#include <new>

thread_local bool watchAlloc=false;
thread_local size_t allocations=0;
void* operator new(size_t n){if(watchAlloc)++allocations; if(auto p=std::malloc(n?n:1))return p;throw std::bad_alloc();}
void operator delete(void* p) noexcept {std::free(p);}
void operator delete(void* p,size_t) noexcept {std::free(p);}
using namespace crankup;
using Clock=std::chrono::steady_clock;
void check(bool ok,const char* why){if(!ok)throw std::runtime_error(why);}
Spec all[]={{1,Gate,1,-54,120,-65},{2,Compressor,1,-22,3,3},{3,Drive,1,9,4900,-3},
    {4,Amp,1,24,5300,-10},{5,Cab,1,65,9800,0},{6,Equalizer,1,1,-2,2},
    {7,Chorus,1,.65f,3.5f,30},{8,Tremolo,1,3,40,0},{9,Delay,1,380,33,24},{10,Room,1,2.5f,48,18},
    {11,Fuzz,1,62,45,0,-3},{12,AutoWah,1,18,320,55,35},{13,Phaser,1,.6f,80,35,50},{14,Flanger,1,.25f,70,55,50},
    {15,Vibe,1,3.2f,75,50,0},{16,Plate,1,2.2f,35,18,22},{17,Distortion,1,60,120,4500,-6},{18,Harmony,1,9,1,5,60},
    {19,TubeAmp,1,6,7,5,6,5,5,0},{20,Parametric,1,80,1,420,-3,2500,1.5f,0,9500},{21,Graphic,1,2,0,-3,-1,1,2,0,0},
    {22,StudioComp,1,-24,4,10,150,6,4,100},{23,DigitalDelay,1,380,0,35,25,2,6000,15,30},{24,Hall,1,3.2f,70,25,40,120,30,40,25},
    {25,Spring,1,45,2,55,30},{26,Rotary,1,1,20,55,100},{27,PitchShift,1,12,8,50},{28,Octaver,1,70,20,30,80,600},
    {29,Crusher,1,8,12000,9000,40},{30,Boost,1,3,0,0},{31,WahPedal,1,50,60,100},{32,Volume,1,80},{33,Swell,1,200,-45}};
constexpr int allCount=int(sizeof(all)/sizeof(all[0]));
static_assert(allCount==KindCount,"every effect kind is exercised");
void convolutionTest(){
    std::mt19937 rand(42);std::uniform_real_distribution<float> uniform(-.1f,.1f);
    for(int len:{1,63,64,65,128,149,640,4096}) {
        std::vector<float> h(len),x(len+300);for(auto& v:h)v=uniform(rand);for(auto& v:x)v=uniform(rand);
        Kernel kernel(h);Convolver filter(kernel.tail.size());
        for(int i=0;i<int(x.size());i++) {
            double direct=0;for(int j=0;j<std::min(i+1,len);j++)direct+=h[j]*x[i-j];
            check(std::abs(filter.tick(x[i],kernel)-direct)<.00002,"partitioned convolution mismatch");
        }
    }
    std::cout<<"FIR reference: 8 impulse lengths, including 4096 taps, sample-accurate.\n";
}
void routingTest(){
    Engine e;e.reset(48000);e.publish(nullptr,0,0,0,false);
    std::array<float,79>x,l,r;x.fill(.19f);for(int i=0;i<200;i++)e.process(x.data(),l.data(),r.data(),79);
    check(std::abs(l.back()-.19f)<.00002&&l==r,"empty chain gain");
    std::vector<Spec> list(std::begin(all),std::end(all));
    for(float rate:{32000.f,44100.f,48000.f,96000.f,192000.f}) {
        e.reset(rate);e.publish(list.data(),allCount,0,-6,false);
        float maxChange=0;int t=0;
        for(int b=0;b<350;++b){
            int frames=(b%3==0?1:b%3==1?31:79);
            for(int i=0;i<frames;i++,t++)x[i]=float(.21*std::sin(t*.023)+.11*std::sin(t*.07));
            watchAlloc=true;e.process(x.data(),l.data(),r.data(),frames);watchAlloc=false;
            for(int i=0;i<frames;i++){check(std::isfinite(l[i])&&std::isfinite(r[i])&&std::abs(l[i])<1&&std::abs(r[i])<1,"DSP invalid");maxChange=std::max(maxChange,std::abs(l[i]-x[i]));}
        }check(maxChange>.05f,"effects inactive");}
    check(allocations==0,"real-time callback allocated memory");
    e.reset(48000);e.publish(all+3,1,0,0,true);x.fill(.15f);
    for(int i=0;i<200;i++)e.process(x.data(),l.data(),r.data(),79);
    check(std::abs(l.back()-.15f)<.00005,"master bypass did not restore DI");
    std::cout<<"DSP: finite stereo output at five rates; dry and bypass continuity; no allocations in tested audio blocks.\n";
}
void concurrencyTest(){
    Engine e;e.reset(48000);std::atomic<bool> done{false},failed{false};std::atomic<int> blocks{0};
    std::thread sound([&]{std::array<float,64>x,l,r;x.fill(.18f);
        do {e.process(x.data(),l.data(),r.data(),64);for(auto a:l)if(!std::isfinite(a)||std::abs(a)>1)failed=true;++blocks;}while(!done.load());});
    for(int i=0;i<8000;i++) {
        Spec s[]={all[2],all[3],all[5]};s[0].a=float(i%35);s[1].enabled=i%2;
        if(i%3==0)std::swap(s[0],s[1]);e.publish(s,i%4,-2,-5,i%13==0);
    }
    done=true;sound.join();check(!failed&&blocks>0,"snapshot publication failed");
    std::cout<<"Concurrent graph edits: 8000 publications, "<<blocks<<" audio blocks.\n";
}
void formatTest(){
    alignas(8) uint8_t raw[32]{};
    for(int t:{16,17,18,19,20,24,25,26,27}) {Format fmt{t};for(float x:{-.998f,-.5f,0.f,.2f,.998f}) {
        fmt.write(raw,1,x);check(std::abs(fmt.read(raw,1)-x)<.00006f,"ASIO conversion");}}
    std::cout<<"ASIO conversion: packed PCM16/24/32, padded PCM16/18/20/24 and float32/64.\n";
}
template<int n> void benchmark(bool modern=false){
    constexpr int cycles=10000;Engine e;e.reset(48000);
    Spec lead[]={all[0],all[2],all[3],all[4],all[8],all[9]};
    Spec fresh[]={all[10],all[11],all[12],all[13],all[14],all[15]};e.publish(modern?fresh:lead,6,0,-6,false);
    float l[n],r[n],input[n];for(int j=0;j<n;j++)input[j]=float(.22*std::sin(j*.114));
    std::vector<double> times;times.reserve(cycles);
    for(int i=-200;i<cycles;++i){
        auto a=Clock::now();e.process(input,l,r,n);auto b=Clock::now();
        if(i>=0)times.push_back(std::chrono::duration<double,std::micro>(b-a).count());
    }
    std::sort(times.begin(),times.end());std::cout<<std::fixed<<std::setprecision(2)
        <<"48 kHz, "<<n<<" frames, 6-pedal "<<(modern?"2.0 chain (fuzz, wah, phaser, flanger, vibe, plate)":"chain")<<", 10000 blocks. DSP microseconds: median="
        <<times[5000]<<", p99="<<times[9900]<<", max="<<times.back()<<", block budget="<<n/0.048<<" us.\n";
}
std::atomic<int> hardwareBlocks{0};
#include "simulated_driver.hpp"
#include "share_loopback.hpp"
void silentCallback(long i,long){host.callback<true>(i);++hardwareBlocks;}
void* silentTimed(void*,long i,long direct){silentCallback(i,direct);return nullptr;}
int hardware(const wchar_t* id) {
    std::cout<<std::unitbuf;
    CoInitializeEx(nullptr,COINIT_APARTMENTTHREADED);
    // Explicit diagnostic mode never reads hardware input or plays a test signal.
    callbacks.switched=silentCallback;callbacks.timed=silentTimed;
    int result=2;
    HWND owner=CreateWindowExW(0,L"STATIC",L"CrankUp ASIO probe",WS_POPUP,0,0,1,1,nullptr,nullptr,GetModuleHandle(nullptr),nullptr);
    std::cout<<"Opening installed ASIO driver.\n";
    if(fxAttach(id,owner)) {
        Info d;fxInfo(&d);std::cout<<"Attached: "<<d.rate<<" Hz, "<<d.frames<<" frames, "<<d.inputs<<" inputs, "<<d.outputs<<" outputs.\n";
        int input=d.inputs>1?1:0;
        if(fxPrepareSized(input,0,nullptr,32) && fxGraph(all,allCount,0,-6,0) && fxStart()){
            fxInfo(&d);std::cout<<"Actual ASIO buffer: "<<d.frames<<" frames.\n";
            for(int j=0;j<200;j++){MSG msg;while(PeekMessage(&msg,nullptr,0,0,PM_REMOVE)){TranslateMessage(&msg);DispatchMessage(&msg);}Sleep(10);}
            Metrics m{};fxMetrics(&m);fxInfo(&d);std::cout<<"Silent callbacks="<<hardwareBlocks<<", driver I/O samples="<<d.inLatency<<"+"<<d.outLatency
                <<", own overruns="<<m.overruns<<", driver events="<<m.resyncs<<", peak callback fraction="<<m.load<<"\n";
            result=hardwareBlocks>0?0:2;
        }
    }
    if(result){
        char utf8[1024]{};
        WideCharToMultiByte(CP_UTF8,0,fxError(),-1,utf8,1024,nullptr,nullptr);
        std::cerr<<"Hardware test unavailable: "<<utf8<<"\n";
    }
    fxClose();DestroyWindow(owner);CoUninitialize();return result;
}
void bridgeTest(){
    for(auto rates:{std::pair<int,int>{48000,48000},{48000,44100},{44100,48000},{96000,44100},{32000,96000}}){
        for(double drift:{-.00018,.00018}){
            auto [source,destination]=rates;playback::AudioBridge bridge;bridge.configure(source,destination,64,480);
            std::array<float,64> l,r;unsigned time=0;double carry=0;std::vector<float> rendered;
            for(int tick=0;tick<1100;tick++){
                carry+=480.*source*(1+drift)/destination;
                while(carry>=64){for(int i=0;i<64;i++,time++){l[i]=float(.28*std::sin(time*2*crankup::pi*440/source));r[i]=-.5f*l[i];}
                    check(bridge.push(l.data(),r.data(),64),"bridge overflow");carry-=64;}
                float stereo[960];bridge.pull(stereo,480);
                if(tick>20)for(int i=0;i<480;i++){check(std::abs(stereo[2*i+1]+.5f*stereo[2*i])<.00001,"stereo separation");rendered.push_back(stereo[2*i]);}
            }
            int crossings=0;for(size_t j=1;j<rendered.size();j++)if(rendered[j]>0&&rendered[j-1]<=0)++crossings;
            double hz=double(crossings)*destination/rendered.size();
            if(bridge.drops.load())std::cerr<<"Bridge drops="<<bridge.drops.load()<<" at "<<source<<" to "<<destination<<", drift "<<drift<<"\n";
            check(std::abs(hz-440)<1,"resampled pitch");check(bridge.drops.load()==0,"clock mismatch dropout");
        }
    }
    std::cout<<"Windows bridge: stereo, pitch, rate conversion and +/-180 ppm clock mismatch on five rate pairs.\n";
}
int wmain(int argc,wchar_t** argv){
    if(argc==2&&std::wstring(argv[1])==L"--share-loopback")return sharing_test::test();
    if(argc==2&&std::wstring(argv[1])==L"--windows-output"){
        CoInitializeEx(nullptr,COINIT_MULTITHREADED);
        std::vector<playback::Device> endpoints;auto hr=playback::devices(endpoints);
        std::cout<<"Windows playback devices: "<<endpoints.size()<<" (enumeration HRESULT 0x"<<std::hex<<hr<<").\n";
        int passed=0;
        for(auto id:{std::wstring(L"@default"),endpoints.empty()?std::wstring():endpoints.front().id}){
            if(id.empty())continue;playback::WindowsOutput sink;
            hr=sink.open(id.c_str(),48000,64);
            if(FAILED(hr)){std::cout<<"Open failed: 0x"<<std::hex<<hr<<"\n";continue;}
            float silent[480]{};for(int i=0;i<30;i++){sink.bridge.push(silent,silent,480);Sleep(10);}
            if(SUCCEEDED(sink.fault.load()))++passed;std::cout<<"WASAPI render period: "<<sink.quantumMs<<" ms.\n";sink.stop();
        }
        std::cout<<"Silent hardware playback routes opened: "<<passed<<"\n";CoUninitialize();return passed==2?0:2;
    }
    if(argc==3&&std::wstring(argv[1])==L"--hardware")return hardware(argv[2]);
    try{_mm_setcsr(_mm_getcsr()|0x8040);convolutionTest();routingTest();concurrencyTest();formatTest();smallBufferTest();hostIntegrationTest();bridgeTest();benchmark<32>();benchmark<64>();benchmark<32>(true);return 0;}
    catch(const std::exception& e){std::cerr<<"FAILED: "<<e.what()<<"\n";return 1;}
}
