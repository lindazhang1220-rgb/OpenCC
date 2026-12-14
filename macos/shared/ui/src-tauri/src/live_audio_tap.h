// Included by live_audio_sources.m so the list and tap use exactly the same
// process identity rules. Never resolve an input by the displayed label.
#import <AudioToolbox/AudioToolbox.h>
#import <AVFoundation/AVFoundation.h>
#import <CoreAudio/AudioHardwareTapping.h>
#import <CoreAudio/CATapDescription.h>
#include <stdatomic.h>
#include <math.h>
#include "../../../../../integrations/vlc/streaming/pcm_tap_ring.h"

// Only when the user opted in, mirror the exact accepted PCM into a
// bounded SPSC buffer. No disk I/O, locks or allocation in the HAL callback.
#define RECORD_FLOATS (1u << 19)
typedef struct {
    atomic_uint head, tail;
    float data[RECORD_FLOATS];
} RecordingQueue;

typedef struct LiveTap {
    struct LiveTap *parent, **lanes;
    NSUInteger laneCount;
    atomic_int_fast64_t mixStart, mixStop;
    // Mixer thread only. Includes idle time before the first real signal.
    int64_t mixCursor;
    RecordingQueue *recording;
    struct opencc_mapping map;
    struct opencc_pcm_ring *ring;
    AudioObjectID taps[32], aggregate;
    UInt32 tapCount, channels;
    AudioDeviceIOProcID proc;
    CFStringRef source;
    CFDictionaryRef members, output, input, file, browser;
    pid_t playerPID;
    bool requested;
    AudioUnit inputUnit;
    float *inputSamples;
    float *lead;
    UInt32 leadHead, leadFrames;
    bool heard;
    UInt32 inputCapacity;
    UInt32 rate;
    atomic_bool cancelled, failed, publishing, inputSignal;
    atomic_uint_fast64_t frames;
    bool running;
} LiveTap;
// One bounded SPSC queue per explicit source. Only the capture owner mixes
// and publishes to the existing SDK ring and recording queue. No real-time
// callback allocates memory, takes locks or calls the encoder.
#include <CoreAudio/HostTime.h>

static int64_t meetingNowUs(void) {
    return (int64_t)(AudioConvertHostTimeToNanos(AudioGetCurrentHostTime()) / 1000);
}
static bool meetingBound(LiveTap *t);
static bool meetingOpen(LiveTap *t, int64_t session, int *failure);
static bool meetingAcceptsInput(LiveTap *t);
static void meetingDetach(LiveTap *t);
static void meetingRelease(LiveTap *t);


// Before starting, find the selected launch's output clients. Afterwards,
// validate the bound object IDs and process births independently of whether
// those clients are currently sending samples. Pausing must not invalidate a
// surviving client. A replacement audio helper is still a different binding.
static NSDictionary *applicationClients(NSString *source, NSDictionary *bound) {
    if (![source hasPrefix:@"app:"]) return nil;
    NSMutableDictionary *matches = [NSMutableDictionary dictionary];
    for (NSNumber *n in readIDs(kAudioObjectSystemObject, kAudioHardwarePropertyProcessObjectList,
                                 kAudioObjectPropertyScopeGlobal)) {
        AudioObjectID object = n.unsignedIntValue;
        pid_t pid = 0, after = 0;
        struct proc_bsdinfo a, b;
        if (!readProperty(object, kAudioProcessPropertyPID, &pid, sizeof(pid)) || !identity(pid, &a)) continue;
        NSString *prior = bound[n];
        if (prior) {
            if (![prior isEqual:processKey(&a)]) return nil;
        } else {
            UInt32 running = 0;
            if (!readProperty(object, kAudioProcessPropertyIsRunningOutput, &running, sizeof(running))) continue;
            if (!running && !readIDs(object, kAudioProcessPropertyDevices, kAudioObjectPropertyScopeOutput).count) continue;
        }
        if (![source isEqual:applicationFor(pid)[@"id"]]) continue;
        if (!readProperty(object, kAudioProcessPropertyPID, &after, sizeof(after)) || after != pid ||
            !identity(pid, &b) || ![processKey(&a) isEqual:processKey(&b)]) return nil;
        matches[n] = processKey(&a);
    }
    return matches.count ? [matches copy] : nil;
}

static NSDictionary *selectedClients(NSString *source) {
    return applicationClients(source,nil);
}

static LiveTap *newTap(NSString *source) {
    LiveTap *t = calloc(1,sizeof(*t));
    if (!t) return NULL;
    atomic_init(&t->cancelled,false);
    atomic_init(&t->publishing,false);
    atomic_init(&t->inputSignal,false);
    atomic_init(&t->failed,false);
    atomic_init(&t->frames,0);
    atomic_init(&t->mixStart,0);
    atomic_init(&t->mixStop,0);
    t->source = CFBridgingRetain(source);
    return t;
}

#include "live_local_media.h"
#include "live_browser.h"

static bool stillBound(LiveTap *t) {
    if (atomic_load(&t->cancelled) || atomic_load(&t->failed)) return false;
    if (t->lanes) return meetingBound(t);
    if (t->browser && (!t->playerPID || !sameBrowser(t))) return false;
    if (t->file) return [(__bridge NSDictionary *)t->members isEqual:fileClients(t)];
    NSString *key = (__bridge NSString *)t->source;
    if (t->input) {
        NSDictionary *input = (__bridge NSDictionary *)t->input;
        if (![input isEqual:selectedInput(key)]) return false;
        if (!t->inputUnit) return true;
        AudioDeviceID device = kAudioObjectUnknown;
        UInt32 bytes = sizeof(device);
        return AudioUnitGetProperty(t->inputUnit,kAudioOutputUnitProperty_CurrentDevice,
                                     kAudioUnitScope_Global,0,&device,&bytes) == noErr &&
               bytes == sizeof(device) && device == [input[@"device"] unsignedIntValue];
    }
    if (t->output) return [(__bridge NSDictionary *)t->output isEqual:selectedOutput(key)];
    NSDictionary *bound = (__bridge NSDictionary *)t->members;
    return bound.count && sameRunningApplication(key) && [bound isEqual:applicationClients(key,bound)];
}

LiveTap *opencc_live_bind(const char *key) {
    @autoreleasepool {
        NSString *source = [NSString stringWithUTF8String:key];
        // Opening a model can outlive the browser's original audio client.
        // Bind the app launch now. Resolve its audio clients in the capture
        // thread only after the worker is ready, even if audio is playing.
        NSDictionary *output = selectedOutput(source);
        NSDictionary *input = selectedInput(source);
        if (!output && !input && !sameRunningApplication(source)) return NULL;
        LiveTap *t = newTap(source);
        if (!t) return NULL;
        t->output = CFBridgingRetain(output);
        t->input = CFBridgingRetain(input);
        t->channels = (input || output) ? [(input ?: output)[@"channels"] unsignedIntValue] : 2;
        return t;
    }
}

// Only the capture thread may promote an unbound launch to its first
// concrete set of audio clients. Never create a process tap with an empty set.
int opencc_live_resolve_app(LiveTap *t) {
    @autoreleasepool {
        if (atomic_load(&t->cancelled) || atomic_load(&t->failed)) return -1;
        if (t->lanes || t->input || t->output || t->members) return 1;
        NSString *key = (__bridge NSString *)t->source;
        if (!sameRunningApplication(key)) return -1;
        NSDictionary *members = selectedClients(key);
        if (!members.count) return 0;
        if (!sameRunningApplication(key) || atomic_load(&t->cancelled)) return -1;
        t->members = CFBridgingRetain(members);
        return 1;
    }
}

// One tap per output stream. An empty exclusion list is permitted only
// together with the explicit device UID and stream index. Reject a global
// description or a partial match rather than widening the user's selection.
static bool matchesScope(LiveTap *t, CATapDescription *desc, NSUInteger index) {
    if (!desc || !desc.privateTap || desc.muteBehavior != CATapUnmuted) return false;
    if (@available(macOS 26.0, *)) {
        if (desc.processRestoreEnabled || desc.bundleIDs.count) return false;
    }
    if (t->output) {
        NSDictionary *output = (__bridge NSDictionary *)t->output;
        return index < [output[@"streams"] count] && desc.exclusive && !desc.mixdown &&
               !desc.processes.count && [desc.deviceUID isEqual:output[@"uid"]] &&
               [desc.stream isEqual:@(index)];
    }
    NSArray *clients = [(__bridge NSDictionary *)t->members allKeys];
    return index == 0 && !desc.exclusive && clients.count &&
           [[NSSet setWithArray:clients] isEqualToSet:[NSSet setWithArray:desc.processes]];
}

static CATapDescription *tapDescription(LiveTap *t, NSUInteger index) {
    CATapDescription *desc;
    if (t->output) {
        NSDictionary *output = (__bridge NSDictionary *)t->output;
        if (![output[@"uid"] length] || index >= [output[@"streams"] count]) return nil;
        desc = [[CATapDescription alloc] initExcludingProcesses:@[] andDeviceUID:output[@"uid"] withStream:index];
    } else {
        NSArray *clients = [(__bridge NSDictionary *)t->members allKeys];
        if (!clients.count || index != 0) return nil;
        desc = [[CATapDescription alloc] initStereoMixdownOfProcesses:clients];
    }
    desc.name = @"OpenCC Live";
    desc.privateTap = YES;
    desc.muteBehavior = CATapUnmuted;
    if (@available(macOS 26.0, *)) desc.processRestoreEnabled = NO;
    return matchesScope(t,desc,index) ? desc : nil;
}

// Core Audio's RT callback does not call AppKit, query processes, allocate,
// wait on the decoder or touch output audio. Commit only whole PCM slots.
bool opencc_live_record_begin(LiveTap *t) {
    if (t->running || t->recording || atomic_load(&t->cancelled)) return false;
    t->recording = calloc(1,sizeof(RecordingQueue));
    if (!t->recording) return false;
    atomic_init(&t->recording->head,0);
    atomic_init(&t->recording->tail,0);
    return true;
}

static bool queueAudio(RecordingQueue *q, const void *data, UInt32 n) {
    unsigned head = atomic_load_explicit(&q->head,memory_order_relaxed);
    unsigned used = head - atomic_load_explicit(&q->tail,memory_order_acquire);
    if (used > RECORD_FLOATS || n > RECORD_FLOATS - used) return false;
    unsigned at = head % RECORD_FLOATS, a = MIN(n,RECORD_FLOATS - at);
    memcpy(q->data+at,data,a*sizeof(float));
    if (a<n) memcpy(q->data,(const float *)data+a,(n-a)*sizeof(float));
    atomic_store_explicit(&q->head,head+n,memory_order_release);
    return true;
}

// Read only complete frames. The rate is published before the first head.
uint32_t opencc_live_record_read(LiveTap *t, float *out, uint32_t cap, uint32_t *rate, uint32_t *channels) {
    RecordingQueue *q = t->recording;
    unsigned tail = atomic_load_explicit(&q->tail,memory_order_relaxed);
    unsigned available = atomic_load_explicit(&q->head,memory_order_acquire) - tail;
    if (!available) return 0;
    *channels=t->channels;
    *rate=t->rate;
    unsigned n=MIN(cap,available);
    n -= n % t->channels;
    unsigned at = tail % RECORD_FLOATS, a = MIN(n, RECORD_FLOATS-at);
    memcpy(out, q->data+at, a*sizeof(float));
    if (a<n) memcpy(out+a, q->data, (n-a)*sizeof(float));
    atomic_store_explicit(&q->tail,tail+n,memory_order_release);
    return n;
}

static void describePacket(struct opencc_pcm_slot *s, LiveTap *t, UInt32 n, int64_t start) {
    s->output_pts_us = s->callback_us = s->callback_qpc_us = start;
    s->sample_rate = t->rate;
    s->channels = t->channels;
    s->fourcc = UINT32_C(0x32336c66); // fl32
    s->frames = n;
    s->flags = 0;
    s->bytes = n * t->channels * sizeof(float);
}

static bool publishAccepted(LiveTap *t, struct opencc_pcm_slot *s) {
    if (t->recording && !queueAudio(t->recording,s->pcm,s->frames*s->channels)) {
        atomic_store(&t->failed,true);
        opencc_increment(&t->ring->drops);
        return false;
    }
    // Do not confuse the first delivered frame with a non-silent input.
    // The callback already accepted this block. Leave audio and clocks intact,
    // and stop inspecting samples after the first signal above PCM16 dither.
    if (t->input && !t->parent && !atomic_load_explicit(&t->inputSignal,memory_order_relaxed)) {
        const float *pcm = (const float *)s->pcm;
        for (UInt32 i=0; i<s->frames*s->channels; ++i) {
            if (isfinite(pcm[i]) && fabsf(pcm[i]) > 1.0f/32768) {
                atomic_store(&t->inputSignal,true);
                break;
            }
        }
    }
    UInt32 frames = s->frames;
    opencc_increment(&t->ring->head);
    atomic_fetch_add(&t->frames,frames);
    return true;
}

static bool publishPacket(LiveTap *t, struct opencc_pcm_slot *s) {
    // Mark the first packet before checking cancellation. If a stop sees
    // no publication, even a callback in progress cannot enqueue late PCM.
    if (!atomic_load_explicit(&t->publishing,memory_order_relaxed))
        atomic_store(&t->publishing,true);
    if (atomic_load(&t->cancelled)) return false;
    return publishAccepted(t,s);
}

// A silent application may deliver full buffers of zeros before playback.
// Keep the existing half-second lead for captions, without advancing ASR.
// Never trim the timeline of a recording, a meeting lane or a device mix.
static bool preparePlaybackLead(LiveTap *t) {
    bool appCaptions = t->members && !t->parent && !t->lanes &&
                       !t->recording && !t->input && !t->output;
    if (!appCaptions && !t->browser && !t->file) return true;
    if (t->channels != 2 || t->rate < 8000 || t->rate > 192000 || t->lead) return false;
    t->lead = calloc(2*(t->rate/2), sizeof(float));
    return t->lead != NULL;
}

static bool publishLead(LiveTap *t, int64_t first) {
    const UInt32 capacity = t->rate / 2;
    const UInt32 stride = t->channels * sizeof(float);
    struct opencc_pcm_ring *ring = t->ring;
    UInt32 at = (t->leadHead + capacity - t->leadFrames) % capacity;
    // Use one origin for every packet. Subtracting the rounded remaining
    // duration separately can shift intermediate timestamps by a microsecond.
    const int64_t origin = first - (int64_t)t->leadFrames * 1000000 / t->rate;
    UInt32 emitted = 0;
    while (t->leadFrames) {
        // A meeting drains only up to its frozen stop timestamp, even if
        // the first sound was in the final, not-yet-published mix block.
        if (!t->lanes && atomic_load(&t->cancelled)) return false;
        UInt32 n = MIN(t->leadFrames,MIN(capacity-at,OPENCC_PCM_BYTES/stride));
        uint32_t head = (uint32_t)opencc_load(&ring->head);
        if (head - (uint32_t)opencc_load(&ring->tail) >= OPENCC_PCM_SLOTS) goto overflow;
        struct opencc_pcm_slot *s = &ring->slots[head % OPENCC_PCM_SLOTS];
        describePacket(s,t,n,origin + (int64_t)emitted * 1000000 / t->rate);
        memcpy(s->pcm,t->lead + t->channels*at,s->bytes);
        if (!(t->lanes ? publishAccepted(t,s) : publishPacket(t,s))) return false;
        emitted += n;
        t->leadFrames -= n;
        at = (at+n) % capacity;
    }
    return true;
overflow:
    atomic_store(&t->failed,true);
    opencc_increment(&ring->drops);
    return false;
}

static UInt32 keepLead(LiveTap *t, const AudioBufferList *list, UInt32 count) {
    const float *left = list->mBuffers[0].mData;
    UInt32 stride = list->mBuffers[0].mNumberChannels;
    const float *right = stride == 2 ? left+1 : list->mBuffers[1].mData;
    const UInt32 capacity = t->rate / 2;
    for (UInt32 i=0; i<count; ++i) {
        float a = left[i*stride], b = right[i*stride];
        if (!isfinite(a) || !isfinite(b)) { atomic_store(&t->failed,true); return count; }
        if (fabsf(a) > 1.0f/32768 || fabsf(b) > 1.0f/32768) return i;
        t->lead[2*t->leadHead] = a;
        t->lead[2*t->leadHead+1] = b;
        t->leadHead = (t->leadHead+1) % capacity;
        if (t->leadFrames < capacity) ++t->leadFrames;
    }
    return count;
}

static OSStatus tapInput(AudioDeviceID device, const AudioTimeStamp *now, const AudioBufferList *list,
                         const AudioTimeStamp *when, AudioBufferList *output,
                         const AudioTimeStamp *outTime, void *context) {
    (void)device; (void)now; (void)when; (void)output; (void)outTime;
    LiveTap *t = context;
    if (atomic_load(&t->cancelled) || atomic_load(&t->failed)) return noErr;
    if (!list || !list->mNumberBuffers) return noErr;
    const UInt32 channels = t->channels;
    UInt32 count = 0, total = 0;
    if (!list->mBuffers[0].mDataByteSize) return noErr;
    // HAL can supply one interleaved buffer, planar data or one group
    // per hardware stream. Preserve each channel once in the worker slot.
    for (UInt32 i = 0; i < list->mNumberBuffers; i++) {
        const AudioBuffer *buf = &list->mBuffers[i];
        if (!buf->mData || !buf->mNumberChannels || buf->mNumberChannels > channels - total ||
            !buf->mDataByteSize || buf->mDataByteSize % (sizeof(float) * buf->mNumberChannels)) {
            atomic_store(&t->failed,true);
            return noErr;
        }
        UInt32 n = buf->mDataByteSize / (sizeof(float) * buf->mNumberChannels);
        if (i && n != count) {
            atomic_store(&t->failed,true);
            return noErr;
        }
        total += buf->mNumberChannels;
        count = n;
    }
    if (total != channels) {
        atomic_store(&t->failed,true);
        return noErr;
    }
    const UInt32 stride = sizeof(float) * channels;
    int64_t end = opencc_monotonic_us();
    if (t->parent) {
        if (!atomic_load(&t->parent->mixStart) || atomic_load(&t->parent->cancelled)) return noErr;
        if (!when || !(when->mFlags & kAudioTimeStampHostTimeValid)) {
            atomic_store(&t->failed,true);
            return noErr;
        }
        end=(int64_t)(AudioConvertHostTimeToNanos(when->mHostTime)/1000)+(int64_t)count*1000000/t->rate;
    }
    struct opencc_pcm_ring *ring = t->ring;
    UInt32 base = 0;
    if (t->lead && !t->heard) {
        base = keepLead(t,list,count);
        if (base == count || !publishLead(t,end - (int64_t)(count-base)*1000000/t->rate)) return noErr;
        t->heard = true;
    }
    while (base < count) {
        UInt32 n = count - base;
        if (n > OPENCC_PCM_BYTES / stride) n = OPENCC_PCM_BYTES / stride;
        uint32_t head = (uint32_t)opencc_load(&ring->head);
        if (head - (uint32_t)opencc_load(&ring->tail) >= OPENCC_PCM_SLOTS) {
            atomic_store(&t->failed,true);
            opencc_increment(&ring->drops);
            break;
        }
        struct opencc_pcm_slot *s = &ring->slots[head % OPENCC_PCM_SLOTS];
        describePacket(s,t,n,end - (int64_t)(count - base) * 1000000 / t->rate);
        if (list->mNumberBuffers == 1) {
            memcpy(s->pcm, (const uint8_t *)list->mBuffers[0].mData + base * stride, s->bytes);
        } else {
            float *dst = (float *)s->pcm;
            UInt32 offset = 0;
            for (UInt32 j = 0; j < list->mNumberBuffers; j++) {
                const AudioBuffer *buf = &list->mBuffers[j];
                const UInt32 width = buf->mNumberChannels;
                const float *src = (const float *)buf->mData + base * width;
                for (UInt32 i = 0; i < n; i++) {
                    for (UInt32 c = 0; c < width; c++) dst[i*channels+offset+c] = src[i*width+c];
                }
                offset += width;
            }
        }
        if (!publishPacket(t,s)) break;
        base += n;
    }
    return noErr;
}

#include "live_audio_input.h"

static bool attachRing(LiveTap *t, int64_t session) {
    if (t->parent) {
        t->ring=calloc(1,sizeof(*t->ring));
        return t->ring != NULL;
    }
    if (!opencc_mapping_open(&t->map, OPENCC_MAPPING_PCM, opencc_process_id(), session,
                             sizeof(struct opencc_pcm_ring), false)) return false;
    struct opencc_pcm_ring *ring = t->map.view;
    if (ring->version != OPENCC_PCM_VERSION || !opencc_acquire_producer(&ring->producer)) return false;
    t->ring = ring;
    return true;
}

void opencc_live_cancel(LiveTap *t) {
    if (t->lanes) {
        int_fast64_t empty=0;
        atomic_compare_exchange_strong(&t->mixStop,&empty,meetingNowUs());
    }
    atomic_store(&t->cancelled,true);
    for (NSUInteger i=0;i<t->laneCount;++i) atomic_store(&t->lanes[i]->cancelled,true);
}

bool opencc_live_cancelled_before_pcm(LiveTap *t) {
    return atomic_load(&t->cancelled) && !atomic_load(&t->publishing);
}

// Cancellation is allowed from the UI. The owner alone starts, polls,
// detaches and releases this handle. No callback can outlive the mapping.
void opencc_live_detach(LiveTap *t) {
    opencc_live_cancel(t);
    if (t->lanes) meetingDetach(t);
    else if (t->inputUnit) {
        if (t->running) AudioOutputUnitStop(t->inputUnit);
        AudioUnitUninitialize(t->inputUnit);
        AudioComponentInstanceDispose(t->inputUnit);
        t->inputUnit = NULL;
        free(t->inputSamples);
        t->inputSamples = NULL;
    } else if (t->running) AudioDeviceStop(t->aggregate,t->proc);
    if (t->proc) AudioDeviceDestroyIOProcID(t->aggregate,t->proc);
    if (t->aggregate) AudioHardwareDestroyAggregateDevice(t->aggregate);
    while (t->tapCount) AudioHardwareDestroyProcessTap(t->taps[--t->tapCount]);
    if (t->ring) opencc_store(&t->ring->producer,0);
    opencc_mapping_close(&t->map);
    memset(&t->map,0,sizeof(t->map));
    if (!t->parent) t->ring = NULL; // Keep lane packets until the final mix drains.
    t->running = false;
    t->proc = NULL;
    t->aggregate = 0;
}

void opencc_live_release(LiveTap *t) {
    opencc_live_detach(t);
    if (t->lanes) meetingRelease(t);
    if (t->parent) free(t->ring);
    if (t->members) CFRelease(t->members);
    if (t->output) CFRelease(t->output);
    if (t->input) CFRelease(t->input);
    if (t->file) CFRelease(t->file);
    if (t->browser) CFRelease(t->browser);
    CFRelease(t->source);
    free(t->lead);
    free(t->recording);
    free(t);
}

int opencc_live_start(LiveTap *t, int64_t session) {
    @autoreleasepool {
        if (!stillBound(t) || t->ring || !attachRing(t,session)) return 1;
        if (t->lanes) {
            int failure=1;
            return meetingOpen(t,session,&failure) ? 0 : failure;
        }
        if (t->input) return startSelectedInput(t);
        if (![NSBundle.mainBundle objectForInfoDictionaryKey:@"NSAudioCaptureUsageDescription"]) return 3;
        NSDictionary *output = (__bridge NSDictionary *)t->output;
        const NSUInteger count = output ? [output[@"streams"] count] : 1;
        if (!count || count > 32) return 1;
        NSMutableArray *subtaps = [NSMutableArray arrayWithCapacity:count];
        for (NSUInteger i = 0; i < count; ++i) {
            CATapDescription *desc = tapDescription(t,i);
            if (!desc || !stillBound(t)) return 1;
            AudioObjectID tap = kAudioObjectUnknown;
            OSStatus result = AudioHardwareCreateProcessTap(desc,&tap);
            if (result != noErr || !tap) return result == kAudioDevicePermissionsError ? 2 : 3;
            t->taps[t->tapCount++] = tap;
            if (atomic_load(&t->cancelled)) return 1;
            NSString *uid = readString(tap,kAudioTapPropertyUID);
            if (!uid.length || !matchesScope(t,desc,i) || !stillBound(t)) return 1;
            AudioStreamBasicDescription fmt = {0};
            UInt32 channels = output ? [output[@"widths"][i] unsignedIntValue] : 2;
            if (!readProperty(tap,kAudioTapPropertyFormat,&fmt,sizeof(fmt)) ||
                fmt.mFormatID != kAudioFormatLinearPCM || !(fmt.mFormatFlags & kAudioFormatFlagIsFloat) ||
                (fmt.mFormatFlags & kAudioFormatFlagIsBigEndian) || fmt.mBitsPerChannel != 32 ||
                fmt.mChannelsPerFrame != channels || !isfinite(fmt.mSampleRate) ||
                fmt.mSampleRate < 8000 || fmt.mSampleRate > 192000 ||
                (output && fmt.mSampleRate != [output[@"rate"] unsignedIntValue])) return 3;
            t->rate = (UInt32)fmt.mSampleRate;
            [subtaps addObject:@{@kAudioSubTapUIDKey:uid, @kAudioSubTapDriftCompensationKey:@YES}];
        }
        if (!preparePlaybackLead(t)) return 1;
        // Private, input only. Never add a physical device as an input,
        // redirect playback, or change the user's system default.
        NSDictionary *description = @{
            @kAudioAggregateDeviceNameKey: @"OpenCC Live",
            @kAudioAggregateDeviceUIDKey: NSUUID.UUID.UUIDString,
            @kAudioAggregateDeviceIsPrivateKey: @YES,
            @kAudioAggregateDeviceIsStackedKey: @NO,
            @kAudioAggregateDeviceTapAutoStartKey: @YES,
            @kAudioAggregateDeviceTapListKey: subtaps
        };
        OSStatus status = AudioHardwareCreateAggregateDevice((__bridge CFDictionaryRef)description,&t->aggregate);
        if (status != noErr) return status == kAudioDevicePermissionsError ? 2 : 3;
        if (atomic_load(&t->cancelled)) return 1;
        status = AudioDeviceCreateIOProcID(t->aggregate,tapInput,t,&t->proc);
        if (status != noErr) return status == kAudioDevicePermissionsError ? 2 : 3;
        if (!stillBound(t)) return 1;
        status = AudioDeviceStart(t->aggregate,t->proc);
        if (status != noErr) return status == kAudioDevicePermissionsError ? 2 : 3;
        t->running = true;
        return 0;
    }
}

// Poll just the published-frame counter while waiting for the first packet.
// The owner still verifies the selected device with opencc_live_bound.
bool opencc_live_input_has_signal(LiveTap *t) {
    return atomic_load(&t->inputSignal);
}

bool opencc_live_has_audio(LiveTap *t) {
    return atomic_load(&t->frames) != 0;
}

// The owner calls this after detaching the unit. Cancellation is the normal
// stop path. A failed render or full ring invalidates delivery even at EOF.
uint64_t opencc_live_finished_frames(LiveTap *t) {
    return t->running || atomic_load(&t->failed) ? 0 : atomic_load(&t->frames);
}

bool opencc_live_bound(LiveTap *t, uint64_t *frames, uint32_t *rate) {
    @autoreleasepool {
        *frames = atomic_load(&t->frames);
        *rate = t->rate;
        return stillBound(t);
    }
}

#include "live_meeting_mix.h"
