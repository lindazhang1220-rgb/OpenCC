// The only destination is the original writable selection. Never read the
// document, change the clipboard, send keystrokes or replace the whole value.
static id axCopy(AXUIElementRef element, CFStringRef key) {
    CFTypeRef value = NULL;
    if (!element || AXUIElementCopyAttributeValue(element,key,&value) != kAXErrorSuccess) return nil;
    return CFBridgingRelease(value);
}

static bool axElement(id value) {
    return value && CFGetTypeID((__bridge CFTypeRef)value) == AXUIElementGetTypeID();
}

@interface OCCTextTarget : NSObject
@property(nonatomic, strong) id app, window, field;
@property(nonatomic) pid_t pid;
@property(nonatomic) CFIndex position, length;
@end
@implementation OCCTextTarget
@end

static pid_t activeProcess(void) {
    return NSWorkspace.sharedWorkspace.frontmostApplication.processIdentifier;
}

static OCCTextTarget *textTarget(void) {
    pid_t pid = activeProcess();
    if (pid <= 1 || pid == getpid() || IsSecureEventInputEnabled() || !AXIsProcessTrusted()) return nil;
    id owner = CFBridgingRelease(AXUIElementCreateApplication(pid));
    AXUIElementRef app = (__bridge AXUIElementRef)owner;
    if (!app || AXUIElementSetMessagingTimeout(app,0.12f) != kAXErrorSuccess) return nil;
    id win = axCopy(app,kAXFocusedWindowAttribute);
    id item = axCopy(app,kAXFocusedUIElementAttribute);
    if (!axElement(item) || !axElement(win)) return nil;
    AXUIElementRef field = (__bridge AXUIElementRef)item;
    pid_t actual = 0;
    if (AXUIElementGetPid(field,&actual) != kAXErrorSuccess || actual != pid ||
        AXUIElementSetMessagingTimeout(field,0.12f) != kAXErrorSuccess) return nil;
    id role = axCopy(field,kAXRoleAttribute);
    if (![role isEqual:(__bridge NSString *)kAXTextFieldRole] &&
        ![role isEqual:(__bridge NSString *)kAXTextAreaRole]) return nil;
    CFTypeRef sub = NULL;
    AXError err = AXUIElementCopyAttributeValue(field,kAXSubroleAttribute,&sub);
    if (err != kAXErrorSuccess && err != kAXErrorAttributeUnsupported && err != kAXErrorNoValue) return nil;
    id subtype = CFBridgingRelease(sub);
    if (subtype && ![subtype isEqual:(__bridge NSString *)kAXSearchFieldSubrole] &&
        ![subtype isEqual:@"AXUnknown"]) return nil;
    // AppKit NSTextView can omit AXEnabled while still exposing a
    // writable selection. Explicitly disabled fields, missing values and
    // transport failures must never be treated as writable.
    CFTypeRef rawEnabled = NULL;
    AXError enabledStatus = AXUIElementCopyAttributeValue(field,kAXEnabledAttribute,&rawEnabled);
    id enabled = CFBridgingRelease(rawEnabled);
    bool implicitTextArea = [role isEqual:(__bridge NSString *)kAXTextAreaRole] &&
                            enabledStatus == kAXErrorAttributeUnsupported && !enabled;
    if (!implicitTextArea && (enabledStatus != kAXErrorSuccess || ![enabled isEqual:@YES])) return nil;
    if (![axCopy(field,kAXFocusedAttribute) isEqual:@YES] ||
        ![win isEqual:axCopy(field,kAXWindowAttribute)]) return nil;
    Boolean writable = false;
    if (AXUIElementIsAttributeSettable(field,kAXSelectedTextAttribute,&writable) != kAXErrorSuccess ||
        !writable) return nil;
    id selection = axCopy(field,kAXSelectedTextRangeAttribute);
    id length = axCopy(field,kAXNumberOfCharactersAttribute);
    CFRange range;
    if (!selection || CFGetTypeID((__bridge CFTypeRef)selection) != AXValueGetTypeID() ||
        !AXValueGetValue((__bridge AXValueRef)selection,kAXValueCFRangeType,&range) ||
        range.length || range.location < 0 || ![length isKindOfClass:NSNumber.class] ||
        range.location > [length longValue] || activeProcess() != pid || IsSecureEventInputEnabled()) return nil;
    OCCTextTarget *t = [OCCTextTarget new];
    t.pid = pid;
    t.app = owner;
    t.window = win;
    t.field = item;
    t.position = range.location;
    t.length = [length longValue];
    return t;
}

static bool sameCaret(OCCTextTarget *initial, OCCTextTarget *now, CFIndex extra) {
    return initial && now && initial.pid == now.pid && [initial.window isEqual:now.window] &&
        [initial.field isEqual:now.field] && now.position - initial.position == extra &&
        now.length - initial.length == extra;
}

enum { NoWrite, Inserted, Unconfirmed, Discard };
static int insertOnce(OCCTextTarget *original, NSString *text) {
    if (!text.length || [text rangeOfCharacterFromSet:NSCharacterSet.controlCharacterSet].length ||
        !sameCaret(original,textTarget(),0)) return NoWrite;
    AXUIElementRef field = (__bridge AXUIElementRef)original.field;
    // A timeout may have succeeded. Treat all post-dispatch errors as
    // unconfirmed, with no retry, undo or fallback to synthesized input.
    if (AXUIElementSetAttributeValue(field,kAXSelectedTextAttribute,(__bridge CFStringRef)text) != kAXErrorSuccess ||
        !sameCaret(original,textTarget(),text.length)) return Unconfirmed;
    CFRange inserted = CFRangeMake(original.position,text.length);
    id range = CFBridgingRelease(AXValueCreate(kAXValueCFRangeType,&inserted));
    CFTypeRef result = NULL;
    if (!range || AXUIElementCopyParameterizedAttributeValue(field,kAXStringForRangeParameterizedAttribute,
        (__bridge CFTypeRef)range,&result) != kAXErrorSuccess) return Unconfirmed;
    return [text isEqual:CFBridgingRelease(result)] ? Inserted : Unconfirmed;
}
