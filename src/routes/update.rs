use crate::localwasmtime::validate_product;
use crate::startup::AppState;
use actix_web::{web, Error, HttpResponse};

pub async fn update_product(
    data: web::Data<AppState>,
    payload: web::Payload,
) -> Result<HttpResponse, Error> {
    let product = super::read_product(payload, data.settings.max_size).await?;
    let mut catalogue = data
        .products
        .lock()
        .map_err(|_| actix_web::error::ErrorInternalServerError("Catalogue unavailable"))?;
    let mut next = catalogue.clone();
    let products = &mut next.products;

    match validate_product(&data.settings, &product) {
        Ok(validated_product) => {
            // replace product with same id
            let index = products
                .iter()
                .position(|p| p.id == product.id)
                .ok_or_else(|| actix_web::error::ErrorNotFound("Product not found"))?;
            products[index] = validated_product.clone();

            catalogue.commit(&data.catalogue_path, next).map_err(|_| {
                actix_web::error::ErrorInternalServerError("Could not save catalogue")
            })?;
            Ok(HttpResponse::Ok().json(validated_product))
        }
        Err(e) => Ok(HttpResponse::BadRequest().body(e.to_string())),
    }
}
