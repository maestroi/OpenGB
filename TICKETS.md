# Tickets

User reports from the web UI. The lead files each open `- [ ]` ticket into PLAN.md, marks it `- [~]` with the increment ids, and `- [x]` once they are done and its check passes (or `- [x] wontfix: why`).

- [x] T1 · bug · urgent · 2026-12-18 12:13 -> (T1) reproduce + fix, (T1) [ux] re-check
  In a real terminal (kitty and iTerm, also locally without SSH), Libbet's copyright screen shows black bars running across the screen and smeared, unreadable text. During play the status line at the bottom ("Combo", the percentage, the floor count) is garbled too, and there are lots of artifacts. The headless --screenshot of the same moment looks fine, so a person playing sees something different from what the checks see.
  reopened by the reporter: Not fixed for me: the picture in my terminal is still pretty bad (latest build, playing Libbet in kitty/iTerm). Better than before: the floor and the status line read correctly now. Still wrong: on the copyright screen the lower half and the area to the right of the text are solid black, while the headless --screenshot of the same moment is white there. Please compare what a terminal shows with the headless picture on every screen, not only the floor.
  More detail: when I start the game the picture is bad, but as soon as I resize the terminal window it looks much better. So it starts out wrong and only a resize puts it right; it should look right from the first screen without touching the window.

- [x] T2 · feature · urgent · 2026-12-18 12:13 -> (T2) integer-scale fallback
  The game only shows when the terminal is at least 160x73 characters, so I have to zoom out a lot before anything appears. It should fit the terminal I have: scale the picture to the window instead of refusing to draw, keeping the Game Boy's shape. The full-size picture is still the best when the window is big enough.
  reopened by the reporter: Fitting the window works, but the picture only looks right at some window sizes. At about 330x150 characters it is crisp. At 250x110 the checkered background turns into blotchy patches and the word Combo is garbled; at 180x80 the background becomes scattered dots and Combo disappears; at 100x40 the room is blocky, the status text unreadable and there is a white strip on the left. Making the window bigger should never make the game look worse: every window size should show a clean picture with even patterns and readable text.

- [x] T3 · feature · urgent · 2026-12-18 14:12 -> (T3) kitty graphics, (T3) sixel+iTerm+fallback
  Draw the game as real pixels using the terminal's graphics support (kitty's graphics protocol, iTerm inline images, sixel) so it looks crisp at a fixed pixel size in any window, scaled by whole numbers; fall back to the current half-block drawing only when the terminal supports none of them. Today any window smaller than 160x73 characters shrinks the picture until text turns into black blobs (seen in kitty and iTerm), and at sizes in between the patterns break up. This also replaces the half-block-only wording in GOAL.md for the terminal picture.

- [~] T4 · bug · urgent · 2026-12-18 23:48 -> (T4) reproduce + fix, (T4) [ux] re-check
  In kitty the game picture flickers constantly, like a strobe light: the whole picture blinks while Libbet runs, it is not usable to play. The picture also stays at a fixed spot in the top-left: after resizing the window, an older copy of the screen (the story text) stays visible to the right of it, and the key help line is drawn in two pieces, half under the picture and half cut off on the right edge.

- [~] T5 · bug · urgent · 2026-12-18 23:48 -> (T5) reproduce + fix, (T5) [ux] re-check
  In a terminal without kitty/sixel/iTerm graphics (Terminator, 173x56) the half-block picture of Libbet is unreadable: the title screen shows only a few huge squashed black blocks in the middle of a white screen, nothing like the game text, and the picture is much wider than tall.
