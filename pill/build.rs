//! Embeds every `src/i18n/locales/<lang>/translation.json` of the desktop app.

use std::{env, fs, path::Path};

fn main() {
    let manifest = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");

    // macOS reads an unbundled executable's Info.plist from this section (see Info.plist).
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        let plist = Path::new(&manifest).join("Info.plist");
        println!("cargo:rerun-if-changed={}", plist.display());
        println!(
            "cargo:rustc-link-arg-bins=-Wl,-sectcreate,__TEXT,__info_plist,{}",
            plist.display()
        );
    }
    let locales = Path::new(&manifest).join("../src/i18n/locales");
    println!("cargo:rerun-if-changed={}", locales.display());

    let mut entries: Vec<(String, String)> = fs::read_dir(&locales)
        .unwrap_or_else(|e| panic!("read {}: {e}", locales.display()))
        .filter_map(|entry| {
            let dir = entry.ok()?.path();
            let file = dir.join("translation.json");
            file.is_file().then(|| {
                println!("cargo:rerun-if-changed={}", file.display());
                let lang = dir.file_name().unwrap().to_string_lossy().into_owned();
                let path = file.canonicalize().unwrap().display().to_string();
                (lang, path)
            })
        })
        .collect();
    entries.sort();
    assert!(
        entries.iter().any(|(l, _)| l == "en"),
        "the en locale is required"
    );

    let mut out = String::from("pub static LOCALES: &[(&str, &str)] = &[\n");
    for (lang, path) in entries {
        out.push_str(&format!("    ({lang:?}, include_str!({path:?})),\n"));
    }
    out.push_str("];\n");
    let dest = Path::new(&env::var("OUT_DIR").unwrap()).join("locales.rs");
    fs::write(dest, out).unwrap();
}
