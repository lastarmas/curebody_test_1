use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use bigdecimal::BigDecimal;
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::models::{Cart, CartItem, Order, OrderItem, Product};
use crate::db::schema::{cart_items, carts, order_items, orders, products};
use crate::errors::{AppError, AppResult};
use crate::middleware::AuthUser;
use crate::AppState;

// ============================================================================
// DTOs
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct OrdersQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub status: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct OrderResponse {
    pub id: Uuid,
    pub order_number: String,
    pub status: String,
    pub payment_status: String,
    pub subtotal: String,
    pub tax_amount: String,
    pub shipping_amount: String,
    pub discount_amount: String,
    pub total: String,
    pub currency: String,
    pub items: Vec<OrderItemResponse>,
    pub shipping_address: ShippingAddressResponse,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
pub struct OrderItemResponse {
    pub id: Uuid,
    pub product_id: Uuid,
    pub product_name: String,
    pub product_sku: Option<String>,
    pub quantity: i32,
    pub unit_price: String,
    pub total_price: String,
}

#[derive(Debug, Serialize)]
pub struct ShippingAddressResponse {
    pub first_name: String,
    pub last_name: String,
    pub address: String,
    pub city: String,
    pub postal_code: String,
    pub country: String,
    pub phone: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateOrderRequest {
    pub shipping_first_name: String,
    pub shipping_last_name: String,
    pub shipping_address: String,
    pub shipping_city: String,
    pub shipping_postal_code: String,
    pub shipping_country: String,
    pub shipping_phone: Option<String>,
    pub billing_same_as_shipping: Option<bool>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CreateOrderResponse {
    pub order: OrderResponse,
    pub client_secret: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct OrdersListResponse {
    pub data: Vec<OrderResponse>,
    pub page: i64,
    pub per_page: i64,
    pub total: i64,
    pub total_pages: i64,
}

// ============================================================================
// HELPERS
// ============================================================================

fn generate_order_number() -> String {
    use chrono::Utc;
    let now = Utc::now();
    format!(
        "CUR-{}{:02}{:02}-{:04}",
        now.format("%y"),
        now.month(),
        now.day(),
        rand::random::<u16>() % 10000
    )
}

fn build_order_response(order: Order, items: Vec<OrderItem>) -> OrderResponse {
    OrderResponse {
        id: order.id,
        order_number: order.order_number,
        status: order.status,
        payment_status: order.payment_status,
        subtotal: order.subtotal.to_string(),
        tax_amount: order.tax_amount.to_string(),
        shipping_amount: order.shipping_amount.to_string(),
        discount_amount: order.discount_amount.to_string(),
        total: order.total.to_string(),
        currency: order.currency,
        items: items
            .into_iter()
            .map(|item| OrderItemResponse {
                id: item.id,
                product_id: item.product_id,
                product_name: item.product_name,
                product_sku: item.product_sku,
                quantity: item.quantity,
                unit_price: item.unit_price.to_string(),
                total_price: item.total_price.to_string(),
            })
            .collect(),
        shipping_address: ShippingAddressResponse {
            first_name: order.shipping_first_name,
            last_name: order.shipping_last_name,
            address: order.shipping_address,
            city: order.shipping_city,
            postal_code: order.shipping_postal_code,
            country: order.shipping_country,
            phone: order.shipping_phone,
        },
        created_at: order.created_at.to_rfc3339(),
    }
}

// ============================================================================
// HANDLERS
// ============================================================================

/// GET /api/orders
pub async fn list_orders(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Query(query): Query<OrdersQuery>,
) -> AppResult<Json<OrdersListResponse>> {
    let mut conn = state.pool.get()?;

    let page = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(10).min(50);
    let offset = (page - 1) * per_page;

    let mut base_query = orders::table
        .filter(orders::user_id.eq(auth_user.0.sub))
        .into_boxed();

    if let Some(status) = &query.status {
        base_query = base_query.filter(orders::status.eq(status));
    }

    let total: i64 = orders::table
        .filter(orders::user_id.eq(auth_user.0.sub))
        .count()
        .get_result(&mut conn)?;

    let orders_list: Vec<Order> = base_query
        .order(orders::created_at.desc())
        .offset(offset)
        .limit(per_page)
        .load(&mut conn)?;

    let order_ids: Vec<Uuid> = orders_list.iter().map(|o| o.id).collect();

    let all_items: Vec<OrderItem> = order_items::table
        .filter(order_items::order_id.eq_any(&order_ids))
        .load(&mut conn)?;

    let mut items_map: std::collections::HashMap<Uuid, Vec<OrderItem>> =
        std::collections::HashMap::new();
    for item in all_items {
        items_map.entry(item.order_id).or_default().push(item);
    }

    let data: Vec<OrderResponse> = orders_list
        .into_iter()
        .map(|order| {
            let items = items_map.remove(&order.id).unwrap_or_default();
            build_order_response(order, items)
        })
        .collect();

    let total_pages = (total as f64 / per_page as f64).ceil() as i64;

    Ok(Json(OrdersListResponse {
        data,
        page,
        per_page,
        total,
        total_pages,
    }))
}

/// GET /api/orders/:id
pub async fn get_order(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<OrderResponse>> {
    let mut conn = state.pool.get()?;

    let order = orders::table
        .filter(orders::id.eq(id))
        .filter(orders::user_id.eq(auth_user.0.sub))
        .first::<Order>(&mut conn)
        .optional()?
        .ok_or_else(|| AppError::NotFound("Commande non trouvée".to_string()))?;

    let items: Vec<OrderItem> = order_items::table
        .filter(order_items::order_id.eq(order.id))
        .load(&mut conn)?;

    Ok(Json(build_order_response(order, items)))
}

/// POST /api/orders
pub async fn create_order(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Json(payload): Json<CreateOrderRequest>,
) -> AppResult<(StatusCode, Json<CreateOrderResponse>)> {
    let mut conn = state.pool.get()?;

    // Récupérer le panier de l'utilisateur
    let cart = carts::table
        .filter(carts::user_id.eq(auth_user.0.sub))
        .first::<Cart>(&mut conn)
        .optional()?
        .ok_or_else(|| AppError::ValidationError("Panier vide".to_string()))?;

    let cart_items_list: Vec<(CartItem, Product)> = cart_items::table
        .inner_join(products::table)
        .filter(cart_items::cart_id.eq(cart.id))
        .load(&mut conn)?;

    if cart_items_list.is_empty() {
        return Err(AppError::ValidationError("Panier vide".to_string()));
    }

    // Calculer les totaux
    let mut subtotal = BigDecimal::from(0);
    for (item, product) in &cart_items_list {
        let item_total = &product.price * BigDecimal::from(item.quantity);
        subtotal += item_total;
    }

    let tax_rate = BigDecimal::from(20) / BigDecimal::from(100); // TVA 20%
    let tax_amount = &subtotal * &tax_rate;
    let shipping_amount = if subtotal >= BigDecimal::from(50) {
        BigDecimal::from(0)
    } else {
        BigDecimal::from(5)
    };
    let discount_amount = BigDecimal::from(0);
    let total = &subtotal + &tax_amount + &shipping_amount - &discount_amount;

    // Créer la commande
    let order_id = Uuid::new_v4();
    let order_number = generate_order_number();

    diesel::insert_into(orders::table)
        .values((
            orders::id.eq(order_id),
            orders::user_id.eq(auth_user.0.sub),
            orders::order_number.eq(&order_number),
            orders::status.eq("pending"),
            orders::payment_status.eq("pending"),
            orders::subtotal.eq(&subtotal),
            orders::tax_amount.eq(&tax_amount),
            orders::shipping_amount.eq(&shipping_amount),
            orders::discount_amount.eq(&discount_amount),
            orders::total.eq(&total),
            orders::currency.eq("EUR"),
            orders::shipping_first_name.eq(&payload.shipping_first_name),
            orders::shipping_last_name.eq(&payload.shipping_last_name),
            orders::shipping_address.eq(&payload.shipping_address),
            orders::shipping_city.eq(&payload.shipping_city),
            orders::shipping_postal_code.eq(&payload.shipping_postal_code),
            orders::shipping_country.eq(&payload.shipping_country),
            orders::shipping_phone.eq(&payload.shipping_phone),
            orders::billing_same_as_shipping.eq(payload.billing_same_as_shipping.unwrap_or(true)),
            orders::notes.eq(&payload.notes),
        ))
        .execute(&mut conn)?;

    // Créer les items de commande
    for (cart_item, product) in &cart_items_list {
        let item_total = &product.price * BigDecimal::from(cart_item.quantity);

        diesel::insert_into(order_items::table)
            .values((
                order_items::id.eq(Uuid::new_v4()),
                order_items::order_id.eq(order_id),
                order_items::product_id.eq(product.id),
                order_items::product_name.eq(&product.name),
                order_items::product_sku.eq(&product.sku),
                order_items::quantity.eq(cart_item.quantity),
                order_items::unit_price.eq(&product.price),
                order_items::total_price.eq(&item_total),
            ))
            .execute(&mut conn)?;

        // Mettre à jour le stock
        if product.track_quantity {
            diesel::update(products::table.find(product.id))
                .set(products::quantity.eq(products::quantity - cart_item.quantity))
                .execute(&mut conn)?;
        }
    }

    // Vider le panier
    diesel::delete(cart_items::table.filter(cart_items::cart_id.eq(cart.id)))
        .execute(&mut conn)?;

    // Récupérer la commande créée
    let order = orders::table.find(order_id).first::<Order>(&mut conn)?;

    let items: Vec<OrderItem> = order_items::table
        .filter(order_items::order_id.eq(order_id))
        .load(&mut conn)?;

    // TODO: Créer un PaymentIntent Stripe et retourner le client_secret
    let client_secret = None;

    Ok((
        StatusCode::CREATED,
        Json(CreateOrderResponse {
            order: build_order_response(order, items),
            client_secret,
        }),
    ))
}

/// PATCH /api/orders/:id/cancel
pub async fn cancel_order(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<OrderResponse>> {
    let mut conn = state.pool.get()?;

    let order = orders::table
        .filter(orders::id.eq(id))
        .filter(orders::user_id.eq(auth_user.0.sub))
        .first::<Order>(&mut conn)
        .optional()?
        .ok_or_else(|| AppError::NotFound("Commande non trouvée".to_string()))?;

    // Vérifier que la commande peut être annulée
    if order.status != "pending" && order.status != "confirmed" {
        return Err(AppError::ValidationError(
            "Cette commande ne peut plus être annulée".to_string(),
        ));
    }

    // Annuler la commande
    diesel::update(orders::table.find(id))
        .set((
            orders::status.eq("cancelled"),
            orders::payment_status.eq("cancelled"),
        ))
        .execute(&mut conn)?;

    // Restaurer le stock
    let items: Vec<OrderItem> = order_items::table
        .filter(order_items::order_id.eq(id))
        .load(&mut conn)?;

    for item in &items {
        diesel::update(products::table.find(item.product_id))
            .set(products::quantity.eq(products::quantity + item.quantity))
            .execute(&mut conn)?;
    }

    let updated_order = orders::table.find(id).first::<Order>(&mut conn)?;

    Ok(Json(build_order_response(updated_order, items)))
}
