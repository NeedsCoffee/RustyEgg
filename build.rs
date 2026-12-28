//! Cargo build script for generated loader geometry, backend selection and Windows resources.

use num_traits::ToPrimitive;
use std::{env, fs, path::PathBuf};

// Evaluate BASIC lines 120-270 once. Store vertices, not rasterised triangles.
// MODE 5 maps eight horizontal and four vertical graphics units to one dot.
/// Precompute projected ring vertices with the original rounding at 300 degrees.
fn logo_vertices() -> Vec<u8> {
    let mut vertices = Vec::new();
    for (radius, step) in [(40, 24), (120, 15), (200, 15), (280, 15)] {
        let angles = (0..360).step_by(step).chain([354]);
        for angle in angles {
            let radians = f64::from(angle).to_radians();
            let project = |v: f64| {
                let scaled = v * f64::from(radius);
                (scaled + 1e-8_f64.copysign(v))
                    .to_i32()
                    .expect("bounded logo radius")
            };
            let x = project(radians.sin());
            // BBC BASIC's COS(RAD(300)) is just below one half.
            let y = if angle == 300 {
                radius / 2 - 1
            } else {
                project(radians.cos())
            };
            vertices.extend([
                u8::try_from(81 + x.div_euclid(8)).unwrap(),
                u8::try_from(131 - y.div_euclid(4)).unwrap(),
            ]);
        }
    }
    vertices
}

/// Emit target-specific configuration and prepare assets for the selected backend.
fn main() {
    println!("cargo:rustc-check-cfg=cfg(linux_console)");
    if cfg!(feature = "console") && env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        println!("cargo:rustc-cfg=linux_console");
    }
    println!("cargo:rustc-check-cfg=cfg(native_windows)");
    if cfg!(not(feature = "portable"))
        && env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
    {
        println!("cargo:rustc-cfg=native_windows");
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("logo.bin"), logo_vertices()).unwrap();
    #[cfg(windows)]
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=assets/rustyegg.ico");
        winresource::WindowsResource::new()
            .set_icon("assets/rustyegg.ico")
            .compile()
            .expect("Failed to embed the RustyEgg icon");
    }
}
