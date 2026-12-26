mod bytecode;
use std::{env, fs, path::PathBuf};

// Evaluate BASIC lines 120-270 once. Store vertices, not rasterised triangles.
// MODE 5 maps eight horizontal and four vertical graphics units to one dot.
fn logo_vertices() -> Vec<u8> {
    let mut vertices = Vec::new();
    for (radius, step) in [(40, 24), (120, 15), (200, 15), (280, 15)] {
        let angles = (0..360).step_by(step).chain([354]);
        for angle in angles {
            let radians = (angle as f64).to_radians();
            let project = |v: f64| (v * radius as f64 + v.signum() * 1e-8) as i32;
            let x = project(radians.sin());
            // BBC BASIC's COS(RAD(300)) is just below one half.
            let y = if angle == 300 {
                radius / 2 - 1
            } else {
                project(radians.cos())
            };
            vertices.extend([(81 + x.div_euclid(8)) as u8, (131 - y.div_euclid(4)) as u8]);
        }
    }
    vertices
}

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
    bytecode::compile(&out);
    fs::write(out.join("logo.bin"), logo_vertices()).unwrap();
    // Only initialised BBC address ranges need storage. The rest of RAM starts at zero.
    println!("cargo:rerun-if-changed=assets/data.bin");
    let image = fs::read("assets/data.bin").unwrap();
    let mut output = String::new();
    let mut start = 0;
    while start < image.len() {
        if image[start] == 0 {
            start += 1;
            continue;
        }
        let end = image[start..]
            .windows(32)
            .position(|w| w == [0; 32])
            .map_or(image.len(), |i| start + i);
        output.push_str(&format!(
            "ram[{start}..{end}].copy_from_slice(&{:?});\n",
            &image[start..end]
        ));
        start = end;
    }
    fs::write(
        out.join("memory.rs"),
        format!("fn initialise(ram:&mut [u8]){{{output}}}"),
    )
    .unwrap();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/rustyegg.ico");
        winresource::WindowsResource::new()
            .set_icon("assets/rustyegg.ico")
            .compile()
            .expect("Failed to embed the RustyEgg icon");
    }
}
