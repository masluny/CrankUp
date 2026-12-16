// C interface between CrankUp and its audio host: CoreAudio on macOS (host.cpp, for the Swift and
// Rune apps), ASIO on Windows (windows/src/rune_host.cpp, for the Rune app). All functions are
// called from the UI thread; audio runs on the device's I/O thread.
#pragma once
#ifdef __cplusplus
extern "C" {
#endif

// Up to eight parameters per effect, in catalogue order; unused ones are zero.
typedef struct { int id, kind, enabled; float a, b, c, d, e, f, g, h; } CrankSpec;

typedef struct {
    unsigned id;
    char name[128];
    char uid[256];
    int inputs, outputs;
    double rate;
    int minFrames, maxFrames;
} CrankDevice;

typedef struct {
    float inputPeak, outputPeak, load;   // peaks since the last call; load = callback time / buffer time
    int overruns, overloads;             // own budget overruns, CoreAudio processor overloads
    int blocks;                          // callbacks since start
    int running, lost;                   // lost: the device disappeared or changed its sample rate
    double rate;
    int frames;
    double latencyMs;                    // device-reported round trip: buffers, safety offsets, converters
} CrankMetrics;

int crank_devices(CrankDevice* out, int capacity);
unsigned crank_default_device(int input);
// inputDevice 0 runs without input (silence). Returns 1 on success, 0 with crank_error() set.
int crank_start(unsigned inputDevice, int inputChannel, unsigned outputDevice, int firstOutput, int frames);
void crank_stop(void);
int crank_graph(const CrankSpec* specs, int count, float inputDb, float outputDb, int bypass);
int crank_impulse(int id, const float* samples, int count, int rate);
void crank_metrics(CrankMetrics* out);
const char* crank_error(void);

// Player tools. They work whether or not audio is running; the looper's memory is set up by crank_start.
typedef struct {
    int state;            // 0 empty, 1 recording, 2 playing, 3 overdubbing, 4 stopped
    int length, position; // frames
    int layers, reverse, half, canUndo, canRedo;
    double rate;
} CrankLooper;
// 1 record/overdub, 2 play/stop, 3 undo, 4 redo, 5 clear, 6 reverse, 7 half speed.
void crank_looper(int command);
void crank_looper_level(float db);
void crank_looper_status(CrankLooper* out);
void crank_metronome(int on, float bpm, int beats, float volumeDb);
int crank_metronome_beat(void);
void crank_mute(int on);
// The newest `count` samples of the guitar input and the mono output (either pointer may be null).
int crank_scope(float* input, float* output, int count);
// Pitch of the guitar input in Hz (0 without a clear note) and its clarity 0..1.
float crank_tuner(float* clarity);
// Recording: frames are queued as left, right, dry guitar. Returns frames copied; *dropped counts lost frames.
void crank_capture(int on);
int crank_capture_read(float* dest, int maxFrames, int* dropped);

#ifdef _WIN32
// Opens an ASIO driver's own control panel (buffer size, clock), from the Windows host. Returns 0
// for a device that is not an ASIO driver.
int crank_panel(unsigned device);
#endif

#ifdef __cplusplus
}
#endif
