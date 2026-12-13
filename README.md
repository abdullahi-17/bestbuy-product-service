# RetailOps | Product Service

Store Front and Store Admin use this Rust API to read the same electronics catalogue. The service loads 12 products from [src/data.rs](src/data.rs) into memory at startup. Employees can add, edit or delete products. Restarting the service restores the original catalogue, so changes made during a demo are temporary.

## Run locally

Install [Rust](https://www.rust-lang.org/tools/install) and run the service from this directory. The catalogue works without the order queue or database.

```bash
cargo run
```

The API listens on port 3002. Open [health](http://localhost:3002/health), then [the catalogue](http://localhost:3002/). In a fresh instance, [product 4](http://localhost:3002/4) should be a PlayStation 5 priced at $649.99 CAD.

Use [test-product-service.http](./test-product-service.http) with the VS Code [REST Client](https://marketplace.visualstudio.com/items?itemName=humao.rest-client) extension to try the requests against a local instance. The add, update and delete requests change the in-memory catalogue.

## Optional starter features

The AI routes need a separate service. Manual catalogue edits work without it. RetailOps starts with the [WebAssembly rules engine](WASM_RULES_ENGINE.md) disabled. Run `cargo test --locked` to check the three host tests against the compiled component in `tests/rule_engine.wasm`.

## Deployment and project credits

A push to main runs the [deployment workflow](.github/workflows/deploy.yaml). It publishes a Docker image tagged with the commit hash, updates product-service in the retailops namespace and waits for AKS to finish the rollout. [View the recorded deployment](https://github.com/abdullahi-17/bestbuy-product-service/actions/runs/49057216170).

I adapted the Lab 8 Algonquin Pet Store code for the CST8915 Best Buy project. The [project report](https://github.com/abdullahi-17/CST8915-FInal-Project#starter-code-and-ai-use) links the starter versions and describes how I used ChatGPT and Codex for development, testing and documentation.
