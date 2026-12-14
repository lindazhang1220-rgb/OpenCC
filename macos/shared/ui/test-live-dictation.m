// Unit seam at Carbon registration and AX IPC only. No keyboard event is
// posted, no application observed, no microphone opened, no TCC request.
#import <AppKit/AppKit.h>
#import <ApplicationServices/ApplicationServices.h>
#import <Carbon/Carbon.h>
#include <assert.h>

static int presses, stops, cancellations, rejections, writes, prompts, installs;
static BOOL trusted, secure, reserved, fieldWritable, held, timeout;
static BOOL area, disabled;
static AXError enabledStatus;
static pid_t front;
static NSString *key, *windowName, *fieldName, *subrole, *contents;
static CFRange caret;
static CFRunLoopSourceRef source;
static EventHotKeyID trigger, escape;
static NSString *const expected = @"测试 OK";
static int anchorUpdates;
static dispatch_semaphore_t readStarted, resumeRead, readDone;

void opencc_live_panel_anchor(const char *sessionID, CGRect bounds) {
    assert(NSThread.isMainThread && [key isEqual:[NSString stringWithUTF8String:sessionID]]);
    assert(CGRectEqualToRect(bounds,CGRectMake(45,60,1,19)));
    anchorUpdates++;
}

@interface LocalWorkspace : NSObject
@property(nonatomic) NSNotificationCenter *notificationCenter;
@end
@implementation LocalWorkspace
+ (LocalWorkspace *)sharedWorkspace {
    static LocalWorkspace *workspace;
    if (!workspace) {
        workspace = [LocalWorkspace new];
        workspace.notificationCenter = [NSNotificationCenter new];
    }
    return workspace;
}
- (LocalWorkspace *)frontmostApplication { return self; }
- (pid_t)processIdentifier { return front; }
@end

void opencc_live_shortcut_signal(const char *sessionID, int event) {
    if (event == 1) { presses++; key = [NSString stringWithUTF8String:sessionID]; }
    if (event == 2) stops++;
    if (event == 3) cancellations++;
    if (event == 4 || event == 5) rejections++;
}

static AXError readAttribute(AXUIElementRef element, CFStringRef name, CFTypeRef *result) {
    assert(element);
    id answer = nil;
    if (CFEqual(name,kAXFocusedWindowAttribute) || CFEqual(name,kAXWindowAttribute)) answer = windowName;
    else if (CFEqual(name,kAXFocusedUIElementAttribute)) answer = fieldName;
    else if (CFEqual(name,kAXEnabledAttribute)) {
        if (enabledStatus != kAXErrorSuccess) return enabledStatus;
        answer = @(!disabled);
    }
    else if (CFEqual(name,kAXFocusedAttribute)) answer = @YES;
    else if (CFEqual(name,kAXRoleAttribute)) answer = area ? @"AXTextArea" : @"AXTextField";
    else if (CFEqual(name,kAXSubroleAttribute)) answer = subrole;
    else if (CFEqual(name,kAXNumberOfCharactersAttribute)) answer = @(contents.length);
    else if (CFEqual(name,kAXSelectedTextRangeAttribute)) {
        *result = AXValueCreate(kAXValueCFRangeType,&caret);
        return kAXErrorSuccess;
    } else assert(false);
    *result = CFBridgingRetain(answer);
    return answer ? kAXErrorSuccess : kAXErrorNoValue;
}
static AXError writeSelection(AXUIElementRef element, CFStringRef attr, CFTypeRef value) {
    assert(CFEqual(attr,kAXSelectedTextAttribute) && !caret.length && fieldWritable && !secure);
    assert([(__bridge NSString *)element isEqual:@"text"]);
    NSString *text = (__bridge NSString *)value;
    writes++;
    contents = [contents stringByReplacingCharactersInRange:NSMakeRange(caret.location,0) withString:text];
    caret.location += text.length;
    return timeout ? kAXErrorCannotComplete : kAXErrorSuccess;
}
static AXError readRange(AXUIElementRef element, CFStringRef name, CFTypeRef arg, CFTypeRef *out) {
    CFRange r;
    if (CFEqual(name,kAXBoundsForRangeParameterizedAttribute)) {
        assert(!NSThread.isMainThread && AXValueGetValue((AXValueRef)arg,kAXValueCFRangeType,&r));
        assert(r.location==2 && r.length==0);
        if (readStarted) {
            dispatch_semaphore_signal(readStarted);
            assert(!dispatch_semaphore_wait(resumeRead,dispatch_time(DISPATCH_TIME_NOW,NSEC_PER_SEC)));
            dispatch_semaphore_signal(readDone);
        }
        CGRect rect=CGRectMake(45,60,0,19);
        *out=AXValueCreate(kAXValueCGRectType,&rect);
        return kAXErrorSuccess;
    }
    assert(element && CFEqual(name,kAXStringForRangeParameterizedAttribute));
    assert(AXValueGetValue((AXValueRef)arg,kAXValueCFRangeType,&r));
    assert(r.location == 2 && (NSUInteger)r.length == expected.length);
    *out = CFBridgingRetain([contents substringWithRange:NSMakeRange(r.location,r.length)]);
    return kAXErrorSuccess;
}
static OSStatus registerKey(UInt32 code, UInt32 flags, EventHotKeyID idKey, EventTargetRef target,
                            OptionBits options, EventHotKeyRef *result) {
    (void)target;
    assert(options==kEventHotKeyExclusive);
    if (reserved) return eventHotKeyExistsErr;
    if (code==kVK_Escape) escape=idKey;
    else { assert(code==kVK_ANSI_D && flags==(cmdKey|controlKey|shiftKey)); trigger=idKey; }
    *result = (EventHotKeyRef)(uintptr_t)(code+1);
    installs++;
    return noErr;
}

#define NSWorkspace LocalWorkspace
#define AXIsProcessTrusted() trusted
#define AXIsProcessTrustedWithOptions(opts) ((void)++prompts)
#define IsSecureEventInputEnabled() secure
#define AXUIElementCreateApplication(pid) ((AXUIElementRef)CFRetain(CFSTR("fixture")))
#define AXUIElementGetTypeID() CFStringGetTypeID()
#define AXUIElementSetMessagingTimeout(el,t) ((void)(el), kAXErrorSuccess)
#define AXUIElementGetPid(el,p) (*(p)=front,kAXErrorSuccess)
#define AXUIElementIsAttributeSettable(el,k,ok) (*(ok)=fieldWritable,kAXErrorSuccess)
#define AXUIElementCopyAttributeValue readAttribute
#define AXUIElementSetAttributeValue writeSelection
#define AXUIElementCopyParameterizedAttributeValue readRange
#define AXObserverCreate(pid,cb,out) ((void)(cb),*(out)=(AXObserverRef)CFRetain(CFSTR("observer")),kAXErrorSuccess)
#define AXObserverAddNotification(o,e,n,p) ((void)(e),kAXErrorSuccess)
#define AXObserverGetRunLoopSource(o) source
#define CGEventSourceKeyState(state,code) held
#define GetApplicationEventTarget() NULL
#define RegisterEventHotKey registerKey
#define UnregisterEventHotKey(x) ((void)(x),--installs,noErr)
#undef InstallApplicationEventHandler
#define InstallApplicationEventHandler(cb,n,types,data,ref) ((void)(types),*(ref)=(EventHandlerRef)(uintptr_t)1,noErr)
#define RemoveEventHandler(x) ((void)(x))
#import "src-tauri/src/live_dictation.m"

static void fire(EventHotKeyID keyId, bool down) {
    EventRef event = NULL;
    if (keyId.signature=='OCCD') held=down;
    assert(!CreateEvent(NULL,kEventClassKeyboard,down?kEventHotKeyPressed:kEventHotKeyReleased,0,0,&event));
    assert(!SetEventParameter(event,kEventParamDirectObject,typeEventHotKeyID,sizeof(keyId),&keyId));
    assert(!chordEvent(NULL,event,NULL));
    ReleaseEvent(event);
}
static void reset(void) {
    assert(!session);
    contents=@"abcd"; caret=CFRangeMake(2,0);
    windowName=@"window"; fieldName=@"text"; front=getpid()+1;
    subrole=nil; secure=timeout=false; fieldWritable=true;
    area=disabled=false; enabledStatus=kAXErrorSuccess;
}
static void start(bool record) {
    reset();
    int count=presses;
    fire(trigger,true); fire(trigger,true);
    assert(presses==count+1 && session && installs==2);
    assert(!opencc_shortcut_allow(key.UTF8String,!record));
    assert(opencc_shortcut_allow(key.UTF8String,record));
    assert(opencc_shortcut_first_audio(key.UTF8String,record,441,44100));
    assert(!opencc_shortcut_first_audio(key.UTF8String,record,441,44100));
}
static int finish(void) {
    int result=opencc_shortcut_finish(key.UTF8String,expected.UTF8String);
    assert(opencc_shortcut_finish(key.UTF8String,expected.UTF8String)==Discard);
    assert(!session && installs==1);
    return result;
}

int main(int argc,const char *argv[]) { @autoreleasepool {
    CFRunLoopSourceContext context = {0};
    source = CFRunLoopSourceCreate(NULL,0,&context);
    assert(opencc_shortcut_set('D',14,true,false,false)==2 && prompts==0);
    assert(opencc_shortcut_set('D',14,true,false,true)==2 && prompts==1);
    trusted=true;
    assert(opencc_shortcut_set('D',8,true,false,false)==1 && installs==0);
    assert(!opencc_shortcut_set('D',14,true,false,false) && installs==1);
    if (argc==2 && !strcmp(argv[1],"--geometry")) {
        start(false);
        for(int i=0;i<12;i++) changed(binding.observer,NULL,
            i%2 ? kAXMovedNotification : kAXWindowResizedNotification,NULL);
        [NSRunLoop.mainRunLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:.45]];
        assert(anchorUpdates==1 && !binding.stopping && !writes && prompts==1);
        readStarted=dispatch_semaphore_create(0);
        resumeRead=dispatch_semaphore_create(0);
        readDone=dispatch_semaphore_create(0);
        changed(binding.observer,NULL,kAXLayoutChangedNotification,NULL);
        [NSRunLoop.mainRunLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:.25]];
        assert(!dispatch_semaphore_wait(readStarted,DISPATCH_TIME_NOW));
        changed(binding.observer,NULL,kAXSelectedTextChangedNotification,NULL);
        assert(binding.lost && binding.stopping);
        fire(trigger,false);
        assert(finish()==NoWrite);
        start(false);
        dispatch_semaphore_signal(resumeRead);
        assert(!dispatch_semaphore_wait(readDone,dispatch_time(DISPATCH_TIME_NOW,NSEC_PER_SEC)));
        [NSRunLoop.mainRunLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:.15]];
        assert(anchorUpdates==1 && !binding.stopping && !writes);
        fire(trigger,false);
        assert(finish()==Inserted && writes==1);
        opencc_shortcut_close();
        assert(!installs && prompts==1);
        CFRelease(source);
        puts("12 moves coalesced to 1 background geometry read; selection loss stopped, stale bounds ignored, later delivery once");
        return 0;
    }
    reserved=true;
    assert(opencc_shortcut_set('J',14,true,false,false)==1 && installs==1);
    reserved=false;
    for(int i=0;i<5;i++) {
        reset();
        switch(i){
            case 0: subrole=@"AXSecureTextField"; break;
            case 1: secure=true; break;
            case 2: fieldWritable=false; break;
            case 3: caret.length=1; break;
            case 4: front=getpid(); break;
        }
        fire(trigger,true);fire(trigger,false);
        assert(!session && presses==0);
    }
    assert(rejections==5);
    reset();
    area=true; enabledStatus=kAXErrorAttributeUnsupported;
    assert(textTarget());
    area=false;
    assert(!textTarget());
    area=true; fieldWritable=false;
    assert(!textTarget());
    fieldWritable=true; enabledStatus=kAXErrorNoValue;
    assert(!textTarget());
    enabledStatus=kAXErrorCannotComplete;
    assert(!textTarget());
    disabled=true; enabledStatus=kAXErrorSuccess;
    assert(!textTarget());
    reset();
    fire(trigger,true);
    assert(opencc_shortcut_allow(key.UTF8String,false));
    assert(!binding.listening);
    held=false;
    assert(!opencc_shortcut_first_audio(key.UTF8String,false,441,44100));
    fire(trigger,false);
    assert(!session && cancellations==1);
    start(false); fire(trigger,false);
    assert(finish()==Inserted && writes==1 && [contents isEqual:@"ab测试 OKcd"]);
    start(false); fire(escape,true); fire(trigger,false);
    assert(finish()==Discard && writes==1 && cancellations==2);
    start(false); caret.location=3; fire(trigger,false);
    assert(finish()==NoWrite && writes==1);
    start(false); fieldName=@"other"; fire(trigger,false);
    assert(finish()==NoWrite && writes==1);
    start(false); windowName=@"other"; fire(trigger,false);
    assert(finish()==NoWrite && writes==1);
    start(false); front++; tick(watchdog); front--; fire(trigger,false);
    assert(finish()==NoWrite && writes==1);
    start(false); changed(binding.observer,NULL,NULL,NULL); fire(trigger,false);
    assert(finish()==NoWrite && writes==1);
    start(false); timeout=true; fire(trigger,false);
    assert(finish()==Unconfirmed && writes==2);
    assert(!opencc_shortcut_set('D',14,false,true,false));
    start(true); fire(trigger,false);
    assert(!binding.stopping);
    fire(trigger,true);fire(trigger,false);
    assert(finish()==Inserted && writes==3 && [contents isEqual:@"ab测试 OKcd"]);
    // Advancing the watchdog clock never starts a microphone.
    int before = stops;
    reset(); fire(trigger,true); fire(trigger,false);
    binding.start -= 15;
    double preparing = binding.start;
    assert(opencc_shortcut_allow(key.UTF8String,true));
    assert(!opencc_shortcut_first_audio(key.UTF8String,true,0,44100));
    assert(!opencc_shortcut_first_audio(key.UTF8String,true,441,0));
    assert(!binding.listening && binding.start==preparing);
    assert(opencc_shortcut_first_audio(key.UTF8String,true,441,44100));
    binding.start -= 295;
    tick(watchdog);
    assert(stops==before && !binding.stopping);
    fire(trigger,true); fire(trigger,false);
    binding.start -= 6;
    tick(watchdog);
    assert(stops==before+1 && finish()==Inserted && writes==4);
    assert([contents isEqual:@"ab测试 OKcd"]);

    start(true); fire(trigger,false);
    binding.start -= 301;
    tick(watchdog); tick(watchdog);
    assert(stops==before+2 && !binding.cancelled && finish()==Inserted && writes==5);
    assert([contents isEqual:@"ab测试 OKcd"]);

    start(true); fire(trigger,false);
    binding.start -= 301;
    tick(watchdog); fire(escape,true);
    assert(finish()==Discard && writes==5 && [contents isEqual:@"abcd"]);

    start(true); fire(trigger,false);
    binding.start -= 301;
    tick(watchdog); changed(binding.observer,NULL,NULL,NULL);
    assert(finish()==NoWrite && writes==5 && [contents isEqual:@"abcd"]);

    reset(); fire(trigger,true); fire(trigger,false);
    binding.start -= 31;
    assert(!opencc_shortcut_first_audio(key.UTF8String,true,441,44100));
    tick(watchdog);
    assert(!session && writes==5 && cancellations==4 && stops==before+4);
    // The worker and input unit can both be ready before any frames arrive.
    reset(); fire(trigger,true); fire(trigger,false);
    NSString *abandoned=key;
    assert(opencc_shortcut_allow(key.UTF8String,true));
    assert(opencc_shortcut_allow(key.UTF8String,true) && !binding.listening);
    fire(trigger,true); fire(trigger,false);
    assert(!session && cancellations==5 && stops==before+4);
    reset(); fire(trigger,true); fire(trigger,false);
    assert(!opencc_shortcut_first_audio(abandoned.UTF8String,true,441,44100));
    assert(opencc_shortcut_finish(abandoned.UTF8String,expected.UTF8String)==Discard);
    assert(session && !binding.listening && writes==5);
    fieldName=@"other";
    assert(!opencc_shortcut_first_audio(key.UTF8String,true,441,44100));
    fire(escape,true);
    assert(!session && cancellations==6 && writes==5);
    opencc_shortcut_close();
    assert(!installs);
    CFRelease(source);
    printf("{\"hold\":1,\"toggle\":1,\"targetChangesBlocked\":5,\"unsafeBeforeStart\":5,\"discardOnEsc\":true,\"releasedDuringPrepare\":true,\"workerReadyDoesNotArm\":true,\"invalidAudioBlocked\":true,\"latePacketBlocked\":true,\"caretRecheckedAtFirstAudio\":true,\"timedOutOnceNotRetried\":true,\"registryEmpty\":true,\"maxIntervalGuard\":true,\"finalAcrossLimit\":1,\"stopAtLimit\":1,\"escapeAfterStop\":0,\"lostAfterStop\":0,\"expiredPrepareBlocked\":true,\"writesIncludingUnconfirmed\":%d}\n",writes);
} }
