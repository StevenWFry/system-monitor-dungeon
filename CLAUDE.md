# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```sh
cargo build                   # dev build
cargo build --release         # optimised build (use for playtesting)
cargo run                     # build + launch (requires an interactive TTY)
cargo check                   # fast type-check without producing a binary
cargo clippy                  # lints
```

There are no tests yet. The binary requires a real terminal to run — it cannot be launched inside a non-TTY shell (e.g. `cargo run` piped or backgrounded will panic on `enable_raw_mode`).

## Architecture

The game is a turn-based roguelite TUI. The loop in `main.rs` polls crossterm events at 50 ms and calls `app.handle_key()` → `GameState` methods → `ui::draw()` on every frame.

### Data flow

```
main.rs  →  app.rs (input routing only, no logic)
                ↓
         game/mod.rs (GameState — owns all mutable state)
                ↓ calls into
         game/map.rs       game/enemy.rs    game/combat.rs   game/player.rs
                ↓
         ui.rs (read-only borrow of App; all ratatui rendering)
```

`app.rs` does nothing except route `KeyCode` to the right `GameState` method based on `GameMode`. All game logic lives in `game/mod.rs`.

### GameState

Central struct. Key fields:
- `mode: GameMode` — drives which key handler and which UI screen is active (`MainMenu | Exploring | Combat | Dead | Victory`)
- `map: Map` — 120×60 tile grid + room tree
- `enemies: Vec<Enemy>` — all enemies on the current floor; dead ones stay in the vec with `alive = false`
- `active_enemy_idx: Option<usize>` — set when `GameMode::Combat`; indexes into `enemies`
- `viewport_offset: (i32, i32)` — top-left corner of the visible map window, updated by `center_viewport()` after every player move

Turn sequence on `move_player`: move → `tick_enemies()` → `player.tick()` → check death → check stairs.

### Map / floor generation (`game/map.rs`)

Floors are generated as a **process tree**, not a grid. `generate_floor()`:
1. Places a root `Room` (systemd, pid 1) near the top-centre of the 120×60 grid.
2. Iteratively attaches child rooms using 8 hard-coded directional offsets (children trend downward, mimicking `pstree` output). Max depth 5, max rooms capped at `min(6 + floor*2, 20)`.
3. Carves L-shaped corridors between each child and its parent centre.
4. Places `StairsDown` at the centre of the deepest leaf room.
5. Stores the full `Vec<Room>` on `Map` — `ui.rs` uses room metadata (pid, process_name, depth) for rendering labels.

### Combat (`game/combat.rs`)

`resolve(action, _player, enemy) -> (damage: u8, log_lines: Vec<String>, cost: ActionCost)` is pure and stateless. The caller (`GameState::combat_action`) applies the cost, applies damage, handles the counter-attack, and transitions `GameMode`. **Adding a new combat action = add a variant to `CombatAction`, an arm in `resolve()`, and an entry in the `ACTIONS` const (used by the UI).**

`Strace` is the only action that suppresses the counter-attack — signalled by the caller receiving `counter_dmg = 0` when `enemy_died` is false and the action was `Strace`. Currently this is implicit (strace damage is low enough that enemies always survive and the counter is still applied). This needs to be made explicit when balancing.

### Stats as resources

| Field | Analogue | Starts | Recovers |
|---|---|---|---|
| `player.cpu` | HP | 100 | +1 per 15 turns |
| `player.memory` | Mana | 512 MB | +12 MB per 8 turns |
| `player.fd_used` | Action cost | 0/64 | Not yet recovered |

Enemy HP is `cpu_pct`. Enemy difficulty scales as `base_cpu * (1 + floor/3)`, capped at 95.

### Biomes

`Biome` (in `game/mod.rs`) controls room process names (`biome_roots` in `map.rs`) and enemy name flavour (`pick_name` in `enemy.rs`). Adding a biome requires updating both match arms.

### UI (`ui.rs`)

`draw()` dispatches on `GameMode`. Dead and Victory render the game beneath an overlay (`Clear` widget + centred `Rect`). Combat renders the game + a combat overlay (no separate screen). All rendering is read-only; no game state is mutated in `ui.rs`.

Log lines are coloured by prefix: `$` = green (commands), `!` = red (damage), `FATAL` = red, `[` / `>` = yellow (events), `#` = cyan (system messages).
