// Blood supplies all notes, envelopes and scheduling. The phone renders each
// strike to a mono buffer, leaving the audio thread independent of the game.
#import <AVFoundation/AVFoundation.h>
#import <QuartzCore/QuartzCore.h>

static AVAudioEngine *engine;
static AVAudioFormat *format;
static NSMutableArray<AVAudioPlayerNode *> *players;
static struct Voice { float attack, decay, curve; int wave; } voices[24];
static int count;

#ifdef STRATA_PROBE
static unsigned scheduled;
unsigned probe_scheduled(void) { return scheduled; }
#endif

uint32_t pdb_sound_time(void) { return (uint32_t)(uint64_t)(CACurrentMediaTime()*44100); }
uint64_t pdb_synths_new(void) {
    if (count >= 24) abort();
    return ++count;
}
uint64_t pdb_synths_envelope(uint64_t s) { return s; }
void pdb_envelopes_set_curvature(uint64_t s,float c) { voices[s-1].curve = c; }
void pdb_synths_set_attack_time(uint64_t s,float t) { voices[s-1].attack = t; }
void pdb_synths_set_decay_time(uint64_t s,float t) { voices[s-1].decay = t; }
// All Blood notes decay to zero without a sustained portion.
void pdb_synths_set_release_time(uint64_t s,float t) {}
void pdb_synths_set_sustain_level(uint64_t s,float t) {}
void pdb_synths_set_waveform(uint64_t s,int wave) { voices[s-1].wave = wave; }
void pdb_synths_stop(uint64_t s) { [players[s-1] stop]; }

void journey_quiet(void) {
    for (AVAudioPlayerNode *player in players) [player stop];
    [engine pause];
}
void audio_reset(void) {
    journey_quiet();
    players = nil;
    engine = nil;
    count = 0;
}
void pdb_synths_play_note(uint64_t s,float hz,float gain,float seconds,uint32_t when) {
    if (!engine) {
        engine = [AVAudioEngine new];
        players = [NSMutableArray new];
        format = [[AVAudioFormat alloc] initStandardFormatWithSampleRate:44100 channels:1];
        for (int i=0; i<count; i++) {
            AVAudioPlayerNode *node = [AVAudioPlayerNode new];
            [players addObject:node];
            [engine attachNode:node];
            [engine connect:node to:engine.mainMixerNode format:format error:nil];
        }
    }
    if (!engine.running && ![engine startAndReturnError:nil]) {
#ifdef STRATA_PROBE
        abort();
#else
        return;
#endif
    }
    struct Voice v = voices[s-1];
    int delay = when ? MAX(0,(int32_t)(when-pdb_sound_time())) : 0;
    int length = seconds*44100;
    AVAudioPCMBuffer *pcm = [[AVAudioPCMBuffer alloc] initWithPCMFormat:format frameCapacity:length+delay];
    pcm.frameLength = length+delay;
    float *samples = pcm.floatChannelData[0];
    memset(samples,0,delay*sizeof(float));
    uint32_t noise = arc4random();
    for (int i=0; i<length; i++) {
        float t = i/44100.f;
        float level = t < v.attack ? t/v.attack : powf(fmaxf(0,(seconds-t)/v.decay),1+4*v.curve);
        noise = noise*1664525u + 1013904223u;
        float signal = v.wave == 3 ? (int32_t)noise/2147483648.f : sinf(2*M_PI*hz*t);
        samples[i+delay] = signal*gain*level*0.22f;
    }
    AVAudioPlayerNode *player = players[s-1];
    // Replace this voice immediately without stopping the node on the game thread.
    [player scheduleBuffer:pcm atTime:nil options:AVAudioPlayerNodeBufferInterrupts completionHandler:nil];
    if (!player.playing) [player playAndReturnError:nil];
#ifdef STRATA_PROBE
    if (!player.playing) abort();
    scheduled++;
#endif
}
