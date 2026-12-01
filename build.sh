cd wasm-gun/ && \
cargo build --target wasm32-unknown-unknown --release && \
mv target/wasm32-unknown-unknown/release/wasm.wasm ../gpu-game.wasm && \
cd .. && \
npx serve .