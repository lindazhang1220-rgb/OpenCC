// A file selection is a draft. Audio may only come from the exact process
// returned by a user-requested new launch, never another copy of the player.
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>
#include <sys/stat.h>
#include <sys/mount.h>

static NSString *fileStamp(NSString *path, BOOL executable) {
    struct stat st;
    struct statfs volume;
    const char *p = path.fileSystemRepresentation;
    if (!p || lstat(p,&st) || !S_ISREG(st.st_mode) || st.st_size <= 0 ||
        statfs(p,&volume) || !(volume.f_flags & MNT_LOCAL) || access(p,executable ? X_OK : R_OK)) return nil;
    return [NSString stringWithFormat:@"%d:%llu:%lld:%lld:%ld",st.st_dev,(unsigned long long)st.st_ino,
            (long long)st.st_size,(long long)st.st_mtimespec.tv_sec,st.st_mtimespec.tv_nsec];
}

static NSString *playbackFileStamp(NSString *path) {
    if (![path hasPrefix:@"/"] || [path hasPrefix:@"//"] ||
        [path rangeOfCharacterFromSet:NSCharacterSet.controlCharacterSet].length) return nil;
    NSString *types = @" wav mp3 mp4 mov mkv webm m4a flac ogg aac opus aif aiff avi wma m4v m4b mpg mpeg mts m2ts ts wmv flv 3gp ogv oga mka caf ac3 weba ";
    NSString *ext = path.pathExtension.lowercaseString;
    if (!ext.length || [ext containsString:@" "] ||
        ![types containsString:[NSString stringWithFormat:@" %@ ",ext]]) return nil;
    return fileStamp(path,NO);
}

static NSDictionary *registeredMediaApp(NSString *key, NSString *name, NSString *identifier) {
    NSString *leaf = [name stringByAppendingPathExtension:@"app"];
    NSWorkspace *workspace = NSWorkspace.sharedWorkspace;
    NSArray *registered = [workspace URLsForApplicationsWithBundleIdentifier:identifier];
    // LaunchServices can also return installer backups, mounted images,
    // test copies and the Trash. Never silently choose one of those.
    for (NSString *base in @[@"/Applications",[NSHomeDirectory() stringByAppendingPathComponent:@"Applications"]]) {
        NSString *package = [base stringByAppendingPathComponent:leaf];
        for (NSURL *url in registered) {
            if (!url.isFileURL || ![url.path isEqual:package] ||
                ![url.URLByResolvingSymlinksInPath.path isEqual:package]) continue;
            NSBundle *app = [NSBundle bundleWithURL:url];
            NSString *exe = [package stringByAppendingFormat:@"/Contents/MacOS/%@",name];
            if (![app.bundleIdentifier isEqual:identifier] || ![exe isEqual:app.executablePath]) continue;
            NSString *stamp = fileStamp(exe,YES);
            if (!stamp) continue;
            NSString *token = endpointKey(key,0,[exe stringByAppendingFormat:@":%@",stamp]);
            if (token) return @{@"id":key,@"label":name,@"route":token,@"identifier":identifier,
                                @"bundle":url,@"executable":exe};
        }
    }
    return nil;
}

static NSDictionary *installedPlayer(NSString *key) {
    BOOL vlc = [key isEqual:@"file:vlc"];
    if (!vlc && ![key isEqual:@"file:iina"]) return nil;
    NSString *name = vlc ? @"VLC" : @"IINA";
    NSString *identifier = vlc ? @"org.videolan.vlc" : @"com.colliderli.iina";
    return registeredMediaApp(key,name,identifier);
}

char *opencc_live_players(const char *extension) {
    @autoreleasepool {
        NSString *suffix = [NSString stringWithUTF8String:extension];
        if (!suffix.length || suffix.length > 8 ||
            [suffix rangeOfCharacterFromSet:NSCharacterSet.alphanumericCharacterSet.invertedSet].length) return NULL;
        UTType *type = [UTType typeWithFilenameExtension:suffix];
        NSURL *preferred = type ? [NSWorkspace.sharedWorkspace URLForApplicationToOpenContentType:type] : nil;
        NSMutableArray *list = [NSMutableArray array];
        for (NSString *key in @[@"file:iina",@"file:vlc"]) {
            NSDictionary *player = installedPlayer(key);
            if (!player) continue;
            BOOL matched = [preferred.path isEqual:[player[@"bundle"] path]];
            [list addObject:@{@"kind":@"player",@"id":key,@"label":player[@"label"],
                              @"route":player[@"route"],@"preferred":@(matched)}];
        }
        NSData *data = [NSJSONSerialization dataWithJSONObject:list options:0 error:nil];
        return data ? strndup(data.bytes,data.length) : NULL;
    }
}

static LiveTap *bindLocalPlayer(NSString *route, NSString *path, int *failure) {
    NSString *key = [route hasPrefix:@"file:iina:"] ? @"file:iina" : @"file:vlc";
    NSDictionary *player = installedPlayer(key);
    NSString *stamp = playbackFileStamp(path);
    *failure = stamp ? 1 : 2;
    if (!stamp || ![player[@"route"] isEqual:route]) return NULL;
    LiveTap *t = newTap(route);
    if (!t) return NULL;
    t->file = CFBridgingRetain(@{@"player":player,@"path":path,@"stamp":stamp});
    t->channels = 2;
    return t;
}

LiveTap *opencc_live_bind_file(const char *route, const char *path, int *failure) {
    @autoreleasepool {
        return bindLocalPlayer([NSString stringWithUTF8String:route],[NSString stringWithUTF8String:path],failure);
    }
}

static NSWorkspaceOpenConfiguration *playerConfiguration(NSDictionary *draft) {
    NSWorkspaceOpenConfiguration *config = NSWorkspaceOpenConfiguration.configuration;
    config.createsNewApplicationInstance = YES;
    config.allowsRunningApplicationSubstitution = NO;
    config.addsToRecentItems = NO;
    config.promptsUserIfNeeded = NO;
    // Separate arguments, no shell, no remote control and no URL conversion.
    // The user retains transport controls and starts playback in this player.
    NSString *pause = [draft[@"player"][@"id"] isEqual:@"file:vlc"] ? @"--start-paused" : @"--mpv-pause=yes";
    config.arguments = @[pause,draft[@"path"]];
    return config;
}

static BOOL sameFilePlayer(LiveTap *t) {
    struct proc_bsdinfo born;
    NSDictionary *draft = (__bridge NSDictionary *)t->file;
    return identity(t->playerPID,&born) &&
           [processKey(&born) isEqual:(__bridge NSString *)t->source] &&
           [draft[@"player"][@"executable"] isEqual:binaryPath(t->playerPID)];
}

static NSDictionary *fileClients(LiveTap *t) {
    if (!sameFilePlayer(t)) return nil;
    // Query this PID even if the paused player has no running output yet.
    AudioObjectPropertyAddress at = { kAudioHardwarePropertyTranslatePIDToProcessObject,
        kAudioObjectPropertyScopeGlobal,kAudioObjectPropertyElementMain };
    AudioObjectID client = kAudioObjectUnknown;
    UInt32 size = sizeof(client);
    pid_t owner = 0;
    if (AudioObjectGetPropertyData(kAudioObjectSystemObject,&at,sizeof(t->playerPID),&t->playerPID,&size,&client) ||
        size != sizeof(client) || !client || !readProperty(client,kAudioProcessPropertyPID,&owner,sizeof(owner)) ||
        owner != t->playerPID || !sameFilePlayer(t)) return nil;
    return @{@(client):(__bridge NSString *)t->source};
}

// Called once on the session's blocking thread, only after the matching model
// is ready. A completion cannot launch anything or reference a retired tap.
int opencc_live_launch_file(LiveTap *t) {
    @autoreleasepool {
        if (!t->file || t->requested || t->playerPID || NSThread.isMainThread || atomic_load(&t->cancelled)) return 1;
        t->requested = true;
        NSDictionary *draft = (__bridge NSDictionary *)t->file;
        NSDictionary *player = draft[@"player"];
        if (![player isEqual:installedPlayer(player[@"id"])]) return 1;
        if (![draft[@"stamp"] isEqual:playbackFileStamp(draft[@"path"])]) return 2;
        NSMutableSet *prior = [NSMutableSet set];
        for (NSRunningApplication *app in [NSRunningApplication runningApplicationsWithBundleIdentifier:player[@"identifier"]])
            [prior addObject:@(app.processIdentifier)];
        dispatch_semaphore_t result = dispatch_semaphore_create(0);
        __block NSRunningApplication *opened = nil;
        NSWorkspaceOpenConfiguration *config = playerConfiguration(draft);
        if (atomic_load(&t->cancelled)) return 1;
        [NSWorkspace.sharedWorkspace openApplicationAtURL:player[@"bundle"] configuration:config
            completionHandler:^(NSRunningApplication *app,NSError *error) {
                if (!error) opened = app;
                dispatch_semaphore_signal(result);
            }];
        for (unsigned i=0; i<200; i++) {
            if (atomic_load(&t->cancelled)) return 1;
            if (!dispatch_semaphore_wait(result,dispatch_time(DISPATCH_TIME_NOW,50*NSEC_PER_MSEC))) break;
            if (i==199) return 1;
        }
        pid_t pid = opened.processIdentifier;
        struct proc_bsdinfo born;
        if (atomic_load(&t->cancelled) || !opened || opened.terminated || [prior containsObject:@(pid)] ||
            ![player[@"identifier"] isEqual:opened.bundleIdentifier] ||
            ![[player[@"bundle"] path] isEqual:opened.bundleURL.path] || !identity(pid,&born) ||
            ![player[@"executable"] isEqual:binaryPath(pid)] ||
            ![draft[@"stamp"] isEqual:playbackFileStamp(draft[@"path"])]) return 1;
        t->playerPID = pid;
        CFRelease(t->source);
        t->source = CFBridgingRetain(processKey(&born));
        return sameFilePlayer(t) ? 0 : 1;
    }
}

// The user may wait before pressing Play. Never widen to a sibling instance,
// the current default device, or an application that reused the same PID.
bool opencc_live_wait_file(LiveTap *t) {
    if (!t->file || !t->playerPID || t->members) return false;
    while (!atomic_load(&t->cancelled)) {
        @autoreleasepool {
            if (!sameFilePlayer(t)) return false;
            NSDictionary *clients = fileClients(t);
            if (clients) {
                t->members = CFBridgingRetain(clients);
                return !atomic_load(&t->cancelled);
            }
        }
        usleep(50000);
    }
    return false;
}
