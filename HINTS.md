# HINTS

## M7b-2

### (1) Root cause

`gb-core/src/mmu.rs:525-534` — the `$FF02` (SC) arm of `Mmu::write` acts on the
SC write itself:

```rust
self.io[o] = v;
if v & 0x80 != 0 {
    self.serial_out.push(self.io[0x01]); // line 531: byte leaves at once
    self.io[0x0F] |= 0x08;               // line 532: IF bit 3 at once
}
```

It never clears SC bit 7, so the transfer looks permanently in flight. Tobu's
init/handler writes `SC=$80` (external clock, bit 0 = 0) at `$01BC`/`$351E`
(NOTES.md `M7b-2b diagnosis`, lines 628/630), so every re-arm re-fires the
serial interrupt before main code runs. Probe evidence (NOTES.md:628): at
60/300/600 frames `pc=006B halted=false ime=false lcdc=C0 vram_nonzero=0
oam_nonzero=0 rom_bank=0001`, 600-frame screenshot `#FFFFFF 23040 / shades: 1`.
Not `ppu.rs` (LCDC=$C0, STAT modes cycle — rendering downstream of empty
VRAM/OAM) and not MBC1 (bank never leaves 1 because main code never reaches
the bank-switch trampoline). Fix only `gb-core/src/mmu.rs`; no `gb.rs` edit
is needed (see below).

### (2) Exact edit — `gb-core/src/mmu.rs` only

No `gb.rs` change: every tick path funnels through `tick_partial`
(`tick()` at mmu.rs:562 wraps it; gb.rs calls it per instruction at
169/177 and via `tick(4)` halt / `tick(8)`/`tick(12)` interrupt-service at
150/156/237/245/255). Put the countdown at the top of `tick_partial`'s
per-cycle loop and it inherits the per-step interleave.

**Struct** (after `serial_out`, mmu.rs:44) / **init** (after
`serial_out: Vec::new()`, mmu.rs:135):

```rust
serial: Option<(u32, u8)>, // Some((cycles_left, SB captured)); 0 = external: never counts down
serial_queue: Vec<u8>,     // SB writes while active; chained on completion
```

```rust
serial: None,
serial_queue: Vec::new(),
```

**SB arm** — before: `0x01 => self.io[o] = v, // SB holds the character`

```rust
0x01 => {
    if self.serial.is_some() {
        self.serial_queue.push(v);
    }
    self.io[o] = v;
}
```

**SC arm** — before: the 9-line block at mmu.rs:525-534 quoted in (1).

```rust
0x02 => {
    self.io[o] = v;
    if v & 0x80 == 0 {
        self.serial = None;
        self.serial_queue.clear();
    } else if self.serial.is_none() {
        self.serial = Some((if v & 1 != 0 { 4096 } else { 0 }, self.io[0x01]));
    }
    // bit 7 set while active: a level, not an edge — no restart.
}
```

Semantics: bit 7 set + idle starts a transfer capturing SB (no byte, no IF,
SC bit 7 stays set); bit 7 clear cancels any pending transfer; bit 7 set
after a clear is a fresh start ("re-arm" = clear-then-write, not a
mid-flight rewrite). Internal (`bit 0 = 1`) counts down 4096; external
(`bit 0 = 0`) stores `0` and never counts down.

**`tick_partial`** — insert at the top of `for _ in 0..cycles` (mmu.rs:571):

```rust
if let Some((mut left, byte)) = self.serial.take() {
    if left == 0 {
        self.serial = Some((0, byte)); // external: stays in flight
    } else {
        left -= 1;
        if left == 0 {
            self.serial_out.push(byte);
            self.io[0x0F] |= 0x08;
            if self.serial_queue.is_empty() {
                self.io[0x02] &= !0x80;
            } else {
                let next = self.serial_queue.remove(0);
                self.io[0x01] = next;
                self.serial = Some((4096, next));
            }
        } else {
            self.serial = Some((left, byte));
        }
    }
}
```

`serial.take()` makes the completion/queue writes borrow-clean; completion
lands on exactly the 4096th tick (`tick(4095)` = nothing, `tick(1)` = done).

**Tests** (same increment): new `gb-core/tests/serial_timing.rs` driving
`Mmu` directly (`write`/`tick`/`io_get`/`take_serial`, clear IF first with
`write(0xFF0F, 0x00)`), six tests, all red on the old code:

1. `internal_transfer_completes_after_4096_cycles` — `$81`: nothing/IF 0/SC
   bit 7 set after write, after `tick(4095)`; byte + IF bit 3 + SC bit 7
   clear after `tick(1)`.
2. `external_transfer_never_completes_alone` — `$80`, `tick(100_000)`: no
   byte, no IF, SC bit 7 still set.
3. `clearing_sc_bit7_cancels_pending_transfer` — `$81`, `tick(100)`,
   write `0x01`, `tick(10_000)`: nothing, no IF.
4. `cancelling_then_rearming_restarts_transfer` — `$81`, `tick(4000)`, clear,
   SB=`'B'`, `$81`, `tick(96)` nothing, `tick(3999)` nothing, `tick(1)` only
   `'B'` + IF.
5. `sc_write_with_bit7_set_does_not_restart_in_flight_transfer` — `$83`,
   `tick(4000)`, rewrite `$83`, `tick(96)`: `'A'` + IF (no restart).
6. `successive_internal_transfers_stay_in_order` — `'a'`, `$81`, `tick(4096)`,
   `'b'`, `$81`, `tick(4096)`: `take_serial() == b"ab"`.

Also update the three existing tests in `gb-core/tests/serial.rs` to
`tick(4096)` after each `$81` (they currently expect instant emission).

### (3) Verification

```sh
cargo test -q -p gb-core --test serial_timing --test serial
# expect: serial_timing 6 passed; serial 3 passed

cargo test -q -p gb-core --test serial_timing   # red on old code, green after
./verify.sh
# expect: verify.sh: all checks passed.

# regressions (attempt evidence):
./checks/run-mooneye.sh test-roms/mooneye/acceptance/timer/*.gb \
  test-roms/mooneye/acceptance/interrupts/*.gb test-roms/mooneye/acceptance/oam_dma/*.gb
# expect: 17 PASS, 0 FAIL
cargo run -q -p opengb -- --headless --serial test-roms/mem_timing.gb | tail -1
# expect: Passed all tests
cargo build --release -p opengb &&
  ./target/release/opengb --headless --frames 600 --screenshot /tmp/opencode/tobu.png roms/tobu.gb &&
  ./target/release/opengb --headless --frames 600 --dump-state /tmp/opencode/tobu-dump-600.txt roms/tobu.gb
# expect after fix: dump shows vram_nonzero>0 and rom_bank != 0001 (attempts: vram_nonzero=1576, rom_bank=0009)

# PLAN check, verbatim:
curl -fsSL -o /tmp/opencode/tobu-ref.bmp https://raw.githubusercontent.com/gbdev/database/master/entries/tobutobugirl/screenshot1.bmp &&
cargo build --release -p opengb &&
./target/release/opengb --headless --frames 600 --screenshot /tmp/opencode/tobu.png roms/tobu.gb &&
python3 -c "from PIL import Image; Image.open('/tmp/opencode/tobu-ref.bmp').convert('RGB').save('/tmp/opencode/tobu-ref.png')" &&
python3 checks/png.py grey /tmp/opencode/tobu-ref.png /tmp/opencode/tobu-ref-grey.png &&
python3 checks/png.py cmp /tmp/opencode/tobu.png /tmp/opencode/tobu-ref-grey.png | grep -q '^identical' &&
./verify.sh
# expect: grep succeeds (identical) and verify.sh: all checks passed.
```

If `serial_timing` + Mooneye + mem_timing pass and the 600 dump shows
`vram_nonzero>0`/`rom_bank=0009` but the `cmp` still fails, run the
smallest experiment: `./target/release/opengb --headless --frames 1600
--screenshot /tmp/opencode/tobu-1600.png roms/tobu.gb` and `cmp` it the
same way. Prior attempts (`.git/openloop-attempt-20261222-063846…`,
`-070038…`, dropped, not in HEAD) found the title scene only at ~1500–1600
frames with a minimum 166 px diff (animated cat) — i.e. 600 frames is the
logos scene on a correct build. That outcome means the serial fix landed
and the 600-frame leg is a game-phase premise problem for the lead, not a
reason to tweak serial/PPU/MBC1. Conversely, `vram_nonzero=0 rom_bank=0001`
after the edit means the countdown was not landed (most likely in `tick()`
only, or SC still emitting immediately).

### (4) Pitfalls / dead ends (NOTES.md)

- **Do not restart on every bit-7-set SC write.** Attempt 3's strict
  re-arm-restart broke Mooneye (only `34` sent). Bit 7 is a level: only
  idle → active starts, clear cancels, clear-then-write re-arms.
- **Do not drop the SB queue.** Mooneye's harness writes the next byte
  ~1232 cycles into a 4096-cycle transfer; ignoring in-flight SB writes
  (or SC writes entirely, attempt 2's model) breaks Mooneye serial.
  Attempt 2's `serial_active`-ignore-everything SC arm also failed to
  cancel on clear.
- **Do not put the countdown in `gb.rs`'s `run_one` or in `tick()` only**
  — halt (4-cycle) and interrupt-service (8+12) ticks and deferred
  pending chunks would skip it. `tick_partial` covers all.
- **Do not diagnose Tobu with `--headless --log`**: log-mode LY reads
  `$90`, so the wait at `$34DD` (`CP $91`) spins forever (3,956,862 lines,
  only the first 25,814 reach `$34D1`). `--dump-state` (raw LY) is
  authoritative (NOTES.md:628, 630).
- **Do not chase PPU/MBC1 or the LY drift**: `ly=00/03/07` at 60/300/600
  is per-frame instruction overshoot; STAT modes cycle and dmg-acid2/libbet
  dumps show the same (NOTES.md:629). MBC1 bank stays 1 only because main
  code never runs.
- **Do not weaken the check**: no non-blank substitute, no re-recording
  `screenshot1.bmp` (the `grey` conversion is verified, wiki: Acceptance
  Checks). `verify.sh` green alone does not prove real-game drawing
  (DIRECTION.md Watch; attempts 1–3 failed on unrelated `t1_term` at
  30 s) — judge by `serial_timing`, the Mooneye/mem_timing runs, and the
  Tobu dump/screenshot above.
