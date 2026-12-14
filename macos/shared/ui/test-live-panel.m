// AppKit-only exercise with generated text and a private test preference
// domain. Render just the panel's view. Never read display pixels or user audio.
#import <AppKit/AppKit.h>
#import <assert.h>
static unsigned stops;
static CGRect testField;
bool opencc_live_dictation_rect(const char *key, CGRect *bounds) {
    if (strcmp(key, "d")) return false;
    *bounds=testField;
    return true;
}
void opencc_live_panel_lock_changed(const char *key, bool locked) { (void)key; (void)locked; }
void opencc_live_finish_shortcut(const char *key) { (void)key; assert(false); }
void opencc_live_panel_stop(const char *key) {
    assert(!strcmp(key,"b") || !strncmp(key,"preview-",8));
    ++stops;
}
static NSUserDefaults *defaults;
@interface PanelPreferences : NSObject
@end
@implementation PanelPreferences
+ (NSUserDefaults *)standardUserDefaults { return defaults; }
@end
#define NSUserDefaults PanelPreferences
#import "src-tauri/src/live_captions.m"
#undef NSUserDefaults

static void deliver(const char *key, const char *action, NSString *value) {
    opencc_live_panel_send(key,action,value.UTF8String);
    __block BOOL done=NO;
    dispatch_async(dispatch_get_main_queue(),^{done=YES;});
    NSDate *limit=[NSDate dateWithTimeIntervalSinceNow:1];
    while (!done && limit.timeIntervalSinceNow>0)
        [NSRunLoop.mainRunLoop runMode:NSDefaultRunLoopMode beforeDate:limit];
    assert(done);
}
static void render(NSString *path) {
    NSView *view=current.contentView;
    [view layoutSubtreeIfNeeded];
    [view displayIfNeeded];
    NSBitmapImageRep *bitmap=[view bitmapImageRepForCachingDisplayInRect:view.bounds];
    assert(bitmap);
    [view cacheDisplayInRect:view.bounds toBitmapImageRep:bitmap];
    NSData *data=[bitmap representationUsingType:NSBitmapImageFileTypePNG properties:@{}];
    assert(data.length>500 && [data writeToFile:path atomically:YES]);
}
static NSButton *control(NSString *name) {
    for(NSButton *button in current.buttons) if ([button.identifier isEqual:name]) return button;
    abort();
}
static void hover(void) {
    [current updateHitRegion:NSMakePoint(NSMidX(current.frame),NSMaxY(current.frame)-12)];
}
static void click(NSString *name) {
    NSButton *button=control(name);
    assert(!button.hidden && button.enabled && button.image && button.accessibilityLabel.length);
    assert([button sendAction:button.action to:button.target]);
}
static NSString *contents(NSString *path) {
    return [NSString stringWithContentsOfFile:path encoding:NSUTF8StringEncoding error:NULL];
}

int main(int argc,const char *argv[]) {
    @autoreleasepool {
        assert(argc==3 || (argc==4 && (!strcmp(argv[3],"--wrap") || !strcmp(argv[3],"--edge") || !strcmp(argv[3],"--onset") || !strcmp(argv[3],"--scene") || !strcmp(argv[3],"--geometry") || !strcmp(argv[3],"--delivery") || !strcmp(argv[3],"--finalizing") || !strcmp(argv[3],"--preview"))));
        NSString *suite=[@"OpenCC.Tests.Panel." stringByAppendingString:NSUUID.UUID.UUIDString];
        defaults=[[NSUserDefaults alloc] initWithSuiteName:suite];
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
        [NSApp finishLaunching];
        pid_t before=NSWorkspace.sharedWorkspace.frontmostApplication.processIdentifier;
        NSString *labels=contents([NSString stringWithUTF8String:argv[1]]);
        NSString *svg=contents([NSString stringWithUTF8String:argv[2]]);
        assert(labels && svg && homeScreen());
        @try {
            if (argc==4 && !strcmp(argv[3],"--preview")) {
                const char *mini="{\"compact\":\"dictation\",\"close\":\"关闭\"}";
                assert(opencc_live_panel_open("preview-1","OpenCC Live","字幕预览 · 光标听写","字幕预览",mini,svg.UTF8String));
                assert(current.compact && current.visible && !current.keyWindow);
                CGFloat initial=current.points;
                deliver("preview-1","larger",@"");
                assert(current.points==initial+2);
                render(@"preview.png");
                click(@"close");
                assert(stops==1);
                deliver("preview-1","dispose",@"");
                assert(!current);
                assert(opencc_live_panel_open("preview-2","OpenCC Live","字幕预览 · 光标听写","字幕预览",mini,svg.UTF8String));
                assert(current.points==initial+2);
                assert(opencc_live_panel_open("b","OpenCC Live","Preparing","Waiting",labels.UTF8String,svg.UTF8String));
                assert(stops==2 && current.points==initial);
                deliver("preview-2","dispose",@"");
                assert(!opencc_live_panel_open("preview-3","OpenCC Live","Test","Test",mini,svg.UTF8String));
                assert([current.key isEqual:@"b"] && current.visible && !current.closing);
                deliver("b","dispose",@"");
                assert(!current && before==NSWorkspace.sharedWorkspace.frontmostApplication.processIdentifier);
                puts("preview: compact resize retained, separate video geometry, no shortcut, real session protected, no focus transfer");
                return 0;
            }
            if (argc==4 && !strcmp(argv[3],"--finalizing")) {
                assert(opencc_live_panel_open("b","Meeting","准备","等待声音",labels.UTF8String,svg.UTF8String));
                deliver("b","clock",@"00:10");
                deliver("b","text",@"今天的会议");
                click(@"close");
                deliver("b","stopping",@"");
                deliver("old","finalizing",@"");
                assert([current.sourceLabel.stringValue isEqual:@"正在停止…"]);
                deliver("b","finalizing",@"");
                deliver("b","clock",@"00:11");
                deliver("b","stopping",@"");
                deliver("b","idle",@"");
                deliver("b","text",@"");
                assert(current.visible && !current.keyWindow && control(@"close").hidden);
                assert([current.sourceLabel.stringValue isEqual:@"正在定稿…"]);
                assert([current.caption.accessibilityValue isEqual:@"今天的会议"]);
                render(@"finalizing.png");
                deliver("b","final",@"今天的会议到此结束。");
                assert(stops==1 && current.visible && current.sourceLabel.hidden);
                assert([current.caption.accessibilityValue isEqual:@"今天的会议到此结束。"]);
                render(@"tail.png");
                deliver("b","dispose",@"");
                assert(!current && before==NSWorkspace.sharedWorkspace.frontmostApplication.processIdentifier);
                puts("stop once, confirmed drain, preview preserved, late clock/idle ignored, complete tail, focus unchanged");
                return 0;
            }
            if (argc==4 && !strcmp(argv[3],"--delivery")) {
                const char *controls="{\"compact\":\"dictation\",\"close\":\"停止\",\"stopping\":\"正在停止…\"}";
                assert(opencc_live_panel_open("notice","Input","Preparing","Listening",controls,svg.UTF8String));
                deliver("notice","text",@"Private preview");
                deliver("notice","stopping",@"");
                assert([current.caption.accessibilityValue isEqual:@"Private preview"]);
                NSString *notice=@"听写可能未完整输入，请检查原输入框。";
                deliver("notice","final",notice);
                deliver("notice","text",@"Stale preview");
                assert(current.visible && current.finishing && current.ignoresMouseEvents);
                assert([current.caption.accessibilityValue isEqual:notice]);
                render(@"delivery.png");
                assert(opencc_live_panel_open("next","Input","Preparing","Listening",controls,svg.UTF8String));
                deliver("notice","dispose",@"");
                assert(current.visible && [current.key isEqual:@"next"]);
                deliver("next","dispose",@"");
                assert(!current && before==NSWorkspace.sharedWorkspace.frontmostApplication.processIdentifier);
                puts("delivery: original preview retained until verdict, notice only, stale text and old dismissal ignored, focus retained");
                return 0;
            }
            if (argc==4 && !strcmp(argv[3],"--geometry")) {
                const char *controls="{\"compact\":\"dictation\",\"close\":\"Stop\"}";
                assert(opencc_live_panel_open("d","Input","Preparing","Listening",controls,svg.UTF8String));
                deliver("d","text",@"Dictation");
                NSRect first=current.frame;
                CGFloat top=NSMaxY(NSScreen.screens.firstObject.frame);
                CGRect cursor=CGRectMake(NSMidX(first),top-NSMidY(first),1,18);
                opencc_live_panel_anchor("stale",cursor);
                assert(NSEqualRects(first,current.frame));
                opencc_live_panel_anchor("d",cursor);
                NSRect next=current.frame;
                assert(!NSEqualRects(first,next) && !NSIntersectsRect(next,current.protectedArea));
                assert(current.visible && !current.keyWindow && !control(@"close").hidden);
                opencc_live_panel_anchor("d",cursor);
                deliver("d","text",@"Dictation continues");
                assert(NSEqualRects(next,current.frame));
                current.manuallyPlaced=YES;
                opencc_live_panel_anchor("d",CGRectMake(NSMidX(next),top-NSMidY(next),1,18));
                assert(NSEqualRects(next,current.frame));
                assert(![defaults persistentDomainForName:suite].count);
                assert(before==NSWorkspace.sharedWorkspace.frontmostApplication.processIdentifier);
                deliver("d","dispose",@"");
                puts("active dictation moved clear, no focus change, Stop visible, stable on next text, manual position retained, no preference writes");
                return 0;
            }
            if (argc==4 && !strcmp(argv[3],"--scene")) {
                NSRect area=homeScreen().visibleFrame;
                NSMutableDictionary *controls=[decode(labels.UTF8String) mutableCopy];
                controls[@"meeting"]=@"Recording";
                NSMutableArray *inputs=[NSMutableArray array];
                NSMutableArray *positions=[NSMutableArray array];
                for (NSString *mode in @[@"video",@"meeting",@"dictation"]) {
                    if ([mode isEqual:@"meeting"]) controls[@"layout"]=mode;
                    if ([mode isEqual:@"dictation"]) controls=[@{@"compact":mode,@"close":@"Stop"} mutableCopy];
                    NSData *data=[NSJSONSerialization dataWithJSONObject:controls options:0 error:NULL];
                    NSString *value=[[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
                    [inputs addObject:value];
                    assert(opencc_live_panel_open("b","Private test","Preparing","Waiting",value.UTF8String,svg.UTF8String));
                    NSRect frame=current.frame;
                    frame.origin.x=NSMinX(area)+22*inputs.count;
                    frame.origin.y=NSMinY(area)+30*inputs.count;
                    frame.size.width=380+20*inputs.count;
                    [current reflow:frame screen:homeScreen()];
                    [current remember];
                    [positions addObject:[NSValue valueWithRect:current.frame]];
                    deliver("b","dispose",@"");
                }
                for (NSNumber *index in @[@2,@0,@1]) {
                    NSUInteger i=index.unsignedIntegerValue;
                    assert(opencc_live_panel_open("b","Other test","Preparing","Waiting",[inputs[i] UTF8String],svg.UTF8String));
                    NSRect expected=[positions[i] rectValue], actual=current.frame;
                    assert(!current.locked && current.visible && fabs(NSMinX(expected)-NSMinX(actual))<=1 &&
                        fabs(NSMinY(expected)-NSMinY(actual))<=1 && fabs(NSWidth(expected)-NSWidth(actual))<=1);
                    printf("layout %lu restored %.0f %.0f %.0f unlocked\n",(unsigned long)i,actual.origin.x,actual.origin.y,actual.size.width);
                    deliver("b","dispose",@"");
                }
                NSDictionary *prefs=[defaults persistentDomainForName:suite];
                assert(prefs.count==3 && ![prefs.description containsString:@"Private test"] && ![prefs.description containsString:@"locked"]);
                assert(before==NSWorkspace.sharedWorkspace.frontmostApplication.processIdentifier);
                return 0;
            }
            if (argc==4 && !strcmp(argv[3],"--onset")) {
                assert(opencc_live_panel_open("b","Meeting","准备","等待声音",labels.UTF8String,svg.UTF8String));
                deliver("b","text",@"");
                deliver("b","clock",@"00:01");
                deliver("stale","onset",@"");
                assert([current.caption.accessibilityValue isEqual:@"等待声音"]);
                deliver("b","onset",@"");
                deliver("b","clock",@"00:02");
                assert([current.caption.accessibilityValue isEqual:@"识别中"]);
                render(@"onset.png");
                deliver("b","text",@"First words");
                deliver("b","onset",@"");
                [NSRunLoop.mainRunLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:3.2]];
                assert([current.caption.accessibilityValue isEqual:@"First words"] && current.visible);
                click(@"close");
                deliver("b","final",@"Last words");
                assert(stops==1 && [current.caption.accessibilityValue isEqual:@"Last words"]);
                deliver("b","dispose",@"");
                assert(!current && before==NSWorkspace.sharedWorkspace.frontmostApplication.processIdentifier);
                puts("clock alone stays waiting, onset changes the visible label, stale events and timer cannot replace real text, final visible");
                return 0;
            }
            if (argc==4 && !strcmp(argv[3],"--edge")) {
                assert(opencc_live_panel_open("b","Meeting","Preparing","Waiting",labels.UTF8String,svg.UTF8String));
                deliver("b","text",@"Full caption");
                click(@"lock");
                assert(current.locked);
                NSRect area=homeScreen().visibleFrame;
                NSPoint lost=NSMakePoint(NSMaxX(area)-70,NSMidY(area));
                current.dragging=YES;
                OCCCaptionSurface *surface=(OCCCaptionSurface *)current.contentView;
                surface.edge=1;
                [current setFrameOrigin:lost];
                [current displaysChanged:nil];
                assert(current.visible && !NSContainsRect(area,current.frame));
                // Simulate a resize interrupted before mouseUp, without
                // clearing either of the two gesture flags on its behalf.
                NSDate *start=[NSDate date];
                while (!NSContainsRect(area,current.frame) && -start.timeIntervalSinceNow<2)
                    [NSRunLoop.mainRunLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:.01]];
                assert(!current.dragging && !surface.edge);
                assert(current.visible && current.locked && NSContainsRect(area,current.frame));
                assert([current.snapshot isEqual:@"Full caption"] && !current.keyWindow && stops==0);
                NSRect stop=[current convertRectToScreen:control(@"close").frame];
                assert(NSContainsRect(area,stop) && !NSIsEmptyRect(stop));
                [current updateHitRegion:NSMakePoint(NSMidX(stop),NSMidY(stop))];
                assert(!current.ignoresMouseEvents);
                [current updateHitRegion:NSMakePoint(NSMidX(current.frame),NSMidY(current.frame))];
                assert(current.ignoresMouseEvents);
                assert(before>0 && before==NSWorkspace.sharedWorkspace.frontmostApplication.processIdentifier);
                printf("partial offscreen: %.0f ms, lock and caption retained, Stop reachable, body click-through, no focus change\n",
                    -1000*start.timeIntervalSinceNow);
                click(@"lock");
                assert(!current.locked);
                click(@"close");
                assert(stops==1 && current.visible && current.closing);
                deliver("b","dispose",@"");
                assert(!current);
                return 0;
            }
            if (argc==4) {
                assert(opencc_live_panel_open("layout","IINA","正在准备字幕","等待声音",labels.UTF8String,svg.UTF8String));
                [current orderOut:nil];  // Render the layout offscreen for this geometry check.
                current.expanded=YES;
                current.points=18;
                current.dense=YES;
                current.hover=YES;
                [current reflow:current.frame screen:homeScreen()];
                NSString *reading=@"开头。晨雾笼罩着海岸，沿岸的渔船刚刚返航。我们穿过古老的港口，沿着防波堤往前走，听见海浪拍打礁石的声音。"
                    @"路边的石阶一直通向山顶。山上有座白色灯塔，百年来始终守望这片海域。我们在灯塔下稍作休息，看见一群海鸟从水面掠过。"
                    @"阳光穿过云层，远处的岛屿渐渐清晰。我们沿着小径走进松林，空气中有淡淡的松香。到了山脊，脚下是一片开阔的海湾。"
                    @"潮水正在退去，沙滩上留下细密的纹路。两个孩子沿着海边奔跑，身后的脚印很快被浪花冲平。"
                    @"傍晚，回程的船缓缓靠岸，第一盏灯也亮了。";
                [current present:reading];
                assert(current.caption.lines==8);
                assert(![current.caption.accessibilityValue hasPrefix:@"开头。"]);
                assert([current.caption.accessibilityValue hasSuffix:@"第一盏灯也亮了。"]);
                render(@"eight.png");
                NSRect small=current.frame;
                small.size.width=340;
                current.points=40;
                [current reflow:small screen:homeScreen()];
                assert(current.caption.lines<=8 && [current.caption.accessibilityValue hasSuffix:@"也亮了。"]);
                current.points=16;
                current.expanded=NO;
                [current reflow:current.frame screen:homeScreen()];
                assert(current.caption.lines==2 && [current.caption.accessibilityValue hasSuffix:@"也亮了。"]);
                assert([current.snapshot isEqual:reading]);
                puts("8 complete lines with intact ending at 536 pt; 340 pt with 40 pt font retains ending; 2-line collapse keeps snapshot");
                return 0;
            }
            assert(opencc_live_panel_open("a","IINA","正在准备字幕","请在「IINA」中播放。",labels.UTF8String,svg.UTF8String));
            assert(current.visible && !current.keyWindow && !current.canBecomeKeyWindow && !current.canBecomeMainWindow);
            [current updateHitRegion:NSMakePoint(NSMidX(current.frame),NSMidY(current.frame))];
            assert(current.ignoresMouseEvents && current.buttons.count==7 && current.icons.count==9 && !control(@"close").hidden && !control(@"lock").hidden);
            assert(NSWidth(current.frame)==536 && !current.expanded);
            assert(!opencc_live_panel_open("other","Other","Preparing","Waiting",labels.UTF8String,svg.UTF8String));
            assert([current.caption.accessibilityValue isEqual:@"正在准备字幕"]);
            deliver("a","text",@"");
            assert([current.snapshot isEqual:@"请在「IINA」中播放。"]);
            assert([current.caption.accessibilityValue isEqual:current.snapshot]);
            NSString *line=@"沿着海岸线向北，清晨的雾还没散。船靠岸时，海鸟在灯塔周围盘旋。远处的云层被阳光照亮，露出一道金色的边缘。我们从码头出发，沿着石阶走到山顶。站在这里向南望去，可以看见整座海湾。穿过松林，再走一小段路，就到了今天的目的地。";
            deliver("a","text",line);
            assert(current.caption.lines==2 && [current.caption.accessibilityValue hasSuffix:@"目的地。"]);
            NSString *compact=current.caption.accessibilityValue;
            render(@"compact.png");
            hover();
            assert(!control(@"close").hidden);
            CGFloat edge=NSMinY(current.frame);
            click(@"expand");
            assert(current.expanded && current.caption.lines>2 && current.caption.lines<=8);
            assert(NSMinY(current.frame)==edge && [current.caption.accessibilityValue length]>compact.length);
            click(@"larger");
            click(@"contrast");
            assert(current.points==18 && current.dense);
            render(@"expanded.png");
            click(@"smaller");
            click(@"expand");
            assert([current.caption.accessibilityValue isEqual:compact]);
            deliver("a","text",@"The first word appears here. 标点和文字会一起保留。");
            render(@"hover.png");
            click(@"lock");
            assert(current.locked && !control(@"close").hidden && !control(@"lock").hidden);
            NSRect lockedFrame=current.frame;
            click(@"lock");
            assert(!current.locked && NSEqualRects(lockedFrame,current.frame));
            click(@"lock");
            deliver("a","restore",@"");
            assert(!current.locked && current.dense && current.points==16 && current.visible);
            NSRect moved=current.frame;
            moved.size.width=420;
            moved.origin=NSMakePoint(-50000,-20000);
            [current reflow:moved screen:homeScreen()];
            assert(NSContainsRect(homeScreen().visibleFrame,current.frame));
            [current remember];
            assert(NSWidth(current.frame)==420);
            deliver("a","idle",@"");
            assert([current.caption.accessibilityValue isEqual:@"等待声音"]);
            deliver("a","text",@"أهلاً بكم في الدرس الأخير. هذه جملة عربية للاختبار.");
            render(@"rtl.png");
            deliver("a","final",@"最后一句。");
            assert(current.finishing && [current.caption.accessibilityValue isEqual:@"最后一句。"]);
            NSMutableDictionary *room=[decode(labels.UTF8String) mutableCopy];
            room[@"meeting"]=@"录音中";
            NSString *meeting=[[NSString alloc] initWithData:[NSJSONSerialization dataWithJSONObject:room options:0 error:nil] encoding:NSUTF8StringEncoding];
            assert(opencc_live_panel_open("b","Meeting","Preparing","Waiting",meeting.UTF8String,svg.UTF8String));
            assert(NSWidth(current.frame)==420 && current.dense && !current.locked);
            deliver("a","dispose",@"");
            deliver("a","text",@"stale");
            assert([current.caption.accessibilityValue isEqual:@"Preparing"]);
            assert(!current.meetingClock);
            deliver("b","clock",@"00:08");
            deliver("b","text",@"Meeting preview");
            deliver("b","idle",@"");
            [current updateHitRegion:NSMakePoint(NSMidX(current.frame),NSMidY(current.frame))];
            assert([current.sourceLabel.stringValue containsString:@"00:08"] && !current.sourceLabel.hidden);
            assert(!control(@"close").hidden && [current.caption.accessibilityValue isEqual:@"Meeting preview"]);
            puts("meeting clock after audio, persistent stop, silence retains preview");
            hover();
            click(@"close");
            [current windowShouldClose:current];
            assert(current.visible && current.closing && stops==1);
            deliver("b","dispose",@"");
            assert(!current);
            NSDictionary *saved=[defaults persistentDomainForName:suite];
            NSDictionary *layout=saved[screenKey(homeScreen())];
            assert(layout.count==7 && [layout[@"width"] intValue]==420 && !layout[@"locked"]);
            assert(![saved.description containsString:@"Video"] && ![saved.description containsString:@"IINA"]);
            NSRect area=homeScreen().visibleFrame;
            NSRect field=NSMakeRect(NSMidX(area)-150,NSMinY(area)+NSHeight(area)*.1+10,300,36);
            testField=CGRectMake(NSMinX(field),NSMaxY(NSScreen.screens.firstObject.frame)-NSMaxY(field),300,36);
            assert(opencc_live_panel_open("d","Microphone","Preparing","Listening",NULL,NULL));
            assert(!current.buttons.count && !current.expanded && !current.dense && NSWidth(current.frame)==420);
            assert(!NSIntersectsRect(current.frame,field));
            NSRect placed=current.frame;
            deliver("d","text",@"Two");
            deliver("d","text",@"Two updates");
            assert(NSEqualRects(current.frame,placed));
            [current updateHitRegion:NSMakePoint(NSMidX(placed),NSMidY(placed))];
            assert(current.ignoresMouseEvents && !current.keyWindow);
            puts("input avoided, stable dictation position, body ignores pointer, controls reachable, stays visible until stop acknowledgement");
            deliver("d","dispose",@"");
            assert(!current && stops==1);
            pid_t after=NSWorkspace.sharedWorkspace.frontmostApplication.processIdentifier;
            assert(before>0 && before==after);
            puts("panel ordered, non-key, unchanged foreground; prepare -> wait -> 2 lines -> expand -> zoom -> collapse -> hover -> lock -> restore -> idle -> RTL -> final");
            puts("invalid geometry clamped; per-display 420pt style restored; no lock/text/source persisted; late session ignored; 1 close signal; dictation isolated");
        } @finally {
            [current orderOut:nil];
            [defaults removePersistentDomainForName:suite];
        }
    }
    return 0;
}
