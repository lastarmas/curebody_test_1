use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::models::{Cart, CartItem, Product};
use crate::db::schema::{cart_items, carts, products};
use crate::errors::{AppError, AppResult};
use crate::middleware::AuthUser;
use crate::AppState;

// ============================================================================
// DTOs
// ============================================================================

#[derive(Debug, Serialize)]
pub struct CartResponse {
    pub id: Uuid,
    pub items: Vec<CartItemResponse>,
    pub subtotal: String,
    pub items_count: i32,
}

#[derive(Debug, Serialize)]
pub struct CartItemResponse {
    pub id: Uuid,
    pub product_id: Uuid,
    pub product_name: String,
    pub product_slug: String,
    pub product_image: Option<String>,
    pub price: String,
    pub quantity: i32,
    pub total: String,
}

#[derive(Debug, Deserialize)]
pub struct AddToCartRequest {
    pub product_id: Uuid,
    pub quantity: i32,
}

#[derive(Debug, Deserialize)]
pub struct UpdateCartItemRequest {
    pub quantity: i32,
}

// ============================================================================
// HELPERS
// ============================================================================

fn get_or_create_cart(conn: &mut diesel::PgConnection, user_id: Uuid) -> AppResult<Cart> {
    // Chercher un panier existant
    let existing_cart = carts::table
        .filter(carts::user_id.eq(user_id))
        .first::<Cart>(conn)
        .optional()?;

    if let Some(cart) = existing_cart {
        return Ok(cart);
    }

    // Créer un nouveau panier
    let new_cart_id = Uuid::new_v4();
    diesel::insert_into(carts::table)
        .values((
            carts::id.eq(new_cart_id),
            carts::user_id.eq(user_id),
        ))
        .execute(conn)?;

    carts::table
        .find(new_cart_id)
        .first::<Cart>(conn)
        .map_err(|e| AppError::DatabaseError(e.to_string()))
}

fn build_cart_response(
    conn: &mut diesel::PgConnection,
    cart: &Cart,
) -> AppResult<CartResponse> {
    let items: Vec<(CartItem, Product)> = cart_items::table
        .inner_join(products::table)
        .filter(cart_items::cart_id.eq(cart.id))
        .load(conn)?;

    let mut subtotal = bigdecimal::BigDecimal::from(0);
    let mut items_count = 0;

    let cart_items_response: Vec<CartItemResponse> = items
        .into_iter()
        .map(|(item, product)| {
            let item_total = &product.price * bigdecimal::BigDecimal::from(item.quantity);
            subtotal += &item_total;
            items_count += item.quantity;

            CartItemResponse {
                id: item.id,
                product_id: item.product_id,
                product_name: product.name,
                product_slug: product.slug,
                product_image: product.image_url,
                price: product.price.to_string(),
                quantity: item.quantity,
                total: item_total.to_string(),
            }
        })
        .collect();

    Ok(CartResponse {
        id: cart.id,
        items: cart_items_response,
        subtotal: subtotal.to_string(),
        items_count,
    })
}

// ============================================================================
// HANDLERS
// ============================================================================

/// GET /api/cart
pub async fn get_cart(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> AppResult<Json<CartResponse>> {
    let mut conn = state.pool.get()?;
    let cart = get_or_create_cart(&mut conn, auth_user.0.sub)?;
    let response = build_cart_response(&mut conn, &cart)?;
    Ok(Json(response))
}

/// POST /api/cart/items
pub async fn add_to_cart(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Json(payload): Json<AddToCartRequest>,
) -> AppResult<(StatusCode, Json<CartResponse>)> {
    if payload.quantity <= 0 {
        return Err(AppError::ValidationError(
            "La quantité doit être supérieure à 0".to_string(),
        ));
    }

    let mut conn = state.pool.get()?;

    // Vérifier que le produit existe et est actif
    let product = products::table
        .filter(products::id.eq(payload.product_id))
        .filter(products::is_active.eq(true))
        .first::<Product>(&mut conn)
        .optional()?
        .ok_or_else(|| AppError::NotFound("Produit non trouvé".to_string()))?;

    // Vérifier le stock
    if product.track_quantity && product.quantity < payload.quantity && !product.allow_backorder {
        return Err(AppError::ValidationError(format!(
            "Stock insuffisant. Disponible: {}",
            product.quantity
        )));
    }

    let cart = get_or_create_cart(&mut conn, auth_user.0.sub)?;

    // Vérifier si le produit est déjà dans le panier
    let existing_item = cart_items::table
        .filter(cart_items::cart_id.eq(cart.id))
        .filter(cart_items::product_id.eq(payload.product_id))
        .first::<CartItem>(&mut conn)
        .optional()?;

    if let Some(item) = existing_item {
        // Mettre à jour la quantité
        let new_quantity = item.quantity + payload.quantity;
        diesel::update(cart_items::table.find(item.id))
            .set(cart_items::quantity.eq(new_quantity))
            .execute(&mut conn)?;
    } else {
        // Ajouter un nouvel item
        diesel::insert_into(cart_items::table)
            .values((
                cart_items::id.eq(Uuid::new_v4()),
                cart_items::cart_id.eq(cart.id),
                cart_items::product_id.eq(payload.product_id),
                cart_items::quantity.eq(payload.quantity),
            ))
            .execute(&mut conn)?;
    }

    let response = build_cart_response(&mut conn, &cart)?;
    Ok((StatusCode::CREATED, Json(response)))
}

/// PATCH /api/cart/items/:id
pub async fn update_cart_item(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(item_id): Path<Uuid>,
    Json(payload): Json<UpdateCartItemRequest>,
) -> AppResult<Json<CartResponse>> {
    let mut conn = state.pool.get()?;
    let cart = get_or_create_cart(&mut conn, auth_user.0.sub)?;

    // Vérifier que l'item appartient au panier de l'utilisateur
    let item = cart_items::table
        .filter(cart_items::id.eq(item_id))
        .filter(cart_items::cart_id.eq(cart.id))
        .first::<CartItem>(&mut conn)
        .optional()?
        .ok_or_else(|| AppError::NotFound("Article non trouvé dans le panier".to_string()))?;

    if payload.quantity <= 0 {
        // Supprimer l'item
        diesel::delete(cart_items::table.find(item.id))
            .execute(&mut conn)?;
    } else {
        // Vérifier le stock
        let product = products::table
            .find(item.product_id)
            .first::<Product>(&mut conn)?;

        if product.track_quantity && product.quantity < payload.quantity && !product.allow_backorder
        {
            return Err(AppError::ValidationError(format!(
                "Stock insuffisant. Disponible: {}",
                product.quantity
            )));
        }

        diesel::update(cart_items::table.find(item.id))
            .set(cart_items::quantity.eq(payload.quantity))
            .execute(&mut conn)?;
    }

    let response = build_cart_response(&mut conn, &cart)?;
    Ok(Json(response))
}

/// DELETE /api/cart/items/:id
pub async fn remove_from_cart(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(item_id): Path<Uuid>,
) -> AppResult<Json<CartResponse>> {
    let mut conn = state.pool.get()?;
    let cart = get_or_create_cart(&mut conn, auth_user.0.sub)?;

    // Vérifier que l'item appartient au panier de l'utilisateur
    let item = cart_items::table
        .filter(cart_items::id.eq(item_id))
        .filter(cart_items::cart_id.eq(cart.id))
        .first::<CartItem>(&mut conn)
        .optional()?
        .ok_or_else(|| AppError::NotFound("Article non trouvé dans le panier".to_string()))?;

    diesel::delete(cart_items::table.find(item.id))
        .execute(&mut conn)?;

    let response = build_cart_response(&mut conn, &cart)?;
    Ok(Json(response))
}

/// DELETE /api/cart
pub async fn clear_cart(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> AppResult<Json<CartResponse>> {
    let mut conn = state.pool.get()?;
    let cart = get_or_create_cart(&mut conn, auth_user.0.sub)?;

    diesel::delete(cart_items::table.filter(cart_items::cart_id.eq(cart.id)))
        .execute(&mut conn)?;

    let response = build_cart_response(&mut conn, &cart)?;
    Ok(Json(response))
}
