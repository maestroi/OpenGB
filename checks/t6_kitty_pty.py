#!/usr/bin/env python3
"""t6_kitty_pty.py — the T6 test's pty: a raw terminal answering with the
exact bytes real kitty 0.32.2 gave when probed from inside a real kitty
window (dumped 2026-12-19, /tmp/opencode/t6diag.txt): the APC query action
gets `ESC_Gi=31;OK ESC \\` + DA1 `ESC[?62;c` (graphics-protocol.rst "Querying
support"; kitty's own DA1 answer, not the `?62;22c` a guess would give),
CSI 14t the pixel window, CSI 16t the cell size. Same argv/commands as
checks/t4_kitty_pty.py (COLS ROWS PXW PXH CELLW CELLH BIN ROM; stdin:
key <hex> / resize / quit) — the child's raw output goes to stdout.

The difference from t4_kitty_pty.py is the answers' exact bytes; the T6
fault it exposes is in the stream the program writes (the image ids it
deletes and retransmits), which only a real kitty shows."""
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
ANSWER_PROBE = b"\x1b_Gi=31;OK\x1b\\\x1b[?62;c"  # real kitty's own answers
ANSWER_DA1 = b"\x1b[?62;c"  # real kitty's DA1: no level code 4 (not sixel)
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
            while True:  # a bare DA1 (sixel rung) gets real kitty's answer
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
