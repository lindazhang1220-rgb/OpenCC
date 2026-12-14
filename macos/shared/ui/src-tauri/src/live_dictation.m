#import <AppKit/AppKit.h>
#import <ApplicationServices/ApplicationServices.h>
#import <Carbon/Carbon.h>
#import "live_dictation_target.h"

// Carbon delivers only the requested chord and, during a take, Escape.
// Carbon registration, target checks and session transitions share the main queue.
extern void opencc_live_shortcut_signal(const char *key, int event);
extern void opencc_live_panel_anchor(const char *key, CGRect bounds);
static void scheduleAnchorRefresh(void);
enum { Trigger = 1, Stop, Cancel, Unavailable, Access };
static struct {
    EventHandlerRef handler;
    EventHotKeyRef shortcut, escape;
    UInt32 keyCode, modifiers, generation, escapeGeneration;
    bool pressed, hold, record, listening, stopping, lost, cancelled;
    CFAbsoluteTime start;
    AXObserverRef observer;
} binding;
static OCCTextTarget *target;
static NSString *session;
static NSTimer *watchdog;
static NSTimer *anchorTimer;
static NSUInteger anchorRevision;
static const NSTimeInterval prepareLimit = 30;
static const NSTimeInterval captureLimit = 300;
static NSMutableArray *workspaceTokens;

static int serialized(int (^block)(void)) {
    if (NSThread.isMainThread) return block();
    __block int result;
    dispatch_sync(dispatch_get_main_queue(),^{ result = block(); });
    return result;
}

static void releaseTarget(void) {
    ++anchorRevision;
    [anchorTimer invalidate];
    anchorTimer = nil;
    [watchdog invalidate];
    watchdog = nil;
    if (binding.observer) {
        CFRunLoopRemoveSource(CFRunLoopGetMain(),AXObserverGetRunLoopSource(binding.observer),kCFRunLoopCommonModes);
        CFRelease(binding.observer);
        binding.observer = NULL;
    }
    for (id observation in workspaceTokens)
        [NSWorkspace.sharedWorkspace.notificationCenter removeObserver:observation];
    workspaceTokens = nil;
    if (binding.escape) UnregisterEventHotKey(binding.escape);
    binding.escape = NULL;
    target = nil;
    session = nil;
    binding.listening = binding.stopping = binding.lost = binding.cancelled = false;
}

static void requestStop(bool discard) {
    if (!session || binding.cancelled || (binding.stopping && !discard)) return;
    binding.stopping = true;
    bool cancel = discard || !binding.listening;
    binding.cancelled = cancel;
    NSString *key = session;
    if (!binding.listening) releaseTarget();
    opencc_live_shortcut_signal(key.UTF8String,cancel ? Cancel : Stop);
}

static void lostTarget(void) {
    if (!session) return;
    binding.lost = true;
    // If recording was explicitly requested, retain the received part on
    // focus loss. An explicit Escape always discards it.
    requestStop(false);
}

static void changed(AXObserverRef observer, AXUIElementRef element, CFStringRef name, void *context) {
    (void)element; (void)context;
    if (!observer || observer != binding.observer) return;
    if (name && (CFEqual(name,kAXMovedNotification) || CFEqual(name,kAXResizedNotification) ||
                 CFEqual(name,kAXWindowMovedNotification) || CFEqual(name,kAXWindowResizedNotification) ||
                 CFEqual(name,kAXLayoutChangedNotification))) {
        scheduleAnchorRefresh();
        return;
    }
    lostTarget();
}

static bool observeCaret(void) {
    if (AXObserverCreate(target.pid,changed,&binding.observer) != kAXErrorSuccess) return false;
    AXUIElementRef app = (__bridge AXUIElementRef)target.app;
    AXUIElementRef field = (__bridge AXUIElementRef)target.field;
    if (AXObserverAddNotification(binding.observer,app,kAXFocusedUIElementChangedNotification,NULL) ||
        AXObserverAddNotification(binding.observer,app,kAXFocusedWindowChangedNotification,NULL) ||
        AXObserverAddNotification(binding.observer,field,kAXSelectedTextChangedNotification,NULL) ||
        AXObserverAddNotification(binding.observer,field,kAXValueChangedNotification,NULL)) return false;
    // These observations are optional. The focus and selection guards above
    // remain mandatory even when an editor doesn't report geometry changes.
    AXUIElementRef window = (__bridge AXUIElementRef)target.window;
    (void)AXObserverAddNotification(binding.observer,window,kAXMovedNotification,NULL);
    (void)AXObserverAddNotification(binding.observer,window,kAXResizedNotification,NULL);
    (void)AXObserverAddNotification(binding.observer,window,kAXWindowMovedNotification,NULL);
    (void)AXObserverAddNotification(binding.observer,window,kAXWindowResizedNotification,NULL);
    (void)AXObserverAddNotification(binding.observer,field,kAXLayoutChangedNotification,NULL);
    CFRunLoopAddSource(CFRunLoopGetMain(),AXObserverGetRunLoopSource(binding.observer),kCFRunLoopCommonModes);
    workspaceTokens = [NSMutableArray array];
    NSString *observed = session;
    for (NSString *name in @[NSWorkspaceDidActivateApplicationNotification, NSWorkspaceSessionDidResignActiveNotification,
                            NSWorkspaceWillSleepNotification, NSWorkspaceScreensDidSleepNotification]) {
        id entry = [NSWorkspace.sharedWorkspace.notificationCenter addObserverForName:name object:nil
            queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *note) {
                if (![observed isEqual:session]) return;
                if ([note.name isEqual:NSWorkspaceDidActivateApplicationNotification]) lostTarget();
                else requestStop(true);
            }];
        [workspaceTokens addObject:entry];
    }
    return true;
}

static bool released(void) {
    return binding.hold && !CGEventSourceKeyState(kCGEventSourceStateCombinedSessionState,binding.keyCode);
}

static void tick(NSTimer *timer) {
    if (timer != watchdog || !session) return;
    double age = NSProcessInfo.processInfo.systemUptime - binding.start;
    if (!binding.listening && age >= prepareLimit) requestStop(true);
    else if (!binding.lost && (activeProcess() != target.pid || IsSecureEventInputEnabled())) lostTarget();
    // The capture deadline acts like key-up, not Escape. A pending final
    // still observes loss of focus and explicit cancellation.
    else if (!binding.stopping && (released() || age >= captureLimit)) requestStop(false);
}

static void beginRequest(void) {
    if (!AXIsProcessTrusted()) { opencc_live_shortcut_signal("",Access); return; }
    target = textTarget();
    session = NSUUID.UUID.UUIDString.lowercaseString;
    if (!target || !observeCaret() || !sameCaret(target,textTarget(),0) ||
        RegisterEventHotKey(kVK_Escape,0,(EventHotKeyID){'OCCX',++binding.escapeGeneration},GetApplicationEventTarget(),
                            kEventHotKeyExclusive,&binding.escape)) {
        releaseTarget();
        opencc_live_shortcut_signal("",Unavailable);
        return;
    }
    if (released()) { releaseTarget(); return; }
    binding.start = NSProcessInfo.processInfo.systemUptime;
    watchdog = [NSTimer timerWithTimeInterval:0.1 repeats:YES block:^(NSTimer *timer) { tick(timer); }];
    [NSRunLoop.mainRunLoop addTimer:watchdog forMode:NSRunLoopCommonModes];
    opencc_live_shortcut_signal(session.UTF8String,Trigger);
}

static OSStatus chordEvent(EventHandlerCallRef next, EventRef event, void *context) {
    (void)next; (void)context;
    EventHotKeyID key;
    if (GetEventParameter(event,kEventParamDirectObject,typeEventHotKeyID,NULL,sizeof(key),NULL,&key) ||
        !binding.shortcut) return eventNotHandledErr;
    bool down = GetEventKind(event) == kEventHotKeyPressed;
    if (key.signature == 'OCCX') {
        if (down && key.id == binding.escapeGeneration) requestStop(true);
        return noErr;
    }
    if (key.signature != 'OCCD' || key.id != binding.generation) return eventNotHandledErr;
    if (down == binding.pressed) return noErr;
    binding.pressed = down;
    if (session) {
        if (down != binding.hold) requestStop(false);
    } else if (down) beginRequest();
    return noErr;
}

int opencc_shortcut_set(UInt32 key, UInt32 bits, bool hold, bool record, bool ask) {
    return serialized(^int{
        if (session) return 1;
        if (!key) {
            if (binding.shortcut && UnregisterEventHotKey(binding.shortcut)) return 1;
            binding.shortcut = NULL;
            binding.pressed = false;
            if (binding.handler) RemoveEventHandler(binding.handler);
            binding.handler = NULL;
            return 0;
        }
        static const UInt32 codes[] = {
            kVK_ANSI_A,kVK_ANSI_B,kVK_ANSI_C,kVK_ANSI_D,kVK_ANSI_E,kVK_ANSI_F,kVK_ANSI_G,
            kVK_ANSI_H,kVK_ANSI_I,kVK_ANSI_J,kVK_ANSI_K,kVK_ANSI_L,kVK_ANSI_M,kVK_ANSI_N,
            kVK_ANSI_O,kVK_ANSI_P,kVK_ANSI_Q,kVK_ANSI_R,kVK_ANSI_S,kVK_ANSI_T,kVK_ANSI_U,
            kVK_ANSI_V,kVK_ANSI_W,kVK_ANSI_X,kVK_ANSI_Y,kVK_ANSI_Z };
        if (key < 'A' || key > 'Z' || bits > 15 || !(bits & (bits-1))) return 1;
        if (!AXIsProcessTrusted()) {
            if (ask) AXIsProcessTrustedWithOptions((__bridge CFDictionaryRef)@{
                (__bridge NSString *)kAXTrustedCheckOptionPrompt:@YES});
            return 2;
        }
        UInt32 code = codes[key-'A'];
        UInt32 flags = ((bits&1) ? optionKey : 0) | ((bits&2) ? controlKey : 0) |
                       ((bits&4) ? shiftKey : 0) | ((bits&8) ? cmdKey : 0);
        if (!binding.handler) {
            const EventTypeSpec types[] = {{kEventClassKeyboard,kEventHotKeyPressed},
                                           {kEventClassKeyboard,kEventHotKeyReleased}};
            if (InstallApplicationEventHandler(chordEvent,2,types,NULL,&binding.handler)) return 1;
        }
        if (!binding.shortcut || binding.keyCode != code || binding.modifiers != flags) {
            EventHotKeyRef fresh = NULL;
            UInt32 generation = binding.generation + 1;
            if (RegisterEventHotKey(code,flags,(EventHotKeyID){'OCCD',generation},GetApplicationEventTarget(),
                                    kEventHotKeyExclusive,&fresh)) return 1;
            if (binding.shortcut && UnregisterEventHotKey(binding.shortcut)) {
                UnregisterEventHotKey(fresh);
                return 1;
            }
            binding.shortcut = fresh;
            binding.generation = generation;
            binding.pressed = false;
            binding.keyCode = code;
            binding.modifiers = flags;
        }
        binding.hold = hold;
        binding.record = record;
        return 0;
    });
}

static bool currentSession(const char *key) {
    return session && [session isEqual:[NSString stringWithUTF8String:key]];
}

static bool canLocateCaret(void) {
    return session && target && !binding.cancelled && !binding.lost && !binding.stopping &&
        activeProcess()==target.pid && !IsSecureEventInputEnabled() && AXIsProcessTrusted();
}

static bool readAnchor(id fieldObject, CFIndex position, CGRect *bounds) {
    AXUIElementRef edit = (__bridge AXUIElementRef)fieldObject;
    CFRange range = CFRangeMake(position,0);
    AXValueRef anchor = AXValueCreate(kAXValueCFRangeType,&range);
    CFTypeRef value = NULL;
    if (anchor) {
        AXUIElementCopyParameterizedAttributeValue(edit,kAXBoundsForRangeParameterizedAttribute,anchor,&value);
        CFRelease(anchor);
    }
    CGRect caret = CGRectZero;
    if (value) {
        if (CFGetTypeID(value)==AXValueGetTypeID())
            AXValueGetValue((AXValueRef)value,kAXValueCGRectType,&caret);
        CFRelease(value);
    }
    if (caret.size.height>0) {
        caret.size.width=MAX(caret.size.width,1);
        *bounds=caret;
        return true;
    }
    // Single-line fields may expose only their outer box.
    id pos=axCopy(edit,kAXPositionAttribute), size=axCopy(edit,kAXSizeAttribute);
    if (!pos || !size || CFGetTypeID((__bridge CFTypeRef)pos)!=AXValueGetTypeID() ||
        CFGetTypeID((__bridge CFTypeRef)size)!=AXValueGetTypeID()) return false;
    CGRect field=CGRectZero;
    if (!AXValueGetValue((__bridge AXValueRef)pos,kAXValueCGPointType,&field.origin) ||
        !AXValueGetValue((__bridge AXValueRef)size,kAXValueCGSizeType,&field.size) ||
        CGRectIsEmpty(field) || field.size.height>260) return false;
    *bounds=field;
    return true;
}

bool opencc_live_dictation_rect(const char *key, CGRect *bounds) {
    return NSThread.isMainThread && key && bounds && currentSession(key) && canLocateCaret() &&
        readAnchor(target.field,target.position,bounds);
}

// Position changes do not change the destination. Coalesce resize bursts,
// query only the captured range off the UI thread, then reject stale replies.
static void scheduleAnchorRefresh(void) {
    if (!session || binding.stopping) return;
    NSUInteger revision=++anchorRevision;
    [anchorTimer invalidate];
    anchorTimer=[NSTimer timerWithTimeInterval:0.15 repeats:NO block:^(NSTimer *timer) {
        if (timer!=anchorTimer) return;
        anchorTimer=nil;
        if (!canLocateCaret()) return;
        NSString *key=session;
        id field=target.field;
        CFIndex position=target.position;
        dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED,0),^{
            CGRect bounds=CGRectZero;
            if (!readAnchor(field,position,&bounds)) return;
            dispatch_async(dispatch_get_main_queue(),^{
                if (revision==anchorRevision && key==session && canLocateCaret())
                    opencc_live_panel_anchor(key.UTF8String,bounds);
            });
        });
    }];
    [NSRunLoop.mainRunLoop addTimer:anchorTimer forMode:NSRunLoopCommonModes];
}

// Preflight may run several times. Only an accepted packet can move the
// shortcut from the preparation deadline to the capture deadline.
static bool checkShortcut(const char *key, bool record, bool begin) {
    return serialized(^int{
        if (!currentSession(key) || binding.listening || binding.stopping || binding.record != record ||
            binding.lost || !sameCaret(target,textTarget(),0) || released()) return false;
        double now = NSProcessInfo.processInfo.systemUptime;
        if (now - binding.start >= prepareLimit) return false;
        if (begin) {
            binding.start = now;
            binding.listening = true;
        }
        return true;
    });
}

bool opencc_shortcut_allow(const char *key, bool record) {
    return checkShortcut(key,record,false);
}

bool opencc_shortcut_first_audio(const char *key, bool record, uint64_t frames, uint32_t rate) {
    return frames && rate && checkShortcut(key,record,true);
}

void opencc_shortcut_stop(const char *key, bool discard) {
    serialized(^int{
        if (currentSession(key)) requestStop(discard);
        return 0;
    });
}

int opencc_shortcut_finish(const char *key, const char *utf8) {
    return serialized(^int{
        if (!currentSession(key)) return Discard;
        OCCTextTarget *destination = target;
        bool discard = binding.cancelled;
        bool write = binding.listening && !discard && !binding.lost && binding.stopping && utf8;
        releaseTarget();
        if (discard) return Discard;
        return write ? insertOnce(destination,[NSString stringWithUTF8String:utf8]) : NoWrite;
    });
}

void opencc_shortcut_dismiss(const char *key) {
    serialized(^int{
        if (currentSession(key) && !binding.listening) releaseTarget();
        return 0;
    });
}

void opencc_shortcut_close(void) {
    serialized(^int{ releaseTarget(); return 0; });
    opencc_shortcut_set(0,0,false,false,false);
}
