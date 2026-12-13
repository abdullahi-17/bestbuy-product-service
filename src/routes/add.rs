use crate::localwasmtime::validate_product;
use crate::startup::AppState;
use actix_web::{web, Error, HttpResponse};

pub async fn add_product(
    data: web::Data<AppState>,
    payload: web::Payload,
) -> Result<HttpResponse, Error> {
    let mut product = super::read_product(payload, data.settings.max_size).await?;
    let mut products = data.products.lock().unwrap();
    product.id = products.len() as i32 + 1;

    match validate_product(&data.settings, &product) {
        Ok(validated_product) => {
            // add product to products
            products.push(validated_product.clone());

            Ok(HttpResponse::Ok().json(validated_product))
        }
        Err(e) => Ok(HttpResponse::BadRequest().body(e.to_string())),
    }
}
