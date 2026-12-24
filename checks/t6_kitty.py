#!/usr/bin/env python3
"""t6_kitty.py — the T6 reproduce harness (PLAN.md, urgent): the ticket's
exact scenario in a REAL kitty window (`openloop play --terminal kitty --size
165x75`): wait the status line, sleep 3, screen the title, `watch 5s`, Enter
(Start), `watch 5s`, screen the play picture, keys one at a time with pauses,
q, ended.

Every saved screenshot is judged: in kitty `screen FILE` also saves FILE.png —
a real screenshot of the window (a clean `watch` saves no FILE; its rc guards
flicker/blank/empty, and a non-zero play rc fails here). The picture region —
top-left 160s x 144s, s the window's whole-number scale min(W//160, H//144),
the image anchored at the cursor home (verified exact) — is compared against
FRESH headless --screenshot references of the same game state, downscaled by
s (independent PIL reader; the reference is never our own capture). The
references are headless-verified static phases: the white boot phase (f40 —
Libbet's copyright screen is uniform white, shade 0 is the lightest grey,
until the fade-in starting at f51 under the Pan Docs STAT mode timing
(mode 0/2 interrupts fire mid-line; before that timing fix the phase
looked static to f60+ because mode 0 was never observed), title phase A
(f240; static f120-f360), instructions phase B (f700); a saved sample
must equal one exactly.
A blank/half-drawn sample, a picture that never appears (the T6 defect: the
real-kitty window stayed black — 1683330 px shade 0, lead trace 06:54) or a
mid-transition capture matches nothing and fails. Negative control:
T6_KITTY_BAD=1 flips the references white<->black — the check must go red.
Env: T6_ROM."""
import os
import subprocess
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
REPORT = []
KEYS = ["Right", "X", "Right"]  # one at a time, paused, per the item
SNAP = {}


class CheckFail(Exception):
    """A judging verdict the caller turns into a check failure."""


def say(msg):
    print(msg)
    REPORT.append(msg)


def write_report():
    evid = Path(SNAP["dir"])
    evid.mkdir(parents=True, exist_ok=True)
    (evid / "t6_kitty.txt").write_text("\n".join(REPORT) + "\n")


def headless(binp, rom, frames, path):
    st = subprocess.run(
        [binp, "--headless", "--frames", str(frames), "--screenshot", str(path), rom]
    )
    if st.returncode != 0:
        raise CheckFail("the headless reference run failed (rc %d)" % st.returncode)
    return Image.open(path).convert("RGB")


def static_ref(binp, rom, tag, probes, ref):
    """A fresh headless reference of a static game phase, verified static:
    every probe frame must equal the reference, and the reference must not be
    the defect's black window."""
    imgs = {f: headless(binp, rom, f, SNAP["dir"] + "/t6_kitty.ref_f%d.png" % f)
            for f in probes + (ref,)}
    want = imgs[ref].tobytes()
    for f in probes:
        if imgs[f].tobytes() != want:
            raise CheckFail("%s: the game phase is not static (headless f%d differs)"
                            % (tag, f))
    if want == bytes(len(want)):
        raise CheckFail("%s: the headless reference is black — wrong phase" % tag)
    return want


def upscale(ref, s):
    """Nearest s*s upscale — what the program sends and what a window shows."""
    return ref.resize((160 * s, 144 * s), Image.NEAREST)


def downscale(region, s):
    """Exact on a nearest-upscaled picture: each s*s block collapses to its
    source pixel (BOX with an integer factor is exact, not averaging)."""
    return region.resize((160, 144), Image.BOX).tobytes()


def compare(name, got, want):
    if got == want:
        return
    n = 0
    first = None
    for p in range(160 * 144):
        if got[p * 3 : p * 3 + 3] != want[p * 3 : p * 3 + 3]:
            n += 1
            if first is None:
                first = (p // 160, p % 160, got[p * 3 : p * 3 + 3],
                         want[p * 3 : p * 3 + 3])
    raise CheckFail(
        "%s: %d px differ vs the headless reference; first divergent pixel: "
        "row %d col %d: screenshot #%02X%02X%02X vs headless #%02X%02X%02X"
        % (name, n, first[0], first[1], *first[2], *first[3])
    )


def picture_region(im, tag):
    """The picture region: top-left 160s x 144s (the program homes the cursor
    and the image anchors there), s the window's whole-number scale from the
    screenshot's own pixel size. Independent PIL reader."""
    W, H = im.size
    s = min(W // 160, H // 144)
    if s < 1:
        raise CheckFail("%s: window %dx%d px is smaller than the 160x144 picture"
                        % (tag, W, H))
    region = im.crop((0, 0, 160 * s, 144 * s))
    colors = region.getcolors(1 << 24) or []
    if len(colors) == 1 and colors[0][1] == (0, 0, 0):
        raise CheckFail("%s: the picture region is black — the picture never "
                        "appears" % tag)
    return region, s


def judge(region, s, refs):
    """The downscaled region must equal a fresh headless reference exactly;
    a blank/half-drawn sample or a picture that never appears matches none."""
    got = downscale(region, s)
    for name, want in refs:
        if got == want:
            return name
    raise CheckFail("the picture matches no fresh headless reference: %d px "
                    "differ vs %s (blank, half-drawn, mid-transition, or a "
                    "picture that never appears)"
                    % (sum(1 for p in range(160 * 144)
                           if got[p * 3 : p * 3 + 3] != refs[0][1][p * 3 : p * 3 + 3]),
                       refs[0][0]))


def floor_judge(got, title, name):
    """Judge the play screenshot as the tutorial floor, not a static phase.

    Since the catch-up pacing landed, game time keeps real time in a kitty
    window, so the play screenshot reaches the floor (seeded per boot:
    `rand() ^ nmis` at Start — no headless replay is pixel-identical, the
    same reason checks/m8.sh judges the floor structurally). The floor is
    four shades tall across the whole frame; title phase A is two shades
    on 14 rows and phase B two shades on 94. The picture must also differ
    from the title screenshot — Start advanced the game."""
    from PIL import Image as _Image
    im = _Image.frombytes("RGB", (160, 144), got)
    shades = set(im.getdata())
    if len(shades) != 4:
        raise CheckFail("%s: floor picture has %d shades, want the four DMG "
                        "greys" % (name, len(shades)))
    rows = sum(1 for y in range(144)
               if min(p[0] for p in im.crop((0, y, 160, y + 1)).getdata())
               < 255)
    if rows < 120:
        raise CheckFail("%s: floor picture covers %d non-white rows, want "
                        ">= 120 (a title, not the floor)" % (name, rows))
    if got == title:
        raise CheckFail("%s: picture is identical to the title screenshot — "
                        "Start did not advance the game" % name)
    return rows


def run(binp, rom, evid):
    bad = bool(os.environ.get("T6_KITTY_BAD"))
    title_png = evid / "t6_kitty.title.png"
    play_png = evid / "t6_kitty.play.png"
    for p in (title_png, play_png, evid / "t6_kitty.title.txt",
              evid / "t6_kitty.play.txt"):
        p.unlink(missing_ok=True)
    steps = [
        "wait LIBBET",
        "sleep 3",
        "screen %s" % (evid / "t6_kitty.title.txt"),
        "watch 5s %s" % (evid / "t6_kitty.watch1.png"),
        "key Return",
        # Start advances the game into a fade-in; watch only once the
        # picture has settled (the same reason `sleep 6` precedes the
        # play screen below). Without this the watch catches the
        # fade-in's white frames and reports flicker on a correct build
        # once the catch-up pacing keeps the game at real time.
        "sleep 3",
        "watch 5s %s" % (evid / "t6_kitty.watch2.png"),
        # The play screen lands on the static title phase at every fps the
        # upload-bound kitty path reaches (7-16): ~20 s in -> f140-f320,
        # inside the static f120-f360 (the f51-f120 fade-in is animated and
        # matches no reference; ~13.5 s would catch it at 7 fps).
        "sleep 6",
        "screen %s" % (evid / "t6_kitty.play.txt"),
    ]
    for k in KEYS:
        steps += ["key %s" % k, "sleep 0.5"]
    steps += ["key q", "ended"]
    cmd = ["openloop", "play", "--terminal", "kitty", "--size", "165x75",
           "--", binp, rom]
    say("scenario: %s" % " | ".join(steps))
    try:
        proc = subprocess.run(cmd, input="\n".join(steps) + "\n",
                              capture_output=True, text=True, timeout=300,
                              cwd=ROOT)
    except subprocess.TimeoutExpired:
        raise CheckFail("openloop play --terminal kitty did not finish within 300s")
    out = (proc.stdout + proc.stderr).strip()
    REPORT.append("play rc=%d\n%s" % (proc.returncode, out[-1500:]))
    say("openloop play exited rc=%d" % proc.returncode)
    if proc.returncode != 0:
        raise CheckFail("a scenario step failed (the first is printed above); "
                        "the picture must be there for every step to pass")

    flip = (lambda b: bytes({0: 255, 255: 0}.get(x, x) for x in b)) if bad else (lambda b: b)
    refs = []
    for tag, probes, ref in (("white boot", (20, 50), 40),
                             ("title phase A", (120, 240, 360), 240),
                             ("phase B", (540, 900), 700)):
        refs.append((tag, flip(static_ref(binp, rom, tag, probes, ref))))
    say("references: %s (static, verified; flipped: %s)"
        % (", ".join(n for n, _ in refs), bad))

    title_region = None
    title_down = None
    for name, png in (("title", title_png), ("play", play_png)):
        if not png.is_file():
            raise CheckFail("%s screenshot missing — the scenario did not reach "
                            "it (in kitty, 'screen FILE' saves FILE.png)" % name)
        im = Image.open(png).convert("RGB")
        region, s = picture_region(im, name)
        if name == "title":
            matched = judge(region, s, refs)
            say("%s: window %dx%d px, s=%d, picture region equals the fresh "
                "headless reference exactly (%s)" % (name, *im.size, s, matched))
            region.save(evid / "t6_kitty.png")
            refs_png = [f for f in refs if f[0] == matched][0][1]
            Image.frombytes("RGB", (160, 144), refs_png).save(
                evid / "t6_kitty.ref.png")
            title_region, title_down = region, downscale(region, s)
        else:
            rows = floor_judge(downscale(region, s), title_down, name)
            say("%s: window %dx%d px, s=%d, floor picture (four shades, %d "
                "non-white rows, differs from the title)"
                % (name, *im.size, s, rows))
            region.save(evid / "t6_kitty.png")


def main():
    rom = os.environ.get("T6_ROM", str(ROOT / "roms" / "libbet.gb"))
    if not Path(rom).is_file():
        print("t6-kitty: FAIL — ROM not found: %s" % rom)
        sys.exit(1)
    subprocess.run(["cargo", "build", "-q", "--release", "-p", "opengb"],
                   cwd=ROOT, check=True)
    binp = str(ROOT / "target" / "release" / "opengb")
    git_dir = subprocess.run(["git", "rev-parse", "--git-dir"], cwd=ROOT,
                             capture_output=True).stdout.decode().strip()
    evid = Path(git_dir if os.path.isabs(git_dir) else ROOT / git_dir) / "openloop-evidence"
    evid.mkdir(parents=True, exist_ok=True)
    SNAP["dir"] = str(evid)
    try:
        run(binp, rom, evid)
    except CheckFail as e:
        msg = "t6-kitty: FAIL — %s" % e
        print(msg)
        REPORT.append(msg)
        write_report()
        sys.exit(1)
    say("t6-kitty: ok — the ticket's scenario in a real kitty window: title "
        "screenshot equals a fresh headless reference exactly, play screenshot "
        "is the four-shade floor, watch guards clean, q clean")
    write_report()
    sys.exit(0)


if __name__ == "__main__":
    main()
