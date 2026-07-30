# Préparer un projet Pico 2 RP2350A

## Prérequis

Il faut la target `thumbv8m.main-none-eabihf`

```bash
rustup target add thumbv8m.main-none-eabihf
```

Il faut également le binaire précompilé pour windows `picotool.exe`

## Mise en place des dépendances

```bash
cargo add cortex-m
cargo add cortex-m-rt
cargo add defmt
cargo add defmt-rtt
cargo add panic-probe --features print-defmt
cargo add embassy-executor --features platform-cortex-m,executor-thread,defmt
cargo add embassy-rp --features rp235xa,critical-section-impl,time-driver,defmt,binary-info
cargo add embassy-time --features defmt,defmt-timestamp-uptime
cargo add embassy-futures
```

## Mise en place de la configuration

projet/.config/config.toml :

```toml
[build]
target = "thumbv8m.main-none-eabihf"

[target.thumbv8m.main-none-eabihf]
rustflags = [
    "-C",
    "link-arg=-Tlink.x",
]
```

## Compiler le projet

```bash
cargo clean # Pour être sûr
cargo build --release # Le release n'est pas obligé, c'est pour avoir une version plus optimisé
```

## Flasher la Pico 2

```bash
cargo run
```
