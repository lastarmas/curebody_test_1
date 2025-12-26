use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ============================================================================
// Auth Types
// ============================================================================

#[derive(Debug, Clone, Serialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    pub first_name: String,
    pub last_name: String,
    pub phone: Option<String>,
    pub newsletter_subscribed: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AuthResponse {
    pub access_token: String,
    pub token_type: String,
    pub user: User,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub age: Option<i32>,
    pub gender: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub newsletter_subscribed: bool,
}

// ============================================================================
// Product Types
// ============================================================================

#[derive(Debug, Clone, Deserialize)]
pub struct Product {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub description: String,
    pub short_description: Option<String>,
    pub price: String,
    pub compare_at_price: Option<String>,
    pub quantity: i32,
    pub category_id: Option<Uuid>,
    pub category: Option<Category>,
    pub image_url: Option<String>,
    pub images: Option<serde_json::Value>,
    pub tags: Option<serde_json::Value>,
    pub is_active: bool,
    pub is_featured: bool,
    pub rating: Option<f64>,
    pub reviews_count: i32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Category {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub image_url: Option<String>,
    pub is_active: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PaginatedProducts {
    pub data: Vec<Product>,
    pub page: i64,
    pub per_page: i64,
    pub total: i64,
    pub total_pages: i64,
}

// ============================================================================
// Cart Types
// ============================================================================

#[derive(Debug, Clone, Deserialize)]
pub struct Cart {
    pub id: Uuid,
    pub items: Vec<CartItem>,
    pub subtotal: String,
    pub items_count: i32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CartItem {
    pub id: Uuid,
    pub product_id: Uuid,
    pub product_name: String,
    pub product_slug: String,
    pub product_image: Option<String>,
    pub price: String,
    pub quantity: i32,
    pub total: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AddToCartRequest {
    pub product_id: Uuid,
    pub quantity: i32,
}

// ============================================================================
// Order Types
// ============================================================================

#[derive(Debug, Clone, Deserialize)]
pub struct Order {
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
    pub items: Vec<OrderItem>,
    pub shipping_address: ShippingAddress,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OrderItem {
    pub id: Uuid,
    pub product_id: Uuid,
    pub product_name: String,
    pub product_sku: Option<String>,
    pub quantity: i32,
    pub unit_price: String,
    pub total_price: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ShippingAddress {
    pub first_name: String,
    pub last_name: String,
    pub address: String,
    pub city: String,
    pub postal_code: String,
    pub country: String,
    pub phone: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CreateOrderRequest {
    pub shipping_first_name: String,
    pub shipping_last_name: String,
    pub shipping_address: String,
    pub shipping_city: String,
    pub shipping_postal_code: String,
    pub shipping_country: String,
    pub shipping_phone: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PaginatedOrders {
    pub data: Vec<Order>,
    pub page: i64,
    pub per_page: i64,
    pub total: i64,
    pub total_pages: i64,
}

// ============================================================================
// Cure Types
// ============================================================================

#[derive(Debug, Clone, Deserialize)]
pub struct Cure {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub description: String,
    pub duration_days: i32,
    pub difficulty_level: String,
    pub objectives: serde_json::Value,
    pub benefits: Option<serde_json::Value>,
    pub image_url: Option<String>,
    pub price: String,
    pub products: Option<Vec<CureProduct>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CureProduct {
    pub day_number: i32,
    pub quantity: i32,
    pub instructions: Option<String>,
    pub product: ProductSummary,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProductSummary {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub price: String,
    pub image_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PaginatedCures {
    pub data: Vec<Cure>,
    pub page: i64,
    pub per_page: i64,
    pub total: i64,
    pub total_pages: i64,
}

// ============================================================================
// API Error
// ============================================================================

#[derive(Debug, Clone, Deserialize)]
pub struct ApiError {
    pub error: bool,
    pub message: String,
    pub code: u16,
}
