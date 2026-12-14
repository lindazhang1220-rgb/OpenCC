// Compile on macOS with clang -fobjc-arc -Wall -Wextra -Werror
// -framework AppKit -framework CoreAudio. Only inspect output metadata:
// never create a process tap, start IO, change a device or run a recognizer.
#import "src-tauri/src/live_audio_sources.m"
#include <assert.h>

static void checkPacket(LiveTap *t, UInt32 channels, UInt32 count, UInt32 groups) {
    assert(count && channels >= groups && groups > 0);
    struct opencc_pcm_ring *ring = calloc(1,sizeof(*ring));
    assert(ring);
    t->ring=ring;
    t->channels=channels;
    const uint64_t base=atomic_load(&t->frames);
    const size_t bytes=offsetof(AudioBufferList,mBuffers)+groups*sizeof(AudioBuffer);
    AudioBufferList *list=calloc(1,bytes);
    list->mNumberBuffers=groups;
    UInt32 offset=0;
    for (UInt32 j=0;j<groups;j++) {
        AudioBuffer *buf=&list->mBuffers[j];
        UInt32 width=(j==groups-1) ? channels-offset : 1;
        buf->mNumberChannels=width;
        buf->mDataByteSize=width*count*sizeof(float);
        float *data=calloc(width*count,sizeof(float));
        buf->mData=data;
        for (UInt32 i=0;i<count;i++)
            for (UInt32 k=0;k<width;k++) data[i*width+k]=(float)(i*channels+offset+k)/131072;
        offset+=width;
    }
    tapInput(0,NULL,list,NULL,NULL,NULL,t);
    assert(!atomic_load(&t->failed));
    assert(atomic_load(&t->frames)==base+count && opencc_load(&ring->drops)==0);
    UInt32 written=0;
    for (int j=0;j<opencc_load(&ring->head);++j) {
        struct opencc_pcm_slot *s=&ring->slots[j];
        assert(s->channels==channels && s->sample_rate==t->rate && s->fourcc==0x32336c66);
        assert(s->frames && s->bytes==s->frames*channels*sizeof(float));
        for (UInt32 i=0;i<s->frames*channels;++i)
            assert(((float *)s->pcm)[i]==(float)(written*channels+i)/131072);
        written+=s->frames;
    }
    assert(written==count);
    for (UInt32 j=0;j<groups;j++) free(list->mBuffers[j].mData);
    free(list);
    free(ring);
    t->ring=NULL;
}

// Exercise the real tap callback with silent buffers and a right-only
// onset. No audio device or permission is used by this case.
static void checkApplicationPreroll(void) {
    LiveTap t={0};
    t.members=CFBridgingRetain(@{@"fixture":@1});
    t.channels=2;
    t.rate=16000;
    t.ring=calloc(1,sizeof(*t.ring));
    assert(t.ring && preparePlaybackLead(&t) && t.lead);
    float pcm[640]={0};
    AudioBufferList buffers={1,{{2,sizeof(pcm),pcm}}};
    for (int n=0;n<500;n++) tapInput(0,NULL,&buffers,NULL,NULL,NULL,&t);
    assert(!opencc_live_has_audio(&t) && !t.heard && !opencc_load(&t.ring->head));
    assert(t.leadFrames==8000);
    pcm[8]=1.0f/32768;
    pcm[11]=0.125f;
    tapInput(0,NULL,&buffers,NULL,NULL,NULL,&t);
    assert(t.heard && !t.leadFrames && !atomic_load(&t.failed));
    assert(atomic_load(&t.frames)==8000+315);
    uint64_t index=0;
    for (int j=0;j<opencc_load(&t.ring->head);j++) {
        struct opencc_pcm_slot *slot=&t.ring->slots[j];
        assert(slot->channels==2);
        for (UInt32 k=0;k<slot->frames*2;k++,index++) {
            float expected=index==15998 ? 1.0f/32768 : index==16001 ? 0.125f : 0;
            assert(((float*)slot->pcm)[k]==expected);
        }
    }
    assert(index==2*(8000+315));
    memset(pcm,0,sizeof(pcm));
    tapInput(0,NULL,&buffers,NULL,NULL,NULL,&t);
    assert(atomic_load(&t.frames)==8000+315+320);
    free(t.lead);
    free(t.ring);
    t.lead=NULL;
    t.ring=NULL;
    t.heard=false;
    assert(opencc_live_record_begin(&t));
    assert(preparePlaybackLead(&t) && !t.lead);
    free(t.recording);
    t.recording=NULL;
    LiveTap parent={0};
    t.parent=&parent;
    assert(preparePlaybackLead(&t) && !t.lead);
    CFRelease(t.members);
}

static void checkSilentInput(void) {
    LiveTap *t=newTap(@"fixture");
    assert(t && !opencc_live_input_has_signal(t));
    t->input=CFBridgingRetain(@{});
    t->ring=calloc(1,sizeof(*t->ring));
    assert(t->ring);
    t->channels=1; t->rate=48000;
    float data[480]={0};
    AudioBufferList b={1,{{1,sizeof(data),data}}};
    data[0]=1.0f/32768;
    for (int n=0;n<650;n++) {
        tapInput(0,NULL,&b,NULL,NULL,NULL,t);
        opencc_store(&t->ring->tail,opencc_load(&t->ring->head));
    }
    assert(!atomic_load(&t->failed) && opencc_live_has_audio(t));
    assert(!opencc_live_input_has_signal(t) && atomic_load(&t->frames)==312000);
    data[479]=-2.0f/32768;
    tapInput(0,NULL,&b,NULL,NULL,NULL,t);
    assert(opencc_live_input_has_signal(t));
    memset(data,0,sizeof(data));
    tapInput(0,NULL,&b,NULL,NULL,NULL,t);
    assert(opencc_live_input_has_signal(t) && atomic_load(&t->frames)==312960);
    free(t->ring); t->ring=NULL;
    opencc_live_release(t);
}

int main(void) {
    @autoreleasepool {
        checkApplicationPreroll();
        checkSilentInput();
        NSMutableArray *summary=[NSMutableArray array];
        NSMutableArray *descriptions=[NSMutableArray array];
        AudioObjectID before=0, after=0;
        assert(readProperty(kAudioObjectSystemObject,kAudioHardwarePropertyDefaultOutputDevice,&before,sizeof(before)));
        // Test the serialized native payload consumed by serde, not boolValue:
        // NSNumber(0/1) would otherwise silently pass here and hide every source in Live.
        char *raw=opencc_live_playback_sources();
        assert(raw);
        NSData *data=[NSData dataWithBytesNoCopy:raw length:strlen(raw) freeWhenDone:YES];
        NSArray *sources=[NSJSONSerialization JSONObjectWithData:data options:0 error:NULL];
        assert([sources isKindOfClass:NSArray.class]);
        for (NSDictionary *entry in sources) {
            for (NSString *flag in @[@"active", @"default", @"unsupported", @"preferred", @"busy"]) {
                if (entry[flag]) assert(CFGetTypeID((__bridge CFTypeRef)entry[flag])==CFBooleanGetTypeID());
            }
            if (![entry[@"kind"] isEqual:@"output"]) continue;
            assert(![entry[@"unsupported"] boolValue]);
            NSString *key=entry[@"id"];
            LiveTap *t=opencc_live_bind(key.UTF8String);
            assert(t && !t->members && t->output && stillBound(t));
            NSDictionary *binding=(__bridge NSDictionary *)t->output;
            const NSUInteger n=[binding[@"streams"] count];
            assert(n && [binding[@"channels"] unsignedIntValue]==t->channels);
            for (NSUInteger i=0;i<n;i++) {
                CATapDescription *desc=tapDescription(t,i);
                assert(desc && desc.exclusive && !desc.mixdown && desc.privateTap);
                assert(desc.muteBehavior==CATapUnmuted && !desc.processes.count);
                assert([desc.deviceUID isEqual:binding[@"uid"]] && [desc.stream isEqual:@(i)]);
                for (CATapDescription *other in descriptions) assert(!matchesScope(t,other,i));
                [descriptions addObject:desc];
                CATapDescription *global=[[CATapDescription alloc] initStereoGlobalTapButExcludeProcesses:@[]];
                global.privateTap=YES;
                assert(!matchesScope(t,global,i));
            }
            assert(!tapDescription(t,n));
            NSString *stale=[key stringByAppendingString:@"-stale"];
            assert(!opencc_live_bind(stale.UTF8String));
            t->rate=[binding[@"rate"] unsignedIntValue];
            checkPacket(t,t->channels,512,1);
            checkPacket(t,t->channels,5000,t->channels);
            [summary addObject:@{@"isDefault":@([binding[@"device"] unsignedIntValue]==before),
                @"streams":@(n), @"channels":@(t->channels), @"rate":@(t->rate)}];
            // Simulate a device that now presents a different stream format.
            NSMutableDictionary *changed=[binding mutableCopy];
            changed[@"rate"]=@0;
            CFRelease(t->output);
            t->output=CFBridgingRetain(changed);
            assert(!stillBound(t));
            opencc_live_cancel(t);
            assert(!stillBound(t));
            opencc_live_release(t);
        }
        assert(summary.count && !opencc_live_bind("render:0:default") && !opencc_live_bind("render:"));
        assert(readProperty(kAudioObjectSystemObject,kAudioHardwarePropertyDefaultOutputDevice,&after,sizeof(after)));
        assert(before==after);
        LiveTap pending={0};
        assert(!opencc_live_cancelled_before_pcm(&pending));
        opencc_live_cancel(&pending);
        assert(opencc_live_cancelled_before_pcm(&pending));
        // A callback that was already constructing a packet must not write
        // anything to a retired session, even after a late permission grant.
        struct opencc_pcm_slot late={0};
        assert(!publishPacket(&pending,&late) && !opencc_live_has_audio(&pending));
        LiveTap synthetic={0};
        synthetic.rate=48000;
        checkPacket(&synthetic,1,9200,1);
        checkPacket(&synthetic,6,4000,3);
        checkPacket(&synthetic,8,8192,8);
        struct opencc_pcm_ring *ring=calloc(1,sizeof(*ring));
        synthetic.ring=ring;
        float invalid[8]={0};
        AudioBufferList wrong={1,{{1,sizeof(invalid),invalid}}};
        tapInput(0,NULL,&wrong,NULL,NULL,NULL,&synthetic);
        assert(atomic_load(&synthetic.failed) && opencc_load(&ring->head)==0);
        free(ring);
        opencc_live_cancel(&synthetic);
        assert(!opencc_live_cancelled_before_pcm(&synthetic));
        NSDictionary *report=@{@"outputs":summary,@"defaultUnchanged":@YES,@"noGlobalFallback":@YES,
            @"staleIdentityRejected":@YES,@"layoutChangeRejected":@YES,@"scopeDescriptors":@(descriptions.count),
            @"syntheticChannels":@[@1,@6,@8],@"sampleComparison":@"exact",@"latePacketRejected":@YES,@"startedStreamNeedsDrain":@YES,@"realCapture":@NO};
        NSData *json=[NSJSONSerialization dataWithJSONObject:report options:NSJSONWritingPrettyPrinted error:nil];
        fwrite(json.bytes,1,json.length,stdout);
        putchar('\n');
    }
}
