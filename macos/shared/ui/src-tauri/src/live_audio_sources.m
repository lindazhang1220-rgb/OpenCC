#import <AppKit/AppKit.h>
#import <CoreAudio/CoreAudio.h>
#import <CommonCrypto/CommonDigest.h>
#include <libproc.h>
#include <string.h>
#include <stdlib.h>
#include <unistd.h>

// Discovery reads HAL metadata only. It must never create an IOProc, a tap,
// an aggregate device, a microphone session or a screen capture session.
static BOOL readProperty(AudioObjectID obj, AudioObjectPropertySelector key,
                         void *result, UInt32 bytes) {
    AudioObjectPropertyAddress at = {key, kAudioObjectPropertyScopeGlobal,
                                     kAudioObjectPropertyElementMain};
    UInt32 actual = bytes;
    return AudioObjectGetPropertyData(obj, &at, 0, NULL, &actual, result) == noErr && actual == bytes;
}

static NSString *readString(AudioObjectID obj, AudioObjectPropertySelector key) {
    CFStringRef text = NULL;
    if (!readProperty(obj, key, &text, sizeof(text))) return nil;
    return CFBridgingRelease(text);
}

static NSArray<NSNumber *> *readIDs(AudioObjectID obj, AudioObjectPropertySelector key,
                                    AudioObjectPropertyScope scope) {
    AudioObjectPropertyAddress at = {key, scope, kAudioObjectPropertyElementMain};
    // A client can terminate or open a new stream between these two reads.
    for (unsigned attempt = 0; attempt < 2; ++attempt) {
        UInt32 bytes = 0;
        if (AudioObjectGetPropertyDataSize(obj, &at, 0, NULL, &bytes) != noErr ||
            bytes > 65536 || bytes % sizeof(AudioObjectID)) return nil;
        if (!bytes) return @[];
        NSMutableData *buffer = [NSMutableData dataWithLength:bytes];
        OSStatus error = AudioObjectGetPropertyData(obj, &at, 0, NULL, &bytes, buffer.mutableBytes);
        if (error == kAudioHardwareBadPropertySizeError) continue;
        if (error != noErr || bytes > buffer.length || bytes % sizeof(AudioObjectID)) return nil;
        const AudioObjectID *ids = buffer.bytes;
        NSMutableArray *result = [NSMutableArray array];
        for (size_t i = 0; i < bytes / sizeof(*ids); i++) {
            if (ids[i] != kAudioObjectUnknown) [result addObject:@(ids[i])];
        }
        return result;
    }
    return nil;
}

static BOOL identity(pid_t pid, struct proc_bsdinfo *info) {
    return pid > 1 && pid != getpid() &&
        proc_pidinfo(pid, PROC_PIDTBSDINFO, 0, info, sizeof(*info)) == sizeof(*info) &&
        info->pbi_pid == (uint32_t)pid && info->pbi_uid == geteuid() && info->pbi_start_tvsec;
}

static NSString *processKey(const struct proc_bsdinfo *info) {
    uint64_t born = info->pbi_start_tvsec * 1000000ULL + info->pbi_start_tvusec;
    return [NSString stringWithFormat:@"app:%u:%llu", info->pbi_pid, (unsigned long long)born];
}

static NSString *binaryPath(pid_t pid) {
    char path[PROC_PIDPATHINFO_MAXSIZE];
    int size = proc_pidpath(pid, path, sizeof(path));
    if (size <= 0 || size >= (int)sizeof(path)) return nil;
    return [NSString stringWithUTF8String:path];
}

// A browser can own several renderer/audio processes. Only climb to a real
// ancestor whose application package contains this particular executable.
// A shell or a launcher is not authority over the apps it started.
static NSDictionary *applicationFor(pid_t pid) {
    struct proc_bsdinfo owner, candidate;
    if (!identity(pid, &owner)) return nil;
    NSString *path = binaryPath(pid);
    if (!path.length) return nil;
    NSString *birth = processKey(&owner);
    NSRunningApplication *app = [NSRunningApplication runningApplicationWithProcessIdentifier:pid];
    pid_t parent = (pid_t)owner.pbi_ppid;
    for (unsigned depth = 0; depth < 12 && parent > 1; depth++) {
        if (parent == getpid()) return nil;
        if (!identity(parent, &candidate)) break;
        NSRunningApplication *ancestor = [NSRunningApplication runningApplicationWithProcessIdentifier:parent];
        NSString *bundle = ancestor.bundleURL.path;
        if (bundle.length && [bundle.pathExtension.lowercaseString isEqual:@"app"] &&
            [path hasPrefix:[bundle stringByAppendingString:@"/Contents/"]]) {
            owner = candidate;
            app = ancestor;
        }
        parent = (pid_t)candidate.pbi_ppid;
    }
    if ([app.bundleIdentifier hasPrefix:@"org.openstems.opencc"] || app.terminated) return nil;
    NSString *label = app.localizedName;
    if (!label.length) label = path.lastPathComponent;
    if (!label.length || !identity(pid, &candidate) || ![birth isEqual:processKey(&candidate)]) return nil;
    if (!identity((pid_t)owner.pbi_pid, &candidate) || ![processKey(&owner) isEqual:processKey(&candidate)]) return nil;
    return @{@"id":processKey(&owner), @"kind":@"application", @"label":label};
}

// Do not expose hardware serials to the WebView or use a label as a key.
static NSString *endpointKey(NSString *direction, AudioObjectID device, NSString *uid) {
    NSData *bytes = [uid dataUsingEncoding:NSUTF8StringEncoding];
    if (!bytes.length || bytes.length > 65536) return nil;
    unsigned char digest[CC_SHA256_DIGEST_LENGTH];
    CC_SHA256(bytes.bytes, (CC_LONG)bytes.length, digest);
    NSMutableString *key = [NSMutableString stringWithFormat:@"%@:%u:", direction, device];
    for (unsigned i = 0; i < sizeof(digest); i++) [key appendFormat:@"%02x", digest[i]];
    return key;
}

static NSString *outputKey(AudioObjectID device, NSString *uid) {
    return endpointKey(@"render",device,uid);
}

// Check the UID, stream layout and direction before exposing a usable endpoint.
static NSDictionary *deviceBinding(AudioObjectID device, NSArray<NSNumber *> *streams,
                                   NSString *uid, AudioObjectPropertyScope scope) {
    if (!uid.length || !streams.count || streams.count > 32) return nil;
    UInt32 total = 0, rate = 0;
    NSMutableArray *widths = [NSMutableArray array];
    for (NSNumber *stream in streams) {
        AudioStreamBasicDescription f = {0};
        if (!readProperty(stream.unsignedIntValue, kAudioStreamPropertyVirtualFormat, &f, sizeof(f))
            || f.mFormatID != kAudioFormatLinearPCM || !isfinite(f.mSampleRate)
            || f.mSampleRate < 8000 || f.mSampleRate > 192000 || f.mSampleRate != (UInt32)f.mSampleRate
            || (rate && f.mSampleRate != rate) || !f.mChannelsPerFrame || f.mChannelsPerFrame > 32 - total) return nil;
        rate = (UInt32)f.mSampleRate;
        total += f.mChannelsPerFrame;
        [widths addObject:@(f.mChannelsPerFrame)];
    }
    if (![uid isEqual:readString(device, kAudioDevicePropertyDeviceUID)] ||
        ![streams isEqual:readIDs(device, kAudioDevicePropertyStreams, scope)]) return nil;
    return @{@"uid":uid, @"device":@(device), @"streams":streams, @"widths":[widths copy],
             @"channels":@(total), @"rate":@(rate)};
}

static NSDictionary *outputBinding(AudioObjectID device, NSArray<NSNumber *> *streams, NSString *uid) {
    return deviceBinding(device,streams,uid,kAudioObjectPropertyScopeOutput);
}

static NSString *liveDeviceUID(AudioObjectID device) {
    UInt32 alive = 0, hidden = 0;
    if (!readProperty(device, kAudioDevicePropertyDeviceIsAlive, &alive, sizeof(alive)) || !alive ||
        !readProperty(device, kAudioDevicePropertyIsHidden, &hidden, sizeof(hidden)) || hidden) return nil;
    return readString(device, kAudioDevicePropertyDeviceUID);
}

static NSDictionary *selectedOutput(NSString *key) {
    if (![key hasPrefix:@"render:"]) return nil;
    // Use the numeric part only as a lookup hint. Recompute and compare
    // the full key, including the UID digest, on every revalidation.
    long long value = [[key componentsSeparatedByString:@":"][1] longLongValue];
    if (value <= 0 || value > UINT32_MAX) return nil;
    AudioObjectID device = (AudioObjectID)value;
    NSString *uid = liveDeviceUID(device);
    if (!uid.length || ![key isEqual:outputKey(device,uid)]) return nil;
    return outputBinding(device, readIDs(device,kAudioDevicePropertyStreams,kAudioObjectPropertyScopeOutput),uid);
}

static AudioObjectID defaultInputDevice(void) {
    AudioObjectID device = kAudioObjectUnknown;
    return readProperty(kAudioObjectSystemObject, kAudioHardwarePropertyDefaultInputDevice,
                        &device, sizeof(device)) ? device : kAudioObjectUnknown;
}

// Even a system-default selection pins the exact endpoint seen in the menu.
// A changed default invalidates the take. A named input is independent of it.
static NSDictionary *selectedInput(NSString *source) {
    BOOL follow = [source hasPrefix:@"default:input:"];
    NSString *key = follow ? [source substringFromIndex:@"default:".length] : source;
    if (![key hasPrefix:@"input:"]) return nil;
    long long value = [[key componentsSeparatedByString:@":"][1] longLongValue];
    if (value <= 0 || value > UINT32_MAX) return nil;
    AudioObjectID device = (AudioObjectID)value;
    if (follow && defaultInputDevice() != device) return nil;
    NSString *uid = liveDeviceUID(device);
    if (!uid.length || ![key isEqual:endpointKey(@"input",device,uid)]) return nil;
    NSArray *streams = readIDs(device, kAudioDevicePropertyStreams, kAudioObjectPropertyScopeInput);
    NSDictionary *binding = deviceBinding(device,streams,uid,kAudioObjectPropertyScopeInput);
    return follow && defaultInputDevice() != device ? nil : binding;
}

// Resolve a silent foreground-capable app by launch, not by its bundle ID.
// A later launch of the same browser must be explicitly chosen again.
static BOOL sameRunningApplication(NSString *key) {
    if (![key hasPrefix:@"app:"]) return NO;
    NSArray<NSString *> *parts = [key componentsSeparatedByString:@":"];
    if (parts.count != 3) return NO;
    pid_t pid = parts[1].intValue;
    struct proc_bsdinfo owner;
    return identity(pid, &owner) && [processKey(&owner) isEqual:key];
}

static NSArray *playbackSources(void) {
    NSArray *processes = readIDs(kAudioObjectSystemObject, kAudioHardwarePropertyProcessObjectList,
                                 kAudioObjectPropertyScopeGlobal);
    NSArray *devices = readIDs(kAudioObjectSystemObject, kAudioHardwarePropertyDevices,
                               kAudioObjectPropertyScopeGlobal);
    if (!processes && !devices) return nil;
    NSMutableDictionary *apps = [NSMutableDictionary dictionary];
    for (NSNumber *object in processes) {
        AudioObjectID process = object.unsignedIntValue;
        pid_t pid = 0, after = 0;
        UInt32 running = 0;
        if (!readProperty(process, kAudioProcessPropertyPID, &pid, sizeof(pid)) ||
            !readProperty(process, kAudioProcessPropertyIsRunningOutput, &running, sizeof(running))) continue;
        if (!running && !readIDs(process, kAudioProcessPropertyDevices, kAudioObjectPropertyScopeOutput).count) continue;
        NSDictionary *owner = applicationFor(pid);
        if (!owner || !readProperty(process, kAudioProcessPropertyPID, &after, sizeof(after)) || after != pid) continue;
        NSString *key = owner[@"id"];
        NSMutableDictionary *entry = apps[key];
        if (!entry) {
            entry = [owner mutableCopy];
            entry[@"active"] = @NO;
            apps[key] = entry;
        }
        if (running) entry[@"active"] = @YES;
    }
    // Core Audio may not have created a process object at all yet.
    // Only running apps, never Launch Services' list of installed programs.
    for (NSRunningApplication *app in NSWorkspace.sharedWorkspace.runningApplications) {
        if (app.terminated || app.activationPolicy != NSApplicationActivationPolicyRegular ||
            [app.bundleIdentifier isEqual:@"com.apple.finder"] ||
            [app.bundleIdentifier isEqual:@"com.apple.Terminal"]) continue;
        NSDictionary *owner = applicationFor(app.processIdentifier);
        NSString *key = owner[@"id"];
        if (!key || apps[key]) continue;
        NSMutableDictionary *entry = [owner mutableCopy];
        entry[@"active"] = @NO;
        apps[key] = entry;
    }
    NSMutableArray *result = [NSMutableArray arrayWithArray:apps.allValues];
    AudioObjectID defaultInput = defaultInputDevice();
    for (NSNumber *number in devices) {
        AudioObjectID device = number.unsignedIntValue;
        NSString *uid = liveDeviceUID(device);
        if (!uid.length) continue;
        NSString *label = readString(device, kAudioObjectPropertyName);
        NSArray *inputs = readIDs(device, kAudioDevicePropertyStreams, kAudioObjectPropertyScopeInput);
        if (inputs.count && label.length) {
            NSString *input = endpointKey(@"input",device,uid);
            BOOL usable = deviceBinding(device,inputs,uid,kAudioObjectPropertyScopeInput) != nil;
            if (input.length && [uid isEqual:liveDeviceUID(device)]) {
                [result addObject:@{@"id":input, @"kind":@"microphone", @"label":label,
                                    @"default":device == defaultInput ? @YES : @NO,
                                    @"unsupported":usable ? @NO : @YES}];
            }
        }
        NSArray *streams = readIDs(device, kAudioDevicePropertyStreams, kAudioObjectPropertyScopeOutput);
        if (!streams.count) continue;
        NSString *key = outputKey(device, uid);
        BOOL supported = outputBinding(device,streams,uid) != nil;
        if (key.length && label.length && [uid isEqual:readString(device, kAudioDevicePropertyDeviceUID)]) {
            [result addObject:@{@"id":key, @"kind":@"output", @"label":label, @"unsupported":supported ? @NO : @YES}];
        }
    }
    [result sortUsingDescriptors:@[
        [NSSortDescriptor sortDescriptorWithKey:@"kind" ascending:YES],
        [NSSortDescriptor sortDescriptorWithKey:@"active" ascending:NO],
        [NSSortDescriptor sortDescriptorWithKey:@"label" ascending:YES selector:@selector(localizedStandardCompare:)],
        [NSSortDescriptor sortDescriptorWithKey:@"id" ascending:YES]
    ]];
    return result;
}

char *opencc_live_playback_sources(void) {
    @autoreleasepool {
        NSArray *rows = playbackSources();
        if (!rows) return NULL;
        NSData *data = [NSJSONSerialization dataWithJSONObject:rows options:0 error:nil];
        if (!data || data.length > 1024 * 1024) return NULL;
        return strndup(data.bytes, data.length);
    }
}

#include "live_audio_tap.h"
