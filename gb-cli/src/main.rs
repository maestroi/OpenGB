//! gb-cli — terminal Game Boy (DMG) frontend. M3a: the headless end-to-end
//! run (`--headless --frames N --screenshot out.png ROM`); M2: `--info ROM`
//! prints the cartridge header. `--serial` (M5), `--log` (M7) and the
//! terminal UI (M4) come later.

use std::{env, fs, process};

use gb_core::cartridge::{CartKind, Cartridge};
use gb_core::gb::{Gb, CYCLES_PER_FRAME};

/// GOAL.md grey shades for colors 0–3 (lightest to darkest).
const SHADES: [u8; 4] = [255, 170, 85, 0];

fn die(msg: &str) -> ! {
    eprintln!("gb-cli: {msg}");
    process::exit(1);
}

/// M2 `--info` (GOAL.md): title ($0134–$0143, colour flag excluded), type by
/// name, ROM/RAM sizes, header-checksum validity — one line per field.
fn print_info(cart: &Cartridge) {
    let kind = match cart.kind() {
        CartKind::RomOnly => "ROM ONLY",
        CartKind::Mbc1 => "MBC1",
        CartKind::Mbc3 => "MBC3",
        CartKind::Mbc5 => "MBC5",
    };
    let (rom_bytes, ram_bytes) = cart.sizes();
    println!("title: {}", cart.title());
    println!("type: {kind}");
    println!("rom: {} KiB", rom_bytes / 1024);
    println!("ram: {} KiB", ram_bytes / 1024);
    println!(
        "checksum: {}",
        if cart.checksum_ok() { "ok" } else { "BAD" }
    );
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut headless = false;
    let mut info = false;
    let mut frames: u32 = 1;
    let mut screenshot: Option<String> = None;
    let mut rom: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "--headless" => headless = true,
            "--info" => info = true,
            "--frames" => {
                i += 1;
                frames = args
                    .get(i)
                    .and_then(|v| v.parse().ok())
                    .unwrap_or_else(|| die("--frames needs a number"));
            }
            "--screenshot" => {
                i += 1;
                screenshot = Some(
                    args.get(i)
                        .cloned()
                        .unwrap_or_else(|| die("--screenshot needs a path")),
                );
            }
            other if other.starts_with('-') => die(&format!("unknown flag {other}")),
            other => {
                if rom.is_some() {
                    die("more than one ROM given");
                }
                rom = Some(other.to_string());
            }
        }
        i += 1;
    }
    let rom_path = rom.unwrap_or_else(|| die("no ROM given"));
    let bytes =
        fs::read(&rom_path).unwrap_or_else(|e| die(&format!("cannot read {rom_path}: {e}")));
    let cart = Cartridge::load(&bytes)
        .unwrap_or_else(|e| die(&format!("not a supported cartridge ({rom_path}): {e:?}")));
    if info {
        print_info(&cart);
        return;
    }
    if !headless {
        die("terminal mode arrives at M4; for now pass --headless");
    }
    let mut gb = Gb::new(&cart);
    for _ in 0..frames {
        gb.step(CYCLES_PER_FRAME);
    }
    if let Some(path) = screenshot {
        let pixels: Vec<u8> = gb
            .frame_buffer()
            .iter()
            .map(|&s| SHADES[(s & 3) as usize])
            .collect();
        let file =
            fs::File::create(&path).unwrap_or_else(|e| die(&format!("cannot write {path}: {e}")));
        let mut enc = png::Encoder::new(file, 160, 144);
        enc.set_color(png::ColorType::Grayscale);
        enc.set_depth(png::BitDepth::Eight);
        let mut w = enc
            .write_header()
            .unwrap_or_else(|e| die(&format!("PNG header failed for {path}: {e}")));
        if let Err(e) = w.write_image_data(&pixels) {
            die(&format!("PNG encode failed for {path}: {e}"));
        }
        if let Err(e) = w.finish() {
            die(&format!("PNG finish failed for {path}: {e}"));
        }
    }
}
