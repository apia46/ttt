cargo build --release --target "x86_64-unknown-linux-gnu"
cargo build --release --target "x86_64-pc-windows-gnu"
patchelf --set-interpreter /lib64/ld-linux-x86-64.so.2 target/x86_64-unknown-linux-gnu/release/ttt_client
