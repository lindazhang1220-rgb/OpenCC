#if !defined(__arm64__)
#error OpenCC_AutoSubs_loader_requires_arm64
#endif
#import <Cocoa/Cocoa.h>
#import <WebKit/WebKit.h>
#import <Security/Security.h>
#import <objc/runtime.h>
#import <sys/socket.h>
#import <sys/stat.h>
#import <sys/un.h>
#import <poll.h>
#import <unistd.h>
#import <errno.h>
#import <string.h>
#import <sys/time.h>

// M1 engineering candidate. The containing bundle and all embedded files must
// be signed and verified by the installer; no model code or routing lives here.
static const NSUInteger OCMaxFrame=16*1024*1024, OCMaxContext=2*1024*1024;
static BOOL OCWriteAll(int fd,const void *buffer,size_t length){
    const uint8_t *p=buffer;
    while(length){ssize_t n=write(fd,p,length);if(n<0&&errno==EINTR)continue;if(n<=0)return NO;p+=n;length-=(size_t)n;}
    return YES;
}
static BOOL OCValidID(NSString *value){
    if(![value isKindOfClass:NSString.class]||value.length==0||value.length>128)return NO;
    return [value rangeOfCharacterFromSet:[[NSCharacterSet characterSetWithCharactersInString:@"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_"] invertedSet]].location==NSNotFound;
}
static BOOL OCAllowedFrame(WKFrameInfo *frame){
    if(!frame.mainFrame)return NO;
    WKSecurityOrigin *origin=frame.securityOrigin;
    return ([origin.protocol isEqualToString:@"tauri"]&&[origin.host isEqualToString:@"localhost"])||
           (([origin.protocol isEqualToString:@"http"]||[origin.protocol isEqualToString:@"https"])&&[origin.host isEqualToString:@"tauri.localhost"]);
}

@interface OCSession:NSObject
@property(nonatomic,strong) NSTask *child;
@property(nonatomic,copy) NSString *sessionID;
@property(nonatomic,copy) NSString *directory;
@property(nonatomic,copy) NSString *socketPath;
@property(nonatomic) int fd;
@property(nonatomic) BOOL cancelled;
@property(nonatomic) ino_t directoryInode;
@property(nonatomic) ino_t socketInode;
@property(nonatomic,strong) NSMutableArray<NSString *> *queue;
@property(nonatomic,strong) NSMutableSet<NSString *> *outstanding;
-(BOOL)start:(NSDictionary *)context error:(NSString **)error;
-(NSString *)poll;
-(BOOL)reply:(NSString *)data;
-(void)closeSession;
@end

@implementation OCSession
-(instancetype)init{if((self=[super init])){_fd=-1;_queue=[NSMutableArray array];_outstanding=[NSMutableSet set];}return self;}
-(void)closeSession{
    @synchronized(self){
        _cancelled=YES;
        if(_fd>=0){shutdown(_fd,SHUT_RDWR);close(_fd);_fd=-1;}
        struct stat dir,sock;
        if(_directory&&_socketPath&&lstat(_directory.fileSystemRepresentation,&dir)==0&&S_ISDIR(dir.st_mode)&&dir.st_uid==geteuid()&&dir.st_ino==_directoryInode&&
           lstat(_socketPath.fileSystemRepresentation,&sock)==0&&S_ISSOCK(sock.st_mode)&&sock.st_uid==geteuid()&&sock.st_ino==_socketInode){unlink(_socketPath.fileSystemRepresentation);rmdir(_directory.fileSystemRepresentation);}
        [_queue removeAllObjects];[_outstanding removeAllObjects];
    }
}
-(void)readLoop:(int)readFD{
    NSMutableData *line=[NSMutableData data];uint8_t chunk[8192];
    for(;;){ssize_t n=read(readFD,chunk,sizeof(chunk));if(n<0&&errno==EINTR)continue;if(n<=0)break;
        for(ssize_t i=0;i<n;){
            uint8_t *newline=memchr(chunk+i,'\n',(size_t)(n-i));NSUInteger count=newline?(NSUInteger)(newline-(chunk+i)+1):(NSUInteger)(n-i);
            [line appendBytes:chunk+i length:count];i+=(ssize_t)count;if(line.length>OCMaxFrame){close(readFD);[self closeSession];return;}
            if(newline){
                NSData *frame=[line copy];[line setLength:0];
                NSDictionary *object=[NSJSONSerialization JSONObjectWithData:frame options:0 error:NULL];
                if(![object isKindOfClass:NSDictionary.class]){close(readFD);[self closeSession];return;}
                NSString *message=object[@"messageId"];
                if(![object[@"protocolVersion"] isEqual:@1]||![object[@"kind"] isEqual:@"request"]||![object[@"sessionId"] isEqual:self.sessionID]||!OCValidID(message)) {close(readFD);[self closeSession];return;}
                NSString *encoded=[[NSString alloc] initWithData:frame encoding:NSUTF8StringEncoding];if(!encoded){close(readFD);[self closeSession];return;}
                @synchronized(self){if(self.queue.count>=32||[self.outstanding containsObject:message]){close(readFD);[self closeSession];return;}[self.outstanding addObject:message];[self.queue addObject:encoded];}
            }
        }
    }
    close(readFD);[self closeSession];
}
-(BOOL)start:(NSDictionary *)context error:(NSString **)error{
    NSString *sid=context[@"sessionId"];
    if(!OCValidID(sid)||![context[@"source"] isEqual:@"AutoSubs"]){*error=@"invalid context identity";return NO;}
    NSURL *ui=[[NSBundle mainBundle].resourceURL URLByAppendingPathComponent:@"OpenCC/OpenCC"];
    if(![[NSFileManager defaultManager] isExecutableFileAtPath:ui.path]){*error=@"OpenCC UI not installed";return NO;}
    uint8_t random[16];if(SecRandomCopyBytes(kSecRandomDefault,sizeof(random),random)!=errSecSuccess){*error=@"random source unavailable";return NO;}
    NSMutableString *hex=[NSMutableString string];for(NSUInteger i=0;i<sizeof(random);i++)[hex appendFormat:@"%02x",random[i]];
    NSString *dir=[NSString stringWithFormat:@"/private/tmp/opencc-%u-%@",geteuid(),hex];
    if(mkdir(dir.fileSystemRepresentation,0700)!=0){*error=@"private directory unavailable";return NO;}
    struct stat dm;if(lstat(dir.fileSystemRepresentation,&dm)!=0||!S_ISDIR(dm.st_mode)||dm.st_uid!=geteuid()||(dm.st_mode&0777)!=0700){rmdir(dir.fileSystemRepresentation);*error=@"private directory invalid";return NO;}
    NSString *socketPath=[dir stringByAppendingPathComponent:@"s"];int listener=socket(AF_UNIX,SOCK_STREAM,0);
    if(listener<0){rmdir(dir.fileSystemRepresentation);*error=@"socket unavailable";return NO;}
    struct sockaddr_un address={0};address.sun_family=AF_UNIX;const char *p=socketPath.fileSystemRepresentation;
    if(strlen(p)>=sizeof(address.sun_path)){close(listener);rmdir(dir.fileSystemRepresentation);*error=@"socket path too long";return NO;}
    strlcpy(address.sun_path,p,sizeof(address.sun_path));address.sun_len=SUN_LEN(&address);
    if(bind(listener,(struct sockaddr *)&address,address.sun_len)!=0||listen(listener,1)!=0){close(listener);unlink(p);rmdir(dir.fileSystemRepresentation);*error=@"socket bind failed";return NO;}
    struct stat sm;if(lstat(p,&sm)!=0||!S_ISSOCK(sm.st_mode)||sm.st_uid!=geteuid()){close(listener);unlink(p);rmdir(dir.fileSystemRepresentation);*error=@"socket identity invalid";return NO;}
    @synchronized(self){
        if(self.cancelled){close(listener);unlink(p);rmdir(dir.fileSystemRepresentation);*error=@"OpenCC launch cancelled";return NO;}
        self.directory=dir;self.socketPath=socketPath;self.directoryInode=dm.st_ino;self.socketInode=sm.st_ino;self.sessionID=sid;
    }
    NSTask *child=[NSTask new];child.executableURL=ui;child.arguments=@[@"--mac-host-socket",socketPath,@"--mac-host-parent",[NSString stringWithFormat:@"%d",getpid()],@"--mac-session",sid];
    NSError *launchError=nil;if(![child launchAndReturnError:&launchError]){close(listener);[self closeSession];*error=@"OpenCC launch failed";return NO;}
    @synchronized(self){self.child=child;if(self.cancelled){close(listener);if(child.running)[child terminate];*error=@"OpenCC launch cancelled";return NO;}}
    struct pollfd waitFD={.fd=listener,.events=POLLIN};int ready=poll(&waitFD,1,10000);
    int peer=ready>0?accept(listener,NULL,NULL):-1;close(listener);
    if(peer<0){if(child.running)[child terminate];[self closeSession];*error=@"OpenCC connection timed out";return NO;}
    pid_t pid=0;socklen_t len=sizeof(pid);uid_t uid=0;gid_t gid=0;
    if(getsockopt(peer,SOL_LOCAL,LOCAL_PEERPID,&pid,&len)!=0||len!=sizeof(pid)||getpeereid(peer,&uid,&gid)!=0||pid!=child.processIdentifier||uid!=geteuid()){
        close(peer);if(child.running)[child terminate];[self closeSession];*error=@"OpenCC peer identity mismatch";return NO;
    }
    int noSigPipe=1;setsockopt(peer,SOL_SOCKET,SO_NOSIGPIPE,&noSigPipe,sizeof(noSigPipe));struct timeval sendTimeout={.tv_sec=5,.tv_usec=0};setsockopt(peer,SOL_SOCKET,SO_SNDTIMEO,&sendTimeout,sizeof(sendTimeout));
    NSDictionary *hello=@{@"protocolVersion":@1,@"kind":@"hello",@"sessionId":sid,@"context":context};
    NSData *data=[NSJSONSerialization dataWithJSONObject:hello options:0 error:NULL];
    __block int readFD=-1;
    @synchronized(self){
        if(self.cancelled){close(peer);if(child.running)[child terminate];*error=@"OpenCC launch cancelled";return NO;}
        self.fd=peer;
        if(!data||data.length>OCMaxContext||!OCWriteAll(peer,data.bytes,data.length)||!OCWriteAll(peer,"\n",1)){if(child.running)[child terminate];[self closeSession];*error=@"OpenCC context send failed";return NO;}
        readFD=dup(peer);if(readFD<0){if(child.running)[child terminate];[self closeSession];*error=@"OpenCC channel unavailable";return NO;}
    }
    dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED,0),^{[self readLoop:readFD];});return YES;
}
-(NSString *)poll{@synchronized(self){if(!self.queue.count)return nil;NSString *first=self.queue.firstObject;[self.queue removeObjectAtIndex:0];return first;}}
-(BOOL)reply:(NSString *)value{
    if(![value isKindOfClass:NSString.class]||[value containsString:@"\n"])return NO;NSData *data=[value dataUsingEncoding:NSUTF8StringEncoding];if(!data||data.length+1>OCMaxFrame)return NO;
    NSDictionary *object=[NSJSONSerialization JSONObjectWithData:data options:0 error:NULL];if(![object isKindOfClass:NSDictionary.class])return NO;NSString *message=object[@"messageId"];
    @synchronized(self){if(self.fd<0||![object[@"protocolVersion"] isEqual:@1]||![object[@"kind"] isEqual:@"response"]||![object[@"sessionId"] isEqual:self.sessionID]||!OCValidID(message)||![self.outstanding containsObject:message])return NO;
        if(!OCWriteAll(self.fd,data.bytes,data.length)||!OCWriteAll(self.fd,"\n",1)){[self closeSession];return NO;}[self.outstanding removeObject:message];return YES;}
}
@end

static BOOL OCDesktopId(NSString *value){
    if(value.length!=32)return NO;
    return [value rangeOfCharacterFromSet:[[NSCharacterSet characterSetWithCharactersInString:@"0123456789abcdef"] invertedSet]].location==NSNotFound;
}

@interface OCDesktopReceiver:NSObject
@property(nonatomic,copy) NSString *directory;
@property(nonatomic,copy) NSString *session;
@property(nonatomic,copy) NSString *request;
-(NSString *)poll:(NSString *)data error:(NSString **)error;
-(BOOL)reply:(NSString *)data;
@end

@implementation OCDesktopReceiver
-(void)close{
    if(self.directory.length){
        [[NSFileManager defaultManager] removeItemAtPath:[self.directory stringByAppendingPathComponent:@"receiver.json"] error:NULL];
        rmdir(self.directory.fileSystemRepresentation);
    }
    self.directory=nil;self.session=nil;self.request=nil;
}
-(void)dealloc{[self close];}
-(NSString *)poll:(NSString *)data error:(NSString **)error{
    if(![data isKindOfClass:NSString.class]||data.length<32||data.length>32000){
        *error=@"invalid desktop registration";return nil;
    }
    NSString *session=[data substringToIndex:32];
    if(!OCDesktopId(session)){*error=@"invalid desktop session";return nil;}
    if(data.length==32){if([self.session isEqual:session])[self close];return nil;}
    NSFileManager *files=[NSFileManager defaultManager];
    if(![self.session isEqual:session]){
        [self close];
        NSString *root=[NSHomeDirectory() stringByAppendingPathComponent:@"Library/Application Support/OpenCC/DesktopDelivery/AutoSubs"];
        NSDictionary *permissions=@{NSFilePosixPermissions:@0700};
        NSString *directory=[root stringByAppendingPathComponent:[@"desktop-" stringByAppendingString:session]];
        if(![files createDirectoryAtPath:root withIntermediateDirectories:YES attributes:permissions error:NULL]||
           mkdir(directory.fileSystemRepresentation,0700)!=0){*error=@"cannot create desktop receiving window";return nil;}
        self.directory=directory;self.session=session;
    }
    NSData *record=[[data substringFromIndex:32] dataUsingEncoding:NSUTF8StringEncoding];
    if(!record||record.length>32768||![record writeToFile:[self.directory stringByAppendingPathComponent:@"receiver.json"] options:NSDataWritingAtomic error:NULL]){
        *error=@"cannot publish desktop receiving window";return nil;
    }
    for(NSString *name in [files contentsOfDirectoryAtPath:self.directory error:NULL]){
        if(name.length!=45||![name hasPrefix:@"request-"]||![name hasSuffix:@".json"])continue;
        NSString *request=[name substringWithRange:NSMakeRange(8,32)];
        if(!OCDesktopId(request))continue;
        NSString *path=[self.directory stringByAppendingPathComponent:name];
        NSDictionary *properties=[files attributesOfItemAtPath:path error:NULL];
        unsigned long long size=[properties fileSize];
        if(![[properties fileType] isEqual:NSFileTypeRegular]||!size||size>8*1024*1024)continue;
        NSFileHandle *file=[NSFileHandle fileHandleForReadingAtPath:path];
        NSData *raw=[file readDataUpToLength:8*1024*1024+1 error:NULL];
        [file closeFile];
        if(!raw||raw.length!=size)continue;
        NSString *value=[[NSString alloc] initWithData:raw encoding:NSUTF8StringEncoding];
        if(value&&[files removeItemAtPath:path error:NULL]){self.request=request;return value;}
    }
    return nil;
}
-(BOOL)reply:(NSString *)data{
    if(![data isKindOfClass:NSString.class]||data.length<=32||data.length>32000||
       ![[data substringToIndex:32] isEqual:self.request])return NO;
    NSString *path=[self.directory stringByAppendingPathComponent:[NSString stringWithFormat:@"receipt-%@.json",self.request]];
    self.request=nil;
    NSData *raw=[[data substringFromIndex:32] dataUsingEncoding:NSUTF8StringEncoding];
    return raw&&raw.length<=32768&&[raw writeToFile:path options:NSDataWritingAtomic error:NULL];
}
@end

@interface OCHandler:NSObject<WKScriptMessageHandlerWithReply>
@property(nonatomic,strong) OCSession *session;
@property(nonatomic,strong) OCDesktopReceiver *desktop;
@end
@implementation OCHandler
-(void)userContentController:(WKUserContentController *)controller didReceiveScriptMessage:(WKScriptMessage *)message replyHandler:(void (^)(id,NSString *))replyHandler{
    (void)controller;if(!OCAllowedFrame(message.frameInfo)||![message.body isKindOfClass:NSDictionary.class]){replyHandler(nil,@"origin rejected");return;}
    NSString *op=message.body[@"op"],*data=message.body[@"data"];
    if([op isEqual:@"desktop-poll"]){
        if(!self.desktop)self.desktop=[OCDesktopReceiver new];
        NSString *error=nil;
        NSString *request=[self.desktop poll:data error:&error];
        replyHandler(request,error);return;
    }
    if([op isEqual:@"desktop-reply"]){
        BOOL ok=[self.desktop reply:data];
        replyHandler(ok?@YES:nil,ok?nil:@"desktop receipt rejected");return;
    }
    if([op isEqual:@"close"]){[self.session closeSession];self.session=nil;replyHandler(@YES,nil);return;}
    if([op isEqual:@"poll"]){if(!self.session||self.session.fd<0){self.session=nil;replyHandler(nil,@"host channel closed");return;}replyHandler([self.session poll],nil);return;}
    if([op isEqual:@"reply"]){BOOL ok=[self.session reply:data];if(!ok)[self.session closeSession];replyHandler(ok?@YES:nil,ok?nil:@"host reply rejected");return;}
    if(![op isEqual:@"open"]||![data isKindOfClass:NSString.class]||[data lengthOfBytesUsingEncoding:NSUTF8StringEncoding]>OCMaxContext){replyHandler(nil,@"invalid operation");return;}
    NSDictionary *context=[NSJSONSerialization JSONObjectWithData:[data dataUsingEncoding:NSUTF8StringEncoding] options:0 error:NULL];
    if(![context isKindOfClass:NSDictionary.class]){replyHandler(nil,@"invalid context");return;}
    if(self.session&&self.session.fd>=0){NSRunningApplication *running=[NSRunningApplication runningApplicationWithProcessIdentifier:self.session.child.processIdentifier];[running activateWithOptions:0];replyHandler(@YES,nil);return;}
    if(self.session){replyHandler(nil,@"OpenCC launch is already in progress");return;}
    OCSession *session=[OCSession new];self.session=session;
    dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED,0),^{NSString *error=nil;BOOL ok=[session start:context error:&error];dispatch_async(dispatch_get_main_queue(),^{if(self.session!=session){[session closeSession];replyHandler(nil,@"OpenCC launch cancelled");return;}if(!ok)self.session=nil;replyHandler(ok?@YES:nil,error);});});
}
@end

static char OCHandlerKey;
@implementation WKWebView(OpenCCLoader)
-(instancetype)oc_initWithFrame:(CGRect)frame configuration:(WKWebViewConfiguration *)configuration{
    WKUserContentController *controller=configuration.userContentController;
    if(controller&&!objc_getAssociatedObject(controller,&OCHandlerKey)){
        NSURL *url=[[NSBundle mainBundle].resourceURL URLByAppendingPathComponent:@"OpenCC/bootstrap.macos.js"];
        NSString *script=[NSString stringWithContentsOfURL:url encoding:NSUTF8StringEncoding error:NULL];
        if(script.length){@try{OCHandler *handler=[OCHandler new];[controller addScriptMessageHandlerWithReply:handler contentWorld:WKContentWorld.pageWorld name:@"opencc"];
            [controller addUserScript:[[WKUserScript alloc] initWithSource:script injectionTime:WKUserScriptInjectionTimeAtDocumentStart forMainFrameOnly:YES]];
            objc_setAssociatedObject(controller,&OCHandlerKey,handler,OBJC_ASSOCIATION_RETAIN_NONATOMIC);
        }@catch(NSException *exception){(void)exception;}}
    }
    return [self oc_initWithFrame:frame configuration:configuration];
}
@end
__attribute__((constructor)) static void OCInstall(void){
    NSBundle *bundle=NSBundle.mainBundle;if(![bundle.bundleIdentifier isEqual:@"com.autosubs"]||![[bundle objectForInfoDictionaryKey:@"CFBundleShortVersionString"] isEqual:@"3.11.0"]||![[bundle objectForInfoDictionaryKey:@"CFBundleExecutable"] isEqual:@"autosubs"])return;
    Method original=class_getInstanceMethod(WKWebView.class,@selector(initWithFrame:configuration:));
    Method replacement=class_getInstanceMethod(WKWebView.class,@selector(oc_initWithFrame:configuration:));
    if(original&&replacement)method_exchangeImplementations(original,replacement);
}
