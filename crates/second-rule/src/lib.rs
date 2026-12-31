wit_bindgen::generate!({
    path: "../../rule_engine.wit",
    world: "rule-extension",
});

export!(Component);

use aksstoredemo::rules::{engine as downstream, logging};
use exports::aksstoredemo::rules::engine::{Error, Guest, Product};

struct Component;

impl Guest for Component {
    fn execute(input: Product) -> Result<Product, Error> {
        logging::get_logger().log("Checking price to ensure it is lower than $100.00");
        if input.price > 100.0 {
            return Err(Error::PricingStandardsViolation(
                "Price is too high!".to_string(),
            ));
        }

        downstream::execute(&input)
    }
}
