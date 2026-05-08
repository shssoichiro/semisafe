# make sure we run on both debug and release modes
precommit:
    cargo fmt
    cargo clippy
    cargo clippy --release
    cargo test
    cargo test --release
