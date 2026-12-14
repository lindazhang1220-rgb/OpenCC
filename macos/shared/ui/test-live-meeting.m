// Synthetic Core Audio buffers only. No device startup or permission request.
#import "src-tauri/src/live_audio_sources.m"
#include <assert.h>

static void sendPacket(LiveTap *lane, int64_t us, float value) {
    UInt32 n=lane->rate/100;
    float pcm[960]={0};
    assert(n*lane->channels<=960);
    for (UInt32 i=0;i<n*lane->channels;++i) pcm[i]=value;
    AudioBufferList buffer={.mNumberBuffers=1,.mBuffers={{lane->channels,n*lane->channels*(UInt32)sizeof(float),pcm}}};
    AudioTimeStamp when={.mHostTime=AudioConvertNanosToHostTime((UInt64)us*1000),.mFlags=kAudioTimeStampHostTimeValid};
    assert(tapInput(0,&when,&buffer,&when,NULL,NULL,lane)==noErr);
    assert(!atomic_load(&lane->failed));
}

// No device startup. Idle sources, PCM16 dither and an eventual first
// signal must not be mistaken for three separate recordings.
static void idleMeeting(bool stopBeforeSound) {
    const int64_t epoch=21000000;
    LiveTap *root=newTap(@"idle");
    assert(root && opencc_live_record_begin(root));
    root->laneCount=2;
    root->lanes=calloc(2,sizeof(LiveTap *));
    root->ring=calloc(1,sizeof(*root->ring));
    root->rate=48000;
    root->channels=1;
    root->running=true;
    for (unsigned i=0;i<2;i++) {
        LiveTap *lane=root->lanes[i]=newTap(@"lane");
        lane->parent=root; lane->channels=i+1; lane->rate=i==0?44100:48000;
        assert(attachRing(lane,0));
    }
    atomic_store(&root->mixStart,epoch);
    uint32_t rate=0,channels=0;
    float samples[28000];
    for (unsigned i=0;i<1000;i++) {
        int64_t now=epoch+i*10000;
        if (i>=300) {
            sendPacket(root->lanes[0],now,1.f/32768);
            sendPacket(root->lanes[1],now,1.f/32768);
        }
        assert(pumpMeeting(root,now,false));
        assert(!opencc_live_has_audio(root) && !opencc_load(&root->ring->head));
    }
    assert(!opencc_live_record_read(root,samples,28000,&rate,&channels));
    const int64_t onset=epoch+10000000;
    if (!stopBeforeSound) sendPacket(root->lanes[1],onset,0.25f);
    // The first sound is still in the 80 ms mixer delay when Stop is pressed.
    atomic_store(&root->mixStop,onset+55000);
    opencc_live_cancel(root);
    meetingDetach(root);
    assert(!atomic_load(&root->failed));
    if (stopBeforeSound) {
        assert(!opencc_live_has_audio(root) && !opencc_load(&root->ring->head));
        assert(!opencc_live_record_read(root,samples,28000,&rate,&channels));
    } else {
        // Half a second of lead, a 10 ms signal, then a real pause.
        assert(atomic_load(&root->frames)==26640);
        assert(opencc_live_record_read(root,samples,28000,&rate,&channels)==26640);
        assert(rate==48000 && channels==1);
        unsigned pos=0;
        for (int i=0;i<opencc_load(&root->ring->head);++i) {
            const struct opencc_pcm_slot *s=&root->ring->slots[i];
            assert(s->output_pts_us==onset-500000+(int64_t)pos*1000/48);
            assert(!memcmp(samples+pos,s->pcm,s->bytes));
            pos+=s->frames;
        }
        assert(pos==26640);
        for (unsigned i=0;i<pos;i++) {
            const float expected=i>=24000&&i<24480 ? 0.25f/sqrtf(2.f):0;
            assert(fabsf(samples[i]-expected)<1e-6f);
        }
    }
    struct opencc_pcm_ring *ring=root->ring;
    opencc_live_detach(root);
    assert(!opencc_live_record_read(root,samples,28000,&rate,&channels));
    opencc_live_release(root);
    free(ring);
}

// Resolve only the endpoint metadata. No actual IOProc, permission request,
// device change, or microphone. Both streams below supply generated samples.
static void interruptedOutput(void) {
    AudioObjectID before=0, after=0;
    assert(readProperty(kAudioObjectSystemObject,kAudioHardwarePropertyDefaultOutputDevice,&before,sizeof(before)));
    NSString *uid=liveDeviceUID(before);
    assert(uid.length);
    LiveTap *output=opencc_live_bind(outputKey(before,uid).UTF8String);
    assert(output && output->output && stillBound(output));
    LiveTap *root=newTap(@"test");
    assert(root && opencc_live_record_begin(root));
    root->lanes=calloc(2,sizeof(LiveTap *));
    root->laneCount=2;
    root->lanes[0]=output;
    root->lanes[1]=newTap(@"synthetic");
    root->rate=48000; root->channels=1;
    root->ring=calloc(1,sizeof(*root->ring));
    root->running=true;
    const int64_t origin=12000000;
    atomic_store(&root->mixStart,origin);
    for (unsigned i=0;i<2;i++) {
        LiveTap *lane=root->lanes[i];
        lane->parent=root; lane->rate=48000; lane->channels=1;
        assert(attachRing(lane,0));
        sendPacket(lane,origin,0.25f);
    }
    // Same numeric device ID, different UID. The selected output must be
    // lost, even if the system still presents a perfectly usable default.
    CFRelease(output->source);
    output->source=CFBridgingRetain(outputKey(before,[uid stringByAppendingString:@"-previous"]));
    uint64_t frames=0;
    uint32_t rate=0,channels=0;
    assert(!stillBound(output) && !opencc_live_bound(root,&frames,&rate));
    atomic_store(&root->mixStop,origin+10000);
    opencc_live_cancel(root);
    sendPacket(root->lanes[1],origin+10000,1.f);
    struct opencc_pcm_ring *ring=root->ring;
    opencc_live_detach(root);
    float pcm[960];
    assert(opencc_live_finished_frames(root)==480);
    assert(opencc_live_record_read(root,pcm,960,&rate,&channels)==480);
    assert(opencc_load(&ring->head)==1 && ring->slots[0].frames==480);
    assert(!memcmp(pcm,ring->slots[0].pcm,480*sizeof(float)));
    for(unsigned i=0;i<480;i++) assert(fabsf(pcm[i]-0.5f/sqrtf(2.f))<1e-6f);
    assert(!opencc_live_record_read(root,pcm,960,&rate,&channels));
    opencc_live_release(root);
    free(ring);
    assert(readProperty(kAudioObjectSystemObject,kAudioHardwarePropertyDefaultOutputDevice,&after,sizeof(after)));
    assert(before==after);
    puts("output UID mismatch rejected; original default unchanged; queued 480 mixed frames retained once; late lane ignored");
}

int main(int argc, const char **argv) {
    @autoreleasepool {
        if (argc==2 && !strcmp(argv[1],"--output-loss")) { interruptedOutput(); return 0; }
        idleMeeting(true);
        idleMeeting(false);
        puts("Idle and dither: 10 s, zero packets. Onset at Stop retained once with 500 ms lead and 45 ms pause.");
        const int64_t epoch=10000000;
        LiveTap *root=newTap(@"mix test");
        assert(root && opencc_live_record_begin(root));
        root->lanes=calloc(3,sizeof(LiveTap *));
        root->laneCount=3;
        root->ring=calloc(1,sizeof(*root->ring));
        root->channels=1;
        root->rate=48000;
        root->running=true;
        for(unsigned i=0;i<3;++i){
            LiveTap *lane=newTap(@"stub");
            root->lanes[i]=lane;
            lane->parent=root;
            lane->channels=i==1?2:1;
            lane->rate=i==0?44100:48000;
            assert(attachRing(lane,0));
        }
        // No frames from devices which opened before all lanes were armed.
        sendPacket(root->lanes[0],epoch-10000,1);
        assert(!atomic_load(&root->lanes[0]->frames));
        atomic_store(&root->mixStart,epoch);
        for(unsigned i=0;i<40;++i) {
            int64_t now=epoch+i*10000;
            if (i>=12 && i<24) sendPacket(root->lanes[1],now,0.25f);
            if (i>=8 && i<18) sendPacket(root->lanes[0],now,0.25f);
            if (i>=29) sendPacket(root->lanes[2],now,0.25f);
            assert(pumpMeeting(root,now,false));
        }
        // Stop in the middle of the last packet. No replay on a second stop.
        atomic_store(&root->mixStop,epoch+395000);
        opencc_live_cancel(root);
        uint64_t old=atomic_load(&root->lanes[2]->frames);
        sendPacket(root->lanes[2],epoch+400000,1);
        assert(atomic_load(&root->lanes[2]->frames)==old);
        meetingDetach(root);
        assert(!atomic_load(&root->failed));
        assert(atomic_load(&root->frames)==18960);
        float written[19200];
        uint32_t rate=0,channels=0;
        assert(opencc_live_record_read(root,written,19200,&rate,&channels)==18960);
        assert(rate==48000 && channels==1);
        uint32_t pos=0;
        for(int i=0;i<opencc_load(&root->ring->head);++i) {
            struct opencc_pcm_slot *s=&root->ring->slots[i];
            assert(s->output_pts_us==epoch+(int64_t)pos*1000/48);
            assert(!memcmp(written+pos,s->pcm,s->bytes));
            for(unsigned j=0;j<s->frames;++j) {
                unsigned block=pos/480;
                int voices=(block>=8 && block<18)+(block>=12 && block<24)+(block>=29);
                float expected=voices*0.25f/sqrtf(3.0f);
                if (fabsf(written[pos]-expected)>=1e-6f) {
                    fprintf(stderr,"sample %u, expected %f, got %f; first packet %lld\n",pos,expected,written[pos],
                            (long long)root->lanes[0]->ring->slots[0].output_pts_us);
                    return 1;
                }
                ++pos;
            }
        }
        assert(pos==18960);
        struct opencc_pcm_ring *ring=root->ring;
        opencc_live_detach(root);
        assert(opencc_live_record_read(root,written,19200,&rate,&channels)==0);
        opencc_live_release(root);
        free(ring);
        puts("3 lanes 44100/48000 Hz, mono/stereo, silence/overlap, partial stop, late callback rejected, SDK and recording 18960 identical samples");
    }
}
