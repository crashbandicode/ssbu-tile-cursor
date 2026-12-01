{% raw %}
# Eden test procedure

This procedure checks the plugin without screenshots. Every step writes a line
to `events.log`, and the game's own record of which tile P1 is hovering is
logged next to the plugin's.

## Build under test

The 2026-10-29 run used this build: 0.1.0 from `15d3f31`, the same NRO as
the v0.1.0 release. Since `a052fd5` (2026-10-30) `main` builds as a cdylib
only and gives a different NRO, which has not been run in Eden: on
2026-11-13 every Eden run configuration on the Surface, Yoga and XPS that
includes the tile cursor (`/home/intpa/eden-runs/*/config.json`) pinned
`b8313ca2…`.

| Item | Value |
|---|---|
| NRO | `dist/libssbu_tile_cursor.nro` (a copy of `target/aarch64-skyline-switch/release/libssbu_tile_cursor.nro`) |
| sha256 | `b8313ca2e66a52f1bcfc4afc764df1b7cdc5aee7e194bdea671cea02746934bc` |
| Game | 13.0.5 |
| Install to | `<eden sdmc>/atmosphere/contents/01006A800016E000/romfs/skyline/plugins/libssbu_tile_cursor.nro` |
| Log | `<eden sdmc>/ultimate/ssbu-tile-cursor/events.log`. It is appended in batches every 100 ms and closed after each batch, so the host file is current. |

## Input commands

The commands below use the Eden control API's `input.button`. Use these button
names: `lstick` (L3), `up`, `down`, `left`, `right`, `a`, `b`.

**Press L3 before the direction.** A D-pad press that arrives before L3 is an
ordinary D-pad press, and it moves the hand as in the unmodified game.

The playbook's `gv.py` (`tools/eden-solo/`) does this when L3 is listed
first:

```text
gv.py press <eNN> lstick,right 150    # presses lstick, then right, holds 150 ms, releases both
```

With `edenctl.py` directly:

```text
edenctl.py --socket <sock> button lstick --state press --lease-ms 3000
edenctl.py --socket <sock> button right --state tap --duration-ms 150 --lease-ms 1000
edenctl.py --socket <sock> button lstick --state release
```

Wait about 0.6 s between steps. The hand eases over about 8 game frames, which
takes longer when Eden runs below 60 fps. The `settled` line appears once the
hand has stopped.

## Steps and expected log

A tick is 1/19.2 MHz, so 250 ms is about 4,800,000 ticks. Tile indices are
positions in the game's tile vector: consecutive within a row on the CSS.

1. **Boot to the title or main menu.** The first new line is:
   ```text
   <t> plugin=ssbu-tile-cursor/0.1.0 hooks=css,sss,cursor_query heap_allocations=0
   ```
   If it reads `result=guard_mismatch site=<name>` or `result=unsupported_version`,
   stop and report the line.

2. **Open the CSS** (Smash, or Training), using the usual route.
   ```text
   <t> screen=css tiles=<n> heap_allocations=0
   ```
   `<n>` is the number of fighter tiles, including Random. It depends on the
   DLC on that save.

3. **Unmodified D-pad.** Run `press right 150` with no L3. The hand moves the
   usual small D-pad distance, and no `step` line is written.

4. **First step from the starting position.** The hand starts below the grid,
   holding P1's token. Run `press lstick,up 150`.
   ```text
   <t> step screen=css dir=up from=none to=<k> token=p1 x=.. y=..
   <t> settled screen=css at=<k> hovered=<k> x=.. y=..
   ```
   The `x`/`y` in `settled` equal those in `step`. `token=p1` means the hand
   carries P1's own token. On the CSS, steps only happen while the hand
   carries a token.

5. **Single steps right.** Run `press lstick,right 150` three times. Expect
   `from=<k> to=<k+1>`, then `from=<k+1> to=<k+2>`, then `from=<k+2> to=<k+3>`,
   each followed by `settled ... at=<to> hovered=<to>`. At the end of a row the
   line is `to=none`: the hand does not move and there is no `settled` line.

6. **Vertical steps.** Run `press lstick,up 150`, then `press lstick,down 150`.
   The first `to` is in the row above, and the second returns to the previous
   tile's index.

7. **Held repeat (frame-based).** Hold L3 + Left for 61 game frames with a
   macro. Expect 5 `step` lines (at held frames 0, 15, 30, 45 and 60), each with
   `to` one less than the line before, until the row starts (`to=none`).
   Whether a held step gets its own `settled` line depends on the frame rate:
   at 60 fps the hand settles in about 8 frames, before the next repeat. A step
   that retargets an easing hand cancels the earlier `settled`. The last tile
   reached always gets one.

8. **Empty hand (intended: nothing happens).** Press `a` to place P1's token
   on the fighter under the hand. The "Ready to fight" banner appears. Then:
   1. Run `press lstick,left 150`. No `step` line is written. The hand moves
      the usual small D-pad distance, as in the unmodified game.
   2. Press `b` to take the token back. Run `press lstick,right 150`. The
      line is `step ... token=p1`, as in step 5.
   3. Press `a` again to place the token for the next step.

9. **CPU token.** This needs a CPU in slot 2 whose coin is on the Random tile.
   The Random tile is to the right of Mii Gunner. P1's token must be placed
   ("Ready to fight" showing), so that P1's hand is empty.
   1. Move the hand onto the CPU's coin on the Random tile with the existing
      route, and press `a` to pick the coin up. The hand pointer is the
      fingertip: the coin is picked up only when the fingertip is on the
      coin. While the coin is carried, the CPU's panel previews the fighter
      under the hand.
   2. Run `press lstick,left 150`, then `press lstick,up 150`. Each step line
      has `token=p2`, which is slot 2's token. The first one goes from the
      Random tile (`from=<r>`) to the tile on its left, normally `to=<r-1>`
      (Mii Gunner). Each is followed by `settled ... at=<to> hovered=<to>`. `hovered` here is
      the hover the game records for slot 2, the slot of the carried coin. The
      coin moves with the hand.
   3. Press `a` to drop the coin. The CPU panel shows the fighter at the last
      `to`. Optionally take one screenshot to confirm this.
   4. With the hand empty again, run `press lstick,right 150`. No `step` line
      is written, as in step 8.

10. **Stage select.** Continue to stage select.
    ```text
    <t> screen=sss tiles=<m> heap_allocations=0
    ```
    Repeat steps 4–7 on this screen. The lines read `screen=sss` and have no
    `token` field. `hovered` is always `none` here, because the game keeps the
    stage hover in Lua; `at` is the game's rectangle under the hand and must
    equal `to`. Switching the stage form tab or page does not change `tiles`;
    the vector is the one the game hit-tests. Report any step whose `to` is an
    off-screen tile.

11. **Nothing outside the two screens.** In a match, run `press lstick,right 150`.
    No `step` line is written and the taunt plays as usual.

## Pass criteria

- Step 1 shows `hooks=css,sss,cursor_query`.
- Every `screen` line shows `heap_allocations=0`.
- Each `step` with `to=<i>` is followed by `settled ... at=<i>`, with
  `hovered=<i>` on the CSS. In a held repeat, at least the final step is.
- Consecutive single steps in one direction visit consecutive tiles, and none
  are skipped.
- On the CSS, every `step` line has `token=p1` while P1's token is carried and
  `token=p2` while slot 2's coin is carried.
- The unmodified D-pad check (step 3) and the empty-hand checks (steps 8.1
  and 9.4) write no `step` line.
- After the CPU coin is dropped (step 9.3), the CPU panel shows the fighter at
  the last `to`.

Report the full `events.log` with the run.

{% endraw %}
