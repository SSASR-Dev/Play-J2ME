//! The program contains build/game.data and the icons, which data/bundle.py makes from the original games. On Windows it
//! also gets its own icon and the details that the system shows about a program.
use std::path::Path;

fn main() {
    let build = Path::new(env!("CARGO_MANIFEST_DIR")).join("../build");
    for name in ["game.data", "icon.ico"] {
        let file = build.join(name);
        println!("cargo:rerun-if-changed={}", file.display());
        if !file.exists() {
            panic!("build/{name} is missing. Build with build.py, or run: python3 data/bundle.py build");
        }
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let icon = std::fs::read(build.join("icon.ico")).unwrap();
        let file = Path::new(&std::env::var_os("OUT_DIR").unwrap()).join("program.res");
        std::fs::write(&file, resources(&icon)).unwrap();
        println!("cargo:rustc-link-arg-bins={}", file.display());
    }
}

/// A .res file with the icon and the version details; the linkers for Windows take it like an object file.
fn resources(ico: &[u8]) -> Vec<u8> {
    const ICON: u16 = 3;
    const GROUP_ICON: u16 = 14;
    const VERSION: u16 = 16;
    // Every such file begins with an empty resource.
    let mut out = vec![0, 0, 0, 0, 32, 0, 0, 0, 0xFF, 0xFF, 0, 0, 0xFF, 0xFF, 0, 0];
    out.resize(32, 0);

    // The group lists the images like the .ico file does, with numbers in place of positions.
    let mut group = ico[..6].to_vec();
    for i in 0..u16::from_le_bytes([ico[4], ico[5]]) {
        let entry = &ico[6 + 16 * i as usize..][..16];
        let number = |at: usize| u32::from_le_bytes(entry[at..at + 4].try_into().unwrap()) as usize;
        resource(&mut out, ICON, i + 1, &ico[number(12)..][..number(8)]);
        group.extend(&entry[..12]);
        group.extend((i + 1).to_le_bytes());
    }
    resource(&mut out, GROUP_ICON, 1, &group);
    resource(&mut out, VERSION, 1, &version());
    out
}

fn resource(out: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    for v in [data.len() as u32, 32, (kind as u32) << 16 | 0xFFFF, (id as u32) << 16 | 0xFFFF, 0] {
        out.extend(v.to_le_bytes());
    }
    // Flags and language (English, US), then two numbers that nobody uses.
    for v in [0x1030u16, 0x0409, 0, 0, 0, 0] {
        out.extend(v.to_le_bytes());
    }
    out.extend(data);
    align(out);
}

fn version() -> Vec<u8> {
    let part = |name: &str| std::env::var(name).unwrap().parse::<u32>().unwrap();
    let high = part("CARGO_PKG_VERSION_MAJOR") << 16 | part("CARGO_PKG_VERSION_MINOR");
    let low = part("CARGO_PKG_VERSION_PATCH") << 16;
    // VS_FIXEDFILEINFO: a program for 32 and 64 bit Windows.
    let fixed: Vec<u8> = [0xFEEF04BD, 0x10000, high, low, high, low, 0x3F, 0, 0x40004, 1, 0, 0, 0]
        .iter()
        .flat_map(|v: &u32| v.to_le_bytes())
        .collect();
    let number = std::env::var("CARGO_PKG_VERSION").unwrap();
    let strings: Vec<Vec<u8>> = [
        ("CompanyName", "SSASR Development"),
        ("FileDescription", "Play the J2ME port of SSASR, now better then ever on your computer"),
        ("FileVersion", &number),
        ("InternalName", "SSASR-J2ME"),
        ("LegalCopyright", "Unofficial fan-made port. Original game © 2010 Gameloft / SEGA"),
        ("OriginalFilename", "ssasr-j2me.exe"),
        ("ProductName", "SSASR J2ME"),
        ("ProductVersion", &number),
    ]
    .iter()
    .map(|(name, value)| block(name, true, &utf16(value), &[]))
    .collect();
    let table = block("040904B0", true, &[], &strings);
    let translation = block("Translation", false, &[0x09, 0x04, 0xB0, 0x04], &[]);
    let children = [block("StringFileInfo", true, &[], &[table]), block("VarFileInfo", true, &[], &[translation])];
    block("VS_VERSION_INFO", false, &fixed, &children)
}

/// One part of the version details: its length, the length of its value, whether that is text, a name, the value and the
/// parts inside it.
fn block(name: &str, text: bool, value: &[u8], children: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0; 6];
    out.extend(utf16(name));
    align(&mut out);
    out.extend(value);
    for child in children {
        align(&mut out);
        out.extend(child);
    }
    let value_length = if text { value.len() / 2 } else { value.len() };
    for (i, v) in [out.len(), value_length, text as usize].into_iter().enumerate() {
        out[2 * i..2 * i + 2].copy_from_slice(&(v as u16).to_le_bytes());
    }
    out
}

fn utf16(text: &str) -> Vec<u8> {
    text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
}

fn align(out: &mut Vec<u8>) {
    out.resize(out.len().next_multiple_of(4), 0);
}
