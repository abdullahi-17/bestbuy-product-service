# RetailOps | Product service

[Azure Kubernetes Platform](https://github.com/abdullahi-17/CST8915-FInal-Project) · [Deployment evidence](https://github.com/abdullahi-17/bestbuy-product-service/actions/runs/49065064542)

Store Front and Store Admin share this Rust API. A fresh instance starts with [12 electronics products](src/data.rs). The first successful change writes a JSON snapshot to `.retailops/catalogue.json`. Set CATALOGUE_PATH to choose a writable location. The service loads that snapshot on restart. If the snapshot is unreadable, startup fails instead of silently resetting edits.

Use one writer per snapshot. A container needs a persistent volume for the file to survive replacement. Multiple replicas need shared transactional storage before scaling. Use a separate test path for destructive tests.

## Run locally

Install [Rust](https://www.rust-lang.org/tools/install) 1.99 and run the service from this directory. The catalogue works without the order queue or database.

```bash
cargo run
```

The API listens on port 3002. Open [health](http://localhost:3002/health), then [the catalogue](http://localhost:3002/). In a fresh instance, [product 4](http://localhost:3002/4) should be a PlayStation 5 priced at $649.99 CAD.

Use [test-product-service.http](test-product-service.http) with a disposable catalogue. Successful changes persist on disk.

## Optional starter features

The AI routes need a separate service. Manual catalogue edits work without it. RetailOps starts with the [WebAssembly rules engine](WASM_RULES_ENGINE.md) disabled. Run `cargo test --locked` to check the three host tests against the compiled component in `tests/rule_engine.wasm`.

## Developer checks

Use [the example](.env.example) as a reference for local shell variables. The Makefile does not load it automatically. Run `make check` to verify this service and `make run` to start it with the settings above. The catalogue runs without Azure.

## Deployment and project credits

[Service CI](.github/workflows/ci.yaml) runs on pull requests targeting main, pushes to main and manual verification. It scans the source, dependency locks and Dockerfile, runs the local checks, then builds and scans a Docker image on the runner. The image stays on the runner.

[Publish and deploy](.github/workflows/deploy.yaml) is manual. It requires main, explicit confirmation, the repository variable `ENABLE_AKS_DEPLOY=true` and a successful verification job. The rebuilt release image must pass a second scan before Docker Hub login. Leave the variable unset for the retired Azure environment. The recorded deployment above predates this change.

I adapted the Algonquin Pet Store starter code for CST8915. See [starter versions and AI assistance](https://github.com/abdullahi-17/CST8915-FInal-Project#starter-code-and-ai-use) for the original sources and my contributions.
