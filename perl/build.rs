//! Compiles src/embed.c against this machine's Perl and links libperl: the
//! headers in Perl's archlib CORE, or, for macOS's own Perl, in the SDK's
//! copy of it.

use std::path::PathBuf;
use std::process::Command;

/// A value of Perl's build configuration (`perl -V:NAME`).
fn config(name: &str) -> String {
    let out = Command::new("perl").arg(format!("-V:{name}")).output().expect("perl");
    let text = String::from_utf8_lossy(&out.stdout);
    text.split('\'').nth(1).unwrap_or_default().to_string()
}

fn main() {
    let core = PathBuf::from(config("archlibexp")).join("CORE");
    let core = if core.join("perl.h").exists() {
        core
    } else {
        let sdk = Command::new("xcrun").arg("--show-sdk-path").output().expect("xcrun");
        let sdk = String::from_utf8_lossy(&sdk.stdout).trim().to_string();
        PathBuf::from(sdk).join(core.strip_prefix("/").unwrap())
    };
    let mut build = cc::Build::new();
    build.file("src/embed.c").include(&core).warnings(false);
    for flag in config("ccflags").split_whitespace().filter(|f| f.starts_with("-D")) {
        build.flag(flag);
    }
    build.compile("embed");
    println!("cargo:rustc-link-search=native={}", core.display());
    println!("cargo:rustc-link-lib=dylib=perl");
    println!("cargo:rerun-if-changed=src/embed.c");
}
