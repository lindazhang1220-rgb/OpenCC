fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref()==Ok("macos") {
        use std::{path::PathBuf,process::Command};
        let out=PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
        let object=out.join("export_panel.o");let archive=out.join("libopencc_export_panel.a");
        assert!(Command::new("/usr/bin/clang").args(["-c","-fobjc-arc","-mmacosx-version-min=15.0","-Wall","-Wextra","-Werror","src/export_panel.m","-o"]).arg(&object).status().expect("clang").success(),"export panel build failed");
        assert!(Command::new("/usr/bin/libtool").args(["-static","-o"]).arg(&archive).arg(&object).status().expect("libtool").success(),"export panel archive failed");
        println!("cargo:rerun-if-changed=src/export_panel.m");
        println!("cargo:rustc-link-search=native={}",out.display());println!("cargo:rustc-link-lib=static=opencc_export_panel");
        println!("cargo:rustc-link-lib=framework=Cocoa");println!("cargo:rustc-link-lib=framework=UniformTypeIdentifiers");
    }
    tauri_build::build()
}
