fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref()==Ok("macos") {
        use std::{path::PathBuf,process::Command};
        let out=PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
        for dep in ["src/live_browser.h","src/live_local_media.h","src/live_dictation_target.h","src/live_audio_tap.h","src/live_audio_input.h","src/live_meeting_mix.h","../../../../integrations/vlc/streaming/pcm_tap_ring.h",
                    "../../../../integrations/vlc/streaming/streaming_ipc.h"] {
            println!("cargo:rerun-if-changed={dep}");
        }
        let archive = out.join("libopencc_export_panel.a");
        let mut archive_cmd = Command::new("/usr/bin/libtool");
        archive_cmd.args(["-static", "-o"]).arg(&archive);
        for source in ["export_panel", "live_audio_sources", "live_captions", "live_dictation"] {
            let input = format!("src/{source}.m");
            let object = out.join(format!("{source}.o"));
            assert!(Command::new("/usr/bin/clang")
                .args(["-c", "-fobjc-arc", "-mmacosx-version-min=15.0", "-Wall", "-Wextra", "-Werror"])
                .arg(&input).arg("-o").arg(&object).status().expect("macOS native UI build failed").success(),
                "could not compile {input}");
            archive_cmd.arg(object);
            println!("cargo:rerun-if-changed={input}");
        }
        assert!(archive_cmd.status().expect("macOS native UI archive failed").success());
        // Rust links with -nodefaultlibs. The native @available guard for
        // process restoration needs Clang's macOS availability shim.
        let runtime = Command::new("/usr/bin/clang").arg("--print-file-name=libclang_rt.osx.a")
            .output().expect("macOS compiler runtime");
        let path = String::from_utf8(runtime.stdout).expect("compiler runtime path");
        assert!(runtime.status.success() && std::path::Path::new(path.trim()).is_file());
        println!("cargo:rustc-link-arg={}",path.trim());
        for framework in ["CoreAudio", "AudioToolbox", "AudioUnit", "AVFoundation", "Carbon", "ApplicationServices"] {
            println!("cargo:rustc-link-lib=framework={framework}");
        }
        println!("cargo:rustc-link-search=native={}",out.display());println!("cargo:rustc-link-lib=static=opencc_export_panel");
        println!("cargo:rustc-link-lib=framework=Cocoa");println!("cargo:rustc-link-lib=framework=UniformTypeIdentifiers");
    }
    tauri_build::build()
}
