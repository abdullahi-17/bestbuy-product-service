use crate::model::ProductInfo;
use crate::startup::AppState;
use actix_web::{web, Error, HttpResponse};

pub async fn get_product(
    data: web::Data<AppState>,
    path: web::Path<ProductInfo>,
) -> Result<HttpResponse, Error> {
    let catalogue = data
        .products
        .lock()
        .map_err(|_| actix_web::error::ErrorInternalServerError("Catalogue unavailable"))?;
    let products = &catalogue.products;

    // find product by id in products
    let index = products.iter().position(|p| p.id == path.product_id);
    if let Some(i) = index {
        return Ok(HttpResponse::Ok().json(&products[i]));
    } else {
        return Ok(HttpResponse::NotFound().body("Product not found"));
    }
}

pub async fn get_products(data: web::Data<AppState>) -> Result<HttpResponse, Error> {
    let catalogue = data
        .products
        .lock()
        .map_err(|_| actix_web::error::ErrorInternalServerError("Catalogue unavailable"))?;
    let products = &catalogue.products;
    Ok(HttpResponse::Ok().json(&*products))
}
