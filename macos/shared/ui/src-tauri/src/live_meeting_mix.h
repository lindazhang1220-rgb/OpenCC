// Included after the ordinary tap, which remains the only source of audio.
LiveTap *opencc_live_bind_meeting(const char *json) {
    @autoreleasepool {
        if (!json) return NULL;
        NSData *data=[NSData dataWithBytes:json length:strlen(json)];
        NSArray *keys=[NSJSONSerialization JSONObjectWithData:data options:0 error:nil];
        if (![keys isKindOfClass:NSArray.class] || keys.count<2) return NULL;
        LiveTap *t=newTap(@"meeting");
        if (!t) return NULL;
        t->lanes=calloc(keys.count,sizeof(LiveTap *));
        if (!t->lanes) { opencc_live_release(t); return NULL; }
        t->rate=48000;
        t->channels=1;
        NSMutableSet *seen=[NSMutableSet set];
        for (NSString *key in keys) {
            if (![key isKindOfClass:NSString.class] ||
                !([key hasPrefix:@"app:"] || [key hasPrefix:@"render:"] ||
                  [key hasPrefix:@"input:"] || [key hasPrefix:@"default:input:"])) {
                opencc_live_release(t); return NULL;
            }
            NSString *identity=[key hasPrefix:@"default:"] ? [key substringFromIndex:8] : key;
            if ([seen containsObject:identity]) { opencc_live_release(t); return NULL; }
            [seen addObject:identity];
            LiveTap *lane=opencc_live_bind(key.UTF8String);
            if (!lane) { opencc_live_release(t); return NULL; }
            lane->parent=t;
            t->lanes[t->laneCount++]=lane;
        }
        return t;
    }
}

static bool meetingAcceptsInput(LiveTap *t) {
    for (NSUInteger i=0;i<t->laneCount;++i) {
        LiveTap *lane=t->lanes[i];
        if (lane->input && !opencc_live_authorize_input(lane)) return false;
    }
    return !atomic_load(&t->cancelled);
}
static bool meetingBound(LiveTap *t) {
    for (NSUInteger i=0;i<t->laneCount;++i) {
        LiveTap *lane=t->lanes[i];
        if (atomic_load(&lane->failed) || atomic_load(&lane->cancelled)) return false;
        if (!lane->input && !lane->output && !lane->members) {
            if (!sameRunningApplication((__bridge NSString *)lane->source)) return false;
        } else if (!stillBound(lane)) return false;
    }
    return true;
}

// An app may be open without an audio client. Resolve it independently;
// never use system output in its place, or hold the other sources waiting.
static int startMeetingLane(LiveTap *lane, int64_t session) {
    int ready=opencc_live_resolve_app(lane);
    if (ready < 0) return 1;
    if (!ready) return 0;
    return opencc_live_start(lane,session);
}
static bool meetingOpen(LiveTap *t, int64_t session, int *failure) {
    *failure=1;
    if (!t->recording || !meetingBound(t)) return false;
    for (NSUInteger i=0;i<t->laneCount;++i) {
        if (atomic_load(&t->cancelled)) return false;
        *failure=startMeetingLane(t->lanes[i],session);
        if (*failure) return false;
    }
    *failure=1;
    if (atomic_load(&t->cancelled) || !meetingBound(t)) return false;
    // Ignore startup packets until all currently available devices are open.
    t->running=true;
    atomic_store(&t->mixStart,meetingNowUs());
    return true;
}

static int64_t mixFrame(int64_t us) {
    return (us*48+(us<0?-500:500))/1000;
}

// Mix in ten-millisecond blocks on the system host clock. A silent
// process tap may send no callbacks. Its gaps stay on that same timeline.
static bool mixLane(LiveTap *lane, int64_t origin, int64_t pos, UInt32 n, float *dst) {
    struct opencc_pcm_ring *ring=lane->ring;
    if (!ring) return true;
    int64_t used=pos;
    for (;;) {
        uint32_t tail=(uint32_t)opencc_load(&ring->tail);
        if (tail==(uint32_t)opencc_load(&ring->head)) break;
        const struct opencc_pcm_slot *s=&ring->slots[tail%OPENCC_PCM_SLOTS];
        const int64_t start=mixFrame(s->output_pts_us-origin);
        if (start>=pos+n) break;
        const int64_t end=start+((int64_t)s->frames*48000+s->sample_rate/2)/s->sample_rate;
        if (end<pos-480 && start>=0) return false;
        const float *pcm=(const float *)s->pcm;
        for (int64_t i=MAX(start,used); i<MIN(end,pos+n); ++i) {
            uint64_t offset=(uint64_t)(i-start)*s->sample_rate;
            UInt32 left=MIN((UInt32)(offset/48000),s->frames-1);
            UInt32 right=MIN(left+1,s->frames-1);
            float f=(float)(offset%48000)/48000.0f, sample=0.0f;
            for (UInt32 c=0;c<s->channels;++c) {
                sample+=pcm[left*s->channels+c]*(1-f)+pcm[right*s->channels+c]*f;
            }
            if (!isfinite(sample)) return false;
            const float mono=sample/s->channels;
            // Several silent endpoints can sum one-bit PCM dither into
            // a false onset. Once started, preserve every sample as before.
            if (lane->parent->heard || fabsf(mono)>1.0f/32768) dst[i-pos]+=mono;
        }
        if (end>pos+n) break;
        used=MAX(used,end);
        opencc_increment(&ring->tail);
    }
    return true;
}

static bool pumpMeeting(LiveTap *t, int64_t until, bool final) {
    const int64_t origin=atomic_load(&t->mixStart);
    if (!origin || !t->running || !t->ring) return true;
    const int64_t limit=mixFrame(until-origin)-(final?0:3840);
    const float gain=1.0f/sqrtf((float)t->laneCount);
    struct opencc_pcm_ring *ring=t->ring;
    int64_t pos=t->mixCursor;
    while (pos<limit && (final || pos+480<=limit)) {
        if (!final && atomic_load(&t->cancelled)) return true;
        UInt32 n=(UInt32)MIN(480,limit-pos);
        float mixed[480]={0};
        for (NSUInteger i=0;i<t->laneCount;++i) {
            if (!mixLane(t->lanes[i],origin,pos,n,mixed)) return false;
        }
        for (UInt32 i=0;i<n;++i) mixed[i]=fmaxf(-1.0f,fminf(1.0f,mixed[i]*gain));

        // Advance the host timeline even if no lane has supplied sound.
        // Keep at most half a second privately. Neither the SDK nor the
        // recorder sees a packet until the first non-silent frame.
        UInt32 onset=0;
        if (!t->heard) {
            const UInt32 capacity=t->rate/2;
            if (!t->lead) {
                t->lead=calloc(capacity,sizeof(float));
                if (!t->lead) return false;
            }
            while (onset<n && fabsf(mixed[onset])<=1.0f/32768) {
                t->lead[t->leadHead]=mixed[onset++];
                t->leadHead=(t->leadHead+1)%capacity;
                if (t->leadFrames<capacity) ++t->leadFrames;
            }
            if (onset<n) {
                if (!publishLead(t,origin+(pos+onset)*1000/48)) return false;
                t->heard=true;
            }
        }
        if (onset<n) {
            uint32_t head=(uint32_t)opencc_load(&ring->head);
            if (head-(uint32_t)opencc_load(&ring->tail)>=OPENCC_PCM_SLOTS) {
                opencc_increment(&ring->drops); return false;
            }
            struct opencc_pcm_slot *s=&ring->slots[head%OPENCC_PCM_SLOTS];
            describePacket(s,t,n-onset,origin+(pos+onset)*1000/48);
            memcpy(s->pcm,mixed+onset,s->bytes);
            if (!publishAccepted(t,s)) return false;
        }
        pos+=n;
        t->mixCursor=pos;
    }
    return true;
}

bool opencc_live_mix_pump(LiveTap *t, bool discover) {
    if (!t->lanes || atomic_load(&t->cancelled)) return true;
    @autoreleasepool {
        for (NSUInteger i=0;i<t->laneCount;++i) {
            LiveTap *lane=t->lanes[i];
            if (atomic_load(&lane->failed)) return false;
            if (discover && !lane->running && startMeetingLane(lane,0)) return false;
        }
        return pumpMeeting(t,meetingNowUs(),false);
    }
}
static void meetingDetach(LiveTap *t) {
    for (NSUInteger i=0;i<t->laneCount;++i) opencc_live_detach(t->lanes[i]);
    const int64_t stop=atomic_load(&t->mixStop);
    if (stop && !atomic_load(&t->failed) && !pumpMeeting(t,stop,true)) atomic_store(&t->failed,true);
}
static void meetingRelease(LiveTap *t) {
    for (NSUInteger i=0;i<t->laneCount;++i) opencc_live_release(t->lanes[i]);
    free(t->lanes);
}
