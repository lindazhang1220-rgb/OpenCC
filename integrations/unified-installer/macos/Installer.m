#import <Cocoa/Cocoa.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>
#import <errno.h>
#import <stdio.h>
#import <stdlib.h>
#import <string.h>
#import <sys/stat.h>
#import <sys/xattr.h>
#import <unistd.h>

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
    for(NSString *key in @[@"fileHostAdapter",@"vlcAdapter",@"nativeFileHosts",@"stemReceiversRoot"]){
        if(!layout[key])continue;
        NSString *entry=OCInside(contents,layout[key]);
        if(!entry||![NSFileManager.defaultManager fileExistsAtPath:entry])return nil;
        resolved[key]=entry;
    }
    return resolved;
}

static NSData *OCReceiverTask(NSString *program,NSArray<NSString *> *arguments,int *status) {
    NSTask *task=[NSTask new];
    task.executableURL=[NSURL fileURLWithPath:program];
    task.arguments=arguments;
    NSPipe *pipe=[NSPipe pipe];
    task.standardOutput=pipe;
    task.standardError=NSFileHandle.fileHandleWithNullDevice;
    if(![task launchAndReturnError:NULL]){*status=1;return nil;}
    NSData *body=[pipe.fileHandleForReading readDataToEndOfFile];
    [task waitUntilExit];
    *status=task.terminationStatus;
    return body;
}

static BOOL OCReceiverFileMatches(NSString *path,NSString *pin) {
    if(![NSFileManager.defaultManager fileExistsAtPath:path])return NO;
    int status;
    NSData *result=OCReceiverTask(@"/usr/bin/shasum",@[@"-a",@"256",path],&status);
    if(status!=0 || !result)return NO;
    NSString *line=[[NSString alloc] initWithData:result encoding:NSUTF8StringEncoding];
    return [line hasPrefix:[pin stringByAppendingString:@" "]];
}

static NSArray<NSDictionary *> *OCStemReceivers(NSDictionary *layout) {
    NSString *support=layout[@"stemReceiversRoot"];
    if(!support)return @[];
    NSMutableArray *rows=[NSMutableArray array];
    NSString *audacity=@"/Applications/Audacity.app/Contents/MacOS/Audacity";
    NSString *module=@"/Library/Application Support/audacity/modules/mod-opencc-stems.so";
    NSString *pkg=[support stringByAppendingPathComponent:@"OpenCC Audacity Receiver.pkg"];
    NSString *audacityVersion=nil;
    if(OCReceiverFileMatches(audacity,@"69e5b8bb6b9c4e0d1bf2ae67d024627eba726fb2b841b24b1b4bc6e2406169c4")){
        audacityVersion=@"3.7.9";
    }else if(OCReceiverFileMatches(audacity,@"1a36678fddc87243b96670291c9482796643595f32a5ce9a794a0123834c4df2")){
        audacityVersion=@"3.7.7";
    }
    if(audacityVersion && [NSFileManager.defaultManager fileExistsAtPath:pkg]){
        BOOL connected=OCReceiverFileMatches(module,@"6e33729c270c3c229f5564f671af2b1dc8dd694382151cc7dbe4c743fdb0e1c2");
        if(connected || OCReceiverFileMatches(module,@"00bef859c37278a3943935aaaa11d474075d257a8e1bc5ec8f597074151eca97") || OCReceiverFileMatches(module,@"07aa7fd14c85390e07bc430fbca360fdefaf4ffc4ef6dccc11e073e0b4a9af9a") || ![NSFileManager.defaultManager fileExistsAtPath:module]){
            BOOL running=[NSRunningApplication runningApplicationsWithBundleIdentifier:@"org.audacityteam.audacity"].count>0;
            [rows addObject:@{@"id":@"Audacity",@"name":@"Audacity",@"version":audacityVersion,
                @"status":connected?@"connected":@"ready",@"running":@(running),@"package":pkg}];
        }
    }

    NSString *runtime=[NSHomeDirectory() stringByAppendingPathComponent:@"Library/Application Support/StemDeck/runtime"];
    NSString *python=[runtime stringByAppendingPathComponent:@"python/bin/python"];
    NSString *backend=[runtime stringByAppendingPathComponent:@"backend"];
    NSString *script=[support stringByAppendingPathComponent:@"stemdeck/install-receiver.py"];
    NSData *identity=[NSData dataWithContentsOfFile:[support stringByAppendingPathComponent:@"stemdeck/macos-release.json"]];
    NSDictionary *release=identity?[NSJSONSerialization JSONObjectWithData:identity options:0 error:NULL]:nil;
    NSString *manifest=[runtime stringByAppendingPathComponent:@"runtime-manifest.json"];
    NSData *installedIdentity=[NSData dataWithContentsOfFile:manifest];
    NSDictionary *installed=installedIdentity?[NSJSONSerialization JSONObjectWithData:installedIdentity options:0 error:NULL]:nil;
    if(![release isKindOfClass:NSDictionary.class] || ![installed isKindOfClass:NSDictionary.class] ||
       ![installed[@"arch"] isEqual:@"arm64"]) return rows;
    NSString *version=installed[@"version"];
    BOOL current=[version isEqual:@"0.22.4"];
    if(current){
        NSArray *extra=release[@"additional"];
        if(![extra isKindOfClass:NSArray.class] || extra.count!=1 ||
           ![extra.firstObject isKindOfClass:NSDictionary.class]) return rows;
        release=extra.firstObject;
        if(![release[@"runtimeManifestSha256"] isKindOfClass:NSString.class] ||
           !OCReceiverFileMatches(manifest,release[@"runtimeManifestSha256"])) return rows;
    } else if(![version isEqual:@"0.21.0"]) return rows;
    NSString *host=nil;
    if([version isEqual:release[@"version"]] && [release[@"launcherSha256"] isKindOfClass:NSString.class] &&
       [release[@"runtimeArchiveSha256"] isKindOfClass:NSString.class]){
        for(NSString *path in @[[NSHomeDirectory() stringByAppendingPathComponent:@"Applications/StemDeck.app"],@"/Applications/StemDeck.app"]){
            NSBundle *bundle=[NSBundle bundleWithPath:path];
            // 0.22.4 keeps the archive digest in the application bundle,
            // while the unpacked runtime carries a version/architecture record.
            NSDictionary *archive=installed;
            if(current){
                NSData *data=[NSData dataWithContentsOfFile:[bundle pathForResource:@"runtime-manifest" ofType:@"json"] ?: @""];
                archive=data?[NSJSONSerialization JSONObjectWithData:data options:0 error:NULL]:nil;
                if(![archive isKindOfClass:NSDictionary.class] || ![archive[@"arch"] isEqual:@"arm64"] ||
                   ![archive[@"version"] isEqual:version]) continue;
            }
            if(![archive[@"runtimeSha256"] isEqual:release[@"runtimeArchiveSha256"]]) continue;
            if([bundle.bundleIdentifier isEqual:@"app.stemdeck.desktop"] &&
               [bundle.infoDictionary[@"CFBundleShortVersionString"] isEqual:version] &&
               OCReceiverFileMatches(bundle.executablePath,release[@"launcherSha256"])){
                host=bundle.executablePath;
                break;
            }
        }
    }
    if(host && [NSFileManager.defaultManager fileExistsAtPath:script] &&
       [release[@"pythonSha256"] isKindOfClass:NSString.class] && OCReceiverFileMatches(python,release[@"pythonSha256"])){
        int status;
        NSData *body=OCReceiverTask(python,@[@"-I",@"-B",script,@"status",backend],&status);
        NSDictionary *report=body&&status==0?[NSJSONSerialization JSONObjectWithData:body options:0 error:NULL]:nil;
        if([report isKindOfClass:NSDictionary.class] && [report[@"host"] isEqual:@"StemDeck"] &&
           [report[@"profile"] isEqual:[@"github-v" stringByAppendingString:version]] &&
           [@[@"ready",@"connected"] containsObject:report[@"status"] ?: @""]){
            BOOL running=[NSRunningApplication runningApplicationsWithBundleIdentifier:@"app.stemdeck.desktop"].count>0;
            [rows addObject:@{@"id":@"StemDeck",@"name":@"StemDeck",@"version":version,
                @"status":report[@"status"],@"running":@(running),@"python":python,@"backend":backend,@"script":script}];
        }
    }
    return rows;
}

static int OCConnectStemReceiver(NSDictionary *layout,NSString *identity) {
    for(NSDictionary *row in OCStemReceivers(layout)){
        if(![row[@"id"] isEqual:identity])continue;
        if([row[@"status"] isEqual:@"connected"])return 0;
        if([row[@"running"] boolValue])return 73;
        int status;
        if([identity isEqual:@"Audacity"]){
            OCReceiverTask(@"/usr/bin/open",@[@"-W",@"-a",@"Installer",row[@"package"]],&status);
        }else{
            OCReceiverTask(row[@"python"],@[@"-I",@"-B",row[@"script"],@"install",row[@"backend"]],&status);
        }
        if(status!=0)return status;
        for(NSDictionary *installed in OCStemReceivers(layout)){
            if([installed[@"id"] isEqual:identity] && [installed[@"status"] isEqual:@"connected"])return 0;
        }
        return 1;
    }
    return 1;
}
static NSString *OCDesktopPath(void) {
    return [NSHomeDirectory() stringByAppendingPathComponent:@"Applications/OpenCC.app"];
}
static NSString *OCDesktopExecutable(NSString *bundle) {
    NSString *path=OCInside([bundle stringByAppendingPathComponent:@"Contents"],@"Helpers/OpenCC.app/Contents/MacOS/OpenCC");
    return path && [NSFileManager.defaultManager isExecutableFileAtPath:path] ? path : nil;
}
static BOOL OCOwnedDesktop(void) {
    NSString *path=OCDesktopPath();
    NSDictionary *attributes=[NSFileManager.defaultManager attributesOfItemAtPath:path error:NULL];
    NSBundle *desktop=[NSBundle bundleWithPath:path];
    return [attributes[NSFileType] isEqual:NSFileTypeDirectory] && desktop.bundleIdentifier &&
        [desktop.bundleIdentifier isEqual:NSBundle.mainBundle.bundleIdentifier] && OCDesktopExecutable(path)!=nil;
}
static NSString *OCDesktopShortcutPath(void) {
    NSURL *desktop=[NSFileManager.defaultManager URLsForDirectory:NSDesktopDirectory inDomains:NSUserDomainMask].firstObject;
    return [desktop URLByAppendingPathComponent:@"OpenCC.app"].path;
}
static BOOL OCNeedsDesktopShortcut(void) {
    NSString *shortcut=OCDesktopShortcutPath();
    struct stat existing;
    return shortcut && lstat(shortcut.fileSystemRepresentation,&existing)!=0 && errno==ENOENT;
}
static BOOL OCNeedsDesktopInstall(void) {
    if (!OCDesktopExecutable(NSBundle.mainBundle.bundlePath)) return NO;
    if (!OCOwnedDesktop()) return YES;
    NSString *relative=@"Contents/MacOS/OpenCCPluginInstaller";
    NSString *installed=[OCDesktopPath() stringByAppendingPathComponent:relative];
    NSFileManager *files=NSFileManager.defaultManager;
    NSString *seal=@"Contents/_CodeSignature/CodeResources";
    return ![files contentsEqualAtPath:[NSBundle.mainBundle.bundlePath stringByAppendingPathComponent:seal]
                              andPath:[OCDesktopPath() stringByAppendingPathComponent:seal]] ||
        ![files contentsEqualAtPath:NSBundle.mainBundle.executablePath andPath:installed] ||
        ![files contentsEqualAtPath:OCDesktopExecutable(NSBundle.mainBundle.bundlePath)
                            andPath:OCDesktopExecutable(OCDesktopPath())];
}
static BOOL OCInstallDesktop(NSError **error) {
    NSString *path=OCDesktopPath();
    NSFileManager *files=NSFileManager.defaultManager;
    BOOL replacing=OCOwnedDesktop();
    if (replacing && !OCNeedsDesktopInstall()) return YES;
    if (!replacing && [files attributesOfItemAtPath:path error:NULL]) {
        if(error) *error=[NSError errorWithDomain:NSCocoaErrorDomain code:NSFileWriteFileExistsError
             userInfo:@{NSLocalizedDescriptionKey:@"An existing OpenCC.app was preserved. Move it to another location, then retry."}];
        return NO;
    }
    NSString *directory=path.stringByDeletingLastPathComponent;
    if(![files createDirectoryAtPath:directory withIntermediateDirectories:YES attributes:nil error:error])return NO;
    NSString *staging=[directory stringByAppendingPathComponent:
        [NSString stringWithFormat:@".OpenCC-%@.app",NSUUID.UUID.UUIDString]];
    if(![files copyItemAtPath:NSBundle.mainBundle.bundlePath toPath:staging error:error])return NO;
    BOOL installed=replacing
        ? [files replaceItemAtURL:[NSURL fileURLWithPath:path] withItemAtURL:[NSURL fileURLWithPath:staging]
            backupItemName:nil options:NSFileManagerItemReplacementUsingNewMetadataOnly
            resultingItemURL:NULL error:error]
        : [files moveItemAtPath:staging toPath:path error:error];
    if (installed) return YES;
    [files removeItemAtPath:staging error:NULL];
    return NO;
}
static NSDictionary *OCRun(NSDictionary *layout,NSDictionary *request){
    NSString *selected=request[@"selectedApp"];
    NSDictionary *info=selected?[NSDictionary dictionaryWithContentsOfFile:[selected stringByAppendingPathComponent:@"Contents/Info.plist"]]:nil;
    NSString *executable=info[@"CFBundleExecutable"];
    NSTask *task=[NSTask new];
    NSString *nodeScript=nil;
    if([request[@"kind"] isEqual:@"BuzzConnection"]){nodeScript=layout[@"buzzConnection"];}
    else if([request[@"kind"] isEqual:@"FileHostAdapter"] && layout[@"fileHostAdapter"]){nodeScript=layout[@"fileHostAdapter"];}
    else if([request[@"kind"] isEqual:@"VLCAdapter"] && layout[@"vlcAdapter"]){nodeScript=layout[@"vlcAdapter"];}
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
    NSString *bundleID=info[@"CFBundleIdentifier"];
    NSString *pendingHost=nil;
    if([bundleID isEqual:@"com.aegisub.aegisub"] && [exe caseInsensitiveCompare:@"aegisub"]==NSOrderedSame) pendingHost=@"Aegisub";
    else if([bundleID isEqual:@"com.colliderli.iina"] && [exe isEqual:@"IINA"]) pendingHost=@"IINA";
    else if([bundleID isEqual:@"org.videolan.vlc"] && [exe isEqual:@"VLC"]) pendingHost=@"VLC";
    if(!se && !asr && !pendingHost) return nil;
    if(![version isKindOfClass:NSString.class] || version.length>80 ||
       [version rangeOfCharacterFromSet:NSCharacterSet.controlCharacterSet].location!=NSNotFound) version=@"Unknown version";
    NSString *binary=[selected stringByAppendingPathComponent:[@"Contents/MacOS" stringByAppendingPathComponent:exe]];
    NSString *binaryIdentity=OCFileIdentity(binary,NO);
    if(!binaryIdentity) return nil;
    NSDictionary *nativeVersions=@{@"Aegisub":@"3.5.1",@"IINA":@"1.5.2",@"VLC":@"3.0.24"};
    if(pendingHost && [nativeVersions[pendingHost] isEqual:version]){
        NSString *app=[pendingHost stringByAppendingPathExtension:@"app"];
        NSString *global=[@"/Applications" stringByAppendingPathComponent:app];
        NSString *personal=[[NSHomeDirectory() stringByAppendingPathComponent:@"Applications"] stringByAppendingPathComponent:app];
        if([selected isEqual:global] || [selected isEqual:personal])
            return @{@"path":selected,@"name":pendingHost,@"host":pendingHost,@"version":version,
                     @"identity":identity,@"binaryIdentity":binaryIdentity,@"fileAdapter":pendingHost,
                     @"bundleID":bundleID,@"nativeCandidate":@YES,@"declaredCompatible":@YES};
    }
    if(![NSFileManager.defaultManager isExecutableFileAtPath:binary]) return nil;
    if([pendingHost isEqual:@"Aegisub"] && [version isEqual:@"3.5.1"]){
        NSData *native=[NSData dataWithContentsOfFile:binary options:NSDataReadingMappedIfSafe error:NULL];
        NSData *receiver=[@"Library/Application Support/OpenCC/DesktopDelivery/Aegisub" dataUsingEncoding:NSUTF8StringEncoding];
        if(native.length && [native rangeOfData:receiver options:0 range:NSMakeRange(0,native.length)].location!=NSNotFound)
            return @{@"path":selected,@"name":pendingHost,@"host":pendingHost,@"version":version,
                     @"identity":identity,@"binaryIdentity":binaryIdentity,@"fileAdapter":pendingHost,@"bundleID":bundleID,@"declaredCompatible":@YES};
    }
    if([pendingHost isEqual:@"IINA"] && [version isEqual:@"1.5.2"]){
        NSData *native=[NSData dataWithContentsOfFile:binary options:NSDataReadingMappedIfSafe error:NULL];
        NSData *menu=[@"org.openstems.opencc.iina" dataUsingEncoding:NSUTF8StringEncoding];
        if(native.length && [native rangeOfData:menu options:0 range:NSMakeRange(0,native.length)].location!=NSNotFound)
            return @{@"path":selected,@"name":pendingHost,@"host":pendingHost,@"version":version,
                     @"identity":identity,@"binaryIdentity":binaryIdentity,@"fileAdapter":pendingHost,@"bundleID":bundleID,@"declaredCompatible":@YES};
    }
    if([pendingHost isEqual:@"VLC"] && [version isEqual:@"3.0.24"]){
        NSString *plugin=OCInside(selected,@"Contents/MacOS/plugins/liblua_plugin.dylib");
        NSString *interface=OCInside(selected,@"Contents/MacOS/plugins/libmacosx_plugin.dylib");
        NSData *lua=plugin?[NSData dataWithContentsOfFile:plugin options:NSDataReadingMappedIfSafe error:NULL]:nil;
        NSData *native=interface?[NSData dataWithContentsOfFile:interface options:NSDataReadingMappedIfSafe error:NULL]:nil;
        NSData *delivery=[@"opencc-delivery" dataUsingEncoding:NSUTF8StringEncoding];
        NSData *menu=[@"OpenCC subtitles" dataUsingEncoding:NSUTF8StringEncoding];
        if(lua.length && native.length &&
           [lua rangeOfData:delivery options:0 range:NSMakeRange(0,lua.length)].location!=NSNotFound &&
           [native rangeOfData:menu options:0 range:NSMakeRange(0,native.length)].location!=NSNotFound)
            return @{@"path":selected,@"name":pendingHost,@"host":pendingHost,@"version":version,
                     @"identity":identity,@"binaryIdentity":binaryIdentity,@"fileAdapter":pendingHost,@"bundleID":bundleID,@"declaredCompatible":@YES};
    }
    if(pendingHost) return @{@"path":selected,@"name":pendingHost,@"host":pendingHost,@"version":version,
        @"identity":identity,@"binaryIdentity":binaryIdentity,@"integrationPending":@YES,@"declaredCompatible":@NO};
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
    if(row[@"fileAdapter"] && layout[@"fileHostAdapter"]){
        request[@"kind"]=@"FileHostAdapter";
        request[@"host"]=row[@"fileAdapter"];
        if(row[@"nativeCandidate"] && layout[@"nativeFileHosts"]) request[@"nativeHost"]=@YES;
    }else if([row[@"fileAdapter"] isEqual:@"VLC"]) request[@"kind"]=@"VLCAdapter";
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

static BOOL OCHostPayloadNeedsUpdate(NSDictionary *row) {
    NSString *uiPath=nil;
    if([row[@"host"] isEqual:@"AutoSubs"]) uiPath=@"Contents/Resources/OpenCC/OpenCC";
    if([row[@"host"] isEqual:@"Subtitle Edit"]) uiPath=@"Contents/Resources/OpenCC/Plugin/OpenCC";
    if(uiPath) {
        NSString *source=OCInside(NSBundle.mainBundle.resourcePath,@"Shared/OpenCC");
        NSString *installed=OCInside(row[@"path"],uiPath);
        if(source && installed && ![NSFileManager.defaultManager contentsEqualAtPath:source andPath:installed]) return YES;
    }
    if(![row[@"host"] isEqual:@"Subtitle Edit"]) return NO;
    NSString *root=[NSBundle.mainBundle.resourcePath stringByAppendingPathComponent:@"SE"];
    NSData *manifest=[NSData dataWithContentsOfFile:[root stringByAppendingPathComponent:@"HOSTS.json"]];
    NSDictionary *catalog=manifest?[NSJSONSerialization JSONObjectWithData:manifest options:0 error:nil]:nil;
    NSArray *parts=[row[@"version"] componentsSeparatedByString:@"."];
    if(parts.count<2 || ![catalog isKindOfClass:NSDictionary.class]) return NO;
    NSString *version=[NSString stringWithFormat:@"%@.%@",parts[0],parts[1]];
    NSDictionary *host=catalog[@"hosts"][version];
    if(!host) return NO;
    NSString *file=OCInside(root,(host[@"adapter"] ?: catalog[@"adapter"])[@"file"]);
    NSString *installed=OCInside(row[@"path"],@"Contents/Resources/OpenCC/Plugin/OpenCC.SE.Adapter.dll");
    NSData *expected=file?[NSData dataWithContentsOfFile:file]:nil;
    NSData *actual=installed?[NSData dataWithContentsOfFile:installed]:nil;
    return expected.length && ![expected isEqualToData:actual];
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
    for(NSString *identifier in @[@"com.autosubs",@"com.nikse.subtitleedit",@"dk.nikse.subtitleedit",@"org.videolan.vlc",@"com.aegisub.aegisub"]) {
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
        BOOL canProbe=[base[@"declaredCompatible"] boolValue] && (!base[@"nativeCandidate"] || layout[@"nativeFileHosts"]);
        NSDictionary *probe=canProbe ? OCRun(layout,OCRequest(layout,base,@"probe")) : nil;
        if([@[@"cleanup-required",@"recovery-required"] containsObject:probe[@"status"] ?: NSNull.null] &&
           [probe[@"data"][@"journal"] isKindOfClass:NSString.class])
            record=@{@"journal":probe[@"data"][@"journal"]};
        BOOL owned=[probe[@"status"] isEqual:@"installed"];
        BOOL supported=[probe[@"ok"] boolValue] && (!record || owned);
        row[@"supported"]=@(supported);row[@"owned"]=@(owned);
        row[@"updateAdapter"]=@(owned && OCHostPayloadNeedsUpdate(base));
        if(record) row[@"journal"]=record[@"journal"];
        if(base[@"fileAdapter"]) row[@"fileAdapterRegistered"]=@([probe[@"data"][@"registered"] boolValue]);
        if(supported && !owned && [probe[@"data"][@"cleanupJournal"] isKindOfClass:NSString.class])
            row[@"cleanupJournal"]=probe[@"data"][@"cleanupJournal"];
        NSString *state=base[@"fileAdapter"] && [probe[@"status"] isEqual:@"conflict"]?@"OpenCC installation needs attention.":
            [base[@"builtIn"] boolValue]?@"OpenCC built in":owned?@"OpenCC installed":
            supported?(OCPreview(base)?@"Host installed. Ready to add OpenCC (compatibility preview).":@"Host installed. Ready to add OpenCC."):
            record?@"OpenCC installation needs attention.":[base[@"integrationPending"] boolValue]?@"Host installed.":[base[@"declaredCompatible"] boolValue]?
            @"Found, but OpenCC could not check this installation.":@"Found, but this version is unsupported.";
        row[@"displayStatus"]=state;
        [rows addObject:row];
    }
    [rows sortUsingDescriptors:@[[NSSortDescriptor sortDescriptorWithKey:@"name" ascending:YES],
        [NSSortDescriptor sortDescriptorWithKey:@"version" ascending:YES selector:@selector(localizedStandardCompare:)],
        [NSSortDescriptor sortDescriptorWithKey:@"path" ascending:YES]]];
    return rows;
}

static NSArray<NSDictionary *> *OCProductApplications(NSArray<NSDictionary *> *applications) {
    NSMutableDictionary<NSString *,NSDictionary *> *byHost=[NSMutableDictionary dictionary];
    for(NSDictionary *row in applications) {
        if(![row[@"supported"] boolValue] && ![row[@"owned"] boolValue] && ![row[@"builtIn"] boolValue]) continue;
        NSString *name=row[@"host"];
        if(!name) continue;
        NSDictionary *selected=byHost[name];
        BOOL installed=[row[@"owned"] boolValue] || [row[@"builtIn"] boolValue];
        BOOL selectedInstalled=[selected[@"owned"] boolValue] || [selected[@"builtIn"] boolValue];
        if(!selected || (installed && !selectedInstalled)) byHost[name]=row;
    }
    NSMutableArray *result=[NSMutableArray array];
    for(NSString *name in @[@"Aegisub",@"AutoSubs",@"IINA",@"Subtitle Edit",@"VLC"])
        if(byHost[name]) [result addObject:byHost[name]];
    return result;
}

static NSArray *OCBusySessions(NSDictionary *row){
    NSString *selected=[row[@"path"] stringByResolvingSymlinksInPath],*prefix=[selected stringByAppendingString:@"/"];
    NSMutableOrderedSet *held=[NSMutableOrderedSet orderedSet];
    for(NSRunningApplication *app in NSWorkspace.sharedWorkspace.runningApplications){
        if(app.processIdentifier==NSProcessInfo.processInfo.processIdentifier)continue;
        NSString *bundle=app.bundleURL.path.stringByResolvingSymlinksInPath,*binary=app.executableURL.path.stringByResolvingSymlinksInPath;
        BOOL sharesSettings=row[@"fileAdapter"] && [app.bundleIdentifier isEqual:row[@"bundleID"]];
        if([bundle isEqual:selected]||[binary hasPrefix:prefix]||sharesSettings)[held addObject:[NSString stringWithFormat:@"%@ (PID %d)",app.localizedName?:row[@"name"],app.processIdentifier]];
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
static NSDictionary *OCSetupWords;
static NSString *OCWord(NSString *key) { return OCSetupWords[key]; }

@interface OCInstaller:NSObject<NSApplicationDelegate,NSWindowDelegate>
@property(nonatomic,strong) NSAlert *languagePanel;
@property(nonatomic,strong) NSWindow *window;
@property(nonatomic,strong) NSArray<NSDictionary *> *applications;
@property(nonatomic,strong) NSArray<NSDictionary *> *stemHosts;
@property(nonatomic,strong) NSTextField *welcomeBusy;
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
-(void)languageChanged:(NSPopUpButton *)sender {
    OCSetupWords = sender.selectedItem.representedObject;
    self.languagePanel.messageText = OCWord(@"language");
    self.languagePanel.buttons[0].title = OCWord(@"next");
    self.languagePanel.buttons[1].title = OCWord(@"cancel");
    sender.accessibilityLabel = OCWord(@"language");
}
-(BOOL)chooseSetupLanguage {
    NSURL *url = [NSBundle.mainBundle URLForResource:@"setup-locales" withExtension:@"json"];
    NSData *data = url ? [NSData dataWithContentsOfURL:url] : nil;
    NSArray *languages = data ? [NSJSONSerialization JSONObjectWithData:data options:0 error:nil] : nil;
    if (![languages isKindOfClass:NSArray.class] || !languages.count) {
        NSAlert *alert=[NSAlert new];
        alert.messageText=@"OpenCC Setup";
        alert.informativeText=@"The installer language resources are missing. Download the installer again.";
        [alert runModal]; return NO;
    }
    NSArray *codes = [languages valueForKey:@"locale"];
    NSString *preferred = [NSBundle preferredLocalizationsFromArray:codes forPreferences:NSLocale.preferredLanguages].firstObject;
    self.languagePanel = [NSAlert new];
    self.languagePanel.window.title = @"OpenCC";
    [self.languagePanel addButtonWithTitle:@"Next"];
    [self.languagePanel addButtonWithTitle:@"Cancel"];
    NSPopUpButton *picker=[[NSPopUpButton alloc] initWithFrame:NSMakeRect(0,0,260,28) pullsDown:NO];
    for (NSDictionary *entry in languages) {
        [picker addItemWithTitle:entry[@"name"]];
        picker.lastItem.representedObject=entry;
    }
    NSUInteger index=[codes indexOfObject:preferred ?: @"en"];
    [picker selectItemAtIndex:index==NSNotFound?0:(NSInteger)index];
    picker.target=self; picker.action=@selector(languageChanged:);
    self.languagePanel.accessoryView=picker;
    [self languageChanged:picker];
    [NSRunningApplication.currentApplication activateWithOptions:0];
    NSModalResponse answer=[self.languagePanel runModal];
    self.languagePanel=nil;
    return answer==NSAlertFirstButtonReturn;
}
-(void)applicationDidFinishLaunching:(NSNotification *)notification{
    (void)notification;
    if (![self chooseSetupLanguage]) { [NSApp terminate:nil]; return; }
    self.layout=OCLayout(NULL);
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
    NSTextField *welcome=[NSTextField labelWithString:[NSString stringWithFormat:@"OpenCC · %@",OCWord(@"install")]];
    welcome.font=[NSFont boldSystemFontOfSize:24];
    welcome.frame=NSMakeRect(176,412,470,34);[self.welcomePage addSubview:welcome];
    NSTextField *instructions=[NSTextField wrappingLabelWithString:
        OCWord(@"busy")];
    instructions.frame=NSMakeRect(176,290,464,109);[self.welcomePage addSubview:instructions];
    self.welcomeBusy=[NSTextField wrappingLabelWithString:@""];
    self.welcomeBusy.frame=NSMakeRect(176,210,464,76);[self.welcomePage addSubview:self.welcomeBusy];
    self.next=[NSButton buttonWithTitle:OCWord(@"next") target:self action:@selector(nextPage:)];
    self.next.frame=NSMakeRect(530,19,126,32);self.next.keyEquivalent=@"\r";
    [self.welcomePage addSubview:self.next];
    NSButton *cancel=[NSButton buttonWithTitle:OCWord(@"cancel") target:self action:@selector(cancelSetup:)];
    cancel.frame=NSMakeRect(400,19,126,32);[self.welcomePage addSubview:cancel];
    NSView *view=self.applicationsPage;
    NSTextField *title=[NSTextField labelWithString:OCWord(@"hosts")];
    title.font=[NSFont boldSystemFontOfSize:21];title.frame=NSMakeRect(24,474,630,30);[view addSubview:title];
    NSTextField *help=[NSTextField wrappingLabelWithString:
        OCWord(@"busy")];
    help.frame=NSMakeRect(24,421,632,44);[view addSubview:help];
    self.installedList=OCReadOnlyList(view,NSMakeRect(24,260,632,105),OCWord(@"hosts"));
    [self showApplications];
    self.startConnection=[NSButton buttonWithTitle:@"Buzz" target:self action:@selector(startBuzz:)];
    self.startConnection.frame=NSMakeRect(24,19,215,32);self.startConnection.enabled=NO;[view addSubview:self.startConnection];
    self.action=[[NSPopUpButton alloc] initWithFrame:NSMakeRect(24,378,220,28) pullsDown:NO];
    [self.action addItemsWithTitles:@[OCWord(@"install"),OCWord(@"repair"),OCWord(@"uninstall"),OCWord(@"recover")]];
    self.action.target=self;self.action.action=@selector(actionChanged:);[view addSubview:self.action];
    self.rescan=[NSButton buttonWithTitle:OCWord(@"rescan") target:self action:@selector(rescan:)];
    self.rescan.frame=NSMakeRect(548,378,108,30);[view addSubview:self.rescan];
    self.status=[NSTextField wrappingLabelWithString:@""];
    self.status.frame=NSMakeRect(24,159,632,49);[view addSubview:self.status];
    self.resultsList=OCReadOnlyList(view,NSMakeRect(24,62,632,89),OCWord(@"results"));
    self.execute=[NSButton buttonWithTitle:OCWord(@"install") target:self action:@selector(execute:)];
    self.execute.bezelStyle=NSBezelStyleRounded;self.execute.frame=NSMakeRect(518,19,138,32);[view addSubview:self.execute];
    self.back=[NSButton buttonWithTitle:OCWord(@"back") target:self action:@selector(backPage:)];
    self.back.frame=NSMakeRect(390,19,118,32);[view addSubview:self.back];
    self.applicationsPage.hidden=YES;
    [self.window makeKeyAndOrderFront:nil];[NSRunningApplication.currentApplication activateWithOptions:0];
    if(self.layout)[self rescan:nil];
}
-(void)nextPage:(id)sender{
    (void)sender;self.welcomePage.hidden=YES;self.applicationsPage.hidden=NO;
    if(!self.busy)[self rescan:nil];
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
    BOOL nativeInstallAvailable=[self.buzzStatus[@"data"][@"nativeInstallAvailable"] boolValue];
    if(index==0 && (!installed || nativeInstallAvailable) && [candidate isKindOfClass:NSDictionary.class]) return @"install";
    if(index==1 && installed) return @"repair";
    if(index==2 && installed) return @"restore";
    return nil;
}
-(NSArray<NSDictionary *> *)targets {
    NSInteger index=self.action.indexOfSelectedItem;
    if(index<0 || index>3) return @[];
    NSMutableArray *targets=[NSMutableArray array];
    NSMutableSet *includedAdapters=[NSMutableSet set];
    NSArray *applications=index==0?OCProductApplications(self.applications):self.applications;
    for(NSDictionary *row in applications) {
        NSString *adapter=row[@"fileAdapter"];
        if(adapter){
            BOOL wanted=index==0 ? [row[@"supported"] boolValue] && ![row[@"owned"] boolValue] :
                (index==1 || index==2) && [row[@"fileAdapterRegistered"] boolValue];
            if(wanted && ![includedAdapters containsObject:adapter]){[targets addObject:row];[includedAdapters addObject:adapter];}
            continue;
        }
        BOOL include=index==0 ? [row[@"supported"] boolValue] && (![row[@"owned"] boolValue] || [row[@"updateAdapter"] boolValue]) :
            index==3 ? (row[@"journal"]!=nil || row[@"cleanupJournal"]!=nil) && ![row[@"owned"] boolValue] : row[@"journal"]!=nil;
        if(include) [targets addObject:row];
    }
    return targets;
}
-(void)actionChanged:(id)sender{
    (void)sender;
    NSInteger index=self.action.indexOfSelectedItem;
    NSUInteger count=[self targets].count+([self buzzAction]?1:0);
    if(index==0)for(NSDictionary *row in self.stemHosts)if([row[@"status"] isEqual:@"ready"])count++;
    BOOL canInstallDesktop=index==0 && (OCNeedsDesktopInstall() || (OCOwnedDesktop() && OCNeedsDesktopShortcut()));
    self.execute.title=index==1?OCWord(@"repair"):index==2?OCWord(@"uninstall"):index==3?OCWord(@"recover"):OCWord(@"install");
    self.execute.enabled=self.layout!=nil && !self.busy && (count>0 || canInstallDesktop);
    if(self.busy) return;
    NSArray *held=[self programsToClose];
    NSString *notice=held.count ? [NSString stringWithFormat:@"%@\n%@",OCWord(@"busy"),[held componentsJoinedByString:@", "]] : @"";
    self.welcomeBusy.stringValue=notice;
    if(held.count){self.status.stringValue=notice;return;}
    id launcher=self.buzzStatus[@"data"][@"launcher"];
    BOOL nativeBuzz=[self.buzzStatus[@"data"][@"nativeInstalled"] boolValue];
    self.startConnection.title=nativeBuzz?@"Buzz":@"Buzz";
    self.startConnection.enabled=[launcher isKindOfClass:NSString.class] && [launcher isAbsolutePath];
    if(!self.layout) self.status.stringValue=OCWord(@"failure");
    else if(index==0) {
        if(count) self.status.stringValue=[NSString stringWithFormat:@"%@ (%lu). %@",OCWord(@"ready"),(unsigned long)count,OCWord(@"busy")];
        else {
            BOOL installed=NO;
            for(NSDictionary *row in self.applications) {
                if([row[@"supported"] boolValue] && [row[@"owned"] boolValue]) {installed=YES;break;}
            }
            self.status.stringValue=canInstallDesktop?OCWord(@"ready"):
                installed?OCWord(@"installed"):
                OCOwnedDesktop()?OCWord(@"nohosts"):
                OCWord(@"nohosts");
        }
    }
    else self.status.stringValue=count?[NSString stringWithFormat:@"%@ (%lu). %@",self.execute.title,(unsigned long)count,OCWord(@"retained")]:
        OCWord(@"retry");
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
    self.status.stringValue=[NSString stringWithFormat:@"%@   %@",self.status.stringValue,elapsed];
}
-(void)showApplications {
    NSMutableArray<NSString *> *lines=[NSMutableArray array];
    for(NSDictionary *row in OCProductApplications(self.applications)) {
        BOOL installed=([row[@"owned"] boolValue] || [row[@"builtIn"] boolValue]) && ![row[@"updateAdapter"] boolValue];
        [lines addObject:[NSString stringWithFormat:@"%@ %@ — %@",row[@"host"],row[@"version"],installed?OCWord(@"installed"):OCWord(@"ready")]];
    }
    NSDictionary *buzz=self.buzzStatus[@"data"];
    NSDictionary *candidate=buzz[@"candidate"];
    NSString *buzzLine=nil;
    if([self.buzzStatus[@"ok"] boolValue] && [candidate isKindOfClass:NSDictionary.class]) {
        BOOL installed=([buzz[@"nativeInstalled"] boolValue] || [self.buzzStatus[@"status"] isEqual:@"installed"]) && ![buzz[@"nativeNeedsUpdate"] boolValue];
        buzzLine=[NSString stringWithFormat:@"Buzz %@ — %@",candidate[@"version"],installed?OCWord(@"installed"):OCWord(@"ready")];
    }
    if(buzzLine) [lines addObject:buzzLine];
    for(NSDictionary *row in self.stemHosts){
        NSString *status=[row[@"status"] isEqual:@"connected"] ? OCWord(@"installed") : OCWord(@"ready");
        [lines addObject:[NSString stringWithFormat:@"%@ %@ — %@",row[@"name"],row[@"version"],status]];
    }
    self.installedList.string=[lines componentsJoinedByString:@"\n"];
}
-(NSArray<NSString *> *)programsToClose {
    NSMutableOrderedSet<NSString *> *names=[NSMutableOrderedSet orderedSet];
    if(self.action.indexOfSelectedItem==0 && OCNeedsDesktopInstall() &&
       OCBusySessions(@{@"path":OCDesktopPath(),@"name":@"OpenCC"}).count)[names addObject:@"OpenCC"];
    for(NSDictionary *row in [self targets])
        if(OCBusySessions(row).count)[names addObject:row[@"host"] ?: row[@"name"]];
    NSDictionary *buzz=self.buzzStatus[@"data"][@"candidate"];
    if([self buzzAction] && [buzz isKindOfClass:NSDictionary.class] && buzz[@"path"] &&
       OCBusySessions(@{@"path":buzz[@"path"],@"name":@"Buzz"}).count)[names addObject:@"Buzz"];
    if(self.action.indexOfSelectedItem==0)for(NSDictionary *row in self.stemHosts){
        if(![row[@"status"] isEqual:@"ready"])continue;
        NSString *identifier=[row[@"id"] isEqual:@"Audacity"]?@"org.audacityteam.audacity":@"app.stemdeck.desktop";
        if([NSRunningApplication runningApplicationsWithBundleIdentifier:identifier].count)[names addObject:row[@"name"]];
    }
    return names.array;
}
-(void)rescan:(id)sender{
    (void)sender;
    if(self.busy || !self.layout){[self actionChanged:nil];return;}
    [self beginWork:OCWord(@"scanning")];
    NSDictionary *layout=self.layout;
    dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED,0),^{
        NSSet *mounts=OCDiskImageMounts();NSArray *apps=OCApplications(layout,mounts);
        NSDictionary *buzz=OCBuzzProbe(layout);
        NSArray *stems=OCStemReceivers(layout);
        dispatch_async(dispatch_get_main_queue(),^{self.applications=apps;self.buzzStatus=buzz;self.stemHosts=stems;[self showApplications];[self endWork];});
    });
}
-(void)execute:(id)sender{
    (void)sender;if(self.busy || !self.layout)return;
    NSArray *targets=[self targets];NSInteger index=self.action.indexOfSelectedItem;
    NSString *buzzAction=[self buzzAction];
    NSDictionary *buzzCandidate=[self.buzzStatus[@"data"][@"candidate"] isKindOfClass:NSDictionary.class]?self.buzzStatus[@"data"][@"candidate"]:nil;
    BOOL installDesktop=index==0 && OCNeedsDesktopInstall();
    BOOL addDesktopShortcut=index==0 && (installDesktop || OCOwnedDesktop()) && OCNeedsDesktopShortcut();
    NSArray *readyStems=index==0?[self.stemHosts filteredArrayUsingPredicate:[NSPredicate predicateWithFormat:@"status == %@",@"ready"]]:@[];
    if((!targets.count && !buzzAction && !installDesktop && !addDesktopShortcut && !readyStems.count) || index<0 || index>3) return;
    if(index>=0) {
        NSArray *busy=[self programsToClose];
        if(busy.count) {
            NSAlert *alert=[NSAlert new];
            alert.messageText=OCWord(@"busy");
            alert.informativeText=[busy componentsJoinedByString:@"\n"];
            [alert beginSheetModalForWindow:self.window completionHandler:nil];
            return;
        }
    }
    [self beginWork:OCWord(@"check")];self.resultsList.string=@"";
    NSArray *actions=@[@"install",@"repair",@"restore",@"recover"];NSString *action=actions[(NSUInteger)index];
    NSDictionary *layout=self.layout;
    dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED,0),^{
        NSMutableArray *results=[NSMutableArray array];
        if(installDesktop) {
            NSError *error=nil;
            if(!OCInstallDesktop(&error)) {
                dispatch_async(dispatch_get_main_queue(),^{
                    self.resultsList.string=error.localizedDescription?:OCWord(@"failure");
                    [self endWork];
                });
                return;
            }
            [results addObject:[NSString stringWithFormat:@"OpenCC — %@",OCWord(@"installed")]];
        }
        if(addDesktopShortcut) {
            NSError *error=nil;
            BOOL created=[NSFileManager.defaultManager createSymbolicLinkAtPath:OCDesktopShortcutPath()
                withDestinationPath:OCDesktopPath() error:&error];
            [results addObject:created ? [NSString stringWithFormat:@"OpenCC — %@",OCDesktopShortcutPath().lastPathComponent] :
                [NSString stringWithFormat:@"OpenCC — %@",error.localizedDescription]];
        }
        NSSet *mounts=OCDiskImageMounts();
        NSUInteger completed=0;
        NSArray *phases=@[OCWord(@"install"),OCWord(@"repair"),OCWord(@"uninstall"),OCWord(@"recover")];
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
               (![fresh[@"version"] isEqual:row[@"version"]] ||
                ![(fresh[@"fileAdapter"]?:NSNull.null) isEqual:(row[@"fileAdapter"]?:NSNull.null)])) message=OCWord(@"retry");
            else if(held.count) message=OCWord(@"busy");
            else {
                NSString *hostAction=index==0 && [row[@"updateAdapter"] boolValue] ? @"repair" : action;
                NSDictionary *result=OCRun(layout,OCRequest(layout,row,hostAction));
                NSString *why=[result[@"error"] isKindOfClass:NSString.class]?result[@"error"]:nil;
                NSString *code=result[@"status"];
                if(![result[@"ok"] boolValue]) message=why?:OCWord(@"failure");
                else if([code isEqual:@"already-installed"]) message=OCWord(@"installed");
                else if([code isEqual:@"not-installed"]) message=OCWord(@"retry");
                else message=index==0?OCWord(@"installed"):index==2?OCWord(@"removed"):OCWord(@"updated");
            }
            completed++;
            [results addObject:[NSString stringWithFormat:@"%@ %@ — %@\n%@",row[@"name"],row[@"version"],message,row[@"path"]]];
        }
        if(buzzAction){
            dispatch_async(dispatch_get_main_queue(), ^{self.workPhase=[NSString stringWithFormat:@"Buzz — %@",OCWord(@"install")];[self showWork];});
            NSMutableDictionary *request=[@{@"schema":@"OpenCC.MacInstallerRequest/1",@"protocolVersion":@1,
                @"kind":@"BuzzConnection",@"action":buzzAction} mutableCopy];
            if([buzzAction isEqual:@"install"] && buzzCandidate){
                request[@"selectedApp"]=buzzCandidate[@"path"];request[@"identity"]=buzzCandidate[@"identity"];request[@"version"]=buzzCandidate[@"version"];
            }
            NSDictionary *reply=OCRun(layout,request);
            [results addObject:[NSString stringWithFormat:@"Buzz — %@",[reply[@"ok"] boolValue] ?
                ([buzzAction isEqual:@"restore"]?OCWord(@"removed"):OCWord(@"installed")) : (reply[@"error"]?:OCWord(@"failure"))]];
        }
        for(NSDictionary *row in readyStems){
            int status=OCConnectStemReceiver(layout,row[@"id"]);
            [results addObject:[NSString stringWithFormat:@"%@ — %@",row[@"name"],OCWord(status==0?@"installed":status==73?@"busy":@"failure")]];
        }
        NSArray *stems=OCStemReceivers(layout);
        NSArray *apps=OCApplications(layout,mounts);
        NSDictionary *buzz=OCBuzzProbe(layout);
        dispatch_async(dispatch_get_main_queue(),^{
            self.stemHosts=stems;
            self.resultsList.string=[results componentsJoinedByString:@"\n\n"];
            self.applications=apps;self.buzzStatus=buzz;[self showApplications];[self endWork];
        });
    });
}
@end


int main(int argc,const char *argv[]){@autoreleasepool{
    if(argc==2&&strcmp(argv[1],"--self-check")==0){NSDictionary *layout=OCLayout(NULL);NSDictionary *result=@{@"schema":@"OpenCC.MacInstallerSelfCheck/1",@"layoutResolved":@(layout!=nil),@"installedHostScan":@YES,@"hostAppRuns":@0,@"modelRuns":@0};NSData *body=[NSJSONSerialization dataWithJSONObject:result options:0 error:NULL];fwrite(body.bytes,1,body.length,stdout);fputc('\n',stdout);return layout?0:1;}
    BOOL scanInstalled=argc==2 && strcmp(argv[1],"--scan-installed-hosts")==0;
    BOOL installHost=argc==3 && strcmp(argv[1],"--install-host")==0;
    if(scanInstalled || installHost){
        NSDictionary *layout=OCLayout(NULL);
        if(!layout)return 1;
        NSString *wanted=installHost ? [NSString stringWithUTF8String:argv[2]] : nil;
        NSMutableArray *rows=[NSMutableArray array];
        if(installHost && [@[@"Audacity",@"StemDeck"] containsObject:wanted ?: @""]){
            return OCConnectStemReceiver(layout,wanted);
        }
        if(scanInstalled){
            for(NSDictionary *row in OCStemReceivers(layout)){
                [rows addObject:@{@"id":row[@"id"],@"name":row[@"name"],@"version":row[@"version"],
                                  @"status":row[@"status"],@"running":row[@"running"]}];
            }
        }
        if(![wanted isEqual:@"Buzz"]) {
            for(NSDictionary *app in OCProductApplications(OCApplications(layout,OCDiskImageMounts()))){
                NSString *name=app[@"host"];
                NSString *identity=[name isEqual:@"Subtitle Edit"] ? @"SubtitleEdit" : name;
                BOOL installed=([app[@"owned"] boolValue] || [app[@"builtIn"] boolValue]) && ![app[@"updateAdapter"] boolValue];
                if(scanInstalled) {
                    [rows addObject:@{@"id":identity,@"name":name,@"version":app[@"version"],
                        @"status":installed?@"connected":@"ready",
                        @"running":@(!installed && OCBusySessions(app).count>0)}];
                } else if([wanted isEqual:identity]) {
                    if(installed)return 0;
                    if(OCBusySessions(app).count)return 73;
                    NSString *action=[app[@"updateAdapter"] boolValue] ? @"repair" : @"install";
                    NSDictionary *reply=OCRun(layout,OCRequest(layout,app,action));
                    return [reply[@"ok"] boolValue]?0:1;
                }
            }
        }
        if(!installHost || [wanted isEqual:@"Buzz"]){
            NSDictionary *report=OCBuzzProbe(layout),*buzz=report[@"data"];
            NSDictionary *candidate=buzz[@"candidate"];
            if([candidate isKindOfClass:NSDictionary.class]){
                BOOL installed=([buzz[@"nativeInstalled"] boolValue] || [report[@"status"] isEqual:@"installed"]) && ![buzz[@"nativeNeedsUpdate"] boolValue];
                BOOL running=OCBusySessions(@{@"name":@"Buzz",@"path":candidate[@"path"]}).count>0;
                if(installHost){
                    if(installed)return 0;
                    if(running)return 73;
                    NSDictionary *request=@{@"schema":@"OpenCC.MacInstallerRequest/1",@"protocolVersion":@1,
                        @"kind":@"BuzzConnection",@"action":@"install",@"selectedApp":candidate[@"path"],
                        @"identity":candidate[@"identity"],@"version":candidate[@"version"]};
                    return [OCRun(layout,request)[@"ok"] boolValue]?0:1;
                }
                [rows addObject:@{@"id":@"Buzz",@"name":@"Buzz",@"version":candidate[@"version"],
                    @"status":installed?@"connected":@"ready",@"running":@(running)}];
            }
        }
        if(installHost)return 1;
        NSData *data=[NSJSONSerialization dataWithJSONObject:rows options:0 error:NULL];
        if(!data)return 1;fwrite(data.bytes,1,data.length,stdout);fputc('\n',stdout);return 0;
    }
    BOOL scan=argc==2 && strcmp(argv[1],"--scan-hosts")==0;
    NSString *bundle=NSBundle.mainBundle.bundlePath;
    // App Translocation preserves the bundle name when it rewrites the mount path.
    // The disk image contains OpenCC Setup.app. The installed app is OpenCC.app.
    BOOL installedName=[bundle.lastPathComponent isEqual:@"OpenCC.app"];
    if(!scan && installedName) {
        NSString *desktop=OCDesktopExecutable(bundle);
        if(desktop){execl(desktop.fileSystemRepresentation,"OpenCC",(char *)NULL);return 1;}
    }
    NSApplication *app=NSApplication.sharedApplication;[app setActivationPolicy:NSApplicationActivationPolicyRegular];OCInstaller *delegate=[OCInstaller new];app.delegate=delegate;[app run];return 0;
}}
