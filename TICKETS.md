# Tickets

User reports from the web UI. The lead files each open `- [ ]` ticket into PLAN.md, marks it `- [~]` with the increment ids, and `- [x]` once they are done and its check passes (or `- [x] wontfix: why`).

- [x] T1 · bug · urgent · 2026-12-18 12:13 -> (T1) reproduce, (T1) fix, (T1) [ux] re-check
  In a real terminal (kitty and iTerm, also locally without SSH), Libbet's copyright screen shows black bars running across the screen and smeared, unreadable text. During play the status line at the bottom ("Combo", the percentage, the floor count) is garbled too, and there are lots of artifacts. The headless --screenshot of the same moment looks fine, so a person playing sees something different from what the checks see.

- [~] T2 · feature · urgent · 2026-12-18 12:13 -> (T2) scale-to-fit terminal picture
  The game only shows when the terminal is at least 160x73 characters, so I have to zoom out a lot before anything appears. It should fit the terminal I have: scale the picture to the window instead of refusing to draw, keeping the Game Boy's shape. The full-size picture is still the best when the window is big enough.
