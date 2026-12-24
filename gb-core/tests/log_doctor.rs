//! M7 ground truth: the instruction log gb-core emits through the Observer
//! (the same path `--log` drives) must be identical to the gameboy-doctor
//! reference logs for every individual cpu_instrs ROM, line for line, until
//! the reference runs out. Rules copied from gameboy-doctor's compare: each
//! line is stripped and cut to 73 chars, compared case-insensitively; line 1
//! must equal its INITIAL_STATE registers; the reference running out = SUCCESS;
//! our side running out first = failure. The reference logs come from the MIT
//! gameboy-doctor clone in git-ignored test-roms/ (truth/zipped/cpu_instrs/
//! N.zip) — never recorded from this project's own output. Skipped when the
//! ROM or the clone is absent (checks/fetch-test-roms.sh + clone).

use std::cell::RefCell;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::Command;
use std::rc::Rc;

use gb_core::cartridge::Cartridge;
use gb_core::cpu::CpuState;
use gb_core::gb::{Gb, Observer, CYCLES_PER_FRAME};

/// gameboy-doctor INITIAL_STATE registers (line 1; PCMEM is not checked).
const INITIAL_STATE: &str = "A:01 F:B0 B:00 C:13 D:00 E:D8 H:01 L:4D SP:FFFE PC:0100";

struct Shared {
    truth: BufReader<File>,
    line_no: u64,
    done: bool,                              // reference exhausted → SUCCESS (doctor)
    mismatch: Option<(u64, String, String)>, // (line, ours, truth)
    prev_ours: String,
}

struct Cmp {
    shared: Rc<RefCell<Shared>>,
}

impl Observer for Cmp {
    fn before_exec(&mut self, s: &CpuState, pc_mem: [u8; 4]) {
        let mut sh = self.shared.borrow_mut();
        if sh.done || sh.mismatch.is_some() {
            return;
        }
        let mut t = String::new();
        match sh.truth.read_line(&mut t) {
            Ok(0) => {
                sh.done = true;
                return;
            }
            Ok(_) => {}
            Err(e) => panic!("read truth log: {e}"),
        }
        sh.line_no += 1;
        let n = sh.line_no;
        // Same format as opengb's CliObserver (verified byte-identical to
        // tools/trace, which is byte-identical to the 02/03 reference logs).
        let ours = format!(
            "A:{:02X} F:{:02X} B:{:02X} C:{:02X} D:{:02X} E:{:02X} H:{:02X} L:{:02X} SP:{:04X} PC:{:04X} PCMEM:{:02X},{:02X},{:02X},{:02X}",
            s.a, s.f, s.b, s.c, s.d, s.e, s.h, s.l, s.sp, s.pc,
            pc_mem[0], pc_mem[1], pc_mem[2], pc_mem[3]
        );
        let t_trim = t.trim();
        let o73: String = ours.chars().take(73).collect();
        let t73: String = t_trim.chars().take(73).collect();
        let ok = if n == 1 {
            let regs = |line: &str| -> String {
                line.split(' ')
                    .filter(|kv| !kv.starts_with("PCMEM:"))
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            regs(&o73).to_lowercase() == INITIAL_STATE.to_lowercase()
        } else {
            o73.to_lowercase() == t73.to_lowercase()
        };
        if !ok {
            sh.mismatch = Some((n, ours, t_trim.to_string()));
            return;
        }
        sh.prev_ours = ours;
    }
    fn serial_byte(&mut self, _b: u8) {}
}

fn doctor_check(n: u32, rom: &str) {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let rom_path = format!("{manifest}/../test-roms/cpu_instrs/individual/{rom}");
    let doctor = format!("{manifest}/../test-roms/gameboy-doctor");
    let zip = format!("{doctor}/truth/zipped/cpu_instrs/{n}.zip");
    let truth_log = format!("{doctor}/truth/unzipped/cpu_instrs/{n}.log");
    if !Path::new(&rom_path).exists() || !Path::new(&zip).exists() {
        eprintln!("skip: {rom} or gameboy-doctor truth missing — run checks/fetch-test-roms.sh and clone gameboy-doctor into test-roms/");
        return;
    }
    if !Path::new(&truth_log).exists() {
        let st = Command::new("python3")
            .args([
                "-m",
                "zipfile",
                "-e",
                &zip,
                &format!("{doctor}/truth/unzipped/cpu_instrs"),
            ])
            .status()
            .expect("python3 -m zipfile");
        assert!(st.success(), "unzipping {n}.zip failed");
    }
    let bytes = std::fs::read(&rom_path).expect("read rom");
    let cart = Cartridge::load(&bytes).expect("load cart");
    // gameboy-doctor's truth (and INITIAL_STATE) is the DMG post-boot state,
    // so these DMG-era CPU ROMs run in forced DMG mode regardless of the CGB
    // flag in their header.
    let mut gb = Gb::new_dmg(&cart);
    gb.set_log_mode(); // LY reads $90, as in --log mode
    let shared = Rc::new(RefCell::new(Shared {
        truth: BufReader::new(File::open(&truth_log).expect("open truth log")),
        line_no: 0,
        done: false,
        mismatch: None,
        prev_ours: String::new(),
    }));
    let handle = Rc::clone(&shared);
    gb.set_observer(Box::new(Cmp { shared: handle }));
    // Same stepping as the CLI headless loop. Budget: every individual prints
    // "Passed" by 4096 frames (M5b); 8192 leaves headroom for the reference
    // running past it.
    const MAX_FRAMES: u32 = 8192;
    let mut frames = 0;
    while frames < MAX_FRAMES {
        gb.step(CYCLES_PER_FRAME);
        frames += 1;
        if shared.borrow().done || shared.borrow().mismatch.is_some() {
            break;
        }
    }
    let sh = shared.borrow();
    if let Some((line, ours, truth)) = &sh.mismatch {
        panic!(
            "{rom}: log differs from gameboy-doctor truth at line {line}\n  prev: {}\n  OURS:  {ours}\n  TRUTH: {truth}",
            sh.prev_ours
        );
    }
    assert!(
        sh.done,
        "{rom}: reference still had lines after {MAX_FRAMES} frames ({} logged) — log ended early",
        sh.line_no
    );
    eprintln!("{rom}: matched all {} reference lines", sh.line_no);
}

macro_rules! doctor_test {
    ($name:ident, $n:expr, $rom:expr) => {
        #[test]
        fn $name() {
            doctor_check($n, $rom);
        }
    };
}

doctor_test!(special, 1, "01-special.gb");
doctor_test!(interrupts, 2, "02-interrupts.gb");
doctor_test!(op_sp_hl, 3, "03-op sp,hl.gb");
doctor_test!(op_r_imm, 4, "04-op r,imm.gb");
doctor_test!(op_rp, 5, "05-op rp.gb");
doctor_test!(ld_r_r, 6, "06-ld r,r.gb");
doctor_test!(jr_jp_call_ret_rst, 7, "07-jr,jp,call,ret,rst.gb");
doctor_test!(misc_instrs, 8, "08-misc instrs.gb");
doctor_test!(op_r_r, 9, "09-op r,r.gb");
doctor_test!(bit_ops, 10, "10-bit ops.gb");
doctor_test!(op_a_hl, 11, "11-op a,(hl).gb");
