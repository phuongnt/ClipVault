use std::{env, fs, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let sizes = [16u32, 20, 24, 32, 48, 64, 128, 256];
    let mut ico = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut pixels = Vec::new();
    for n in sizes {
        let mut bmp = vec![];
        for x in [40, n, n * 2, 0x200001, 0, 0, 0, 0, 0, 0] {
            bmp.extend(x.to_le_bytes());
        }
        for y in (0..n).rev() {
            for x in 0..n {
                let mut alpha = 0;
                let mut rgb = [0u32; 3];
                for sy in 0..4 {
                    for sx in 0..4 {
                        let px = (x * 4 + sx) as f32 * 9. / n as f32;
                        let py = (y * 4 + sy) as f32 * 9. / n as f32;
                        let rect = |cx: f32, cy: f32, w: f32, h: f32, r: f32| {
                            ((px - cx).abs() - w + r).max(0.).powi(2)
                                + ((py - cy).abs() - h + r).max(0.).powi(2)
                                <= r * r
                        };
                        if rect(18., 18., 18., 18., 10.) {
                            let ink = rect(16., 20., 8., 10., 3.) && !rect(16., 20., 5.5, 7.5, 1.)
                                || !rect(16., 20., 8., 10., 3.)
                                    && rect(21., 15., 8., 10., 3.)
                                    && !rect(21., 15., 5.5, 7.5, 1.);
                            let c = if ink { [52, 48, 13] } else { [199, 227, 99] };
                            for i in 0..3 {
                                rgb[i] += c[i];
                            }
                            alpha += 1;
                        }
                    }
                }
                for c in rgb {
                    bmp.push((c / alpha.max(1)) as u8);
                }
                bmp.push((alpha * 255 / 16) as u8);
            }
        }
        bmp.resize(bmp.len() + (n.div_ceil(32) * 4 * n) as usize, 0);
        ico.extend([n as u8, n as u8, 0, 0, 1, 0, 32, 0]);
        ico.extend((bmp.len() as u32).to_le_bytes());
        ico.extend(((6 + 16 * sizes.len() + pixels.len()) as u32).to_le_bytes());
        pixels.extend(bmp);
    }
    ico.extend(pixels);
    fs::write(out.join("app.ico"), ico).unwrap();
    let version = env!("CARGO_PKG_VERSION");
    let numbers = version.replace('.', ",");
    let product = if cfg!(feature = "preview") {
        "ClipVault Preview"
    } else {
        "ClipVault"
    };
    let rc_source = format!(
        r#"101 ICON "app.ico"
1 VERSIONINFO
FILEVERSION {numbers},0
PRODUCTVERSION {numbers},0
FILEOS 0x40004L
FILETYPE 1
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904B0"
        BEGIN
            VALUE "ProductName", "{product}\0"
            VALUE "FileDescription", "{product}\0"
            VALUE "OriginalFilename", "ClipVault.exe\0"
            VALUE "ProductVersion", "{version}\0"
            VALUE "FileVersion", "{version}\0"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x409, 1200
    END
END
"#
    );
    fs::write(out.join("app.rc"), rc_source).unwrap();
    let sdk = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap()).join(r"Windows Kits\10\bin");
    let rc = fs::read_dir(sdk)
        .unwrap()
        .flatten()
        .map(|e| e.path().join(r"x64\rc.exe"))
        .filter(|p| p.exists())
        .max()
        .expect("Install Windows SDK");
    assert!(
        Command::new(rc)
            .current_dir(&out)
            .args(["/nologo", "app.rc"])
            .status()
            .unwrap()
            .success()
    );
    println!("cargo:rustc-link-arg={}", out.join("app.res").display());
}
