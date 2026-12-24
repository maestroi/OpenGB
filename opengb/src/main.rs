//! opengb — terminal Game Boy (DMG) frontend. M2: `--info ROM` prints the
//! cartridge header; M3: the headless end-to-end run
//! (`--headless --frames N --screenshot out.png ROM`); M4: the terminal UI
//! (no `--headless`: raw mode, half-block picture, status line, key map).
//! `--serial` (M5a) prints the link-cable bytes in headless mode; `--log`
//! (M7a) writes one Gameboy Doctor line per executed instruction to a file
//! (headless), with LY reading $90 in log mode only; `--dump-state` (M7b-2a)
//! writes `Mmu::debug_state` as key=value lines after the requested frames.

use std::{env, fs, process};

use gb_core::cartridge::Cartridge;
use gb_core::cpu::CpuState;
use gb_core::gb::{Gb, Observer, CYCLES_PER_FRAME};
use opengb::{battery, statefile, term};

fn die(msg: &str) -> ! {
    eprintln!("opengb: {msg}");
    process::exit(1);
}

/// `--load-state FILE`: read and validate the file, returning the payload.
/// The OGBS format itself (magic + version + atomic write) lives in
/// `opengb::statefile`, shared with the terminal's live F5/F9 (M2).
fn read_state_file(path: &str) -> Vec<u8> {
    statefile::read(std::path::Path::new(path))
        .unwrap_or_else(|e| die(&format!("--load-state {e}")))
}

/// `--save-state FILE`: write the state atomically — a temp file beside
/// it, then a rename — so a crash or a full disk never destroys the
/// previous state (GOAL "Conventions").
fn write_state_file(path: &str, payload: &[u8]) {
    statefile::write(std::path::Path::new(path), payload)
        .unwrap_or_else(|e| die(&format!("cannot write {path}: {e}")));
}

/// M2 `--info` (GOAL.md): title ($0134–$0143, colour flag excluded), type by
/// name, ROM/RAM sizes, header-checksum validity — one line per field.
fn print_info(cart: &Cartridge) {
    let kind = cart.type_name();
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

/// M4 terminal mode + T2 scale-to-fit (goal change: the ticket outranks
/// GOAL's one-line "needs 160x73" message): every terminal that can draw at
/// least one picture row plus the status row scales the picture to fit,
/// keeping the Game Boy's shape (1:1 at ≥160×73); only a terminal with no
/// drawable layout (no size, or under 1×2) gets one line (exit 0 —
/// checks/m4.sh's small-terminal gate drives the scaled path through
/// `openloop play ... ended`).
fn run_terminal(
    cart: &Cartridge,
    save: Option<battery::LoadedSave>,
    state: Option<Vec<u8>>,
    state_file: Option<std::path::PathBuf>,
) {
    match crossterm::terminal::size() {
        Ok((cols, rows)) if cols >= 1 && rows >= 2 => {
            // The size can come from a terminfo fallback with no terminal
            // behind it (piped stdio); only a real terminal answers /dev/tty.
            if std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open("/dev/tty")
                .is_ok()
            {
                match term::run(
                    cols,
                    rows,
                    term::Run {
                        cart,
                        save,
                        state,
                        state_file,
                    },
                ) {
                    Ok(()) => return,
                    Err(e) => die(&format!("terminal failed: {e}")),
                }
            }
            too_small(None);
        }
        Ok((cols, rows)) => too_small(Some(format!("{cols}x{rows}"))),
        Err(_) => too_small(None),
    }
}

fn too_small(have: Option<String>) -> ! {
    match have {
        Some(h) => println!("opengb: terminal too small: needs 1x2, got {h}"),
        None => println!("opengb: terminal size unknown — run opengb in a terminal"),
    }
    process::exit(0);
}

/// M7-move-prereq-1 `--input`: one `<frame> <0xMASK>` line per change —
/// decimal frame, hex `BTN_*` mask (0x prefix optional). Blank lines are
/// skipped; the mask is 0 before the first line and held until the next.
/// Entries are returned in frame order (stable for equal frames).
fn parse_input_script(text: &str) -> Result<Vec<(u32, u8)>, String> {
    let mut entries = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() != 2 {
            return Err(format!("line {}: expected \"<frame> <0xMASK>\"", n + 1));
        }
        if parts[0].is_empty() || !parts[0].bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("line {}: frame must be a decimal number", n + 1));
        }
        let frame: u32 = parts[0]
            .parse()
            .map_err(|_| format!("line {}: frame out of range", n + 1))?;
        let hex = parts[1]
            .strip_prefix("0x")
            .or_else(|| parts[1].strip_prefix("0X"))
            .unwrap_or(parts[1]);
        if hex.is_empty() || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("line {}: mask must be a hex number", n + 1));
        }
        let mask: u8 = u8::from_str_radix(hex, 16)
            .map_err(|_| format!("line {}: mask out of range (0x00-0xFF)", n + 1))?;
        entries.push((frame, mask));
    }
    entries.sort_by_key(|&(frame, _)| frame);
    Ok(entries)
}

/// M7a `--log`: one Gameboy Doctor line per executed instruction, before it
/// runs (GOAL "Gameboy Doctor" facts); `--serial` bytes stream through the
/// same observer so both flags can share one run.
struct CliObserver {
    log: Option<std::io::BufWriter<fs::File>>,
    serial: bool,
}

impl Observer for CliObserver {
    fn before_exec(&mut self, s: &CpuState, pc_mem: [u8; 4]) {
        if let Some(w) = self.log.as_mut() {
            use std::io::Write;
            let line = format!(
                "A:{:02X} F:{:02X} B:{:02X} C:{:02X} D:{:02X} E:{:02X} H:{:02X} L:{:02X} SP:{:04X} PC:{:04X} PCMEM:{:02X},{:02X},{:02X},{:02X}",
                s.a, s.f, s.b, s.c, s.d, s.e, s.h, s.l, s.sp, s.pc,
                pc_mem[0], pc_mem[1], pc_mem[2], pc_mem[3]
            );
            if let Err(e) = writeln!(w, "{line}") {
                die(&format!("log write failed: {e}"));
            }
        }
    }
    fn serial_byte(&mut self, b: u8) {
        if self.serial {
            use std::io::Write;
            let mut out = std::io::stdout().lock();
            if out.write_all(&[b]).and_then(|_| out.flush()).is_err() {
                die("serial output failed");
            }
        }
    }
}

/// M9 `--help`: the usage a person reads first; the flags and keys are
/// exactly the ones GOAL.md "How a person uses it" documents.
fn print_help() -> ! {
    println!(
        "opengb — play a Game Boy (DMG) ROM in your terminal\n\
         \n\
         usage: opengb [flags] ROM\n\
         \n\
         flags:\n\
         \x20 --info             print the cartridge header (title, type, sizes,\n\
         \x20                     checksum) and exit\n\
         \x20 --headless         run without a terminal\n\
         \x20 --frames N         frames to run headless (default 4096)\n\
         \x20 --screenshot PATH  save the final 160x144 screen as a PNG\n\
         \x20 --serial           print serial (link cable) bytes to stdout\n\
         \x20 --log FILE         write one Gameboy Doctor line per instruction\n\
         \x20 --dump-state PATH  write a key=value state report (pc, halted,\n\
         \x20                     ime, lcdc, ly, stat, vram/oam occupancy,\n\
         \x20                     MBC1 bank) after the requested frames\n\
         \x20 --input PATH       headless: apply `<frame> <0xMASK>` button
         \x20                     script lines (BTN_* mask, held until the
         \x20                     next line) before the named frame
         \x20 --save-state PATH headless: write a save state when the run
         \x20                     ends (atomic: a crash never destroys the
         \x20                     previous state)
         \x20 --load-state PATH start the game at a saved state's moment;
         \x20                     --frames and --input count from it
         \x20 --version          print the version and exit\n\
         \n\
         keys: arrows = Control Pad, X = A, Z = B, Enter = Start,\n\
         \x20     Backspace = Select; p: pause; F5: save state, F9: load state\n\
         \x20     (one per game, `<ROM name>.state` beside the ROM);\n\
         \x20     Esc or q quits."
    );
    process::exit(0)
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut headless = false;
    let mut info = false;
    let mut serial = false;
    let mut log_path: Option<String> = None;
    let mut frames: u32 = 4096; // Blargg's test ROMs run long: individual
                                // 11-op a,(hl) finishes by 2048 (M5b check
                                // passes no --frames); the all-in-one
                                // cpu_instrs.gb needs >3072 (stops at 10 at
                                // 2048, at 11 at 3072, all 11 + "Passed all
                                // tests" by 3584; GOAL's `--headless --serial`
                                // passes no --frames). 4096 = headroom.
    let mut screenshot: Option<String> = None;
    let mut dump_state: Option<String> = None;
    let mut save_state: Option<String> = None;
    let mut load_state: Option<String> = None;
    let mut input_path: Option<String> = None;
    let mut rom: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "--headless" => headless = true,
            "--info" => info = true,
            "--help" => print_help(),
            // The PLAN ruling's local release proof: the binary prints the
            // manifest's version (single-sourced in the root Cargo.toml).
            "--version" => {
                println!("opengb {}", env!("CARGO_PKG_VERSION"));
                process::exit(0);
            }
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
            "--log" => {
                i += 1;
                log_path = Some(
                    args.get(i)
                        .cloned()
                        .unwrap_or_else(|| die("--log needs a path")),
                );
            }
            "--dump-state" => {
                i += 1;
                dump_state = Some(
                    args.get(i)
                        .cloned()
                        .unwrap_or_else(|| die("--dump-state needs a path")),
                );
            }
            "--save-state" => {
                i += 1;
                save_state = Some(
                    args.get(i)
                        .cloned()
                        .unwrap_or_else(|| die("--save-state needs a path")),
                );
            }
            "--load-state" => {
                i += 1;
                load_state = Some(
                    args.get(i)
                        .cloned()
                        .unwrap_or_else(|| die("--load-state needs a path")),
                );
            }
            "--input" => {
                i += 1;
                input_path = Some(
                    args.get(i)
                        .cloned()
                        .unwrap_or_else(|| die("--input needs a path")),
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
    if input_path.is_some() && !headless {
        die("--input needs --headless");
    }
    if save_state.is_some() && !headless {
        die("--save-state needs --headless");
    }
    let rom_path = rom.unwrap_or_else(|| die("no ROM given — run `opengb --help` for usage"));
    let bytes =
        fs::read(&rom_path).unwrap_or_else(|e| die(&format!("cannot read {rom_path}: {e}")));
    let cart = Cartridge::load(&bytes)
        .unwrap_or_else(|e| die(&format!("not a supported cartridge ({rom_path}): {e:?}")));
    if info {
        print_info(&cart);
        return;
    }
    if !headless {
        run_terminal(
            &cart,
            battery::load(&cart, std::path::Path::new(&rom_path)),
            load_state.as_deref().map(read_state_file),
            // Goal 3 M2: F5/F9 use `<ROM name>.state` beside the ROM.
            Some(statefile::state_path(std::path::Path::new(&rom_path))),
        );
        return;
    }
    let input_script: Vec<(u32, u8)> = match &input_path {
        Some(path) => {
            let text = fs::read_to_string(path)
                .unwrap_or_else(|e| die(&format!("--input cannot read {path}: {e}")));
            parse_input_script(&text).unwrap_or_else(|e| die(&format!("--input {path}: {e}")))
        }
        None => Vec::new(),
    };
    let save = battery::load(&cart, std::path::Path::new(&rom_path));
    let mut gb = Gb::new(&cart);
    if let Some(initial) = save.as_ref().and_then(|s| s.initial.as_ref()) {
        let _ = gb.load_cart_ram(initial); // size already checked by battery::load
    }
    // Goal 3: `--load-state FILE` starts the game at that moment; the
    // state carries the cartridge RAM of that moment, so it lands after
    // the `.sav` load and the `.sav` written at the end is the restored
    // one (GOAL "Facts about the target"). `--frames` and `--input`
    // counts run from the loaded moment.
    if let Some(path) = &load_state {
        let payload = read_state_file(path);
        gb.load_state(&payload)
            .unwrap_or_else(|e| die(&format!("--load-state {path}: {e}")));
    }
    if log_path.is_some() || serial {
        // M7a `--log`: Gameboy Doctor lines (LY reads $90 in log mode only);
        // `--serial` streams through the same observer, so the take_serial
        // below then prints nothing extra.
        let mut ob = CliObserver { log: None, serial };
        if let Some(path) = &log_path {
            let file = fs::File::create(path)
                .unwrap_or_else(|e| die(&format!("cannot write {path}: {e}")));
            ob.log = Some(std::io::BufWriter::new(file));
            gb.set_log_mode();
        }
        gb.set_observer(Box::new(ob));
    }
    gb.mmu_mut().set_buttons(0); // mask 0 before the first script line
    let mut next_input = 0;
    for frame in 0..frames {
        // Apply every line naming this frame (or an earlier one) before it.
        while next_input < input_script.len() && input_script[next_input].0 <= frame {
            gb.mmu_mut().set_buttons(input_script[next_input].1);
            next_input += 1;
        }
        gb.step(CYCLES_PER_FRAME);
    }
    if std::env::var("OGB_DUMP").is_ok() {
        gb.mmu_mut().dump_cgb();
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
    // M7b-2a: state report captured before the drop, written after the
    // requested frames (like the screenshot).
    let dump_report: Option<String> = dump_state.as_ref().map(|_| gb.debug_state().render());
    if let (Some(path), Some(report)) = (&dump_state, &dump_report) {
        fs::write(path, report).unwrap_or_else(|e| die(&format!("cannot write {path}: {e}")));
    }
    // Goal 3: `--headless --save-state FILE` writes the state when the
    // run ends (GOAL "How a person uses it").
    if let Some(path) = &save_state {
        write_state_file(path, &gb.save_state());
    }
    // Pixels are copied out before the drop so the log file is flushed even
    // if a later error path exits the process. A colour game's picture is
    // the 15-bit RGB buffer expanded per cgb-acid2's formula; a grey one
    // keeps the shade LUT (GOAL "Conventions").
    let color_png = gb.color_frame().is_some();
    let pixels: Option<Vec<u8>> = screenshot.as_ref().map(|_| match gb.color_frame() {
        Some(rgb) => rgb
            .iter()
            .flat_map(|&c| {
                let (r, g, b) = gb_core::ppu::rgb8(c);
                [r, g, b]
            })
            .collect(),
        None => gb
            .frame_buffer()
            .iter()
            .map(|&s| term::SHADES[(s & 3) as usize].0)
            .collect(),
    });
    // M5: battery saves are written when the headless run ends.
    if let Some(s) = &save {
        battery::save(&s.path, gb.cart_ram())
            .unwrap_or_else(|e| die(&format!("cannot write {}: {e}", s.path.display())));
    }
    drop(gb); // flushes the log file before anything else can exit the process
    if let (Some(path), Some(pixels)) = (screenshot, pixels) {
        let file =
            fs::File::create(&path).unwrap_or_else(|e| die(&format!("cannot write {path}: {e}")));
        let mut enc = png::Encoder::new(file, 160, 144);
        enc.set_color(if color_png {
            png::ColorType::Rgb
        } else {
            png::ColorType::Grayscale
        });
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
