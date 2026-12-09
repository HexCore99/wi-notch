use std::{env, fs, path::PathBuf};

fn main() {
    const NOTIFICATION_WAV: &str = "WI_NOTCH_NOTIFICATION_WAV";
    println!("cargo:rerun-if-env-changed={NOTIFICATION_WAV}");

    let source = env::var_os(NOTIFICATION_WAV)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("assets/sounds/notification.wav"));
    println!("cargo:rerun-if-changed={}", source.display());

    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    fs::copy(&source, output.join("notification.wav"))
        .unwrap_or_else(|error| panic!("Could not bundle {}: {error}", source.display()));
}
