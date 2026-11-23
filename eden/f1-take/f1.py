"""F1 rows (tile-fix-g4, 2026-11-23): Tile Cursor L3 + B on a fighter select, read WITHOUT the bridge.

Every verdict comes from the Tile Cursor's own events.log lines (its source: src/model.rs `describe`):
  screen=css tiles=N ...                                   the fighter select came up, with its tile count
  step screen=css dir=D from=A to=B token=pN ...           an L3 + D-pad step: the hand carries coin pN
  blocked screen=css dir=D presses=N                       an L3 + D-pad press with an empty hand
  take screen=css token=p2                                 the take hook handed the CPU's coin to the game's pick-up
  chord screen=css tiles=N seats=N pad0=.. pad1=.. hand=.. take=..   (0.2.1 and later) one line per L3 + B press
Stills are kept beside each observation. A scenario saves what it saw (f1-<name>.json in the row folder), puts the
game back on the fighter select when it left it, and only then raises when what it saw is not the intended behaviour.
"""
import json
import re
import time
from pathlib import Path

import routes

TILE = 'tile_log'
INSTANT_BACK = 'sdmc:ultimate/instant_back/events.log'
PROBE = r'step screen=css dir=\w+ from=\S+ to=\S+ token=(p\d)|blocked screen=css |token screen=css '
STEP = r'step screen=css dir=\w+ from=(\S+) to=(\S+) token=(p\d)'
SCREEN = re.compile(r'screen=(css|sss) tiles=(\d+)')
_turn = [0]


def _state_file(ctx):
    return Path(ctx.runner.out) / 'f1-state.json'


def _state(ctx):
    path = _state_file(ctx)
    return json.loads(path.read_text()) if path.is_file() else {}


def _size(path):
    return path.stat().st_size if path.is_file() else 0


def _log(ctx, key):
    """The Tile Cursor's log by its instance key; Instant Back's beside it on the same SD (ultimate/instant_back)."""
    tile = routes.instance_path(ctx, TILE)
    return tile if key == TILE else tile.parent.parent / 'instant_back' / 'events.log'


def _since_boot(ctx, key=TILE):
    """The text a plugin log gained since mark_logs (the whole file when it was trimmed at boot)."""
    path = _log(ctx, key)
    if not path.is_file():
        return ''
    mark = _state(ctx).get(key, 0)
    data = path.read_bytes()
    return data[mark if len(data) >= mark else 0:].decode('utf-8', 'replace')


def _cursor(ctx):
    return routes.LogCursor(routes.instance_path(ctx, TILE))


def _collect(cursor, seconds, ctx):
    lines, until = [], time.monotonic() + seconds
    while time.monotonic() < until:
        ctx.check_stop()
        lines += cursor.read()
        time.sleep(0.1)
    return lines


def _screen_now(ctx):
    """(kind, tiles) of the newest `screen=` line of this boot, or (None, None)."""
    found = SCREEN.findall(_since_boot(ctx))
    return (found[-1][0], int(found[-1][1])) if found else (None, None)


def _image_gate(ctx, key, library, tolerance=18, cap=8):
    """A library image gate with the XPS settings the route gates use (scale fit on the 1280x720 frame)."""
    gates = ctx.runner.plan.setdefault('gates', {})
    entry = dict(json.loads((routes.LIBRARY / 'index.json').read_text())['gates'][library])
    entry['reference'] = str(routes.LIBRARY / entry['reference'])
    entry.setdefault('scale', 'fit')
    entry.setdefault('frame', [1280, 720])
    entry.update(tolerance=tolerance, cap=cap)
    gates[key] = entry
    return ctx.gate(key)


def _passes(ctx, key, library, tolerance=18, cap=8):
    try:
        return _image_gate(ctx, key, library, tolerance, cap)
    except RuntimeError:
        return None


# --- boot ------------------------------------------------------------------------------------------------------------

def mark_logs(ctx):
    """Before game.load: where the two plugin logs end, so boot_lines reads this boot's lines only."""
    marks = {TILE: _size(_log(ctx, TILE)), INSTANT_BACK: _size(_log(ctx, INSTANT_BACK))}
    _state_file(ctx).write_text(json.dumps(marks) + '\n')
    return {**marks, 'tile_log': str(_log(ctx, TILE)), 'instant_back_log': str(_log(ctx, INSTANT_BACK))}


def boot_lines(ctx, take=True, observed=False, instant_back=True, cap=90):
    """This boot's install lines: the Tile Cursor's (take hooks in, bridge owner as expected) and Instant Back's."""
    until = time.monotonic() + cap
    while True:
        ctx.check_stop()
        tile = re.findall(r'plugin=ssbu-tile-cursor/\S+ [^\n]*', _since_boot(ctx))
        back = re.findall(r'plugin=instant_back/\S+ [^\n]*', _since_boot(ctx, INSTANT_BACK))
        if tile and (back or not instant_back):
            break
        if time.monotonic() > until:
            raise RuntimeError(f'install lines missing after {cap} s: tile cursor {tile}, instant back {back}')
        time.sleep(0.5)
    out = {'tile_cursor': tile, 'instant_back': back}
    routes._save(ctx, 'f1-boot-lines', out)
    line = tile[-1]
    problems = []
    if len(tile) != 1:
        problems.append(f'{len(tile)} Tile Cursor install lines in one boot')
    if (' take=1' in line) != take:
        problems.append(f'take hooks: wanted take={int(take)}')
    if (' observed=1' in line) != observed:
        problems.append(f'bridge owner: wanted observed={int(observed)}')
    if instant_back and not re.search(r'instant_back/0\.3\.1 css_sites=3/3 sss=hooked result=installed', back[-1]):
        problems.append('Instant Back 0.3.1 did not install all its sites')
    if not instant_back and back:
        problems.append('Instant Back wrote an install line in a boot without it')
    if problems:
        raise RuntimeError(f'boot lines: {problems}; {out}')
    return out


def to_main(ctx, tries=10, look_s=6):
    """Title or opening movie -> the main menu with Smash highlighted (library `main` gate); Start when it is not up."""
    presses = 0
    for attempt in range(tries + 1):
        if _passes(ctx, 'f1.main', 'main', cap=look_s):
            return {'main': True, 'start_presses': presses, 'shot': str(ctx.shot('main'))}
        if attempt < tries:
            routes.play(ctx, 'attract-cancel')
            presses += 1
    raise RuntimeError(f'main menu not reached after {presses} Start presses')


# --- getting to a fighter select and away from it ---------------------------------------------------------------------

def _wait_screen(cursor, kind, cap, ctx):
    found = cursor.wait(rf'screen={kind} tiles=(\d+)', cap, ctx)
    return int(found.group(1))


def enter_training_css(ctx, tiles=None, not_tiles=None):
    """Main menu -> Training's stage select -> its fighter select (library main-stage and stage-css).
    Returns the tile counts the Tile Cursor logged; `tiles` / `not_tiles` pin the fighter-tile count."""
    to_main(ctx)
    cursor = _cursor(ctx)
    try:
        routes.play(ctx, 'main-stage')
        sss = _wait_screen(cursor, 'sss', 60, ctx)
        time.sleep(1.0)
        routes.play(ctx, 'stage-css')
        css = _wait_screen(cursor, 'css', 90, ctx)
    finally:
        cursor.close()
    time.sleep(2.0)
    out = {'sss_tiles': sss, 'css_tiles': css, 'shot': str(ctx.shot('css-entry'))}
    routes._save(ctx, 'f1-enter-training-css', out)
    if sss != 116:
        raise RuntimeError(f'FIXTURE: not Training\'s stage select (116 tiles): {out}')
    if tiles is not None and css != tiles or not_tiles is not None and css == not_tiles:
        raise RuntimeError(f'FIXTURE: fighter tiles {css}, wanted {tiles if tiles is not None else f"not {not_tiles}"}')
    return out


def _reenter_css(ctx):
    """From the stage select the game backed out to: A on the hovered stage, back to the fighter select."""
    cursor = _cursor(ctx)
    try:
        time.sleep(1.5)
        routes.play(ctx, 'stage-css')
        tiles = _wait_screen(cursor, 'css', 90, ctx)
    finally:
        cursor.close()
    time.sleep(2.0)
    return tiles


def _ensure_css(ctx):
    kind, tiles = _screen_now(ctx)
    if kind == 'sss':
        tiles = _reenter_css(ctx)
    elif kind != 'css':
        raise RuntimeError('FIXTURE: no fighter select in this boot\'s Tile Cursor log')
    return tiles


def settle_main(ctx, taps=4):
    """Any main-menu state -> the main menu with Smash highlighted (the library `main` gate). The menu comes back on
    the tab or dashboard it was left from; B taps close it and end on the title, and to_main's Start brings the menu
    up on Smash, as the reviewed back_to_main did."""
    for tap in range(taps):
        if _passes(ctx, 'f1.main', 'main', cap=6):
            return {'main': True, 'b_taps': tap, 'shot': str(ctx.shot('main'))}
        routes.play(ctx, 'tap-b1')
        time.sleep(1.0)
    return {'b_taps': taps, **to_main(ctx)}


def leave_to_main(ctx, presses=3):
    """Out of a fighter select to the main menu with Smash highlighted. With Instant Back only a press that starts
    with P1's own coin in the hand backs out (f1-old-nobridge-1 m00), so that coin is taken first. Then held B
    (library leave-css, 90 frames) for the fighter select and the stage select, then settle_main."""
    looks = []
    if _screen_now(ctx)[0] == 'css':
        looks.append(_holding(ctx, 'p1'))
    for _ in range(presses):
        if _passes(ctx, 'f1.main', 'main', cap=6):
            return routes._save(ctx, 'f1-leave-to-main', {'looks': looks, 'shot': str(ctx.shot('main'))})
        cursor = _cursor(ctx)
        try:
            routes.play(ctx, 'leave-css')
            looks.append([line.split(' ', 1)[1] for line in _collect(cursor, 4, ctx) if SCREEN.search(line)])
        finally:
            cursor.close()
    looks.append(settle_main(ctx))
    return routes._save(ctx, 'f1-leave-to-main', {'looks': looks})


# --- the hand --------------------------------------------------------------------------------------------------------

def _probe(ctx):
    """What P1's hand holds, from one L3 + D-pad press: 'p1' or 'p2' (the step line names the coin) or 'empty'
    (the press is logged as blocked). Raises when the press logs neither: no hand, or not a fighter select."""
    direction = ('right', 'left')[_turn[0] % 2]
    _turn[0] += 1
    cursor = _cursor(ctx)
    try:
        routes.play(ctx, f'tile-{direction}')
        found = cursor.wait(PROBE, 4, ctx)
    finally:
        cursor.close()
    time.sleep(0.8)
    return found.group(1) or 'empty', found.group(0)


def _onto_a_tile(ctx):
    """P1's coin, in the hand, onto a fighter tile (below the grid at entry: Up; on the top row: Down)."""
    for direction in ('up', 'down'):
        cursor = _cursor(ctx)
        try:
            routes.play(ctx, f'tile-{direction}')
            step = cursor.wait(STEP, 4, ctx)
            if step.group(2) != 'none':
                settled = cursor.wait(r'settled screen=css at=(\d+) hovered=(\S+)', 6, ctx)
                return {'step': step.group(0), 'settled': settled.group(0)}
        finally:
            cursor.close()
    raise RuntimeError('FIXTURE: the hand did not reach a fighter tile')


def _holding(ctx, want):
    """Bring the hand to `want` ('p1' = P1's own coin held, 'empty' = P1's coin placed) from where it is, with the
    game's own A and B, and prove it with a probe. A hand that holds the CPU's coin is left alone."""
    trail = []
    for attempt in range(5):
        held, line = _probe(ctx)
        trail.append(line)
        if held == want:
            return trail
        if held == 'p2':
            routes.play(ctx, 'tap-a1')  # the CPU's coin goes down where it is
            time.sleep(1.5)
        elif held == 'p1':
            trail.append(_onto_a_tile(ctx))
            routes.play(ctx, 'tap-a1')
            time.sleep(1.0)
        else:
            # The game's own B takes the coin an empty hand points at, else P1's own (f1-old-nobridge-1 s5 and m00:
            # after the CPU's coin is placed the hand still points at it). Move off it with the stick first.
            x, y = ((0, 1), (-1, 0), (0, -1), (1, 0))[attempt % 4]
            ctx.stick(x, y, 300)
            time.sleep(0.6)
            routes.play(ctx, 'tap-b1')
            time.sleep(1.0)
    raise RuntimeError(f'FIXTURE: the hand does not get to {want}: {trail}')


def hold_own_coin(ctx):
    """P1's own coin into P1's hand with the game's own A and B, from whatever the hand holds or points at."""
    return {'trail': _holding(ctx, 'p1')}


def _ready(ctx, required):
    """The READY banner (library `ready` gate): both coins are placed."""
    shot = _passes(ctx, 'f1.ready', 'ready', cap=6)
    if required and not shot:
        raise RuntimeError(f'FIXTURE: no READY banner; still: {ctx.shot("no-ready")}')
    return bool(shot)


def _l3_b(ctx, hold, watch=8.0):
    """One L3 + B (tile-take: B 4 frames under L3; tile-take-hold: 120 frames) and what the log shows after it."""
    cursor = _cursor(ctx)
    try:
        before = str(ctx.shot('before-l3b'))
        routes.play(ctx, 'tile-take-hold' if hold else 'tile-take')
        lines = _collect(cursor, watch, ctx)
    finally:
        cursor.close()
    screens = [SCREEN.search(line).group(0) for line in lines if SCREEN.search(line)]
    return {'macro': 'tile-take-hold' if hold else 'tile-take',
            'take_line': any(' take screen=css' in line for line in lines),
            'backed_out': any(screen.startswith('screen=sss') for screen in screens),
            'chord_lines': [line.split(' ', 1)[1] for line in lines if ' chord screen=' in line],
            'lines': [line.split(' ', 1)[1] for line in lines][-12:],
            'stills': [before, str(ctx.shot('after-l3b'))]}


def _finish(ctx, name, seen, intended):
    """Save what was seen; put the game back on the fighter select; raise when it is not the intended behaviour."""
    seen['intended'] = intended
    seen['as_intended'] = all(seen.get(key) == value for key, value in intended.items())
    routes._save(ctx, f'f1-{name}', seen)
    if not seen['as_intended']:
        shown = {key: seen.get(key) for key in intended}
        raise RuntimeError(f'{name} (fighter tiles {seen.get("tiles")}): saw {shown}, intended {intended}')
    return {key: seen[key] for key in ('tiles', 'hand_before', 'take_line', 'backed_out', 'hand_after', 'chord_lines')
            if key in seen}


def _after(ctx, seen):
    """After an L3 + B: back onto the fighter select when the game left it; else what the hand holds now."""
    if not seen['backed_out']:
        try:
            seen['hand_after'], seen['probe_after'] = _probe(ctx)
            return seen
        except RuntimeError as error:  # no probe line: a back-out slower than the watch window, or an unknown screen
            until = time.monotonic() + 20
            while _screen_now(ctx)[0] != 'sss':
                if time.monotonic() > until:
                    seen['probe_error'] = repr(error)[:300]
                    routes._save(ctx, 'f1-unknown-after-l3b', seen)
                    raise
                time.sleep(0.5)
            seen['backed_out'] = True
    seen['hand_after'] = 'left the fighter select'
    seen['reentered_tiles'] = _reenter_css(ctx)
    return seen


# --- the scenarios (Training's fighter select) -----------------------------------------------------------------------

def full_hand(ctx, hold=False):
    """P1's own coin in P1's hand (the state on entering: neither fighter selected by P1). L3 + B does nothing."""
    tiles = _ensure_css(ctx)
    setup = _holding(ctx, 'p1')
    seen = _after(ctx, {'tiles': tiles, 'hand_before': 'p1', 'setup': setup, **_l3_b(ctx, hold)})
    return _finish(ctx, 'full-hand-hold' if hold else 'full-hand', seen,
                   {'take_line': False, 'backed_out': False, 'hand_after': 'p1'})


def ready(ctx, ready_gate=False):
    """Both coins placed, READY up, the hand empty. L3 + B takes the CPU's coin into P1's hand. The banner is read
    by the library image gate (recorded, fatal only with ready_gate) and shown by the still before the press."""
    tiles = _ensure_css(ctx)
    setup = _holding(ctx, 'empty')
    banner = _ready(ctx, ready_gate)
    seen = _after(ctx, {'tiles': tiles, 'hand_before': 'empty', 'ready_banner': banner, 'setup': setup,
                        **_l3_b(ctx, False)})
    return _finish(ctx, 'ready', seen, {'take_line': True, 'backed_out': False, 'hand_after': 'p2'})


def cpu_held(ctx):
    """The CPU's coin really in P1's hand (after the take; P1's coin placed). L3 + B, tapped then held, does nothing."""
    tiles = _ensure_css(ctx)
    held, line = _probe(ctx)
    if held != 'p2':
        raise RuntimeError(f'FIXTURE: the hand holds {held}, not the CPU\'s coin: {line}')
    tap = _after(ctx, {'tiles': tiles, 'hand_before': 'p2', **_l3_b(ctx, False)})
    seen = dict(tap)
    if not tap['backed_out']:
        held_press = _after(ctx, {'tiles': tiles, 'hand_before': 'p2', **_l3_b(ctx, True)})
        seen = {**held_press, 'tap': tap, 'take_line': tap['take_line'] or held_press['take_line']}
    return _finish(ctx, 'cpu-held', seen, {'take_line': False, 'backed_out': False, 'hand_after': 'p2'})


def place_cpu_and_take_again(ctx, ready_gate=False):
    """A places the CPU's coin on the tile the L3 + D-pad steps carried it to; READY again; L3 + B takes it again."""
    tiles = _ensure_css(ctx)
    held, line = _probe(ctx)
    if held != 'p2':
        raise RuntimeError(f'FIXTURE: the hand holds {held}, not the CPU\'s coin: {line}')
    routes.play(ctx, 'tap-a1')
    time.sleep(1.5)
    placed, placed_line = _probe(ctx)
    if placed != 'empty':
        raise RuntimeError(f'FIXTURE: A did not place the CPU\'s coin (hand: {placed}): {placed_line}')
    banner = _ready(ctx, ready_gate)
    seen = _after(ctx, {'tiles': tiles, 'hand_before': 'empty', 'ready_banner': banner, 'carried': line,
                        **_l3_b(ctx, False)})
    if seen['hand_after'] == 'p2':  # leave both coins placed for the next row
        routes.play(ctx, 'tap-a1')
        time.sleep(1.5)
        seen['end'] = _probe(ctx)[0]
    return _finish(ctx, 'place-cpu-and-take-again', seen,
                   {'take_line': True, 'backed_out': False, 'hand_after': 'p2'})


def plain_b(ctx):
    """B without L3 stays the game's: with both coins placed and the hand empty, the game's own pick-up takes the
    coin the hand points at (or P1's own), and the take hook logs nothing. A puts that coin back."""
    tiles = _ensure_css(ctx)
    setup = _holding(ctx, 'empty')
    cursor = _cursor(ctx)
    try:
        before = str(ctx.shot('before-plain-b'))
        routes.play(ctx, 'tap-b1')
        lines = _collect(cursor, 2.0, ctx)
    finally:
        cursor.close()
    held, line = _probe(ctx)
    seen = {'tiles': tiles, 'hand_before': 'empty', 'setup': setup, 'picked': held in ('p1', 'p2'), 'hand_after': held,
            'probe_after': line, 'take_line': any(' take screen=css' in text for text in lines),
            'chord_lines': [text.split(' ', 1)[1] for text in lines if ' chord screen=' in text],
            'stills': [before, str(ctx.shot('after-plain-b'))]}
    if seen['picked']:
        routes.play(ctx, 'tap-a1')
        time.sleep(1.5)
        seen['end'] = _probe(ctx)[0]
    seen['no_chord_line'] = not seen['chord_lines']
    return _finish(ctx, 'plain-b', seen, {'picked': True, 'take_line': False, 'no_chord_line': True, 'end': 'empty'})


# --- another fighter select: the take stays out of it ----------------------------------------------------------------

def other_select(ctx, taps=8):
    """Main menu -> Smash (A until a fighter select comes up that is not Training's: its stage select has 118 tiles
    or none). P1's coin is in the hand; an L3 + B tap there stays the game's B, which Instant Back turns into a
    back-out. Ends on the main menu."""
    to_main(ctx)
    cursor = _cursor(ctx)
    seen_screens, css = [], None
    try:
        for _ in range(taps):
            routes.play(ctx, 'tap-a1')
            for line in _collect(cursor, 5.0, ctx):
                found = SCREEN.search(line)
                if found:
                    seen_screens.append(found.group(0))
                    if found.group(1) == 'css':
                        css = int(found.group(2))
            if css is not None:
                break
    finally:
        cursor.close()
    if css is None or 'screen=sss tiles=116' in seen_screens:
        raise RuntimeError(f'FIXTURE: no fighter select outside Training reached: {seen_screens}')
    time.sleep(2.0)
    trail = _holding(ctx, 'p1')
    seen = {'tiles': css, 'route_screens': seen_screens, 'hand_before': 'p1', 'setup': trail, **_l3_b(ctx, False)}
    seen['hand_after'] = 'left the fighter select' if seen['backed_out'] else _probe(ctx)[0]
    seen['native'] = all('take=native' in line for line in seen['chord_lines'])
    seen['seats'] = sorted({m.group(1) for line in seen['chord_lines'] for m in [re.search(r'seats=(\d+)', line)] if m})
    routes._save(ctx, 'f1-other-select', seen)
    back = leave_to_main(ctx)
    seen['back'] = back['looks']
    return _finish(ctx, 'other-select', seen, {'take_line': False, 'backed_out': True, 'native': True})


def poke(ctx, steps):
    """Route building only (MACROS "Building a new route"): each step, then one still. Steps: a button name for a
    120 ms tap (a, b, x, y, plus, minus, up, down, left, right, l, r, zl, zr), "stick:<x>:<y>:<ms>", "wait:<ms>"."""
    stills = []
    for index, step in enumerate(steps):
        ctx.check_stop()
        kind, _, rest = step.partition(':')
        if kind == 'stick':
            x, y, ms = rest.split(':')
            ctx.stick(float(x), float(y), int(ms))
        elif kind == 'wait':
            time.sleep(int(rest) / 1000)
        else:
            ctx.press(step)
        time.sleep(1.2)
        stills.append(str(ctx.shot(f'poke-{index:02d}-{kind}')))
    return {'steps': steps, 'stills': stills, 'screen': _screen_now(ctx)}


def recover(ctx):
    """After a failed row: nothing to press. Every scenario brings the game back to the fighter select itself and
    checks the hand before it acts; this records where the Tile Cursor last saw the game."""
    kind, tiles = _screen_now(ctx)
    return {'screen': kind, 'tiles': tiles}
