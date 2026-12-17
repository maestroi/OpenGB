#!/bin/sh
# fetch-test-roms.sh — download the test ROMs and reference image into the
# git-ignored test-roms/ directory, verified against recorded sha1s.
#
#   ./checks/fetch-test-roms.sh           fetch anything missing, verify everything
#   ./checks/fetch-test-roms.sh --check  verify only, no downloads (exit 1 on any
#                                        missing file or sha1 mismatch)
#
# sha1s: dmg-acid2/libbet are committed under roms/ (roms/LICENSES.md) and not
# re-fetched here; cpu_instrs' sha1 is recorded in REFERENCES.md; the rest were
# computed from the copies the loop downloaded for reference reading.
set -u
cd "$(dirname "$0")/.."

DEST=test-roms
CHECK=0
[ "${1:-}" = "--check" ] && CHECK=1

TABLE="a979a7321b63b8e744d75d6aa7866b1e00d43da8	cpu_instrs/cpu_instrs.gb	https://raw.githubusercontent.com/retrio/gb-test-roms/master/cpu_instrs/cpu_instrs.gb
30def8804393401f7ea68a6a34d783966c69a6cf	cpu_instrs/individual/01-special.gb	https://raw.githubusercontent.com/retrio/gb-test-roms/master/cpu_instrs/individual/01-special.gb
328c8bcae8ebc3ef5e4acac3d09f8a681ba75c6e	cpu_instrs/individual/02-interrupts.gb	https://raw.githubusercontent.com/retrio/gb-test-roms/master/cpu_instrs/individual/02-interrupts.gb
a0d20d837ffedfe51058d62af30692ee6b7374e1	cpu_instrs/individual/03-op sp,hl.gb	https://raw.githubusercontent.com/retrio/gb-test-roms/master/cpu_instrs/individual/03-op%20sp%2Chl.gb
7d709828b7ae2ba2afe4354920fceb0db3886fa7	cpu_instrs/individual/04-op r,imm.gb	https://raw.githubusercontent.com/retrio/gb-test-roms/master/cpu_instrs/individual/04-op%20r%2Cimm.gb
d92e362cbb9bfdddd23e6dd04e81cdb25429fe34	cpu_instrs/individual/05-op rp.gb	https://raw.githubusercontent.com/retrio/gb-test-roms/master/cpu_instrs/individual/05-op%20rp.gb
72619ddc8db25d6315cae6ea5da5567aa7c860a8	cpu_instrs/individual/06-ld r,r.gb	https://raw.githubusercontent.com/retrio/gb-test-roms/master/cpu_instrs/individual/06-ld%20r%2Cr.gb
31ee3c4827f005a2e57fba8e0330cfab35e8ead1	cpu_instrs/individual/07-jr,jp,call,ret,rst.gb	https://raw.githubusercontent.com/retrio/gb-test-roms/master/cpu_instrs/individual/07-jr%2Cjp%2Ccall%2Cret%2Crst.gb
83fc294ec31ae94b58d3ac79d0ac6722e1e5a851	cpu_instrs/individual/08-misc instrs.gb	https://raw.githubusercontent.com/retrio/gb-test-roms/master/cpu_instrs/individual/08-misc%20instrs.gb
5d6f3af0573677d5305fcf788ed77afd80b91b4d	cpu_instrs/individual/09-op r,r.gb	https://raw.githubusercontent.com/retrio/gb-test-roms/master/cpu_instrs/individual/09-op%20r%2Cr.gb
5753b04e28fa9503e2540e778f10eb134c2526be	cpu_instrs/individual/10-bit ops.gb	https://raw.githubusercontent.com/retrio/gb-test-roms/master/cpu_instrs/individual/10-bit%20ops.gb
5bd6040bf3b2f8270256ff51ca9671e26b151c0a	cpu_instrs/individual/11-op a,(hl).gb	https://raw.githubusercontent.com/retrio/gb-test-roms/master/cpu_instrs/individual/11-op%20a%2C(hl).gb
f740e20f3b916448395c795c8fdc0cc1848e7436	instr_timing/instr_timing.gb	https://raw.githubusercontent.com/retrio/gb-test-roms/master/instr_timing/instr_timing.gb
664fd8735679225b949ce881212223a1a476b222	reference-dmg.png	https://raw.githubusercontent.com/mattcurrie/dmg-acid2/master/img/reference-dmg.png
dede8e88df63dbcc1ca51512936737e3adb03ad4	libbet.gif	https://user-images.githubusercontent.com/13617183/47114879-ff63f380-d22a-11e8-8129-665107cea2f3.gif"

verify() { # sha1 relpath
    if [ ! -f "$DEST/$2" ]; then
        echo "MISSING $2"
        return 1
    fi
    got=$(sha1sum "$DEST/$2" | cut -d' ' -f1)
    if [ "$got" != "$1" ]; then
        echo "SHA1 MISMATCH $2 (want $1, got $got)"
        return 1
    fi
    return 0
}

status=0
OLDIFS=$IFS
TAB=$(printf '\t')
IFS='
'
for line in $TABLE; do
    sha=${line%%"$TAB"*}; rest=${line#*"$TAB"}
    rel=${rest%%"$TAB"*}; url=${rest#*"$TAB"}
    [ -n "$sha" ] || continue
    if [ "$CHECK" = 1 ]; then
        verify "$sha" "$rel" || status=1
        continue
    fi
    if verify "$sha" "$rel"; then
        continue
    fi
    mkdir -p "$(dirname "$DEST/$rel")"
    echo "fetching $rel"
    if curl -fsSL -o "$DEST/$rel.tmp" "$url" && mv "$DEST/$rel.tmp" "$DEST/$rel"; then
        verify "$sha" "$rel" || status=1
    else
        echo "DOWNLOAD FAILED $rel ($url)"
        rm -f "$DEST/$rel.tmp"
        status=1
    fi
done
IFS=$OLDIFS

if [ "$status" != 0 ]; then
    exit 1
fi
if [ "$CHECK" = 1 ]; then
    echo "test-roms: all $(printf '%s\n' "$TABLE" | grep -c .) files present and sha1-verified"
else
    echo "test-roms: fetched and sha1-verified into $DEST/"
fi
exit 0
