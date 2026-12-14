// Only browsers whose audio processes can be attributed to the selected
// application tree. Never select a generic WebKit helper by its display name.
static NSDictionary *browserInstall(NSString *key) {
    if ([key isEqual:@"browser:chrome"])
        return registeredMediaApp(key,@"Google Chrome",@"com.google.Chrome");
    if ([key isEqual:@"browser:edge"])
        return registeredMediaApp(key,@"Microsoft Edge",@"com.microsoft.edgemac");
    return nil;
}

// A normal browser may execute a signed clone of its on-disk binary.
// LaunchServices still supplies the registered application URL. Require that
// URL and the lifetime of the actual process (not a matching window title).
static NSString *browserOwner(NSDictionary *app, NSRunningApplication *running) {
    struct proc_bsdinfo birth;
    if (!running || running.terminated || ![running.bundleIdentifier isEqual:app[@"identifier"]] ||
        ![running.bundleURL.path isEqual:[app[@"bundle"] path]] ||
        !identity(running.processIdentifier,&birth)) return nil;
    return processKey(&birth);
}

static NSDictionary *browserState(NSDictionary *app) {
    NSArray *running = [NSRunningApplication runningApplicationsWithBundleIdentifier:app[@"identifier"]];
    if (running.count > 1) return nil;
    NSString *owner = running.count ? browserOwner(app,running.firstObject) : @"new";
    if (!owner) return nil;
    BOOL busy = NO;
    if (running.count) {
        NSArray *clients = readIDs(kAudioObjectSystemObject,kAudioHardwarePropertyProcessObjectList,
                                   kAudioObjectPropertyScopeGlobal);
        if (!clients) return nil;
        for (NSNumber *item in clients) {
            AudioObjectID client = item.unsignedIntValue;
            pid_t pid = 0, after = 0;
            UInt32 active = 0;
            if (!readProperty(client,kAudioProcessPropertyPID,&pid,sizeof(pid))) return nil;
            if (![applicationFor(pid)[@"id"] isEqual:owner]) continue;
            if (!readProperty(client,kAudioProcessPropertyIsRunningOutput,&active,sizeof(active)) ||
                !readProperty(client,kAudioProcessPropertyPID,&after,sizeof(after)) || after != pid) return nil;
            if (active) { busy = YES; break; }
        }
        if (![owner isEqual:browserOwner(app,running.firstObject)]) return nil;
    }
    NSString *identityKey = [app[@"route"] stringByAppendingFormat:@":%@",owner];
    return @{@"route":endpointKey(app[@"id"],0,identityKey),@"owner":owner,@"busy":@(busy)};
}

char *opencc_live_browsers(void) {
    @autoreleasepool {
        NSWorkspace *workspace = NSWorkspace.sharedWorkspace;
        // Resolve both schemes locally. Neither query contains the user's URL.
        NSURL *http = [workspace URLForApplicationToOpenURL:[NSURL URLWithString:@"http://example.invalid/"]];
        NSURL *https = [workspace URLForApplicationToOpenURL:[NSURL URLWithString:@"https://example.invalid/"]];
        NSMutableArray *rows = [NSMutableArray array];
        for (NSString *key in @[@"browser:chrome",@"browser:edge"]) {
            NSDictionary *app = browserInstall(key);
            if (!app) continue;
            NSDictionary *state = browserState(app);
            NSString *bundle = [app[@"bundle"] path];
            BOOL preferred = [http.path isEqual:bundle] && [https.path isEqual:bundle];
            NSMutableDictionary *row = [@{@"id":key,@"label":app[@"label"],@"kind":@"browser",
                @"preferred":@(preferred),@"busy":state[@"busy"] ?: @NO} mutableCopy];
            if (state && ![state[@"busy"] boolValue]) row[@"route"] = state[@"route"];
            [rows addObject:row];
        }
        NSData *json = [NSJSONSerialization dataWithJSONObject:rows options:0 error:nil];
        return json ? strndup(json.bytes,json.length) : NULL;
    }
}

LiveTap *opencc_live_bind_browser(const char *input, int *failure) {
    @autoreleasepool {
        NSString *route = [NSString stringWithUTF8String:input];
        NSString *key = [route hasPrefix:@"browser:chrome:"] ? @"browser:chrome" : @"browser:edge";
        NSDictionary *app = browserInstall(key);
        NSDictionary *state = app ? browserState(app) : nil;
        *failure = [state[@"busy"] boolValue] ? 2 : 1;
        if (!state || *failure == 2 || ![route isEqual:state[@"route"]]) return NULL;
        LiveTap *t = newTap(route);
        if (!t) return NULL;
        t->browser = CFBridgingRetain(@{@"app":app,@"owner":state[@"owner"]});
        t->channels = 2;
        return t;
    }
}

static BOOL sameBrowser(LiveTap *t) {
    NSDictionary *draft = (__bridge NSDictionary *)t->browser;
    NSRunningApplication *active = [NSRunningApplication runningApplicationWithProcessIdentifier:t->playerPID];
    return [(__bridge NSString *)t->source isEqual:browserOwner(draft[@"app"],active)];
}

// Rust verified and canonicalized the URL before preparing the session.
// No command line, shell, logging, downloader, default-app open or retries.
int opencc_live_open_browser(LiveTap *t, const char *url) {
    @autoreleasepool {
        if (!t->browser || t->requested || NSThread.isMainThread || atomic_load(&t->cancelled)) return 1;
        t->requested = true;
        NSURL *link = [NSURL URLWithString:[NSString stringWithUTF8String:url]];
        if ((![link.scheme isEqual:@"https"] && ![link.scheme isEqual:@"http"]) ||
            !link.host.length || link.user || link.password) return 1;
        NSDictionary *draft = (__bridge NSDictionary *)t->browser;
        NSDictionary *app = draft[@"app"];
        if (![app isEqual:browserInstall(app[@"id"])]) return 1;
        NSDictionary *state = browserState(app);
        if ([state[@"busy"] boolValue]) return 2;
        if (![state[@"route"] isEqual:(__bridge NSString *)t->source]) return 1;
        NSWorkspaceOpenConfiguration *config = NSWorkspaceOpenConfiguration.configuration;
        config.createsNewApplicationInstance = NO;
        config.allowsRunningApplicationSubstitution = NO;
        config.addsToRecentItems = NO;
        config.promptsUserIfNeeded = NO;
        dispatch_semaphore_t result = dispatch_semaphore_create(0);
        __block NSRunningApplication *opened = nil;
        if (atomic_load(&t->cancelled)) return 1;
        [NSWorkspace.sharedWorkspace openURLs:@[link] withApplicationAtURL:app[@"bundle"] configuration:config
            completionHandler:^(NSRunningApplication *browser,NSError *error) {
                if (!error) opened = browser;
                dispatch_semaphore_signal(result);
            }];
        for (unsigned i=0; i<200; i++) {
            if (atomic_load(&t->cancelled)) return 1;
            if (!dispatch_semaphore_wait(result,dispatch_time(DISPATCH_TIME_NOW,50*NSEC_PER_MSEC))) break;
            if (i==199) return 1;
        }
        NSString *key = browserOwner(app,opened);
        if (!key || atomic_load(&t->cancelled) ||
            (![draft[@"owner"] isEqual:@"new"] && ![key isEqual:draft[@"owner"]]) ||
            ![app isEqual:browserInstall(app[@"id"])]) return 1;
        t->playerPID = opened.processIdentifier;
        CFRelease(t->source);
        t->source = CFBridgingRetain(key);
        return sameBrowser(t) ? 0 : 1;
    }
}

// Web pages can wait for login or a user Play action. A new process with
// the same browser name never inherits the original session's consent.
bool opencc_live_wait_browser(LiveTap *t) {
    if (!t->browser || !t->playerPID || t->members) return false;
    while (!atomic_load(&t->cancelled)) {
        @autoreleasepool {
            if (!sameBrowser(t)) return false;
            NSDictionary *clients = selectedClients((__bridge NSString *)t->source);
            if (clients.count) {
                t->members = CFBridgingRetain(clients);
                return !atomic_load(&t->cancelled) && sameBrowser(t);
            }
        }
        usleep(50000);
    }
    return false;
}
