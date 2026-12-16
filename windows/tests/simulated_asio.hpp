#pragma once
// In-process test double. It exercises the actual host entry points, double
// buffers, input selection, sample conversion, notifications and shutdown.
struct SimulatedDriver final : Driver {
    std::array<std::array<std::array<float,64>,2>,3> samples{};
    bool active=false,disposed=false,released=false;
    bool allowShort=false;
    std::vector<long> attempts;
    long inputIndex=-1,outputIndex=-1;
    Callbacks* cb=nullptr;
    HRESULT STDMETHODCALLTYPE QueryInterface(REFIID,void**)override{return E_NOINTERFACE;}
    ULONG STDMETHODCALLTYPE AddRef()override{return 1;}
    ULONG STDMETHODCALLTYPE Release()override{released=true;return 0;}
    long init(void*)override{return 1;}
    void driverName(char* p)override{strcpy_s(p,32,"Simulated ASIO");}
    long version()override{return 2;}
    void errorMessage(char* p)override{p[0]=0;}
    long start()override{active=true;return 0;}
    long stop()override{active=false;return 0;}
    long channels(long* in,long* out)override{*in=*out=2;return 0;}
    long latencies(long* in,long* out)override{*in=80;*out=96;return 0;}
    long bufferSize(long* lo,long* hi,long* pref,long* step)override{*lo=32;*hi=1024;*pref=64;*step=-1;return 0;}
    long canRate(double r)override{return r==48000?0:-1;}
    long getRate(double* r)override{*r=48000;return 0;}
    long setRate(double)override{return -1;}
    long clocks(void*,long*)override{return -1;}
    long setClock(long)override{return -1;}
    long position(void*,void*)override{return -1;}
    long channelInfo(ChannelInfo* info)override{info->type=19;strcpy_s(info->name,32,info->channel?"Instrument":"Mic");return 0;}
    long createBuffers(Buffer* b,long count,long frames,Callbacks* registered)override{
        attempts.push_back(frames);
        if(count!=3||(frames!=64&&!(allowShort&&frames==32)))return -1;
        inputIndex=b[0].channel;outputIndex=b[1].channel;
        if(b[2].channel!=outputIndex+1)return -1;
        for(int k=0;k<3;++k)for(int phase=0;phase<2;++phase)b[k].data[phase]=samples[k][phase].data();
        cb=registered;return 0;
    }
    long dispose()override{disposed=true;return 0;}
    long panel()override{return 0;}
    long future(long,void*)override{return -1;}
    long ready()override{return 0;}
};
