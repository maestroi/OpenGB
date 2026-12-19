#!/usr/bin/env python3
"""t4_kitty_pty.py — the T4 test's pty: a raw terminal that answers the kitty
graphics protocol's documented probe the way kitty does (the APC query action
`a=q` plus DA1, CSI 14t with the window's pixel size, CSI 16t with the cell
size — graphics-protocol.rst "Querying support and available transmission
mediums"). Used by `cargo test -p gb-cli --test t4_kitty`; also drivable by
hand.

argv: COLS ROWS PXW PXH CELLW CELLH BIN ROM   (initial window; PXW/PXH are the
pixel window answered to CSI 14t, CELLW/CELLH the cell answered to CSI 16t)

stdin commands (one per line):
  key <hex>                        write bytes to the terminal (a key press)
  resize COLS ROWS PXW PXH         TIOCSWINSZ (the child gets SIGWINCH) and
                                   answer later CSI 14t queries with the new
                                   pixel window
  quit                             tear the pty down

The child's raw output goes to stdout, unmodified."""
import fcntl
import os
import pty
import select
import struct
import sys
import termios

Q_APC = b"a=q,"
Q_DA1 = b"\x1b[c"
Q_14T = b"\x1b[14t"
Q_16T = b"\x1b[16t"
ANSWER_PROBE = b"\x1b_Gi=31;OK\x1b\\\x1b[?62;22c"
ANSWER_DA1 = b"\x1b[?62;22c"  # no level code 4: not sixel
QUERIES = (Q_APC, Q_DA1, Q_14T, Q_16T)


def tail_carry(scan):
    """The longest suffix of scan that is a proper prefix of a query — those
    bytes may complete into a query on the next read. A complete (answered)
    query is never carried, so it is never answered twice."""
    for k in range(min(8, len(scan)), 0, -1):
        sfx = scan[-k:]
        if any(q.startswith(sfx) for q in QUERIES) and sfx not in QUERIES:
            return sfx
    return b""


def main():
    cols, rows, pxw, pxh, cellw, cellh = (int(x) for x in sys.argv[1:7])
    binp, rom = sys.argv[7], sys.argv[8]
    master, slave = pty.openpty()
    fcntl.ioctl(master, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, 0, 0))
    pid = os.fork()
    if pid == 0:
        os.setsid()
        os.close(master)
        fcntl.ioctl(slave, termios.TIOCSCTTY, 0)
        os.dup2(slave, 0)
        os.dup2(slave, 1)
        os.dup2(slave, 2)
        if slave > 2:
            os.close(slave)
        os.execv(binp, [binp, rom])
    os.close(slave)

    out = sys.stdout.buffer
    carry = b""  # a query split across reads: its bytes, only while incomplete
    probe_answered = False
    phase = (pxw, pxh)
    while True:
        r, _, _ = select.select([master, sys.stdin.fileno()], [], [], 0.05)
        if master in r:
            try:
                data = os.read(master, 1 << 16)
            except OSError:
                data = b""
            if not data:  # the child exited
                break
            out.write(data)
            out.flush()
            scan = carry + data
            answers = b""
            if not probe_answered and Q_APC in scan:
                answers += ANSWER_PROBE
                probe_answered = True
            i = 0
            while True:  # answer every 14t (a resize re-queries) with the phase
                j = scan.find(Q_14T, i)
                if j < 0:
                    break
                answers += b"\x1b[4;%d;%dt" % (phase[1], phase[0])
                i = j + len(Q_14T)
            i = 0
            while True:
                j = scan.find(Q_16T, i)
                if j < 0:
                    break
                answers += b"\x1b[6;%d;%dt" % (cellh, cellw)
                i = j + len(Q_16T)
            i = 0
            while True:  # a bare DA1 (sixel rung) gets a non-sixel answer
                j = scan.find(Q_DA1, i)
                if j < 0:
                    break
                answers += ANSWER_DA1
                i = j + len(Q_DA1)
            if answers:
                os.write(master, answers)
            carry = tail_carry(scan)
        if sys.stdin.fileno() in r:
            line = sys.stdin.readline()
            if not line:
                break
            cmd = line.split()
            if not cmd:
                continue
            if cmd[0] == "key" and len(cmd) > 1:
                os.write(master, bytes.fromhex(cmd[1]))
            elif cmd[0] == "resize" and len(cmd) == 5:
                c, r, pw, ph = (int(x) for x in cmd[1:])
                cols, rows = c, r
                phase = (pw, ph)
                fcntl.ioctl(
                    master, termios.TIOCSWINSZ, struct.pack("HHHH", r, c, 0, 0)
                )
            elif cmd[0] == "quit":
                break
    try:
        os.kill(pid, 15)
    except ProcessLookupError:
        pass
    _, status = os.waitpid(pid, 0)
    os._exit(os.waitstatus_to_exitcode(status))


if __name__ == "__main__":
    main()
