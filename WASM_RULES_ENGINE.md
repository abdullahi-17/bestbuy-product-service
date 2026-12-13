# WebAssembly rule tests

The Lab 8 rules require a description of at least 10 bytes and reject prices above $100. RetailOps sells electronics above that price, so the Product Service keeps these optional rules disabled at startup.

Run `cargo test --locked` from the Product Service root. The tests load `tests/rule_engine.wasm` and check a valid product, a short description and a high price. The compiled fixture is included so these tests can run without installing the component build tools.

## Rebuild the fixture

The two rule crates share `rule_engine.wit`. The second rule checks the price and then passes the product to the first rule for description validation. The paths in `config.yml` assume the repository root.

I used Rust 1.80.0 with the legacy wasm32-wasi target, [cargo-component 0.5.0](https://github.com/bytecodealliance/cargo-component/releases/tag/v0.5.0) and [wasm-tools 1.264.0](https://github.com/bytecodealliance/wasm-tools/releases/tag/v1.264.0). Put the two utilities on PATH before rebuilding. The compose command still works in this version, although it prints a deprecation warning.

```bash
rustup toolchain install 1.80.0 --profile minimal --target wasm32-wasi
(cd crates/sample-rule && cargo +1.80.0 component build --release --locked)
(cd crates/second-rule && cargo +1.80.0 component build --release --locked)
wasm-tools compose -o tests/rule_engine.wasm -c config.yml crates/second-rule/target/wasm32-wasi/release/second_rule.wasm
wasm-tools validate tests/rule_engine.wasm
cargo test --locked
```
