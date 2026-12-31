# WebAssembly rule tests

The Lab 8 rules require a description of at least 10 bytes and reject prices above $100. RetailOps sells electronics above that price, so the Product Service keeps these optional rules disabled at startup.

Run `cargo test --locked` from the Product Service root. The tests load `tests/rule_engine.wasm` and check a valid product, a short description and a high price. The compiled fixture is included so these tests can run without installing the component build tools.

## Rebuild the fixture

The original fixture imported prerelease WASI interfaces. The Wasmtime 36 host uses stable WASI Preview 2. Both guest crates use wit-bindgen with the shared `rule_engine.wit` interface. The second rule checks the price and then passes the product to the first rule for description validation.

Run these commands from the repository root with Rust 1.99 and [wasm-tools 1.264.0](https://github.com/bytecodealliance/wasm-tools/releases/tag/v1.264.0) on PATH. The compose command prints a deprecation warning in this version.

```sh
rustup target add wasm32-wasip2
cargo build --manifest-path crates/sample-rule/Cargo.toml --target wasm32-wasip2 --release --locked
cargo build --manifest-path crates/second-rule/Cargo.toml --target wasm32-wasip2 --release --locked
wasm-tools compose -o tests/rule_engine.wasm -c config.yml crates/second-rule/target/wasm32-wasip2/release/second_rule.wasm
wasm-tools validate tests/rule_engine.wasm
cargo test --locked
```
