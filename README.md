# teris4r

A minimal playable terminal Tetris written in Rust.

## Run

```bash
cargo run --release
```

## Controls

- `a` / `d`: move left / right
- `w`: rotate
- `s`: soft drop
- `space`: hard drop
- `q`: quit

## Publish to crates.io (do not run unless you really want to publish)

```bash
cargo package
cargo publish
```
