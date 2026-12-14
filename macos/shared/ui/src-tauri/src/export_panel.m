#import <Cocoa/Cocoa.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>
#include <string.h>
#include <unistd.h>

void opencc_system_language(char *buffer, size_t capacity) {
    @autoreleasepool {
        NSString *locale = NSLocale.preferredLanguages.firstObject ?: @"en";
        if (![locale getCString:buffer maxLength:capacity encoding:NSUTF8StringEncoding]) buffer[0] = 0;
    }
}

void opencc_workspace_alert(const char *title, const char *text) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        NSAlert *alert = [[NSAlert alloc] init];
        alert.messageText = [NSString stringWithUTF8String:title];
        alert.informativeText = [NSString stringWithUTF8String:text];
        alert.alertStyle = NSAlertStyleInformational;
        [alert runModal];
    }
}

// The launch handshake already verifies getppid(), the socket peer PID and UID.
// Never accept a PID or a window identity from the webview for activation.
static NSRunningApplication *nativeMediaOwner;
static __weak NSWindow *nativeMediaReturnWindow;

int opencc_begin_native_media_focus(void) {
    @autoreleasepool {
        if (![NSThread isMainThread] || nativeMediaOwner != nil) return -1;
        pid_t parent = getppid();
        NSRunningApplication *owner = [NSRunningApplication runningApplicationWithProcessIdentifier:parent];
        NSWindow *window = NSApp.keyWindow ?: NSApp.mainWindow;
        if (parent <= 1 || owner.terminated || ![owner.bundleIdentifier isEqualToString:@"com.autosubs"] || window == nil || !window.visible) return -1;
        // These cooperative APIs are available since macOS 14; the unchanged
        // product deployment target is macOS 15. No topmost window or new panel.
        nativeMediaOwner = owner;
        nativeMediaReturnWindow = window;
        [NSApp yieldActivationToApplication:owner];
        if ([owner activateFromApplication:NSRunningApplication.currentApplication options:0]) return 1;
        nativeMediaOwner = nil;
        nativeMediaReturnWindow = nil;
        [NSApp activate];
        return -1;
    }
}

int opencc_end_native_media_focus(void) {
    @autoreleasepool {
        if (![NSThread isMainThread]) return -1;
        NSRunningApplication *owner = nativeMediaOwner;
        NSWindow *window = nativeMediaReturnWindow;
        nativeMediaOwner = nil;
        nativeMediaReturnWindow = nil;
        if (owner == nil || window == nil || !window.visible || window.miniaturized) return 0;
        pid_t active = NSWorkspace.sharedWorkspace.frontmostApplication.processIdentifier;
        // Do not take focus if the user has moved to an unrelated application.
        if (active != owner.processIdentifier && active != getpid()) return 0;
        BOOL allowed = [NSRunningApplication.currentApplication activateFromApplication:owner options:0];
        if (allowed) [window makeKeyAndOrderFront:nil];
        return allowed ? 1 : -1;
    }
}

// Same Tauri main-thread panel bridge as export; selection never updates context.
int opencc_choose_media(char *destination, size_t capacity, const char *title) {
    @autoreleasepool {
        if (![NSThread isMainThread] || destination == NULL || capacity == 0 || title == NULL) return -1;
        NSString *caption = [NSString stringWithUTF8String:title];
        if (caption == nil) return -1;
        NSOpenPanel *panel = [NSOpenPanel openPanel];
        panel.title = caption;
        panel.canChooseFiles = YES;
        panel.canChooseDirectories = NO;
        panel.allowsMultipleSelection = NO;
        panel.allowedContentTypes = @[UTTypeAudio, UTTypeMovie];
        panel.allowsOtherFileTypes = YES;
        if ([panel runModal] != NSModalResponseOK) return 0;
        if (!panel.URL.isFileURL || ![panel.URL getFileSystemRepresentation:destination maxLength:capacity]) return -1;
        return 1;
    }
}

int opencc_choose_folder(char *destination, size_t capacity, const char *title) {
    @autoreleasepool {
        if (![NSThread isMainThread] || destination == NULL || capacity == 0 || title == NULL) return -1;
        NSString *caption = [NSString stringWithUTF8String:title];
        if (caption == nil) return -1;
        NSOpenPanel *panel = [NSOpenPanel openPanel];
        panel.title = caption;
        panel.canChooseFiles = NO;
        panel.canChooseDirectories = YES;
        panel.canCreateDirectories = YES;
        panel.allowsMultipleSelection = NO;
        if ([panel runModal] != NSModalResponseOK) return 0;
        if (!panel.URL.isFileURL || ![panel.URL getFileSystemRepresentation:destination maxLength:capacity]) return -1;
        return 1;
    }
}

// Called only on Tauri's main thread. The selected destination is opened with
// create_new by Rust, so an existing user document is never overwritten.
static int chooseExport(char *destination, size_t capacity, const char *directory, NSString *ext, NSString *name) {
    @autoreleasepool {
        if (![NSThread isMainThread] || destination == NULL || capacity == 0) return -1;
        NSSavePanel *panel = [NSSavePanel savePanel];
        if ([ext isEqual:@"srt"]) panel.title = @"保存为新的字幕文件";
        panel.nameFieldStringValue = name;
        if (directory != NULL) {
            panel.directoryURL = [NSURL fileURLWithFileSystemRepresentation:directory isDirectory:YES relativeToURL:nil];
        }
        panel.allowedContentTypes = @[[UTType typeWithFilenameExtension:ext]];
        panel.allowsOtherFileTypes = NO;
        panel.canCreateDirectories = YES;
        if ([panel runModal] != NSModalResponseOK) return 0;
        if (!panel.URL.isFileURL || ![panel.URL getFileSystemRepresentation:destination maxLength:capacity]) return -1;
        return 1;
    }
}

int opencc_choose_srt(char *destination, size_t capacity, const char *directory) {
    return chooseExport(destination,capacity,directory,@"srt",@"OpenCC.srt");
}
int opencc_choose_recording(char *destination, size_t capacity, const char *directory) {
    return chooseExport(destination,capacity,directory,@"mp3",@"OpenCC Live.mp3");
}
