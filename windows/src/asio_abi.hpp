// The binary interface of a Windows x64 ASIO driver, shared by the WPF app's host (asio_host.cpp)
// and the Rune app's (rune_host.cpp). No SDK or redistributable driver is bundled.
#pragma once
#include <windows.h>
#include <unknwn.h>
#include <algorithm>
#include <cmath>
#include <cstdint>

namespace {
// COM uses the installed driver's CLSID as its interface ID.
struct ChannelInfo { long channel,input,active,group,type; char name[32]; };
struct Buffer { long input,channel; void* data[2]; };
struct Callbacks {
    void (*switched)(long,long); void (*rateChanged)(double);
    long (*message)(long,long,void*,double*); void* (*timed)(void*,long,long);
};
struct Driver : IUnknown {
    virtual long init(void*)=0; virtual void driverName(char*)=0;
    virtual long version()=0; virtual void errorMessage(char*)=0;
    virtual long start()=0; virtual long stop()=0;
    virtual long channels(long*,long*)=0; virtual long latencies(long*,long*)=0;
    virtual long bufferSize(long*,long*,long*,long*)=0;
    virtual long canRate(double)=0; virtual long getRate(double*)=0; virtual long setRate(double)=0;
    virtual long clocks(void*,long*)=0; virtual long setClock(long)=0;
    virtual long position(void*,void*)=0; virtual long channelInfo(ChannelInfo*)=0;
    virtual long createBuffers(Buffer*,long,long,Callbacks*)=0; virtual long dispose()=0;
    virtual long panel()=0; virtual long future(long,void*)=0; virtual long ready()=0;
};
// Some USB drivers close an invalid OS handle when initialization is denied.
// Only contain STATUS_INVALID_HANDLE at the driver boundary. Keep host
// ownership detached before invoking a vendor destructor.
bool initializeDriver(Driver* driver,HWND parent,long* initialized){
    __try{*initialized=driver->init(parent);return true;}
    __except(GetExceptionCode()==0xC0000008u?EXCEPTION_EXECUTE_HANDLER:EXCEPTION_CONTINUE_SEARCH){return false;}
}
void releaseDriver(Driver* driver){
    __try{driver->Release();}
    __except(GetExceptionCode()==0xC0000008u?EXCEPTION_EXECUTE_HANDLER:EXCEPTION_CONTINUE_SEARCH){}
}
static_assert(sizeof(Buffer)==24 && sizeof(ChannelInfo)==52 && sizeof(void*)==8);
struct Format {
    int type=0;
    bool supported() const {return (type>=16 && type<=20) || (type>=24 && type<=27);}
    static constexpr int paddedScale[4]={1<<15,1<<17,1<<19,1<<23};
    float read(const void* ptr,int i) const noexcept {
        switch(type) {
        case 16: return static_cast<const int16_t*>(ptr)[i]*(1.f/32768.f);
        case 17: {auto p=static_cast<const uint8_t*>(ptr)+3*i;int x=p[0]|(p[1]<<8)|(p[2]<<16);
            return float(x-(x&0x800000?0x1000000:0))*(1.f/8388608.f);}
        case 18: return float(static_cast<const int32_t*>(ptr)[i]*(1./2147483648.));
        case 19: return static_cast<const float*>(ptr)[i];
        case 20: return float(static_cast<const double*>(ptr)[i]);
        default: return float(static_cast<const int32_t*>(ptr)[i])/paddedScale[type-24];}
    }
    void write(void* ptr,int i,float x) const noexcept {
        switch(type) {
        case 16: static_cast<int16_t*>(ptr)[i]=int16_t(std::lrint(x*32767.f));break;
        case 17: {int32_t v=int32_t(std::lrint(x*8388607.f));auto p=static_cast<uint8_t*>(ptr)+3*i;
            p[0]=uint8_t(v);p[1]=uint8_t(v>>8);p[2]=uint8_t(v>>16);break;}
        case 18: static_cast<int32_t*>(ptr)[i]=int32_t(double(x)*2147483647.);break;
        case 19: static_cast<float*>(ptr)[i]=x;break;
        case 20: static_cast<double*>(ptr)[i]=x;break;
        default: static_cast<int32_t*>(ptr)[i]=int32_t(std::lrint(x*(paddedScale[type-24]-1)));break;}
    }
};
// The buffer size nearest `requested` that the driver allows, else its preferred one.
int selectFrames(int requested,long lo,long hi,long preferred,long step){
    if(requested<=0||lo<1||hi<lo||preferred<lo||preferred>hi||hi>32768||step==0||step< -1)
        return int(preferred);
    long wanted=std::clamp(long(requested),lo,hi);
    if(step==-1){
        long frames=lo;
        while(frames<wanted && frames<=hi/2)frames*=2;
        return int(frames>=wanted?frames:preferred);
    }
    long long frames=lo+((wanted-lo+static_cast<long long>(step)-1)/step)*step;
    return int(frames<=hi?frames:preferred);
}
} // namespace
