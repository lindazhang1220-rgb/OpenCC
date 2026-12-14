#import <AppKit/AppKit.h>
#import <CoreGraphics/CoreGraphics.h>

// Chromium CaptionBubble dimensions, shared with the Windows Live panel.
// https://github.com/chromium/chromium/blob/main/components/live_caption/views/format_constants.h
// Only the main thread owns AppKit objects. The session key rejects late
// callbacks, including a delayed close from an earlier recording.
extern void opencc_live_panel_stop(const char *key);
extern void opencc_live_panel_lock_changed(const char *key, bool locked);
extern void opencc_live_finish_shortcut(const char *key);
extern bool opencc_live_dictation_rect(const char *key, CGRect *bounds);
static const CGFloat bar=32, footer=28, margin=18, buttonWidth=34;

static CGFloat clamp(CGFloat n, CGFloat lo, CGFloat hi) {
    return MAX(lo,MIN(n,MAX(lo,hi)));
}
static NSRect fitFrame(NSRect frame, NSRect area) {
    frame.size.width=clamp(frame.size.width,MIN(340,area.size.width),area.size.width);
    frame.size.height=clamp(frame.size.height,1,area.size.height);
    frame.origin.x=clamp(frame.origin.x,NSMinX(area),NSMaxX(area)-frame.size.width);
    frame.origin.y=clamp(frame.origin.y,NSMinY(area),NSMaxY(area)-frame.size.height);
    return NSIntegralRect(frame);
}
static NSString *screenKey(NSScreen *screen) {
    NSNumber *number=screen.deviceDescription[@"NSScreenNumber"];
    if (!number) return nil;
    CFUUIDRef uuid=CGDisplayCreateUUIDFromDisplayID(number.unsignedIntValue);
    if (!uuid) return nil;
    NSString *display=CFBridgingRelease(CFUUIDCreateString(NULL,uuid));
    CFRelease(uuid);
    return [@"opencc.live.captions.v1." stringByAppendingString:display];
}
static NSScreen *homeScreen(void) {
    return NSApp.mainWindow.screen ?: NSApp.keyWindow.screen ?: NSScreen.mainScreen;
}

// Accessibility reports global top-left coordinates. AppKit uses the bottom
// of the primary screen as zero, including for a screen above or to its left.
static NSScreen *inputScreen(CGRect r, NSRect *protected) {
    NSArray<NSScreen *> *screens=NSScreen.screens;
    if (screens.count &&
        isfinite(r.origin.x) && isfinite(r.origin.y) &&
        isfinite(r.size.width) && isfinite(r.size.height) && !CGRectIsEmpty(r)) {
        NSRect field=NSMakeRect(r.origin.x,NSMaxY(screens.firstObject.frame)-CGRectGetMaxY(r),
                               r.size.width,r.size.height);
        for (NSScreen *screen in screens) if (NSIntersectsRect(field,screen.visibleFrame)) {
            NSRect keep=NSInsetRect(field,-88,-12);
            CGFloat reserve=MIN(128,NSHeight(screen.visibleFrame)/5);
            if (NSMinY(keep)-reserve>=NSMinY(screen.visibleFrame)) keep.origin.y-=reserve;
            keep.size.height+=reserve;
            *protected=keep;
            return screen;
        }
    }
    return nil;
}
static NSScreen *dictationScreen(const char *key, NSRect *protected) {
    CGRect r=CGRectZero;
    NSScreen *input=opencc_live_dictation_rect(key,&r) ? inputScreen(r,protected) : nil;
    if (input) return input;
    for (NSScreen *screen in NSScreen.screens)
        if (NSPointInRect(NSEvent.mouseLocation,screen.frame)) return screen;
    return homeScreen();
}

static NSRect avoidInput(NSRect frame,NSRect keep,NSRect area) {
    if (NSIsEmptyRect(keep) || !NSIntersectsRect(frame,keep)) return frame;
    const NSPoint origins[]={
        {NSMinX(frame),NSMaxY(keep)+margin},
        {NSMinX(frame),NSMinY(keep)-NSHeight(frame)-margin},
        {NSMinX(keep)-NSWidth(frame)-margin,NSMinY(frame)},
        {NSMaxX(keep)+margin,NSMinY(frame)}
    };
    for (unsigned i=0;i<4;i++) {
        NSRect candidate=fitFrame((NSRect){origins[i],frame.size},area);
        if (!NSIntersectsRect(candidate,keep)) return candidate;
    }
    return frame;
}

// Lay out the bounded worker snapshot once per change. Draw whole visual
// lines from the bottom, never a UTF-16 or pixel slice of the last word.
@interface OCCCaptionText : NSView
@property(strong) NSTextStorage *storage;
@property(strong) NSLayoutManager *layoutManager;
@property NSRange glyphs;
@property NSPoint origin;
@property NSUInteger lines;
- (void)layoutText:(NSString *)value points:(CGFloat)points rows:(NSUInteger)rows;
@end
@implementation OCCCaptionText
- (BOOL)isFlipped { return YES; }
- (NSView *)hitTest:(NSPoint)point { (void)point; return nil; }
- (void)layoutText:(NSString *)value points:(CGFloat)points rows:(NSUInteger)rows {
    if (!self.storage) {
        self.storage=[NSTextStorage new];
        self.layoutManager=[NSLayoutManager new];
        NSTextContainer *box=[[NSTextContainer alloc] initWithSize:NSMakeSize(1,CGFLOAT_MAX)];
        box.lineFragmentPadding=0;
        [self.layoutManager addTextContainer:box];
        [self.storage addLayoutManager:self.layoutManager];
        self.accessibilityElement=YES;
        self.accessibilityRole=NSAccessibilityStaticTextRole;
    }
    NSTextContainer *box=self.layoutManager.textContainers.firstObject;
    box.containerSize=NSMakeSize(MAX(1,NSWidth(self.bounds)),CGFLOAT_MAX);
    NSMutableParagraphStyle *style=[NSMutableParagraphStyle new];
    style.baseWritingDirection=NSWritingDirectionNatural;
    style.alignment=NSTextAlignmentCenter;
    NSDictionary *attrs=@{NSFontAttributeName:[NSFont systemFontOfSize:points weight:NSFontWeightMedium],
                          NSForegroundColorAttributeName:NSColor.whiteColor,NSParagraphStyleAttributeName:style};
    [self.storage setAttributedString:[[NSAttributedString alloc] initWithString:value attributes:attrs]];
    [self.layoutManager ensureLayoutForTextContainer:box];
    NSUInteger end=self.layoutManager.numberOfGlyphs, start=end, count=0;
    CGFloat top=0,bottom=0;
    while (start && count<rows) {
        NSRange span;
        NSRect line=[self.layoutManager lineFragmentRectForGlyphAtIndex:start-1 effectiveRange:&span];
        if (!count) bottom=NSMaxY(line);
        if (span.location>=start || (count && bottom-NSMinY(line)>NSHeight(self.bounds))) break;
        top=NSMinY(line);
        start=span.location;
        ++count;
    }
    self.lines=count;
    self.glyphs=NSMakeRange(start,end-start);
    self.origin=NSMakePoint(0,floor((NSHeight(self.bounds)-(bottom-top))/2)-top);
    NSRange range=[self.layoutManager characterRangeForGlyphRange:self.glyphs actualGlyphRange:NULL];
    self.accessibilityValue=[value substringWithRange:range];
    self.needsDisplay=YES;
}
- (void)drawRect:(NSRect)dirty {
    (void)dirty;
    if (self.glyphs.length) [self.layoutManager drawGlyphsForGlyphRange:self.glyphs atPoint:self.origin];
}
@end

@interface OCCPanelButton : NSButton
@end
@implementation OCCPanelButton
- (BOOL)acceptsFirstMouse:(NSEvent *)event { (void)event; return YES; }
@end

@interface OCCLivePanel : NSPanel <NSWindowDelegate>
@property(copy) NSString *key, *waiting, *snapshot, *meetingClock;
@property(strong) OCCCaptionText *caption;
@property(strong) NSTextField *sourceLabel;
@property(strong) NSDictionary<NSString *,NSString *> *labels;
@property(strong) NSDictionary<NSString *,NSImage *> *icons;
@property(strong) NSArray<NSButton *> *buttons;
@property BOOL expanded,dense,finishing,closing,adjusting,hover,dragging,locked,compact,preparing;
@property BOOL showingOnset,hasCaption,manuallyPlaced,finalizing;
@property NSRect protectedArea;
- (void)updateHitRegion:(NSPoint)point;
- (void)startVisibilityChecks;
@property CGFloat points;
- (void)present:(NSString *)value;
- (void)performControl:(NSString *)action;
- (void)refreshControls;
- (void)remember;
- (void)placeOn:(NSScreen *)screen opening:(BOOL)opening;
- (void)reflow:(NSRect)requested screen:(NSScreen *)screen;
@end
static OCCLivePanel *current;

@interface OCCCaptionSurface : NSView
@property(strong) NSTrackingArea *tracking;
@property NSRect initial;
@property NSPoint down;
@property NSInteger edge;
@end
@implementation OCCCaptionSurface
- (BOOL)acceptsFirstMouse:(NSEvent *)event { (void)event; return YES; }
- (void)updateTrackingAreas {
    if (self.tracking) [self removeTrackingArea:self.tracking];
    self.tracking=[[NSTrackingArea alloc] initWithRect:NSZeroRect
        options:NSTrackingActiveAlways|NSTrackingMouseEnteredAndExited|NSTrackingInVisibleRect
        owner:self userInfo:nil];
    [self addTrackingArea:self.tracking];
    [super updateTrackingAreas];
}
- (void)mouseEntered:(NSEvent *)event {
    (void)event;
    OCCLivePanel *panel=(OCCLivePanel *)self.window;
    panel.hover=YES;
    [panel refreshControls];
}
- (void)mouseExited:(NSEvent *)event {
    (void)event;
    OCCLivePanel *panel=(OCCLivePanel *)self.window;
    panel.hover=NO;
    [panel refreshControls];
}
- (void)resetCursorRects {
    [super resetCursorRects];
    for (NSNumber *x in @[@0,@(NSWidth(self.bounds)-7)])
        [self addCursorRect:NSMakeRect(x.doubleValue,0,7,NSHeight(self.bounds)) cursor:NSCursor.resizeLeftRightCursor];
}
- (void)mouseDown:(NSEvent *)event {
    OCCLivePanel *panel=(OCCLivePanel *)self.window;
    if (panel.finishing || panel.closing || panel.locked) return;
    self.initial=panel.frame;
    self.down=NSEvent.mouseLocation;
    CGFloat x=event.locationInWindow.x;
    self.edge=x<7 ? -1 : x>NSWidth(self.bounds)-7 ? 1 : 0;
    panel.dragging=YES;
    if (!self.edge) {
        [panel performWindowDragWithEvent:event];
        panel.dragging=NO;
        if (!NSEqualPoints(self.initial.origin,panel.frame.origin)) panel.manuallyPlaced=YES;
        [panel reflow:panel.frame screen:panel.screen ?: homeScreen()];
        [panel remember];
    }
}
- (void)mouseDragged:(NSEvent *)event {
    (void)event;
    if (!self.edge) return;
    OCCLivePanel *panel=(OCCLivePanel *)self.window;
    CGFloat delta=NSEvent.mouseLocation.x-self.down.x;
    if (delta!=0) panel.manuallyPlaced=YES;
    NSRect frame=self.initial;
    frame.size.width=MAX(340,NSWidth(frame)+delta*self.edge);
    if (self.edge<0) frame.origin.x=NSMaxX(self.initial)-NSWidth(frame);
    [panel reflow:frame screen:panel.screen ?: homeScreen()];
}
- (void)mouseUp:(NSEvent *)event {
    (void)event;
    if (!self.edge) return;
    self.edge=0;
    OCCLivePanel *panel=(OCCLivePanel *)self.window;
    panel.dragging=NO;
    [panel remember];
}
@end

@implementation OCCLivePanel
// A transparent text view alone cannot pass clicks through an NSWindow.
// Only the title, resize strips and expand button receive pointer input.
- (void)updateHitRegion:(NSPoint)point {
    if (self!=current || self.dragging || self.adjusting) return;
    NSRect f=self.frame;
    BOOL inside=NSPointInRect(point,f);
    BOOL top=point.y>=NSMaxY(f)-bar;
    BOOL grip=self.labels && !self.compact && (point.x<NSMinX(f)+7 || point.x>NSMaxX(f)-7 ||
        (point.y<NSMinY(f)+footer && fabs(point.x-NSMidX(f))<=24));
    BOOL action=NO;
    if (inside && top && self.locked) {
        NSPoint local=[self convertPointFromScreen:point];
        for (NSButton *item in self.buttons) {
            if (([item.identifier isEqual:@"lock"] || [item.identifier isEqual:@"close"]) &&
                !item.hidden && NSPointInRect(local,item.frame)) { action=YES; break; }
        }
    }
    BOOL interactive=inside && (self.locked ? action : (top || grip)) && !self.closing && !self.finishing;
    if (self.ignoresMouseEvents==interactive) self.ignoresMouseEvents=!interactive;
    if (self.hover!=interactive) {
        self.hover=interactive;
        [self refreshControls];
    }
}

- (void)startVisibilityChecks {
    __weak OCCLivePanel *weakPanel=self;
    NSTimer *timer=[NSTimer timerWithTimeInterval:.08 repeats:YES block:^(NSTimer *tick) {
        OCCLivePanel *panel=weakPanel;
        if (!panel || panel!=current || panel.finishing) { [tick invalidate]; return; }
        if (!panel.closing) {
            if (!panel.visible && !NSApp.hidden && NSScreen.screens.count) [panel orderFrontRegardless];
            if (!panel.visible || NSApp.hidden) { [panel windowShouldClose:panel]; return; }
            // Screen reconfiguration can interrupt an edge resize without
            // delivering mouseUp. Leave AppKit's native window drag alone.
            if (panel.dragging && !(NSEvent.pressedMouseButtons & 1) &&
                [panel.contentView isKindOfClass:OCCCaptionSurface.class]) {
                OCCCaptionSurface *surface=(OCCCaptionSurface *)panel.contentView;
                if (surface.edge) {
                    surface.edge=0;
                    panel.dragging=NO;
                }
            }
            // A panel can still be ordered on screen with the Stop button
            // outside the work area. Screen changes during a drag were
            // intentionally deferred, so recheck after the gesture as well.
            if (!panel.dragging && !panel.adjusting) {
                NSScreen *screen=panel.screen ?: homeScreen();
                if (!screen) { [panel windowShouldClose:panel]; return; }
                NSRect area=NSInsetRect(screen.visibleFrame,-0.5,-0.5);
                if (!NSContainsRect(area,panel.frame)) {
                    [panel reflow:panel.frame screen:screen];
                    if (!NSContainsRect(area,panel.frame)) {
                        [panel windowShouldClose:panel];
                        return;
                    }
                }
            }
        }
        [panel updateHitRegion:NSEvent.mouseLocation];
    }];
    [NSRunLoop.mainRunLoop addTimer:timer forMode:NSRunLoopCommonModes];
}

- (BOOL)canBecomeKeyWindow { return NO; }
- (BOOL)canBecomeMainWindow { return NO; }
- (BOOL)windowShouldClose:(NSWindow *)sender {
    (void)sender;
    if (self.closing || self!=current) return NO;
    self.closing=YES;
    self.ignoresMouseEvents=YES;
    [self refreshControls];
    // Request Stop without hiding captions while capture drains.
    if (!self.finishing) opencc_live_panel_stop(self.key.UTF8String);
    return NO;
}
- (void)refreshControls {
    BOOL show=self.hover && !self.ignoresMouseEvents && !self.finishing && !self.closing;
    BOOL recording=self.meetingClock.length && !self.closing && !self.finishing;
    self.sourceLabel.hidden=self.finishing;
    if (self.closing) {
        self.sourceLabel.stringValue=(self.finalizing ? self.labels[@"finalizing"] : nil) ?: self.labels[@"stopping"] ?: self.title;
    } else if (recording) {
        NSString *line=[NSString stringWithFormat:@"●  %@  %@  ·  OpenCC Live",
            self.meetingClock,self.labels[@"meeting"]];
        NSMutableAttributedString *value=[[NSMutableAttributedString alloc] initWithString:line attributes:@{
            NSFontAttributeName:self.sourceLabel.font, NSForegroundColorAttributeName:NSColor.whiteColor}];
        [value addAttribute:NSForegroundColorAttributeName value:NSColor.systemRedColor range:NSMakeRange(0,1)];
        self.sourceLabel.attributedStringValue=value;
    } else self.sourceLabel.stringValue=@"OpenCC Live";
    for (NSButton *item in self.buttons) {
        BOOL lock=[item.identifier isEqual:@"lock"];
        BOOL primary=lock || [item.identifier isEqual:@"close"];
        item.hidden=self.closing || self.finishing || (!primary && (!show || self.locked || NSIsEmptyRect(item.frame)));
        if (lock) {
            NSString *name=self.locked ? @"unlock" : @"lock";
            item.image=self.icons[name];
            item.toolTip=self.labels[name] ?: self.labels[@"lock"];
            item.accessibilityLabel=item.toolTip;
            item.layer.backgroundColor=(self.locked ? NSColor.systemBlueColor : NSColor.clearColor).CGColor;
        }
        if ([item.identifier isEqual:@"expand"]) item.image=self.icons[self.expanded?@"collapse":@"expand"];
        if ([item.identifier isEqual:@"larger"]) item.enabled=self.points<40;
        if ([item.identifier isEqual:@"smaller"]) item.enabled=self.points>12;
    }
}
- (void)clicked:(NSButton *)sender { [self performControl:sender.identifier]; }
- (void)installControls:(NSDictionary *)icons {
    NSMutableDictionary *images=[NSMutableDictionary dictionary];
    for (NSString *name in icons) {
        NSImage *image=[[NSImage alloc] initWithData:[icons[name] dataUsingEncoding:NSUTF8StringEncoding]];
        if (image) { image.size=NSMakeSize(18,18); images[name]=image; }
    }
    self.icons=images;
    NSMutableArray *items=[NSMutableArray array];
    NSArray *actions=self.compact ? @[@"close"] : @[@"close",@"lock",@"flip",@"contrast",@"larger",@"smaller",@"expand"];
    for (NSString *name in actions) {
        OCCPanelButton *item=[[OCCPanelButton alloc] initWithFrame:NSZeroRect];
        item.identifier=name;
        item.bordered=NO;
        item.image=images[name];
        item.imagePosition=NSImageOnly;
        if ([name isEqual:@"close"] || [name isEqual:@"lock"]) {
            item.wantsLayer=YES;
            item.layer.cornerRadius=7;
        }
        if ([name isEqual:@"close"]) {
            item.imagePosition=NSImageLeading;
            item.attributedTitle=[[NSAttributedString alloc] initWithString:self.labels[name] attributes:@{
                NSForegroundColorAttributeName:NSColor.whiteColor,
                NSFontAttributeName:[NSFont systemFontOfSize:13 weight:NSFontWeightSemibold]}];
            item.layer.backgroundColor=[NSColor colorWithSRGBRed:.71 green:.18 blue:.20 alpha:1.].CGColor;
        }
        item.target=self;
        item.action=@selector(clicked:);
        item.toolTip=self.labels[name];
        item.accessibilityLabel=item.toolTip;
        item.refusesFirstResponder=YES;
        [self.contentView addSubview:item];
        [items addObject:item];
    }
    self.buttons=items;
    self.sourceLabel=[NSTextField labelWithString:@"OpenCC Live"];
    self.sourceLabel.textColor=[NSColor colorWithWhite:0.84 alpha:1.];
    self.sourceLabel.font=[NSFont systemFontOfSize:12 weight:NSFontWeightMedium];
    self.sourceLabel.lineBreakMode=NSLineBreakByTruncatingTail;
    self.sourceLabel.selectable=NO;
    [self.contentView addSubview:self.sourceLabel];
    [NSNotificationCenter.defaultCenter addObserver:self selector:@selector(displaysChanged:)
        name:NSApplicationDidChangeScreenParametersNotification object:nil];
}
- (void)displaysChanged:(NSNotification *)note {
    (void)note;
    if (self!=current || self.dragging || self.adjusting || self.closing) return;
    [self reflow:self.frame screen:self.screen ?: homeScreen()];
}
- (void)present:(NSString *)value {
    self.snapshot=value.length || self.closing ? value : self.waiting;
    [self.caption layoutText:self.snapshot points:self.points rows:self.expanded ? 8 : 2];
}
- (void)reflow:(NSRect)requested screen:(NSScreen *)screen {
    if (!screen || self.adjusting) return;
    self.adjusting=YES;
    CGFloat top=bar, bottom=self.compact ? 12 : footer;
    requested.size.height=ceil(self.points*1.5)*(self.expanded?8:2)+top+bottom;
    NSRect frame=fitFrame(requested,screen.visibleFrame);
    if (self.compact && !self.manuallyPlaced) frame=avoidInput(frame,self.protectedArea,screen.visibleFrame);
    [self setFrame:frame display:NO];
    CGFloat width=NSWidth(frame), height=NSHeight(frame);
    self.caption.frame=NSMakeRect(margin,bottom,width-2*margin,MAX(1,height-top-bottom));
    CGFloat right=width-8;
    BOOL showZoom=YES;
    for (NSButton *item in self.buttons) {
        if ([item.identifier isEqual:@"expand"]) {
            item.frame=NSMakeRect((width-44)/2,0,44,footer);
            continue;
        }
        BOOL close=[item.identifier isEqual:@"close"];
        BOOL zoom=[item.identifier isEqual:@"larger"] || [item.identifier isEqual:@"smaller"];
        if ([item.identifier isEqual:@"larger"]) showZoom=right-2*buttonWidth>=104;
        if (!close && ![item.identifier isEqual:@"lock"] &&
            (right-buttonWidth<104 || (zoom && !showZoom))) {
            item.frame=NSZeroRect;
            continue;
        }
        CGFloat w=close ? MIN(MAX(84,ceil(item.attributedTitle.size.width)+44),MAX(50,width-128)) : buttonWidth;
        right-=w;
        item.frame=NSMakeRect(right,height-top+3,w,top-6);
    }
    self.sourceLabel.frame=NSMakeRect(margin,height-top+6,MAX(0,right-margin-4),20);
    NSColor *ink=[NSColor colorWithWhite:0.07 alpha:self.dense ? 1. : .80];
    if (self.labels) self.contentView.layer.backgroundColor=ink.CGColor;
    else self.backgroundColor=ink;
    [self refreshControls];
    [self present:self.snapshot];
    [self invalidateCursorRectsForView:self.contentView];
    self.adjusting=NO;
}
- (NSString *)layoutKey:(NSScreen *)screen {
    // Keep the original video key. A recording clock alone never means
    // meeting. A temporary model preparation panel has no saved geometry.
    NSString *base=screenKey(screen);
    if (!base || !self.labels) return nil;
    if (self.compact) return [self.labels[@"compact"] isEqual:@"dictation"]
        ? [base stringByAppendingString:@".dictation"] : nil;
    return [self.labels[@"layout"] isEqual:@"meeting"]
        ? [base stringByAppendingString:@".meeting"] : base;
}
- (void)placeOn:(NSScreen *)screen opening:(BOOL)opening {
    NSRect area=screen.visibleFrame;
    NSString *key=[self layoutKey:screen];
    NSDictionary *saved=opening && key ? [NSUserDefaults.standardUserDefaults dictionaryForKey:key] : nil;
    NSRect frame=NSMakeRect(0,0,self.compact ? 420 : 536,0);
    if (saved && [saved[@"version"] isEqual:@1]) {
        self.points=clamp([saved[@"points"] doubleValue],12,40);
        self.expanded=[saved[@"expanded"] boolValue];
        self.dense=[saved[@"dense"] boolValue];
        frame.size.width=clamp([saved[@"width"] doubleValue],340,NSWidth(area));
        frame.origin.x=NSMinX(area)+clamp([saved[@"x"] doubleValue],0,1)*(NSWidth(area)-NSWidth(frame));
        CGFloat height=ceil(self.points*1.5)*(self.expanded?8:2)+bar+(self.compact ? 12 : footer);
        frame.origin.y=NSMinY(area)+clamp([saved[@"y"] doubleValue],0,1)*(NSHeight(area)-height);
    } else {
        frame.origin.x=NSMidX(area)-NSWidth(frame)/2;
        frame.origin.y=NSMinY(area)+MAX(20.,NSHeight(area)*.1);
    }
    if (self.locked) opencc_live_panel_lock_changed(self.key.UTF8String,false);
    self.locked=NO;
    self.ignoresMouseEvents=YES;
    [self reflow:frame screen:screen];
    [self updateHitRegion:NSEvent.mouseLocation];
}
- (void)remember {
    if (!self.labels || self!=current || self.finishing || self.closing) return;
    NSScreen *screen=self.screen ?: homeScreen();
    NSString *key=[self layoutKey:screen];
    if (!key) return;
    NSRect area=screen.visibleFrame, frame=self.frame;
    CGFloat x=(NSMinX(frame)-NSMinX(area))/MAX(1.,NSWidth(area)-NSWidth(frame));
    CGFloat y=(NSMinY(frame)-NSMinY(area))/MAX(1.,NSHeight(area)-NSHeight(frame));
    // Store geometry/style only. Never persist words, source names, or locking.
    [NSUserDefaults.standardUserDefaults setObject:@{@"version":@1,@"x":@(clamp(x,0,1)),@"y":@(clamp(y,0,1)),
        @"width":@(NSWidth(frame)),@"points":@(self.points),@"dense":@(self.dense),@"expanded":@(self.expanded)}
        forKey:key];
}
- (void)performControl:(NSString *)action {
    if (self!=current || self.finishing || self.closing || !self.labels) return;
    if ([action isEqual:@"close"]) {
        if ([self.labels[@"compact"] isEqual:@"dictation"] && ![self.key hasPrefix:@"preview-"]) {
            self.closing=YES;
            self.ignoresMouseEvents=YES;
            opencc_live_finish_shortcut(self.key.UTF8String);
        } else [self windowShouldClose:self];
        [self refreshControls];
        return;
    }
    if (self.compact && ![self.key hasPrefix:@"preview-"]) return;
    if ([action isEqual:@"lock"]) {
        self.locked=!self.locked;
        self.hover=NO;
        [self refreshControls];
        [self updateHitRegion:NSEvent.mouseLocation];
        opencc_live_panel_lock_changed(self.key.UTF8String,self.locked);
        return;
    }
    if (self.locked && ![action isEqual:@"restore"]) return;
    NSScreen *screen=self.screen ?: homeScreen();
    if (!screen) return;
    NSRect area=screen.visibleFrame, frame=self.frame;
    BOOL nearTop=NSMidY(frame)>NSMidY(area);
    if ([action isEqual:@"flip"]) {
        CGFloat freeHeight=MAX(0,NSHeight(area)-NSHeight(frame));
        CGFloat inset=MIN(MAX(20.,NSHeight(area)*.1),freeHeight/4);
        frame.origin.y=nearTop ? NSMinY(area)+inset : NSMaxY(area)-inset-NSHeight(frame);
        self.hover=NO;
        [self reflow:frame screen:screen];
        [self updateHitRegion:NSEvent.mouseLocation];
        [self remember];
        return;
    }
    if ([action isEqual:@"restore"]) {
        self.hover=NO;
        [self placeOn:homeScreen() opening:NO];
        [self orderFrontRegardless];
    } else {
        if ([action isEqual:@"contrast"]) self.dense=!self.dense;
        if ([action isEqual:@"expand"]) self.expanded=!self.expanded;
        if ([action isEqual:@"larger"]) self.points=MIN(40,self.points+2);
        if ([action isEqual:@"smaller"]) self.points=MAX(12,self.points-2);
        if (nearTop) frame.origin.y=NSMaxY(frame)-(ceil(self.points*1.5)*(self.expanded?8:2)+bar+footer);
        [self reflow:frame screen:screen];
    }
    [self remember];
}
@end

static void onMain(void (^work)(void)) {
    if (NSThread.isMainThread) work();
    else dispatch_sync(dispatch_get_main_queue(),work);
}

static NSDictionary *decode(const char *s) {
    if (!s) return nil;
    NSData *data=[NSData dataWithBytes:s length:strlen(s)];
    id decoded=[NSJSONSerialization JSONObjectWithData:data options:0 error:nil];
    return [decoded isKindOfClass:NSDictionary.class] ? decoded : nil;
}

bool opencc_live_panel_open(const char *id, const char *source, const char *preparing, const char *waiting,
                            const char *controls, const char *icons) {
    @autoreleasepool {
        __block BOOL ok=NO;
        onMain(^{
            NSRect protectedArea=NSZeroRect;
            NSDictionary *actions=controls ? decode(controls) : nil;
            BOOL compact=!controls || actions[@"compact"]!=nil;
            NSScreen *screen=compact ? dictationScreen(id,&protectedArea) : homeScreen();
            // Only a settings preview may be retired by a new real session.
            // A late preview must not replace the previous take's final cue.
            BOOL preview = strncmp(id,"preview-",8)==0;
            if ([current.key hasPrefix:@"preview-"] && !preview) {
                opencc_live_panel_stop(current.key.UTF8String);
                [current orderOut:nil];
                current=nil;
            }
            if (!screen || (current && (!current.finishing || preview))) return;
            [current orderOut:nil];
            NSWindowStyleMask style=NSWindowStyleMaskNonactivatingPanel;
            // A shortcut can stop or cancel dictation; there is no independent hide action.
            if (!controls) style|=NSWindowStyleMaskTitled|NSWindowStyleMaskFullSizeContentView;
            current=[[OCCLivePanel alloc] initWithContentRect:NSMakeRect(0,0,536,108)
                styleMask:style backing:NSBackingStoreBuffered defer:NO];
            current.compact=compact;
            current.releasedWhenClosed=NO;
            current.protectedArea=protectedArea;
            current.delegate=current;
            current.key=[NSString stringWithUTF8String:id];
            current.waiting=[NSString stringWithUTF8String:waiting];
            // The exact input remains in the Live source selector, not in the title.
            current.title=@"OpenCC Live";
            (void)source;
            current.appearance=[NSAppearance appearanceNamed:NSAppearanceNameDarkAqua];
            current.hidesOnDeactivate=NO;
            current.collectionBehavior=NSWindowCollectionBehaviorCanJoinAllSpaces |
                NSWindowCollectionBehaviorFullScreenAuxiliary | NSWindowCollectionBehaviorIgnoresCycle;
            current.level=NSFloatingWindowLevel;
            current.points=16;
            if (controls) {
                current.labels=actions;
                if (![current.labels[@"close"] isKindOfClass:NSString.class] || ![current.labels[@"close"] length]) {
                    current=nil; return;
                }
                current.opaque=NO;
                current.backgroundColor=NSColor.clearColor;
                current.contentView=[[OCCCaptionSurface alloc] initWithFrame:current.contentView.bounds];
                current.contentView.wantsLayer=YES;
                current.contentView.layer.cornerRadius=7;
                current.contentView.layer.masksToBounds=YES;
                [current installControls:decode(icons)];
                if (!current.labels || current.icons.count!=9) { current=nil; return; }
            } else {
                current.titlebarAppearsTransparent=YES;
                current.movableByWindowBackground=YES;
            }
            current.caption=[[OCCCaptionText alloc] initWithFrame:NSZeroRect];
            [current.contentView addSubview:current.caption];
            current.preparing=YES;
        current.snapshot=[NSString stringWithUTF8String:preparing];
            [current placeOn:screen opening:YES];
            [current orderFrontRegardless];
            ok=current.visible;
            if (ok) [current startVisibilityChecks];
            else { [current orderOut:nil]; current=nil; }
        });
        return ok;
    }
}

void opencc_live_panel_anchor(const char *key, CGRect bounds) {
    if (!NSThread.isMainThread || !key || !current.compact || current.closing || current.finishing ||
        current.locked || current.dragging || current.adjusting || current.manuallyPlaced ||
        ![current.labels[@"compact"] isEqual:@"dictation"] ||
        ![current.key isEqual:[NSString stringWithUTF8String:key]]) return;
    NSRect keep=NSZeroRect;
    NSScreen *screen=inputScreen(bounds,&keep);
    if (!screen) return;
    current.protectedArea=keep;
    // A temporary correction must neither rewrite the saved position nor
    // move back when the caret is clear again.
    if (screen!=current.screen) [current placeOn:screen opening:YES];
    else if (NSIntersectsRect(current.frame,keep)) [current reflow:current.frame screen:screen];
}

void opencc_live_panel_send(const char *id, const char *action, const char *value) {
    @autoreleasepool {
        NSString *key=[NSString stringWithUTF8String:id];
        NSString *verb=[NSString stringWithUTF8String:action];
        NSString *text=[NSString stringWithUTF8String:value];
        dispatch_async(dispatch_get_main_queue(),^{
            if (![current.key isEqual:key]) return;
            if ([verb isEqual:@"dispose"] ||
                ([verb isEqual:@"final"] && !text.length)) {
                [current orderOut:nil];
                current=nil;
                return;
            }
            if (current.finishing) return;
            if ([verb isEqual:@"onset"]) {
                NSString *label=current.labels[@"recognizing"];
                if (current.closing || current.hasCaption || current.showingOnset ||
                    ![label isKindOfClass:NSString.class] || !label.length) return;
                current.preparing=NO;
                current.showingOnset=YES;
                [current present:label];
                dispatch_after(dispatch_time(DISPATCH_TIME_NOW,3*NSEC_PER_SEC),dispatch_get_main_queue(),^{
                    if ([current.key isEqual:key] && current.showingOnset && !current.closing && !current.finishing) {
                        current.showingOnset=NO;
                        [current present:current.waiting];
                    }
                });
                return;
            }
            if ([verb isEqual:@"preparing"]) {
                if (current.preparing && !current.closing) [current present:text];
                return;
            }
            if ([verb isEqual:@"idle"] || [verb isEqual:@"clock"] || [verb isEqual:@"text"] ||
                [verb isEqual:@"stopping"] || [verb isEqual:@"final"]) current.preparing=NO;
            if ([verb isEqual:@"stopping"] || [verb isEqual:@"finalizing"]) {
                if ([verb isEqual:@"finalizing"]) current.finalizing=YES;
                current.preparing=NO;
                current.closing=YES;
                if (current.showingOnset) {
                    current.showingOnset=NO;
                    [current present:@""];
                }
                current.ignoresMouseEvents=YES;
                [current refreshControls];
                return;
            }
            if ([verb isEqual:@"final"]) {
                current.finishing=YES;
                current.ignoresMouseEvents=YES;
                [current refreshControls];
                [current present:text];
                dispatch_after(dispatch_time(DISPATCH_TIME_NOW,2800000000LL),dispatch_get_main_queue(),^{
                    if ([current.key isEqual:key] && current.finishing) {
                        [current orderOut:nil];
                        current=nil;
                    }
                });
            } else if ([verb isEqual:@"clock"]) {
                if (current.labels[@"meeting"].length && !current.closing) {
                    current.meetingClock=text;
                    [current refreshControls];
                }
            } else if ([verb isEqual:@"idle"]) {
                if (!current.closing && !current.meetingClock.length) [current present:current.labels[@"idle"]];
            } else if ([verb isEqual:@"text"]) {
                if (!text.length && (current.showingOnset || current.closing)) return;
                if (text.length) {
                    current.showingOnset=NO;
                    current.hasCaption=YES;
                }
                [current present:text];
            } else {
                [current performControl:verb];
            }
        });
    }
}
