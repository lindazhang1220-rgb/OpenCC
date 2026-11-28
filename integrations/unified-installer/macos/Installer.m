#import <Cocoa/Cocoa.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>
#import <stdio.h>
#import <stdlib.h>
#import <string.h>
#import <sys/stat.h>
#import <sys/xattr.h>

static NSString *OCInside(NSString *contents,NSString *relative){
    if(![relative isKindOfClass:NSString.class]||relative.length==0||relative.isAbsolutePath||[relative containsString:@"\\"])return nil;
    for(NSString *part in relative.pathComponents)if([part isEqual:@".."]||[part isEqual:@"."])return nil;
    NSString *base=contents.stringByResolvingSymlinksInPath;
    NSString *file=[[base stringByAppendingPathComponent:relative] stringByResolvingSymlinksInPath];
    return [file hasPrefix:[base stringByAppendingString:@"/"]]?file:nil;
}
static NSDictionary *OCLayout(NSError **error){
    NSString *contents=[NSBundle.mainBundle.bundlePath stringByAppendingPathComponent:@"Contents"];
    NSData *data=[NSData dataWithContentsOfFile:[contents stringByAppendingPathComponent:@"Resources/installer-layout.json"] options:0 error:error];
    NSDictionary *layout=data?[NSJSONSerialization JSONObjectWithData:data options:0 error:error]:nil;
    if(![layout isKindOfClass:NSDictionary.class]||![layout[@"schema"] isEqual:@"OpenCC.MacInstallerLayout/1"]||![layout[@"anchor"] isEqual:@"bundle-contents"])return nil;
    NSMutableDictionary *resolved=[layout mutableCopy];
    for(NSString *key in @[@"sharedRoot",@"sharedManifest",@"engineRoot",@"nodeExecutable",@"subtitleEditBackend",@"autoSubsRoot",@"buzzConnection"]){
        NSString *file=OCInside(contents,layout[key]);if(!file||![NSFileManager.defaultManager fileExistsAtPath:file])return nil;resolved[key]=file;
    }
    return resolved;
}
static NSDictionary *OCRun(NSDictionary *layout,NSDictionary *request){
    NSString *selected=request[@"selectedApp"];
    NSDictionary *info=selected?[NSDictionary dictionaryWithContentsOfFile:[selected stringByAppendingPathComponent:@"Contents/Info.plist"]]:nil;
    NSString *executable=info[@"CFBundleExecutable"];
    NSTask *task=[NSTask new];
    NSString *nodeScript=nil;
    if([request[@"kind"] isEqual:@"BuzzConnection"]){nodeScript=layout[@"buzzConnection"];}
    else if([executable isEqual:@"SubtitleEdit"]){task.executableURL=[NSURL fileURLWithPath:layout[@"subtitleEditBackend"]];task.arguments=@[];}
    else if([executable isKindOfClass:NSString.class]&&[executable caseInsensitiveCompare:@"autosubs"]==NSOrderedSame){nodeScript=[layout[@"autoSubsRoot"] stringByAppendingPathComponent:@"entry.mjs"];}
    else return @{@"ok":@NO,@"error":@"Select a supported AutoSubs or Subtitle Edit application."};
    if(nodeScript){
        // Foundation can shorten /private/var to /var; Node compares the entry argument to the module's real path.
        char *resolved=realpath(nodeScript.fileSystemRepresentation,NULL);
        if(!resolved)return @{@"ok":@NO,@"error":@"Unable to locate the installer component."};
        NSString *entry=[NSFileManager.defaultManager stringWithFileSystemRepresentation:resolved length:strlen(resolved)];
        free(resolved);
        task.executableURL=[NSURL fileURLWithPath:layout[@"nodeExecutable"]];
        task.arguments=@[entry];
    }
    NSData *body=[NSJSONSerialization dataWithJSONObject:request options:0 error:NULL];
    if(!body||body.length>65536)return @{@"ok":@NO,@"error":@"Invalid installation request."};
    NSPipe *input=NSPipe.pipe,*output=NSPipe.pipe,*errors=NSPipe.pipe;
    task.standardInput=input;task.standardOutput=output;task.standardError=errors;
    NSMutableDictionary *environment=[NSProcessInfo.processInfo.environment mutableCopy];
    for(NSString *key in environment.allKeys)if([key hasPrefix:@"NODE_"]||[key hasPrefix:@"DYLD_"]||[key isEqual:@"LD_PRELOAD"])[environment removeObjectForKey:key];
    environment[@"PATH"]=@"/usr/bin:/bin:/usr/sbin:/sbin";task.environment=environment;
    NSError *launch=nil;if(![task launchAndReturnError:&launch])return @{@"ok":@NO,@"error":[NSString stringWithFormat:@"Unable to start the installer component (%@/%ld).",launch.domain,(long)launch.code]};
    dispatch_group_t group=dispatch_group_create();__block NSData *stdoutData=nil,*stderrData=nil;
    dispatch_group_async(group,dispatch_get_global_queue(QOS_CLASS_UTILITY,0),^{NSMutableData *data=[NSMutableData data];for(;;){NSData *part=output.fileHandleForReading.availableData;if(!part.length)break;if(data.length<1048576)[data appendData:[part subdataWithRange:NSMakeRange(0,MIN(part.length,1048576-data.length))]];}stdoutData=data;});
    dispatch_group_async(group,dispatch_get_global_queue(QOS_CLASS_UTILITY,0),^{NSMutableData *data=[NSMutableData data];for(;;){NSData *part=errors.fileHandleForReading.availableData;if(!part.length)break;if(data.length<4096)[data appendData:[part subdataWithRange:NSMakeRange(0,MIN(part.length,4096-data.length))]];}stderrData=data;});
    @try{[input.fileHandleForWriting writeData:body];[input.fileHandleForWriting closeFile];}@catch(NSException *exception){(void)exception;}
    [task waitUntilExit];dispatch_group_wait(group,DISPATCH_TIME_FOREVER);
    NSDictionary *result=stdoutData?[NSJSONSerialization JSONObjectWithData:stdoutData options:0 error:NULL]:nil;
    if(![result isKindOfClass:NSDictionary.class]||![result[@"schema"] isEqual:@"OpenCC.MacInstallerResult/1"]||![result[@"protocolVersion"] isEqual:@1]||![result[@"ok"] isKindOfClass:NSNumber.class]){
        NSString *detail=[[NSString alloc] initWithData:stderrData?:NSData.data encoding:NSUTF8StringEncoding];
        return @{@"ok":@NO,@"error":detail.length?detail:@"The installer component returned no verified result. Existing applications and recovery records were preserved."};
    }
    if(task.terminationStatus!=0&&[result[@"ok"] boolValue])return @{@"ok":@NO,@"error":@"The installer exit status does not match its receipt. Preserve the recovery records."};
    return result;
}


static NSDictionary *OCBuzzProbe(NSDictionary *layout) {
    NSMutableSet *paths=[NSMutableSet setWithArray:@[@"/Applications/Buzz.app",[NSHomeDirectory() stringByAppendingPathComponent:@"Applications/Buzz.app"]]];
    for(NSRunningApplication *running in NSWorkspace.sharedWorkspace.runningApplications){
        if([running.localizedName caseInsensitiveCompare:@"Buzz"]==NSOrderedSame && running.bundleURL.path) [paths addObject:running.bundleURL.path];
    }
    return OCRun(layout,@{@"schema":@"OpenCC.MacInstallerRequest/1",@"protocolVersion":@1,
        @"kind":@"BuzzConnection",@"action":@"probe",@"candidates":paths.allObjects});
}

static NSString *OCRecordRoot(void){
    NSURL *support=[NSFileManager.defaultManager URLsForDirectory:NSApplicationSupportDirectory inDomains:NSUserDomainMask].firstObject;
    return [support.path stringByAppendingPathComponent:@"org.openstems.opencc/Installer"];
}
static BOOL OCUnder(NSString *value, NSString *root) {
    return [value isEqualToString:root] || [value hasPrefix:[root stringByAppendingString:@"/"]];
}

static BOOL OCExcludedPath(NSString *value) {
    NSArray<NSString *> *parts=value.pathComponents;
    for(NSUInteger i=0;i<parts.count;i++) {
        NSString *part=parts[i].lowercaseString;
        if([part hasPrefix:@"."] || [part containsString:@".opencc-"] ||
           [@[@"downloads",@"trash",@"tmp",@"temporaryitems",@"worktrees",@"apptranslocation",@"deriveddata",@"node_modules",@"payload",@"actual-normal-file-closure"] containsObject:part] ||
           (i+1<parts.count && [part hasSuffix:@".app"]) ||
           [part rangeOfString:@"(^|[-_. ])(qa[0-9]*|ultra[0-9]+|test(s|ing)?|fixture(s)?|dev(elopment)?|codex|build(s)?|dist|staging|backup(s)?|artifact(s)?|cache(s)?|research|source)([-_. ]|$)"
                       options:NSRegularExpressionSearch].location!=NSNotFound) return YES;
    }
    NSString *parent=value.stringByDeletingLastPathComponent;
    for(NSUInteger i=0;i<12 && parent.length>1;i++) {
        if([NSFileManager.defaultManager fileExistsAtPath:[parent stringByAppendingPathComponent:@".git"]]) return YES;
        parent=parent.stringByDeletingLastPathComponent;
    }
    return NO;
}

static NSSet<NSString *> *OCDiskImageMounts(void) {
    NSTask *task=[NSTask new];
    task.executableURL=[NSURL fileURLWithPath:@"/usr/bin/hdiutil"];
    task.arguments=@[@"info",@"-plist"];
    NSPipe *out=NSPipe.pipe;
    task.standardOutput=out;task.standardError=NSFileHandle.fileHandleWithNullDevice;
    if(![task launchAndReturnError:NULL]) return nil;
    NSData *data=[out.fileHandleForReading readDataToEndOfFile];
    [task waitUntilExit];
    if(task.terminationStatus || data.length>8*1024*1024) return nil;
    NSDictionary *info=[NSPropertyListSerialization propertyListWithData:data options:0 format:NULL error:NULL];
    if(![info isKindOfClass:NSDictionary.class] || ![info[@"images"] isKindOfClass:NSArray.class]) return nil;
    NSMutableSet *mounts=[NSMutableSet set];
    for(NSDictionary *image in info[@"images"]) {
        if(![image isKindOfClass:NSDictionary.class]) continue;
        for(NSDictionary *entry in image[@"system-entities"]) {
            if(![entry isKindOfClass:NSDictionary.class]) continue;
            NSString *mount=entry[@"mount-point"];
            if([mount isKindOfClass:NSString.class] && mount.isAbsolutePath) [mounts addObject:mount.stringByResolvingSymlinksInPath];
        }
    }
    return mounts;
}

static NSString *OCFileIdentity(NSString *path, BOOL directory) {
    struct stat info;
    if(lstat(path.fileSystemRepresentation,&info)!=0 || (directory ? !S_ISDIR(info.st_mode) : !S_ISREG(info.st_mode))) return nil;
    return [NSString stringWithFormat:@"%llu:%llu",(unsigned long long)info.st_dev,(unsigned long long)info.st_ino];
}

static NSDictionary *OCAppRow(NSString *candidate, NSSet<NSString *> *imageMounts) {
    if(!candidate.isAbsolutePath || ![candidate.pathExtension isEqual:@"app"]) return nil;
    NSString *selected=candidate.stringByStandardizingPath.stringByResolvingSymlinksInPath;
    if(OCExcludedPath(selected)) return nil;
    for(NSString *mount in imageMounts) if(OCUnder(selected,mount)) return nil;
    NSURL *url=[NSURL fileURLWithPath:selected isDirectory:YES];
    NSNumber *readOnly=nil,*local=nil;
    if(![url getResourceValue:&readOnly forKey:NSURLVolumeIsReadOnlyKey error:NULL] ||
       ![url getResourceValue:&local forKey:NSURLVolumeIsLocalKey error:NULL] ||
       readOnly.boolValue || !local.boolValue || (!imageMounts && OCUnder(selected,@"/Volumes"))) return nil;
    NSString *identity=OCFileIdentity(selected,YES);
    if(!identity) return nil;
    NSDictionary *info=[NSDictionary dictionaryWithContentsOfFile:[selected stringByAppendingPathComponent:@"Contents/Info.plist"]];
    NSString *exe=info[@"CFBundleExecutable"],*version=info[@"CFBundleShortVersionString"];
    if(![exe isKindOfClass:NSString.class]) return nil;
    BOOL se=[exe isEqual:@"SubtitleEdit"],asr=[exe caseInsensitiveCompare:@"autosubs"]==NSOrderedSame;
    if(!se && !asr) return nil;
    if(![version isKindOfClass:NSString.class] || version.length>80 ||
       [version rangeOfCharacterFromSet:NSCharacterSet.controlCharacterSet].location!=NSNotFound) version=@"Unknown version";
    NSString *binary=[selected stringByAppendingPathComponent:[@"Contents/MacOS" stringByAppendingPathComponent:exe]];
    NSString *binaryIdentity=OCFileIdentity(binary,NO);
    if(!binaryIdentity || ![NSFileManager.defaultManager isExecutableFileAtPath:binary]) return nil;
    NSArray *versions=se?@[@"5.1.0",@"5.2.0",@"5.3.0",@"5.4.0",@"5.5.0-beta14"]:@[@"3.8.0",@"3.9.0",@"3.10.0",@"3.10.1",@"3.11.0"];
    NSString *name=info[@"CFBundleDisplayName"] ?: info[@"CFBundleName"];
    if(![name isKindOfClass:NSString.class] || !name.length || name.length>100 ||
       [name rangeOfCharacterFromSet:NSCharacterSet.controlCharacterSet].location!=NSNotFound)
        name=se?@"Subtitle Edit":@"AutoSubs";
    BOOL builtIn=asr && [name caseInsensitiveCompare:@"AutoSubs-Ultra"]==NSOrderedSame &&
        OCFileIdentity([selected stringByAppendingPathComponent:@"Contents/Resources/opencc/distribution.json"],NO)!=nil;
    return @{@"path":selected,@"name":name,@"host":se?@"Subtitle Edit":@"AutoSubs",@"version":version,@"builtIn":@(builtIn),
             @"identity":identity,@"binaryIdentity":binaryIdentity,@"declaredCompatible":@(!builtIn && [versions containsObject:version])};
}

static NSDictionary *OCRequest(NSDictionary *layout, NSDictionary *row, NSString *action) {
    NSMutableDictionary *request=[@{@"schema":@"OpenCC.MacInstallerRequest/1",@"protocolVersion":@1,@"action":action,
       @"selectedApp":row[@"path"],@"recordRoot":OCRecordRoot(),@"sharedManifest":layout[@"sharedManifest"],
       @"engineAssets":layout[@"engineRoot"]} mutableCopy];
    NSString *recoverJournal=row[@"journal"] ?: row[@"cleanupJournal"];
    if([action isEqual:@"recover"] && recoverJournal) request[@"journal"]=recoverJournal;
    return request;
}


static BOOL OCPreview(NSDictionary *application) {
    return [application[@"version"] isEqual:@"5.5.0-beta14"];
}

static NSArray<NSDictionary *> *OCInstallationEvidence(void) {
    NSMutableArray *rows=[NSMutableArray array];
    NSUInteger count=0;
    NSArray *roots=@[OCRecordRoot(),[OCRecordRoot() stringByAppendingPathComponent:@"AutoSubs"]];
    for(NSString *root in roots) {
        for(NSString *token in [NSFileManager.defaultManager contentsOfDirectoryAtPath:root error:NULL]) {
            if(++count>1024) return rows;
            if(![[NSUUID alloc] initWithUUIDString:token]) continue;
            NSString *directory=[root stringByAppendingPathComponent:token];
            if(!OCFileIdentity(directory,YES)) continue;
            NSString *file=[directory stringByAppendingPathComponent:@"transaction.json"];
            NSDictionary *attrs=[NSFileManager.defaultManager attributesOfItemAtPath:file error:NULL];
            if(!OCFileIdentity(file,NO) || [attrs[NSFileSize] unsignedLongLongValue]>2097152) continue;
            NSData *bytes=[NSData dataWithContentsOfFile:file];
            NSDictionary *record=bytes?[NSJSONSerialization JSONObjectWithData:bytes options:0 error:NULL]:nil;
            if(![record isKindOfClass:NSDictionary.class] || ![record[@"token"] isEqual:token] ||
               ![@[@"OpenCC.SE.MacPluginTransaction/1",@"OpenCC.AutoSubs.MacPluginTransaction/1"] containsObject:record[@"schema"] ?: NSNull.null] ||
               ![record[@"selected"] isKindOfClass:NSString.class] || ![record[@"status"] isKindOfClass:NSString.class] ||
               [@[@"restored",@"rolled-back"] containsObject:record[@"status"]]) continue;
            [rows addObject:@{@"selected":record[@"selected"],@"journal":file,@"status":record[@"status"]}];
        }
    }
    return rows;
}

static NSArray<NSDictionary *> *OCApplications(NSDictionary *layout, NSSet<NSString *> *imageMounts) {
    NSMutableOrderedSet<NSString *> *candidates=[NSMutableOrderedSet orderedSet];
    NSMutableArray *queue=[NSMutableArray arrayWithArray:@[@{@"path":@"/Applications",@"depth":@0},
        @{@"path":[NSHomeDirectory() stringByAppendingPathComponent:@"Applications"],@"depth":@0}]];
    NSUInteger inspected=0;
    while(queue.count && inspected<1024) {
        NSDictionary *next=queue.firstObject;
        [queue removeObjectAtIndex:0];
        NSArray *children=[NSFileManager.defaultManager contentsOfDirectoryAtURL:[NSURL fileURLWithPath:next[@"path"]]
             includingPropertiesForKeys:@[NSURLIsDirectoryKey,NSURLIsSymbolicLinkKey] options:NSDirectoryEnumerationSkipsHiddenFiles error:NULL];
        for(NSURL *url in children) {
            if(++inspected>1024) break;
            NSNumber *link=nil,*directory=nil;
            [url getResourceValue:&link forKey:NSURLIsSymbolicLinkKey error:NULL];
            [url getResourceValue:&directory forKey:NSURLIsDirectoryKey error:NULL];
            if(link.boolValue || !directory.boolValue || OCExcludedPath(url.path)) continue;
            if([url.pathExtension isEqual:@"app"]) [candidates addObject:url.path];
            else if([next[@"depth"] integerValue]<1) [queue addObject:@{@"path":url.path,@"depth":@1}];
        }
    }
    for(NSRunningApplication *app in NSWorkspace.sharedWorkspace.runningApplications) {
        if(app.activationPolicy==NSApplicationActivationPolicyRegular && app.launchDate && app.bundleURL.path)
            [candidates addObject:app.bundleURL.path];
    }
    for(NSString *identifier in @[@"com.autosubs",@"com.nikse.subtitleedit",@"dk.nikse.subtitleedit"]) {
        for(NSURL *url in [NSWorkspace.sharedWorkspace URLsForApplicationsWithBundleIdentifier:identifier]) {
            // Registration alone includes development copies. Finder usage is an additional positive signal.
            NSString *path=url.path;
            if(path && !OCExcludedPath(path.stringByResolvingSymlinksInPath) &&
               getxattr(path.fileSystemRepresentation,"com.apple.lastuseddate#PS",NULL,0,0,XATTR_NOFOLLOW)>0)
                [candidates addObject:path];
        }
    }
    NSMutableDictionary *journalByPath=[NSMutableDictionary dictionary];
    for(NSDictionary *entry in OCInstallationEvidence()) {
        NSString *selected=[entry[@"selected"] stringByResolvingSymlinksInPath];
        journalByPath[selected]=entry;
        [candidates addObject:selected];
    }
    NSMutableArray *rows=[NSMutableArray array];
    NSMutableSet *seen=[NSMutableSet set],*seenFiles=[NSMutableSet set];
    for(NSString *candidate in candidates) {
        if(rows.count>=128) break;
        NSDictionary *base=OCAppRow(candidate,imageMounts);
        if(!base || [seen containsObject:base[@"path"]] || [seenFiles containsObject:base[@"identity"]]) continue;
        [seen addObject:base[@"path"]];[seenFiles addObject:base[@"identity"]];
        NSMutableDictionary *row=[base mutableCopy];
        NSDictionary *record=journalByPath[row[@"path"]];
        NSDictionary *probe=[base[@"declaredCompatible"] boolValue] ? OCRun(layout,OCRequest(layout,base,@"probe")) : nil;
        if([@[@"cleanup-required",@"recovery-required"] containsObject:probe[@"status"] ?: NSNull.null] &&
           [probe[@"data"][@"journal"] isKindOfClass:NSString.class])
            record=@{@"journal":probe[@"data"][@"journal"]};
        BOOL owned=[probe[@"status"] isEqual:@"installed"];
        BOOL supported=[probe[@"ok"] boolValue] && (!record || owned);
        row[@"supported"]=@(supported);row[@"owned"]=@(owned);
        if(record) row[@"journal"]=record[@"journal"];
        if(supported && !owned && [probe[@"data"][@"cleanupJournal"] isKindOfClass:NSString.class])
            row[@"cleanupJournal"]=probe[@"data"][@"cleanupJournal"];
        NSString *state=[base[@"builtIn"] boolValue]?@"OpenCC built in":owned?@"OpenCC installed":
            supported?(OCPreview(base)?@"Ready to add OpenCC (compatibility preview).":@"Ready to add OpenCC."):
            record?@"OpenCC installation needs attention.":[base[@"declaredCompatible"] boolValue]?
            @"Found, but OpenCC could not check this installation.":@"Found, but this version is unsupported.";
        row[@"displayStatus"]=state;
        [rows addObject:row];
    }
    [rows sortUsingDescriptors:@[[NSSortDescriptor sortDescriptorWithKey:@"name" ascending:YES],
        [NSSortDescriptor sortDescriptorWithKey:@"version" ascending:YES selector:@selector(localizedStandardCompare:)],
        [NSSortDescriptor sortDescriptorWithKey:@"path" ascending:YES]]];
    return rows;
}

static NSArray *OCBusySessions(NSDictionary *row){
    NSString *selected=[row[@"path"] stringByResolvingSymlinksInPath],*prefix=[selected stringByAppendingString:@"/"];
    NSMutableOrderedSet *held=[NSMutableOrderedSet orderedSet];
    for(NSRunningApplication *app in NSWorkspace.sharedWorkspace.runningApplications){
        if(app.processIdentifier==NSProcessInfo.processInfo.processIdentifier)continue;
        NSString *bundle=app.bundleURL.path.stringByResolvingSymlinksInPath,*binary=app.executableURL.path.stringByResolvingSymlinksInPath;
        if([bundle isEqual:selected]||[binary hasPrefix:prefix])[held addObject:[NSString stringWithFormat:@"%@ (PID %d)",app.localizedName?:row[@"name"],app.processIdentifier]];
    }
    NSTask *ps=[NSTask new];ps.executableURL=[NSURL fileURLWithPath:@"/bin/ps"];ps.arguments=@[@"-axo",@"pid=,comm="];NSPipe *output=NSPipe.pipe;ps.standardOutput=output;ps.standardError=NSFileHandle.fileHandleWithNullDevice;
    if([ps launchAndReturnError:NULL]){
        NSData *data=[output.fileHandleForReading readDataToEndOfFile];[ps waitUntilExit];
        NSString *text=[[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
        for(NSString *line in [text componentsSeparatedByString:@"\n"]){NSScanner *scan=[NSScanner scannerWithString:line];int pid=0;if(![scan scanInt:&pid]||pid==NSProcessInfo.processInfo.processIdentifier)continue;NSString *binary=[[line substringFromIndex:scan.scanLocation] stringByTrimmingCharactersInSet:NSCharacterSet.whitespaceCharacterSet];
            if(![binary hasPrefix:prefix])continue;NSString *name=binary.lastPathComponent;
            if([@[@"OpenCC",@"TaskHostRunner",@"opencc-se-worker",@"SubtitleEdit",@"AutoSubs",@"autosubs"] containsObject:name])[held addObject:[NSString stringWithFormat:@"%@ plugin session / %@ (PID %d)",row[@"name"],name,pid]];
        }
    }
    return held.array;
}
@interface OCInstaller:NSObject<NSApplicationDelegate,NSWindowDelegate>
@property(nonatomic,strong) NSWindow *window;
@property(nonatomic,strong) NSArray<NSDictionary *> *applications;
@property(nonatomic,strong) NSTextView *installedList;
@property(nonatomic,strong) NSTextView *resultsList;
@property(nonatomic,strong) NSTextField *status;
@property(nonatomic,strong) NSView *welcomePage;
@property(nonatomic,strong) NSView *applicationsPage;
@property(nonatomic,strong) NSButton *back;
@property(nonatomic,strong) NSButton *next;
@property(nonatomic,strong) NSButton *startConnection;
@property(nonatomic,strong) NSDictionary *buzzStatus;
@property(nonatomic,strong) NSPopUpButton *action;
@property(nonatomic,strong) NSButton *rescan;
@property(nonatomic,strong) NSButton *execute;
@property(nonatomic,strong) NSDictionary *layout;
@property(nonatomic) BOOL busy;
@property(nonatomic,strong) NSTimer *workTimer;
@property(nonatomic,copy) NSString *workPhase;
@property(nonatomic) NSTimeInterval workStart;
@end

static NSTextView *OCReadOnlyList(NSView *parent, NSRect frame, NSString *label) {
    NSScrollView *scroll=[[NSScrollView alloc] initWithFrame:frame];
    scroll.hasVerticalScroller=YES;scroll.borderType=NSBezelBorder;
    NSTextView *text=[[NSTextView alloc] initWithFrame:scroll.contentView.bounds];
    text.editable=NO;text.selectable=NO;text.font=[NSFont systemFontOfSize:13];
    text.textContainerInset=NSMakeSize(9,8);text.verticallyResizable=YES;
    text.minSize=NSMakeSize(0,NSHeight(scroll.contentView.bounds));
    text.maxSize=NSMakeSize(CGFLOAT_MAX,CGFLOAT_MAX);
    text.textContainer.containerSize=NSMakeSize(NSWidth(scroll.contentView.bounds),CGFLOAT_MAX);
    text.autoresizingMask=NSViewWidthSizable;text.textContainer.widthTracksTextView=YES;
    [text setAccessibilityLabel:label];
    scroll.documentView=text;
    [parent addSubview:scroll];
    return text;
}

@implementation OCInstaller
-(BOOL)applicationShouldTerminateAfterLastWindowClosed:(NSApplication *)sender{(void)sender;return YES;}
-(BOOL)windowShouldClose:(NSWindow *)sender{(void)sender;return !self.busy;}
-(void)applicationDidFinishLaunching:(NSNotification *)notification{
    (void)notification;self.layout=OCLayout(NULL);
    self.window=[[NSWindow alloc] initWithContentRect:NSMakeRect(0,0,680,525)
         styleMask:NSWindowStyleMaskTitled|NSWindowStyleMaskClosable|NSWindowStyleMaskMiniaturizable
         backing:NSBackingStoreBuffered defer:NO];
    self.window.title=@"OpenCC Setup";self.window.delegate=self;[self.window center];
    NSView *content=self.window.contentView;
    self.welcomePage=[[NSView alloc] initWithFrame:content.bounds];
    self.applicationsPage=[[NSView alloc] initWithFrame:content.bounds];
    [content addSubview:self.welcomePage];[content addSubview:self.applicationsPage];
    NSImageView *icon=[[NSImageView alloc] initWithFrame:NSMakeRect(32,328,120,120)];
    icon.image=[NSImage imageNamed:NSImageNameApplicationIcon];
    icon.imageScaling=NSImageScaleProportionallyUpOrDown;
    [self.welcomePage addSubview:icon];
    NSTextField *welcome=[NSTextField labelWithString:@"Welcome to OpenCC Setup"];
    welcome.font=[NSFont boldSystemFontOfSize:24];
    welcome.frame=NSMakeRect(176,412,470,34);[self.welcomePage addSubview:welcome];
    NSTextField *instructions=[NSTextField wrappingLabelWithString:
        @"Setup finds compatible copies of AutoSubs, Subtitle Edit, and Buzz. Review what's installed and choose an action.\n\nSave your work and close those apps before installing OpenCC."];
    instructions.frame=NSMakeRect(176,290,464,109);[self.welcomePage addSubview:instructions];
    self.next=[NSButton buttonWithTitle:@"Next" target:self action:@selector(nextPage:)];
    self.next.frame=NSMakeRect(530,19,126,32);self.next.keyEquivalent=@"\r";
    [self.welcomePage addSubview:self.next];
    NSButton *cancel=[NSButton buttonWithTitle:@"Cancel" target:self action:@selector(cancelSetup:)];
    cancel.frame=NSMakeRect(400,19,126,32);[self.welcomePage addSubview:cancel];
    NSView *view=self.applicationsPage;
    NSTextField *title=[NSTextField labelWithString:@"Applications and action"];
    title.font=[NSFont boldSystemFontOfSize:21];title.frame=NSMakeRect(24,474,630,30);[view addSubview:title];
    NSTextField *help=[NSTextField wrappingLabelWithString:
        @"Setup automatically includes compatible apps. If an app is missing, install it separately and click Rescan."];
    help.frame=NSMakeRect(24,421,632,44);[view addSubview:help];
    self.installedList=OCReadOnlyList(view,NSMakeRect(24,260,632,105),@"Application compatibility and installation status");
    [self showApplications];
    self.startConnection=[NSButton buttonWithTitle:@"Start OpenCC connection" target:self action:@selector(startBuzz:)];
    self.startConnection.frame=NSMakeRect(24,19,215,32);self.startConnection.enabled=NO;[view addSubview:self.startConnection];
    self.action=[[NSPopUpButton alloc] initWithFrame:NSMakeRect(24,378,220,28) pullsDown:NO];
    [self.action addItemsWithTitles:@[@"Install",@"Repair",@"Uninstall",@"Recover incomplete operation"]];
    self.action.target=self;self.action.action=@selector(actionChanged:);[view addSubview:self.action];
    self.rescan=[NSButton buttonWithTitle:@"Rescan" target:self action:@selector(rescan:)];
    self.rescan.frame=NSMakeRect(548,378,108,30);[view addSubview:self.rescan];
    self.status=[NSTextField wrappingLabelWithString:@""];
    self.status.frame=NSMakeRect(24,159,632,49);[view addSubview:self.status];
    self.resultsList=OCReadOnlyList(view,NSMakeRect(24,62,632,89),@"Result for each application");
    self.execute=[NSButton buttonWithTitle:@"Install OpenCC" target:self action:@selector(execute:)];
    self.execute.bezelStyle=NSBezelStyleRounded;self.execute.frame=NSMakeRect(518,19,138,32);[view addSubview:self.execute];
    self.back=[NSButton buttonWithTitle:@"Back" target:self action:@selector(backPage:)];
    self.back.frame=NSMakeRect(390,19,118,32);[view addSubview:self.back];
    self.applicationsPage.hidden=YES;
    [self.window makeKeyAndOrderFront:nil];[NSRunningApplication.currentApplication activateWithOptions:0];
}
-(void)nextPage:(id)sender{
    (void)sender;self.welcomePage.hidden=YES;self.applicationsPage.hidden=NO;
    [self rescan:nil];
}
-(void)backPage:(id)sender{
    (void)sender;if(self.busy)return;
    self.applicationsPage.hidden=YES;self.welcomePage.hidden=NO;
}
-(void)cancelSetup:(id)sender{(void)sender;[self.window performClose:nil];}
-(void)startBuzz:(id)sender{
    (void)sender;
    NSString *launcher=self.buzzStatus[@"data"][@"launcher"];
    if([launcher isKindOfClass:NSString.class] && launcher.isAbsolutePath)
        [NSWorkspace.sharedWorkspace openURL:[NSURL fileURLWithPath:launcher]];
}
-(NSString *)buzzAction{
    NSInteger index=self.action.indexOfSelectedItem;
    BOOL installed=[self.buzzStatus[@"status"] isEqual:@"installed"];
    id candidate=self.buzzStatus[@"data"][@"candidate"];
    if(index==0 && !installed && [candidate isKindOfClass:NSDictionary.class]) return @"install";
    if(index==1 && installed) return @"repair";
    if(index==2 && installed) return @"restore";
    return nil;
}
-(NSArray<NSDictionary *> *)targets {
    NSInteger index=self.action.indexOfSelectedItem;
    if(index<0 || index>3) return @[];
    NSMutableArray *targets=[NSMutableArray array];
    for(NSDictionary *row in self.applications) {
        BOOL include=index==0 ? [row[@"supported"] boolValue] && ![row[@"owned"] boolValue] :
            index==3 ? (row[@"journal"]!=nil || row[@"cleanupJournal"]!=nil) && ![row[@"owned"] boolValue] : row[@"journal"]!=nil;
        if(include) [targets addObject:row];
    }
    return targets;
}
-(void)actionChanged:(id)sender{
    (void)sender;
    NSInteger index=self.action.indexOfSelectedItem;
    NSUInteger count=[self targets].count+([self buzzAction]?1:0);
    self.execute.title=index==1?@"Repair":index==2?@"Uninstall":index==3?@"Recover":@"Install OpenCC";
    self.execute.enabled=self.layout!=nil && !self.busy && count>0;
    if(self.busy) return;
    self.startConnection.enabled=[self.buzzStatus[@"status"] isEqual:@"installed"];
    if(!self.layout) self.status.stringValue=@"Installation resources are incomplete. Obtain the complete installer again.";
    else if(index==0) {
        if(count) self.status.stringValue=[NSString stringWithFormat:@"Ready to add OpenCC to %lu compatible locations. Close those apps first.",(unsigned long)count];
        else {
            BOOL installed=NO;
            for(NSDictionary *row in self.applications) {
                if([row[@"supported"] boolValue] && [row[@"owned"] boolValue]) {installed=YES;break;}
            }
            self.status.stringValue=installed?@"OpenCC is already installed in the supported applications above. Open one of those applications and choose OpenCC.":
                @"Install a supported app separately, then click Rescan.";
        }
    }
    else self.status.stringValue=count?[NSString stringWithFormat:@"%@ affects the %lu OpenCC locations with existing installation records. Models and documents are retained.",self.execute.title,(unsigned long)count]:
        @"No existing OpenCC installation record matches this action.";
}
-(void)setWorking:(BOOL)working {
    self.busy=working;self.action.enabled=!working;self.rescan.enabled=!working;self.back.enabled=!working;
    if(working)self.startConnection.enabled=NO;
    [self actionChanged:nil];
}
-(NSString *)elapsedWork {
    NSUInteger seconds=(NSUInteger)MAX(0,NSProcessInfo.processInfo.systemUptime-self.workStart);
    return [NSString stringWithFormat:@"%lu:%02lu",(unsigned long)(seconds/60),(unsigned long)(seconds%60)];
}
-(void)showWork {
    if(self.busy && self.workPhase) self.status.stringValue=[NSString stringWithFormat:@"%@   %@",self.workPhase,[self elapsedWork]];
}
-(void)beginWork:(NSString *)phase {
    self.workStart=NSProcessInfo.processInfo.systemUptime;
    self.workPhase=phase;
    [self setWorking:YES];
    [self showWork];
    __weak OCInstaller *installer=self;
    NSTimer *timer=[NSTimer timerWithTimeInterval:0.25 repeats:YES block:^(__unused NSTimer *pulse) {
        [installer showWork];
    }];
    self.workTimer=timer;
    [NSRunLoop.mainRunLoop addTimer:timer forMode:NSRunLoopCommonModes];
}
-(void)endWork {
    NSString *elapsed=[self elapsedWork];
    [self.workTimer invalidate];
    self.workTimer=nil;
    self.workPhase=nil;
    [self setWorking:NO];
    self.status.stringValue=[NSString stringWithFormat:@"%@   Last operation %@",self.status.stringValue,elapsed];
}
-(void)showApplications {
    NSMutableArray<NSString *> *lines=[NSMutableArray array];
    NSString *waiting=self.layout?@"Checking this Mac…":@"Could not check this Mac.";
    for(NSString *name in @[@"AutoSubs",@"Subtitle Edit"]){
        NSDictionary *selected=nil;
        NSUInteger found=0;
        for(NSDictionary *row in self.applications){
            if(![row[@"host"] isEqual:name]) continue;
            found++;
            if(!selected || (![selected[@"supported"] boolValue] && [row[@"supported"] boolValue]))
                selected=row;
        }
        NSString *suffix=found>1?[NSString stringWithFormat:@" (%lu copies found)",(unsigned long)found]:@"";
        [lines addObject:selected?[NSString stringWithFormat:@"%@ %@ — %@%@",name,selected[@"version"],selected[@"displayStatus"],suffix]:
            [NSString stringWithFormat:@"%@ — %@",name,self.applications?@"Not detected on this Mac.":waiting]];
    }
    NSDictionary *buzz=self.buzzStatus[@"data"];
    NSString *buzzLine;
    if(!self.buzzStatus) buzzLine=[@"Buzz 1.4.2–1.4.5 — " stringByAppendingString:waiting];
    else if(![self.buzzStatus[@"ok"] boolValue])
        buzzLine=@"Buzz 1.4.2–1.4.5 — Could not check this Mac. Click Rescan.";
    else if([buzz[@"candidate"] isKindOfClass:NSDictionary.class])
        buzzLine=[NSString stringWithFormat:@"Buzz %@ — %@",buzz[@"candidate"][@"version"],
            [self.buzzStatus[@"status"] isEqual:@"installed"]?@"OpenCC connection installed.":@"Ready to connect."];
    else if([buzz[@"unsupportedVersion"] isKindOfClass:NSString.class])
        buzzLine=[NSString stringWithFormat:@"Buzz %@ — Found. OpenCC supports Buzz 1.4.2–1.4.5.",buzz[@"unsupportedVersion"]];
    else
        buzzLine=@"Buzz 1.4.2–1.4.5 — Not detected on this Mac.";
    [lines addObject:buzzLine];
    self.installedList.string=[lines componentsJoinedByString:@"\n"];
}
-(void)rescan:(id)sender{
    (void)sender;
    if(self.busy || !self.layout){[self actionChanged:nil];return;}
    [self beginWork:@"Checking installed applications…"];
    NSDictionary *layout=self.layout;
    dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED,0),^{
        NSSet *mounts=OCDiskImageMounts();NSArray *apps=OCApplications(layout,mounts);
        NSDictionary *buzz=OCBuzzProbe(layout);
        dispatch_async(dispatch_get_main_queue(),^{self.applications=apps;self.buzzStatus=buzz;[self showApplications];[self endWork];});
    });
}
-(void)execute:(id)sender{
    (void)sender;if(self.busy || !self.layout)return;
    NSArray *targets=[self targets];NSInteger index=self.action.indexOfSelectedItem;
    NSString *buzzAction=[self buzzAction];
    NSDictionary *buzzCandidate=[self.buzzStatus[@"data"][@"candidate"] isKindOfClass:NSDictionary.class]?self.buzzStatus[@"data"][@"candidate"]:nil;
    if((!targets.count && !buzzAction) || index<0 || index>3) return;
    [self beginWork:@"Checking application files…"];self.resultsList.string=@"";
    NSArray *actions=@[@"install",@"repair",@"restore",@"recover"];NSString *action=actions[(NSUInteger)index];
    NSDictionary *layout=self.layout;
    dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED,0),^{
        NSMutableArray *results=[NSMutableArray array];
        NSSet *mounts=OCDiskImageMounts();
        NSUInteger completed=0;
        NSArray *phases=@[@"Installing",@"Repairing",@"Restoring",@"Recovering"];
        for(NSDictionary *row in targets) {
            NSUInteger current=completed+1;
            dispatch_async(dispatch_get_main_queue(), ^{
                self.workPhase=[NSString stringWithFormat:@"%@ %@ (%lu of %lu)…",phases[(NSUInteger)index],row[@"name"],
                    (unsigned long)current,(unsigned long)targets.count];
                [self showWork];
            });
            NSDictionary *fresh=OCAppRow(row[@"path"],mounts);
            NSArray *held=fresh?OCBusySessions(fresh):@[];
            NSString *message=nil;
            if(!fresh || ![fresh[@"identity"] isEqual:row[@"identity"]] || ![fresh[@"binaryIdentity"] isEqual:row[@"binaryIdentity"]] ||
               ![fresh[@"version"] isEqual:row[@"version"]]) message=@"Skipped because the application changed. Click Rescan.";
            else if(held.count) message=@"Skipped because the application or its OpenCC session is in use. Save your work, close it normally, and retry.";
            else {
                NSDictionary *result=OCRun(layout,OCRequest(layout,row,action));
                NSString *why=[result[@"error"] isKindOfClass:NSString.class]?result[@"error"]:nil;
                NSString *code=result[@"status"];
                if(![result[@"ok"] boolValue]) message=why?:@"Operation incomplete. Recovery records were preserved.";
                else if([code isEqual:@"already-installed"]) message=@"OpenCC already installed.";
                else if([code isEqual:@"not-installed"]) message=@"No OpenCC installation found.";
                else message=[NSString stringWithFormat:@"Completed (%@).",code?:action];
            }
            completed++;
            [results addObject:[NSString stringWithFormat:@"%@ %@ — %@\n%@",row[@"name"],row[@"version"],message,row[@"path"]]];
        }
        if(buzzAction){
            dispatch_async(dispatch_get_main_queue(), ^{self.workPhase=@"Updating the OpenCC connection…";[self showWork];});
            NSMutableDictionary *request=[@{@"schema":@"OpenCC.MacInstallerRequest/1",@"protocolVersion":@1,
                @"kind":@"BuzzConnection",@"action":buzzAction} mutableCopy];
            if([buzzAction isEqual:@"install"] && buzzCandidate){
                request[@"selectedApp"]=buzzCandidate[@"path"];request[@"identity"]=buzzCandidate[@"identity"];request[@"version"]=buzzCandidate[@"version"];
            }
            NSDictionary *reply=OCRun(layout,request);
            [results addObject:[NSString stringWithFormat:@"Buzz — %@",[reply[@"ok"] boolValue] ?
                (reply[@"status"]?:@"Completed") : (reply[@"error"]?:@"OpenCC connection failed.")]];
        }
        NSArray *apps=OCApplications(layout,mounts);
        NSDictionary *buzz=OCBuzzProbe(layout);
        dispatch_async(dispatch_get_main_queue(),^{
            self.resultsList.string=[results componentsJoinedByString:@"\n\n"];
            self.applications=apps;self.buzzStatus=buzz;[self showApplications];[self endWork];
        });
    });
}
@end


int main(int argc,const char *argv[]){@autoreleasepool{
    if(argc==2&&strcmp(argv[1],"--self-check")==0){NSDictionary *layout=OCLayout(NULL);NSDictionary *result=@{@"schema":@"OpenCC.MacInstallerSelfCheck/1",@"layoutResolved":@(layout!=nil),@"hostAppRuns":@0,@"modelRuns":@0};NSData *body=[NSJSONSerialization dataWithJSONObject:result options:0 error:NULL];fwrite(body.bytes,1,body.length,stdout);fputc('\n',stdout);return layout?0:1;}
    NSApplication *app=NSApplication.sharedApplication;[app setActivationPolicy:NSApplicationActivationPolicyRegular];OCInstaller *delegate=[OCInstaller new];app.delegate=delegate;[app run];return 0;
}}
