mod add;
mod ai;
mod delete;
mod get;
mod health;
mod update;

pub use add::*;
pub use ai::*;
pub use delete::*;
pub use get::*;
pub use health::*;
pub use update::*;

async fn read_product(
    mut payload: actix_web::web::Payload,
    max_size: usize,
) -> Result<crate::model::Product, actix_web::Error> {
    use futures_util::StreamExt;

    let mut body = actix_web::web::BytesMut::new();
    while let Some(chunk) = payload.next().await {
        let chunk = chunk?;
        if body.len() + chunk.len() > max_size {
            return Err(actix_web::error::ErrorBadRequest("overflow"));
        }
        body.extend_from_slice(&chunk);
    }
    let product: crate::model::Product = serde_json::from_slice(&body)
        .map_err(|_| actix_web::error::ErrorBadRequest("Invalid product"))?;
    let cents = f64::from(product.price) * 100.0;
    if product.name.trim().is_empty()
        || product.description.trim().is_empty()
        || !cents.is_finite()
        || cents < 0.99
        || (cents.round() / 100.0) as f32 != product.price
    {
        return Err(actix_web::error::ErrorBadRequest(
            "Check product name, description and price",
        ));
    }
    Ok(product)
}
