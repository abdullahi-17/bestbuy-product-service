use crate::model::ProductInfo;
use crate::startup::AppState;
use actix_web::{web, Error, HttpResponse};

pub async fn delete_product(
    data: web::Data<AppState>,
    path: web::Path<ProductInfo>,
) -> Result<HttpResponse, Error> {
    let mut catalogue = data
        .products
        .lock()
        .map_err(|_| actix_web::error::ErrorInternalServerError("Catalogue unavailable"))?;
    let mut next = catalogue.clone();
    let products = &mut next.products;

    // find product by id in products
    let index = products
        .iter()
        .position(|p| p.id == path.product_id)
        .ok_or_else(|| actix_web::error::ErrorNotFound("Product not found"))?;

    // remove product from products
    products.remove(index);

    catalogue
        .commit(&data.catalogue_path, next)
        .map_err(|_| actix_web::error::ErrorInternalServerError("Could not save catalogue"))?;
    Ok(HttpResponse::Ok().body(""))
}
