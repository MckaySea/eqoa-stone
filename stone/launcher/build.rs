//! The launcher's icon, its version and its manifest, linked in as a resource file
//! written here (MSVC's linker takes a .res as it is).

use std::path::PathBuf;

const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
<trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges><requestedExecutionLevel level="asInvoker" uiAccess="false"/></requestedPrivileges></security></trustInfo>
<compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application><supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/></application></compatibility>
<application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings><dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness><longPathAware xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true</longPathAware></windowsSettings></application>
</assembly>
"#;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/launcher.ico");
    println!("cargo:rerun-if-env-changed=STONE_FEED");
    let is = |k: &str, v: &str| std::env::var(k).as_deref() == Ok(v);
    if !is("CARGO_CFG_TARGET_OS", "windows") || !is("CARGO_CFG_TARGET_ENV", "msvc") {
        return;
    }
    let mut out = vec![0, 0, 0, 0, 32, 0, 0, 0, 0xFF, 0xFF, 0, 0, 0xFF, 0xFF, 0, 0];
    out.extend([0u8; 16]);
    let ico = std::fs::read("assets/launcher.ico").expect("the icon");
    let n = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    // an .ico's list, each entry's place in the file changed for its number
    let mut group = ico[..6].to_vec();
    for i in 0..n {
        let e = &ico[6 + 16 * i..][..16];
        let at = |k: usize| u32::from_le_bytes(e[k..k + 4].try_into().unwrap()) as usize;
        resource(&mut out, 3, i as u16 + 1, &ico[at(12)..at(12) + at(8)]);
        group.extend(&e[..12]);
        group.extend((i as u16 + 1).to_le_bytes());
    }
    resource(&mut out, 14, 1, &group);
    resource(&mut out, 16, 1, &version());
    resource(&mut out, 24, 1, MANIFEST.as_bytes());
    let to = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("launcher.res");
    std::fs::write(&to, out).unwrap();
    println!("cargo:rustc-link-arg-bins={}", to.display());
}

fn resource(out: &mut Vec<u8>, kind: u16, name: u16, data: &[u8]) {
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(32u32.to_le_bytes());
    for v in [0xFFFF, kind, 0xFFFF, name] {
        out.extend(v.to_le_bytes());
    }
    out.extend(0u32.to_le_bytes());
    out.extend(0x1030u16.to_le_bytes());
    out.extend(0x0409u16.to_le_bytes());
    out.extend([0; 8]);
    out.extend(data);
    out.resize(out.len().next_multiple_of(4), 0);
}

/// What the file's Properties say (VS_VERSIONINFO).
fn version() -> Vec<u8> {
    let v = std::env::var("CARGO_PKG_VERSION").unwrap();
    let n: Vec<u32> = v.split('.').map(|p| p.parse().unwrap()).collect();
    let mut fixed = Vec::new();
    for d in [0xFEEF_04BDu32, 0x10000, n[0] << 16 | n[1], n[2] << 16, n[0] << 16 | n[1], n[2] << 16, 0x3F, 0, 0x40004, 1, 0, 0, 0] {
        fixed.extend(d.to_le_bytes());
    }
    let strings: Vec<Vec<u8>> = [("FileDescription", "EQOA Stone UI Launcher"), ("FileVersion", &v), ("InternalName", "EQOA-Stone-UI-Launcher"), ("LegalCopyright", "AGPL-3.0-or-later"), ("OriginalFilename", "EQOA-Stone-UI-Launcher.exe"), ("ProductName", "EQOA Stone UI"), ("ProductVersion", &v)]
        .iter()
        .map(|(k, s)| {
            let w: Vec<u8> = s.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
            block(k, 1, (w.len() / 2) as u16, &w, &[])
        })
        .collect();
    let table = block("040904b0", 1, 0, &[], &strings);
    let info = block("StringFileInfo", 1, 0, &[], &[table]);
    let tongue = block("Translation", 0, 4, &[0x09, 0x04, 0xb0, 0x04], &[]);
    let var = block("VarFileInfo", 1, 0, &[], &[tongue]);
    block("VS_VERSION_INFO", 0, 52, &fixed, &[info, var])
}

fn block(key: &str, text: u16, len: u16, value: &[u8], inside: &[Vec<u8>]) -> Vec<u8> {
    let mut b = vec![0, 0];
    b.extend(len.to_le_bytes());
    b.extend(text.to_le_bytes());
    b.extend(key.encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
    b.resize(b.len().next_multiple_of(4), 0);
    b.extend(value);
    for i in inside {
        b.resize(b.len().next_multiple_of(4), 0);
        b.extend(i);
    }
    let n = b.len() as u16;
    b[..2].copy_from_slice(&n.to_le_bytes());
    b
}
