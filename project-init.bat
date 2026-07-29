@echo off

echo Initializing project...

cargo add cortex-m
cargo add cortex-m-rt
cargo add defmt
cargo add defmt-rtt
cargo add panic-probe --features print-defmt
cargo add embassy-executor --features platform-cortex-m,executor-thread,defmt
cargo add embassy-rp --features rp235xa,critical-section-impl,time-driver,defmt,binary-info
cargo add embassy-time --features defmt,defmt-timestamp-uptime

echo Dependencies added successfully!

echo .cargo/.config.toml needs to be created (follow README instructions).

echo Project initialized successfully!
