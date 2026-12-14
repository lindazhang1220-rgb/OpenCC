// Exercise actual LaunchServices discovery and the file handoff without
// opening a player, taking audio, or disturbing a running application.
#import <AppKit/AppKit.h>
#import <AVFoundation/AVFoundation.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>
#include <assert.h>

static NSUInteger attempts;
static NSWorkspaceOpenConfiguration *observed;
static NSURL *destination;
static NSRunningApplication *simulated;
@interface FileProbeWorkspace : NSObject
@end
@implementation FileProbeWorkspace
+ (instancetype)sharedWorkspace { return [self new]; }
- (NSArray *)URLsForApplicationsWithBundleIdentifier:(NSString *)identifier {
    return [NSWorkspace.sharedWorkspace URLsForApplicationsWithBundleIdentifier:identifier];
}
- (NSURL *)URLForApplicationToOpenContentType:(UTType *)type {
    return [NSWorkspace.sharedWorkspace URLForApplicationToOpenContentType:type];
}
- (NSURL *)URLForApplicationToOpenURL:(NSURL *)url {
    assert([url.host isEqual:@"example.invalid"]);
    return [NSWorkspace.sharedWorkspace URLForApplicationToOpenURL:url];
}
- (void)openURLs:(NSArray<NSURL *> *)links withApplicationAtURL:(NSURL *)app
   configuration:(NSWorkspaceOpenConfiguration *)config
   completionHandler:(void (^)(NSRunningApplication *, NSError *))done {
    assert(links.count==1 && [links.firstObject.absoluteString isEqual:@"https://example.invalid/video"]);
    attempts++;
    observed = config;
    destination = app;
    done(simulated,simulated ? nil : [NSError errorWithDomain:NSCocoaErrorDomain code:NSFileReadUnknownError userInfo:nil]);
}
- (void)openApplicationAtURL:(NSURL *)url configuration:(NSWorkspaceOpenConfiguration *)config
           completionHandler:(void (^)(NSRunningApplication *, NSError *))done {
    attempts++;
    observed = config;
    destination = url;
    done(nil,[NSError errorWithDomain:NSCocoaErrorDomain code:NSFileReadUnknownError userInfo:nil]);
}
@end
#define NSWorkspace FileProbeWorkspace
#import "src-tauri/src/live_audio_sources.m"
#undef NSWorkspace

static int launch(LiveTap *tap) {
    __block int status = -1;
    dispatch_semaphore_t finished = dispatch_semaphore_create(0);
    dispatch_async(dispatch_get_global_queue(QOS_CLASS_DEFAULT,0), ^{
        status = tap->browser ? opencc_live_open_browser(tap,"https://example.invalid/video") : opencc_live_launch_file(tap);
        dispatch_semaphore_signal(finished);
    });
    assert(!dispatch_semaphore_wait(finished,dispatch_time(DISPATCH_TIME_NOW,5*NSEC_PER_SEC)));
    return status;
}

// All PCM is generated. The HAL and browser are never started by this test.
static void pushFrames(LiveTap *tap, UInt32 n, float a, float b) {
    float values[1024];
    assert(n<=512);
    for(UInt32 i=0;i<n;++i) { values[2*i]=a; values[2*i+1]=b; }
    AudioBufferList list = { .mNumberBuffers = 1, .mBuffers = {{2,n*2*sizeof(float),values}} };
    assert(tapInput(0,NULL,&list,NULL,NULL,NULL,tap)==noErr);
}

static void checkLead(UInt32 rate) {
    LiveTap *tap = newTap(@"controlled");
    tap->channels = 2;
    tap->rate = rate;
    tap->lead = calloc(rate,sizeof(float));
    tap->ring = calloc(1,sizeof(*tap->ring));
    assert(tap->lead && tap->ring && opencc_live_record_begin(tap));
    for(unsigned i=0;i<120;++i) pushFrames(tap,512,-0.0f,1.0f/32768);
    assert(!opencc_load(&tap->ring->head) && !atomic_load(&tap->frames) && !atomic_load(&tap->recording->head));
    pushFrames(tap,22,0,-1.0f/32768);
    pushFrames(tap,4,0,0.125f);
    pushFrames(tap,78,0,0);
    const UInt32 total = rate/2+4+78;
    assert(atomic_load(&tap->frames)==total && !atomic_load(&tap->failed));
    float *data = calloc(total*2,sizeof(float));
    UInt32 sampleRate=0,channels=0;
    assert(opencc_live_record_read(tap,data,total*2,&sampleRate,&channels)==total*2);
    assert(sampleRate==rate && channels==2 && data[rate-1]==-1.0f/32768);
    assert(data[rate+1]==0.125f && data[rate+7]==0.125f && data[rate+9]==0 && data[2*total-1]==0);
    UInt32 verified = 0;
    for(int i=0; i<opencc_load(&tap->ring->head); ++i) {
        struct opencc_pcm_slot *part = &tap->ring->slots[i];
        assert(part->sample_rate==rate && part->channels==2 && part->bytes==part->frames*8);
        assert(verified+part->frames<=total && !memcmp(part->pcm,&data[2*verified],part->bytes));
        verified+=part->frames;
    }
    assert(verified==total);
    printf("%u Hz: waiting sent zero frames, %u real leading frames retained, %u frames identical on both queues, trailing silence retained\n",rate,rate/2,verified);
    free(data);
    free(tap->ring);
    tap->ring=NULL;
    opencc_live_release(tap);
}

static void checkBrowser(void) {
    char *raw = opencc_live_browsers();
    assert(raw);
    printf("%s\n",raw);
    NSArray *rows = [NSJSONSerialization JSONObjectWithData:[NSData dataWithBytes:raw length:strlen(raw)] options:0 error:nil];
    free(raw);
    for(NSDictionary *row in rows) {
        NSString *key = row[@"id"];
        NSString *route = row[@"route"];
        int reason=0;
        if (!route) {
            assert(!opencc_live_bind_browser([[key stringByAppendingString:@":invalid"] UTF8String],&reason));
            printf("%s: unavailable or active, no request\n",key.UTF8String);
            continue;
        }
        NSUInteger prior=attempts;
        assert(!opencc_live_bind_browser([[route stringByAppendingString:@"x"] UTF8String],&reason));
        LiveTap *tap=opencc_live_bind_browser(route.UTF8String,&reason);
        assert(tap && !tap->members && !tap->ring);
        opencc_live_cancel(tap);
        assert(launch(tap)==1 && attempts==prior);
        opencc_live_release(tap);
        tap=opencc_live_bind_browser(route.UTF8String,&reason);
        assert(tap && launch(tap)==1 && attempts==prior+1 && !tap->playerPID);
        assert(!observed.createsNewApplicationInstance && !observed.allowsRunningApplicationSubstitution);
        assert(!observed.addsToRecentItems && !observed.arguments.count && !observed.promptsUserIfNeeded);
        assert([destination isEqual:browserInstall(key)[@"bundle"]]);
        assert(launch(tap)==1 && attempts==prior+1 && !opencc_live_wait_browser(tap));
        opencc_live_release(tap);
        NSArray *running=[NSRunningApplication runningApplicationsWithBundleIdentifier:browserInstall(key)[@"identifier"]];
        if(running.count==1) {
            tap=opencc_live_bind_browser(route.UTF8String,&reason);
            simulated=running.firstObject;
            assert(tap && launch(tap)==0 && sameBrowser(tap) && attempts==prior+2);
            assert(!stillBound(tap) && !tap->ring && !tap->members);
            opencc_live_cancel(tap);
            assert(!opencc_live_wait_browser(tap));
            opencc_live_release(tap);
            simulated=nil;
            printf("%s: matched real app on simulated response; stop before audio leaves tap unbound\n",key.UTF8String);
        }
        printf("%s: stale route and cancelled request blocked; failure not retried; OS open intercepted\n",key.UTF8String);
    }
    checkLead(44100);
    checkLead(48000);
}

int main(int argc, const char *argv[]) {
    @autoreleasepool {
        if (argc==2 && !strcmp(argv[1],"--browser")) { checkBrowser(); return 0; }
        char *raw = opencc_live_players("mp4");
        assert(raw);
        NSArray *players = [NSJSONSerialization JSONObjectWithData:[NSData dataWithBytes:raw length:strlen(raw)] options:0 error:nil];
        free(raw);
        assert(players.count);
        NSString *folder = [NSFileManager.defaultManager.currentDirectoryPath stringByAppendingPathComponent:NSUUID.UUID.UUIDString];
        assert([NSFileManager.defaultManager createDirectoryAtPath:folder withIntermediateDirectories:NO attributes:nil error:nil]);
        NSString *path = [folder stringByAppendingPathComponent:@"课程 & $1.mp4"];
        assert(!playbackFileStamp(@"https://example.invalid/a.mp4"));
        for (NSDictionary *row in players) {
            NSString *route = row[@"route"];
            int error = 0;
            NSUInteger before = attempts;
            assert([@"file" writeToFile:path atomically:YES encoding:NSUTF8StringEncoding error:nil]);
            assert(!bindLocalPlayer([route stringByAppendingString:@"0"],path,&error) && error == 1);
            assert(!bindLocalPlayer(route,[path stringByAppendingString:@".missing"],&error) && error == 2);
            LiveTap *tap = opencc_live_bind_file(route.UTF8String,path.fileSystemRepresentation,&error);
            assert(tap && !tap->members && !tap->input && !tap->output && !tap->ring);
            opencc_live_cancel(tap);
            assert(launch(tap) == 1 && attempts == before);
            opencc_live_release(tap);
            tap = bindLocalPlayer(route,path,&error);
            assert(tap && [@"changed" writeToFile:path atomically:YES encoding:NSUTF8StringEncoding error:nil]);
            assert(launch(tap) == 2 && attempts == before);
            opencc_live_release(tap);
            tap = bindLocalPlayer(route,path,&error);
            assert(tap && launch(tap) == 1 && !tap->playerPID && !tap->members && !opencc_live_wait_file(tap));
            assert(launch(tap) == 1 && attempts == before+1);
            NSString *pause = [row[@"id"] isEqual:@"file:vlc"] ? @"--start-paused" : @"--mpv-pause=yes";
            assert(observed.createsNewApplicationInstance && !observed.allowsRunningApplicationSubstitution);
            NSArray *expected = @[pause,path];
            assert([observed.arguments isEqual:expected]);
            assert([destination isEqual:installedPlayer(row[@"id"])[@"bundle"]]);
            opencc_live_release(tap);
            printf("%s: cancelled, stale route, replaced file blocked; isolated request %s; simulated failure, one request, no fallback\n",
                [row[@"label"] UTF8String],pause.UTF8String);
        }
        assert([NSFileManager.defaultManager removeItemAtPath:path error:nil]);
        assert([NSFileManager.defaultManager removeItemAtPath:folder error:nil]);
    }
    return 0;
}
