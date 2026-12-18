//! gb-cli — terminal Game Boy (DMG) frontend. M2: `--info ROM` prints the
//! cartridge header; M3: the headless end-to-end run
//! (`--headless --frames N --screenshot out.png ROM`); M4: the terminal UI
//! (no `--headless`: raw mode, half-block picture, status line, key map).
//! `--serial` (M5a) prints the link-cable bytes in headless mode; `--log`
//! (M7) comes later.

use std::{env, fs, process};

use gb_cli::term;
use gb_core::cartridge::{CartKind, Cartridge};
use gb_core::gb::{Gb, CYCLES_PER_FRAME};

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

/// M4 terminal mode (GOAL.md "How a person uses it"): a terminal under
/// 160×73 gets one line naming the size it needs (exit 0 — checks/m4.sh
/// drives exactly that case); otherwise the game runs until Esc/q, leaving
/// the terminal as it was.
fn run_terminal(cart: &Cartridge) {
    match crossterm::terminal::size() {
        Ok((cols, rows)) if cols >= term::MIN_COLS && rows >= term::MIN_ROWS => {}
        Ok((cols, rows)) => too_small(Some(format!("{cols}x{rows}"))),
        Err(_) => too_small(None),
    }
    term::run(cart).unwrap_or_else(|e| die(&format!("terminal failed: {e}")));
}

fn too_small(have: Option<String>) -> ! {
    match have {
        Some(h) => println!(
            "gb-cli: terminal too small: needs {}x{}, got {h}",
            term::MIN_COLS,
            term::MIN_ROWS
        ),
        None => println!(
            "gb-cli: terminal too small: needs {}x{} (terminal size unknown)",
            term::MIN_COLS,
            term::MIN_ROWS
        ),
    }
    process::exit(0);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut headless = false;
    let mut info = false;
    let mut serial = false;
    let mut frames: u32 = 4096; // Blargg's test ROMs run long: individual
                                // 11-op a,(hl) finishes by 2048 (M5b check
                                // passes no --frames); the all-in-one
                                // cpu_instrs.gb needs >3072 (stops at 10 at
                                // 2048, at 11 at 3072, all 11 + "Passed all
                                // tests" by 3584; GOAL's `--headless --serial`
                                // passes no --frames). 4096 = headroom.
    let mut screenshot: Option<String> = None;
    let mut rom: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "--headless" => headless = true,
            "--info" => info = true,
            "--serial" => serial = true,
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
        run_terminal(&cart);
        return;
    }
    let mut gb = Gb::new(&cart);
    for _ in 0..frames {
        gb.step(CYCLES_PER_FRAME);
    }
    if serial {
        // GOAL.md: `--serial` prints every byte the game sends to the
        // serial port (link cable) to stdout.
        use std::io::Write;
        let bytes = gb.take_serial();
        let mut out = std::io::stdout().lock();
        if let Err(e) = out.write_all(&bytes).and_then(|_| out.flush()) {
            die(&format!("serial output failed: {e}"));
        }
    }
    if let Some(path) = screenshot {
        let pixels: Vec<u8> = gb
            .frame_buffer()
            .iter()
            .map(|&s| term::SHADES[(s & 3) as usize].0)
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
