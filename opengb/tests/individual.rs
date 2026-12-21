//! M5b ground truth: all 11 individual CPU test ROMs must print `Passed`
//! over the serial port with the default headless frames (the M5b check in
//! PLAN.md passes no --frames). Expected strings are the ROMs' own —
//! `strings` on each ROM contains "Passed"/"Failed" — not this project's
//! output. Skipped when the ROMs have not been fetched (checks/fetch-test-
//! roms.sh).

use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_opengb")
}

macro_rules! individual_test {
    ($name:ident, $rom:expr) => {
        #[test]
        fn $name() {
            let rom = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../test-roms/cpu_instrs/individual/",
                $rom
            );
            if !std::path::Path::new(rom).exists() {
                eprintln!("skip: {rom} missing — run checks/fetch-test-roms.sh");
                return;
            }
            let out = Command::new(bin())
                .args(["--headless", "--serial", rom])
                .output()
                .expect("run opengb");
            assert!(
                out.status.success(),
                "opengb failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
            assert!(
                stdout.contains("Passed"),
                "expected the ROM's 'Passed' over serial, got: {stdout:?}"
            );
            assert!(
                !stdout.contains("Failed"),
                "the ROM reported a failure: {stdout:?}"
            );
        }
    };
}

individual_test!(special, "01-special.gb");
individual_test!(interrupts, "02-interrupts.gb");
individual_test!(op_sp_hl, "03-op sp,hl.gb");
individual_test!(op_r_imm, "04-op r,imm.gb");
individual_test!(op_rp, "05-op rp.gb");
individual_test!(ld_r_r, "06-ld r,r.gb");
individual_test!(jr_jp_call_ret_rst, "07-jr,jp,call,ret,rst.gb");
individual_test!(misc_instrs, "08-misc instrs.gb");
individual_test!(op_r_r, "09-op r,r.gb");
individual_test!(bit_ops, "10-bit ops.gb");
individual_test!(op_a_hl, "11-op a,(hl).gb");
