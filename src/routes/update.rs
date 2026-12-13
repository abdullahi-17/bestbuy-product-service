use crate::localwasmtime::validate_product;
use crate::startup::AppState;
use actix_web::{web, Error, HttpResponse};

pub async fn update_product(
    data: web::Data<AppState>,
    payload: web::Payload,
) -> Result<HttpResponse, Error> {
    let product = super::read_product(payload, data.settings.max_size).await?;
    let mut products = data.products.lock().unwrap();

    match validate_product(&data.settings, &product) {
        Ok(validated_product) => {
            // replace product with same id
            let index = products.iter().position(|p| p.id == product.id).unwrap();
            products[index] = validated_product.clone();

            Ok(HttpResponse::Ok().json(validated_product))
        }
        Err(e) => Ok(HttpResponse::BadRequest().body(e.to_string())),
    }
}
