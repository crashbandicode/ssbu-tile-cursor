{% raw %}
# Eden results

Smash 13.0.5 in Eden, this plugin as the only Skyline plugin, driven through
the Eden control API.

## 2026-11-23, the take scope (NRO `0b34f454…671f`, commit `2955235`, 0.2.1)

XPS, Eden `e8dcc673…`, the 21 plugins of the Switch card (lineup `20261123-1140Z`, Instant Back 0.3.1 among
them), GDB stub on, muted. Rows and hook: `eden/f1-take/`. The bridge-free runs read this plugin's `events.log`:
a `step … token=` or `blocked` line shows what the hand holds before and after each press.

| Run | Build | Fighter tiles | Result |
|---|---|---|---|
| `f1-old-nobridge-1` | card build `e7e94625…` (`0353c5a`) | 87 | Correct: no back-out with a full hand, `take` at READY |
| `f1-old-nobridge-2` | the same | 78 (Echo Fighters stacked) | Full hand + L3 + B, tapped or held, left the fighter select; at READY no `take`, P1's own coin in the hand |
| `f1-new-nobridge-1` | this build | 87, then 78 in the same boot | 25 of 25 rows |
| `f1-new-bridge-1` | this build, bridge loaded | 87 | 11 of 11 rows; `take.ack`/`take.applied` 0→1 on the take, `take.applied` unchanged on the three no-ops |

On both rosters with this build: a full hand keeps its coin through a 4-frame and a 120-frame L3 + B; at READY
the CPU's coin goes to the hand (`take screen=css token=p2`, then steps log `token=p2`); with that coin held
L3 + B does nothing; A places it and L3 + B takes it again; B alone is the game's. On the Smash fighter select
(8 seats) the press logged `chord screen=css tiles=78 seats=8 pad0=0:0 pad1=0:-1 hand=1 take=native` and backed
out as the game's B. Consoles: no `panic`, `abort`, `crash` or `Unmapped` line. Not run: an 85-tile roster, a
console, a boot without Instant Back.

## 2026-11-13, the README clips (the same NRO)

The v0.1.0 release NRO (`b8313ca2…`) in Training's stage and character selects,
with ARCropolis, `libnro_hook` and `libparam_hook` also loaded. Eden
`2f315fc4…`, run `pg-tile-1` on the Surface.

| Check | Result |
|---|---|
| Install | `hooks=css,sss,cursor_query heap_allocations=0` |
| Stage select | `tiles=116`; four L3 + Right steps went 0→1→2→3→4 (Training to Final Destination), L3 + Down 4→15; each with a `settled` line at its target |
| Character select, P1's token | `tiles=87`; L3 + Up from P1's panel went to 78 (Steve); from Mii Swordfighter, L3 + Up 84→73, then 73→74→75 (Terry), `token=p1`, hovered equal to each target; A placed it |
| CPU's coin | P1's empty hand picked up the coin on Random; L3 + Left ×3 and Up went 86→85→84→83→72 with `token=p2`, and dropping it set the CPU to Joker |
| A Mii tile | A on Mii Gunner opened the game's Mii list; B closed it, and the hand carried P1's token again (the next step logged `token=p1`) |

## 2026-10-29, build `15d3f31` (NRO sha256 `b8313ca2…934bc`)

| Check | Result |
|---|---|
| Install | `hooks=css,sss,cursor_query heap_allocations=0` |
| Stage select | Six L3 + Right steps from Random landed on Final Destination (tiles 0→6); Down and Up moved one row and back |
| Character select, P1's token | L3 + Up from P1's panel, then steps along the row; `token=p1`, the game's hover matched each target |
| Empty hand | With P1's token placed, L3 + Right wrote nothing and did not move the hand (intended) |
| CPU's coin | P1's hand picked up the Random CPU's coin; L3 + Left ×3 and Up stepped 86→85→84→83→72 with `token=p2`, the CPU panel previewed each fighter, and dropping it set the CPU to Joker |

## 2026-10-29, build `fcd1395` (first build)

Stage select and P1's own token worked as above. With P1's token placed, or
with a CPU's coin in the hand, nothing stepped: the plugin identified P1 by the
carried token's slot (player `+0x30`), and its hook was the fighter-picking
state, which stops running once P1 has chosen. Fixed in `15d3f31`.

{% endraw %}
