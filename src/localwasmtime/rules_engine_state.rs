use wasmtime::component::*;
use wasmtime_wasi::{WasiCtx, WasiCtxBuilder, WasiCtxView, WasiView};

use super::aksstoredemo::rules::logging::{self, HostLogger};
use super::aksstoredemo::rules::types::Host as HostTypes;
use log::info;

pub struct RulesEngineState {
    table: ResourceTable,
    wasi_ctx: WasiCtx,
}

impl RulesEngineState {
    pub fn new() -> Self {
        let wasi_ctx = WasiCtxBuilder::new().inherit_stdio().build();
        let table = ResourceTable::new();
        Self { table, wasi_ctx }
    }
}

impl WasiView for RulesEngineState {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi_ctx,
            table: &mut self.table,
        }
    }
}

impl HostLogger for RulesEngineState {
    fn log(&mut self, this: Resource<logging::Logger>, message: String) -> anyhow::Result<()> {
        let resource: Resource<MyLogger> = Resource::new_own(this.rep());
        self.table.get::<MyLogger>(&resource)?;

        info!("{}", message);
        Ok(())
    }
    fn drop(&mut self, this: Resource<logging::Logger>) -> anyhow::Result<()> {
        let resource: Resource<MyLogger> = Resource::new_own(this.rep());
        Ok(self.table.delete::<MyLogger>(resource).map(|_| ())?)
    }
}

impl HostTypes for RulesEngineState {}

struct MyLogger;

impl logging::Host for RulesEngineState {
    fn get_logger(&mut self) -> anyhow::Result<Resource<logging::Logger>> {
        let resource = self.table.push::<MyLogger>(MyLogger)?;
        Ok(Resource::new_own(resource.rep()))
    }
}
