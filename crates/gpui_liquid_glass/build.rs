#![allow(clippy::disallowed_methods, reason = "build scripts are exempt")]

/// Compiles the shaders with `fxc.exe` from the Windows SDK, so nothing is compiled at startup.
/// `GPUI_FXC_PATH` can name another `fxc.exe`, as for GPUI's renderer.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/glass.hlsl");
    println!("cargo:rerun-if-env-changed=GPUI_FXC_PATH");
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "windows") {
        #[cfg(windows)]
        shader_compilation::compile_shaders();

        #[cfg(not(windows))]
        panic!("gpui_liquid_glass compiles its shaders with fxc.exe, so build it on Windows");
    }
}

#[cfg(windows)]
mod shader_compilation {
    use std::{
        env,
        path::PathBuf,
        process::{Command, Stdio},
    };

    const SHADERS: [&str; 4] = [
        "blur_vertex",
        "blur_fragment",
        "panel_vertex",
        "panel_fragment",
    ];

    pub fn compile_shaders() {
        let compiler = find_compiler();
        let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
        let running: Vec<_> = SHADERS
            .iter()
            .map(|entry| {
                let profile = if entry.ends_with("vertex") {
                    "vs_4_1"
                } else {
                    "ps_4_1"
                };
                let child = Command::new(&compiler)
                    .args(["/nologo", "/O3", "/T", profile, "/E", entry, "/Fo"])
                    .arg(out_dir.join(format!("{entry}.cso")))
                    .arg("src/glass.hlsl")
                    .stdout(Stdio::null())
                    .stderr(Stdio::piped())
                    .spawn()
                    .unwrap_or_else(|error| {
                        panic!("could not run {}: {error}", compiler.display())
                    });
                (entry, child)
            })
            .collect();
        for (entry, child) in running {
            let output = child.wait_with_output().unwrap();
            assert!(
                output.status.success(),
                "compiling {entry} failed:\n{}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }

    /// Returns the shader compiler: the one GPUI_FXC_PATH names, or the one of the Windows SDK.
    fn find_compiler() -> PathBuf {
        if let Some(path) = env::var_os("GPUI_FXC_PATH") {
            return path.into();
        }
        let arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap();
        let sdk =
            find_msvc_tools::find_windows_sdk(&arch).expect("the Windows SDK is not installed");
        sdk.path()
            .map(|directory| directory.join("fxc.exe"))
            .find(|path| path.is_file())
            .expect("the Windows SDK has no fxc.exe; set GPUI_FXC_PATH to one")
    }
}
