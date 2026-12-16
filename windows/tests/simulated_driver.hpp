#include "simulated_asio.hpp"
void smallBufferTest(){
    check(selectFrames(32,16,2048,256,-1)==32,"power-of-two negotiation");
    check(selectFrames(32,48,192,96,-1)==48,"nonstandard driver minimum");
    check(selectFrames(64,48,288,96,24)==72,"linear driver increments");
    check(selectFrames(32,128,128,128,0)==128 && selectFrames(0,16,2048,256,-1)==256,"fixed and preferred buffers");
    for(bool accepts:{false,true}){
        SimulatedDriver sim;sim.allowShort=accepts;host.driver=&sim;host.info={64,2,2,-1,-1,48000};
        check(fxPrepareSized(1,0,nullptr,32)==1 && fxGraph(nullptr,0,0,0,0)==1 && fxStart()==1,"ASIO 32 start or fallback");
        Info current{};fxInfo(&current);int frames=accepts?32:64;
        check(current.frames==frames&&sim.attempts==(accepts?std::vector<long>{32}:std::vector<long>{32,64}),"incorrect negotiated size");
        for(int i=0;i<128;i++)sim.cb->switched(i%2,1);
        host.audience.bridge.configure(48000,48000,frames,64);
        for(auto mode:{Host::Off,Host::Parallel}){
            host.shareMode=mode;
            for(int phase:{0,1}) {
                auto& input=sim.samples[0][phase];input.fill(0);
                int at=phase?frames-1:0;input[at]=.25f;
                sim.cb->switched(phase,1);
                for(int i=0;i<frames;i++)for(int side=1;side<=2;side++)
                    check(std::abs(sim.samples[side][phase][i]-input[i])<.00001f,"ASIO added a sample or deferred a block");
            }
        }
        fxClose();
    }
    std::cout<<"ASIO 32 accepted / 64 fallback: impulse at exact input sample on both monitor channels, with sharing off and on.\n";
}
void hostIntegrationTest(){
    SimulatedDriver sim;host.driver=&sim;host.info={64,2,4,-1,-1,48000};
    check(fxPrepare(2)==0,"invalid channel accepted");check(fxPrepareRoute(1,3,nullptr)==0,"invalid output pair accepted");
    check(fxPrepareRoute(1,2,nullptr)==1,"prepare failed");
    check(sim.inputIndex==1&&sim.outputIndex==2,"wrong input or output pair");
    check(fxGraph(nullptr,0,0,0,0)==1&&fxStart()==1,"start failed");
    for(int block=0;block<200;++block){int phase=block%2;sim.samples[0][phase].fill(phase?.2f:-.1f);sim.cb->switched(phase,1);}
    for(int j=1;j<3;++j){check(std::abs(sim.samples[j][0][63]+.1f)<1e-5f,"buffer 0 routing");
        check(std::abs(sim.samples[j][1][63]-.2f)<1e-5f,"buffer 1 routing");}
    sim.cb->message(15,0,nullptr,nullptr);sim.cb->message(6,0,nullptr,nullptr);
    Metrics m{};fxMetrics(&m);check(m.resyncs==1&&m.reset==2&&m.inPeak>=.199f,"metrics or ASIO messages failed");
    sim.cb->message(3,0,nullptr,nullptr);fxMetrics(&m);check(m.reset==1,"reset lost");
    Info d{};fxInfo(&d);check(d.inLatency==80&&d.outLatency==96,"driver latency");
    check(fxGraph(nullptr,0,0,-6,0)==1,"share test master");
    sim.samples[0][0].fill(.2f);
    for(int i=0;i<200;i++)sim.cb->switched(0,1);
    for(auto mode:{Host::AudienceOnly,Host::Parallel}){
        host.audience.bridge.configure(48000,48000,64,64);host.shareMode=mode;
        for(int i=0;i<6;i++)sim.cb->switched(0,1);
        float rendered[128];host.audience.bridge.pull(rendered,64);
        for(float value:rendered)check(std::abs(value-.10024f)<.0002f,"share audio ignored Master");
        for(int j=1;j<3;j++)check(std::abs(sim.samples[j][0][63]-(mode==Host::Parallel?.10024f:0.f))<.0002f,"share monitor mode");
        host.audience.fault=E_FAIL;sim.cb->switched(0,1);fxMetrics(&m);
        check((m.reset&8)!=0&&sim.samples[1][0][63]>.1f,"ASIO fallback on endpoint loss");
        check(fxShare(0,0,nullptr)==1,"turn sharing off");
        host.audience.fault=S_OK;
    }
    check(fxShare(1,0,L"missing-device-for-test")==0&&host.shareMode==Host::Off,"invalid share endpoint");
    check(fxGraph(nullptr,0,0,0,0)==1,"restore original master");
    for(int i=0;i<200;i++)sim.cb->switched(0,1);
    check(std::abs(sim.samples[1][0][63]-.2f)<.0001,"ASIO after sharing disabled");
    // Substitute the Windows renderer with a deterministic consumer and verify
    // that the physical ASIO outputs stay silent when playback is redirected.
    host.windows.bridge.configure(48000,48000,64,64);host.external=true;
    for(int i=0;i<6;i++){sim.samples[0][i%2].fill(.2f);sim.cb->switched(i%2,1);}
    for(int j=1;j<3;j++)for(auto& phase:sim.samples[j])for(float v:phase)check(v==0,"double monitoring");
    float stereo[128];host.windows.bridge.pull(stereo,64);
    for(float v:stereo)check(std::abs(v-.2f)<.0001,"Windows route lost guitar signal");
    fxClose();check(!sim.active&&sim.released&&sim.disposed,"host cleanup failed");
    std::cout<<"ASIO host integration: start, two buffers, stereo routing, levels, latency, driver reset and close passed (simulated driver).\n";
}
