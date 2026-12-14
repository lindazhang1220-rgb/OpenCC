// Included after tapInput. Only an explicit main-window recording can request
// permission. The completion block never owns or starts a recording session.
bool opencc_live_input_permission_pending(void) {
    @autoreleasepool {
        return [AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeAudio] ==
               AVAuthorizationStatusNotDetermined;
    }
}

bool opencc_live_authorize_input(LiveTap *t) {
    if (t->lanes) return meetingAcceptsInput(t);
    @autoreleasepool {
        if (!t->input || !stillBound(t) || [NSThread isMainThread] ||
            ![NSBundle.mainBundle objectForInfoDictionaryKey:@"NSMicrophoneUsageDescription"]) return false;
        if (opencc_live_input_permission_pending()) {
            dispatch_semaphore_t done = dispatch_semaphore_create(0);
            [AVCaptureDevice requestAccessForMediaType:AVMediaTypeAudio completionHandler:^(BOOL granted) {
                (void)granted;
                dispatch_semaphore_signal(done);
            }];
            while (dispatch_semaphore_wait(done,dispatch_time(DISPATCH_TIME_NOW,50*NSEC_PER_MSEC))) {
                if (atomic_load(&t->cancelled)) return false;
            }
        }
        return [AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeAudio] == AVAuthorizationStatusAuthorized;
    }
}

static OSStatus pullInput(void *context, AudioUnitRenderActionFlags *flags, const AudioTimeStamp *time,
                          UInt32 bus, UInt32 frames, AudioBufferList *unused) {
    (void)unused;
    LiveTap *t = context;
    if (!frames || atomic_load(&t->cancelled) || atomic_load(&t->failed)) return noErr;
    if (bus != 1 || frames > t->inputCapacity) {
        atomic_store(&t->failed,true);
        return noErr;
    }
    UInt32 bytes = frames * t->channels * sizeof(float);
    AudioBufferList list = { .mNumberBuffers = 1, .mBuffers = {{t->channels, bytes, t->inputSamples}} };
    if (AudioUnitRender(t->inputUnit,flags,time,1,frames,&list) != noErr ||
        list.mNumberBuffers != 1 || list.mBuffers[0].mDataByteSize != bytes) {
        atomic_store(&t->failed,true);
        return noErr;
    }
    return tapInput(0,time,&list,time,NULL,NULL,t);
}

// AUHAL operates on the chosen input only. Never change system defaults or
// create an output stream. The encoder alone resamples to the MP3 save rate.
static int startSelectedInput(LiveTap *t) {
    if ([AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeAudio] != AVAuthorizationStatusAuthorized) return 4;
    NSDictionary *input = (__bridge NSDictionary *)t->input;
    AudioDeviceID device = [input[@"device"] unsignedIntValue];
    AudioComponentDescription desc = { .componentType = kAudioUnitType_Output,
        .componentSubType = kAudioUnitSubType_HALOutput, .componentManufacturer = kAudioUnitManufacturer_Apple };
    AudioComponent component = AudioComponentFindNext(NULL,&desc);
    if (!component || AudioComponentInstanceNew(component,&t->inputUnit) != noErr) return 3;
    AudioUnit unit = t->inputUnit;
    UInt32 on = 1, off = 0;
    if (AudioUnitSetProperty(unit,kAudioOutputUnitProperty_EnableIO,kAudioUnitScope_Input,1,&on,sizeof(on)) ||
        AudioUnitSetProperty(unit,kAudioOutputUnitProperty_EnableIO,kAudioUnitScope_Output,0,&off,sizeof(off)) ||
        AudioUnitSetProperty(unit,kAudioOutputUnitProperty_CurrentDevice,kAudioUnitScope_Global,0,&device,sizeof(device)) ||
        !stillBound(t)) return 1;
    t->rate = [input[@"rate"] unsignedIntValue];
    const UInt32 stride = t->channels * sizeof(float);
    AudioStreamBasicDescription pcm = { .mSampleRate = t->rate, .mFormatID = kAudioFormatLinearPCM,
        .mFormatFlags = kAudioFormatFlagsNativeFloatPacked, .mBytesPerPacket = stride, .mFramesPerPacket = 1,
        .mBytesPerFrame = stride, .mChannelsPerFrame = t->channels, .mBitsPerChannel = 32 };
    AURenderCallbackStruct callback = {pullInput,t};
    if (AudioUnitSetProperty(unit,kAudioUnitProperty_StreamFormat,kAudioUnitScope_Output,1,&pcm,sizeof(pcm)) ||
        AudioUnitSetProperty(unit,kAudioOutputUnitProperty_SetInputCallback,kAudioUnitScope_Global,0,&callback,sizeof(callback)) ||
        AudioUnitInitialize(unit)) return 3;
    UInt32 bytes = sizeof(t->inputCapacity);
    if (AudioUnitGetProperty(unit,kAudioUnitProperty_MaximumFramesPerSlice,kAudioUnitScope_Global,0,
                             &t->inputCapacity,&bytes) || !t->inputCapacity || t->inputCapacity > 32768) return 3;
    AudioStreamBasicDescription actual = {0};
    bytes = sizeof(actual);
    if (AudioUnitGetProperty(unit,kAudioUnitProperty_StreamFormat,kAudioUnitScope_Output,1,&actual,&bytes) ||
        actual.mSampleRate != t->rate || actual.mChannelsPerFrame != t->channels ||
        actual.mFormatID != pcm.mFormatID || actual.mBytesPerFrame != stride || actual.mBitsPerChannel != 32 ||
        !(actual.mFormatFlags & kAudioFormatFlagIsFloat) || (actual.mFormatFlags & kAudioFormatFlagIsBigEndian) ||
        (t->channels > 1 && (actual.mFormatFlags & kAudioFormatFlagIsNonInterleaved))) return 3;
    t->inputSamples = calloc(t->inputCapacity,stride);
    if (!t->inputSamples || !stillBound(t)) return 1;
    if (AudioOutputUnitStart(unit)) return 3;
    t->running = true;
    return stillBound(t) ? 0 : 1;
}
