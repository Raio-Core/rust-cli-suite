# Rust CLI & Game Suite (`TaskForge`, `ironforge`, `RogueLike`, `guessing_game`)

Modular Rust workspace built by **Shane Bennett** ([raioix.com](https://raioix.com)) focused on memory-safe state modeling, keyboard-first developer tooling, and deterministic game loops.

## Workspace Crates

| Crate | Description | Run Command |
|---|---|---|
| `taskforge` | Keyboard-driven CLI sprint & backlog task manager with JSON persistence | `cargo run -p taskforge -- list` |
| `ironforge` | Deterministic 2D platformer physics, coyote-time jump & AABB tile collision engine | `cargo run -p ironforge` |
| `roguelike` | Turn-based ASCII dungeon crawler built with traits, structs & exhaustive pattern matching | `cargo run -p roguelike` |
| `guessing_game` | Deterministic PRNG CLI number-guessing warmup utility | `cargo run -p guessing_game` |

## Testing

```bash
cargo test --workspace
```
