use crate::localwasmtime::validate_product;
use crate::startup::AppState;
use actix_web::{web, Error, HttpResponse};

pub async fn add_product(
    data: web::Data<AppState>,
    payload: web::Payload,
) -> Result<HttpResponse, Error> {
    let mut product = super::read_product(payload, data.settings.max_size).await?;
    let mut catalogue = data
        .products
        .lock()
        .map_err(|_| actix_web::error::ErrorInternalServerError("Catalogue unavailable"))?;
    let mut next = catalogue.clone();
    let products = &mut next.products;
    product.id = next.next_id;
    next.next_id += 1;

    match validate_product(&data.settings, &product) {
        Ok(validated_product) => {
            // add product to products
            products.push(validated_product.clone());

            catalogue.commit(&data.catalogue_path, next).map_err(|_| {
                actix_web::error::ErrorInternalServerError("Could not save catalogue")
            })?;
            Ok(HttpResponse::Ok().json(validated_product))
        }
        Err(e) => Ok(HttpResponse::BadRequest().body(e.to_string())),
    }
}
