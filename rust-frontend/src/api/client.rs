use gloo_net::http::Request;
use gloo_storage::{LocalStorage, Storage};
use serde::{de::DeserializeOwned, Serialize};

use super::types::*;

const API_BASE_URL: &str = "http://localhost:8000/api";
const AUTH_TOKEN_KEY: &str = "curebidy_auth_token";

pub struct ApiClient;

impl ApiClient {
    fn get_auth_token() -> Option<String> {
        LocalStorage::get::<String>(AUTH_TOKEN_KEY).ok()
    }

    pub fn set_auth_token(token: &str) {
        let _ = LocalStorage::set(AUTH_TOKEN_KEY, token);
    }

    pub fn clear_auth_token() {
        LocalStorage::delete(AUTH_TOKEN_KEY);
    }

    pub fn is_authenticated() -> bool {
        Self::get_auth_token().is_some()
    }

    async fn request<T: DeserializeOwned>(
        method: &str,
        endpoint: &str,
        body: Option<impl Serialize>,
        auth: bool,
    ) -> Result<T, String> {
        let url = format!("{}{}", API_BASE_URL, endpoint);

        let mut request = match method {
            "GET" => Request::get(&url),
            "POST" => Request::post(&url),
            "PATCH" => Request::patch(&url),
            "DELETE" => Request::delete(&url),
            _ => return Err("Invalid HTTP method".to_string()),
        };

        request = request.header("Content-Type", "application/json");

        if auth {
            if let Some(token) = Self::get_auth_token() {
                request = request.header("Authorization", &format!("Bearer {}", token));
            }
        }

        let request = if let Some(body) = body {
            request.json(&body).map_err(|e| e.to_string())?
        } else {
            request
        };

        let response = request.send().await.map_err(|e| e.to_string())?;

        if response.ok() {
            response.json::<T>().await.map_err(|e| e.to_string())
        } else {
            let error: ApiError = response
                .json()
                .await
                .unwrap_or(ApiError {
                    error: true,
                    message: "Une erreur est survenue".to_string(),
                    code: 500,
                });
            Err(error.message)
        }
    }

    // ========================================================================
    // Auth Endpoints
    // ========================================================================

    pub async fn login(email: &str, password: &str) -> Result<AuthResponse, String> {
        let body = LoginRequest {
            email: email.to_string(),
            password: password.to_string(),
        };
        let response: AuthResponse = Self::request("POST", "/auth/login", Some(body), false).await?;
        Self::set_auth_token(&response.access_token);
        Ok(response)
    }

    pub async fn register(
        email: &str,
        password: &str,
        first_name: &str,
        last_name: &str,
        phone: Option<String>,
        newsletter: bool,
    ) -> Result<AuthResponse, String> {
        let body = RegisterRequest {
            email: email.to_string(),
            password: password.to_string(),
            first_name: first_name.to_string(),
            last_name: last_name.to_string(),
            phone,
            newsletter_subscribed: newsletter,
        };
        let response: AuthResponse = Self::request("POST", "/auth/register", Some(body), false).await?;
        Self::set_auth_token(&response.access_token);
        Ok(response)
    }

    pub async fn logout() -> Result<(), String> {
        let _: serde_json::Value = Self::request("POST", "/auth/logout", None::<()>, true).await?;
        Self::clear_auth_token();
        Ok(())
    }

    pub async fn get_profile() -> Result<User, String> {
        Self::request("GET", "/auth/me", None::<()>, true).await
    }

    // ========================================================================
    // Products Endpoints
    // ========================================================================

    pub async fn get_products(
        page: Option<i64>,
        category: Option<&str>,
        search: Option<&str>,
        featured: Option<bool>,
    ) -> Result<PaginatedProducts, String> {
        let mut params = vec![];
        if let Some(p) = page {
            params.push(format!("page={}", p));
        }
        if let Some(c) = category {
            params.push(format!("category={}", c));
        }
        if let Some(s) = search {
            params.push(format!("search={}", s));
        }
        if let Some(f) = featured {
            params.push(format!("featured={}", f));
        }

        let query = if params.is_empty() {
            String::new()
        } else {
            format!("?{}", params.join("&"))
        };

        Self::request("GET", &format!("/products{}", query), None::<()>, false).await
    }

    pub async fn get_featured_products() -> Result<Vec<Product>, String> {
        Self::request("GET", "/products/featured", None::<()>, false).await
    }

    pub async fn get_product_by_slug(slug: &str) -> Result<Product, String> {
        Self::request("GET", &format!("/products/slug/{}", slug), None::<()>, false).await
    }

    // ========================================================================
    // Categories Endpoints
    // ========================================================================

    pub async fn get_categories() -> Result<Vec<Category>, String> {
        Self::request("GET", "/categories", None::<()>, false).await
    }

    pub async fn get_category_by_slug(slug: &str) -> Result<Category, String> {
        Self::request("GET", &format!("/categories/slug/{}", slug), None::<()>, false).await
    }

    pub async fn get_category_products(
        category_id: &str,
        page: Option<i64>,
    ) -> Result<PaginatedProducts, String> {
        let query = page.map_or(String::new(), |p| format!("?page={}", p));
        Self::request(
            "GET",
            &format!("/categories/{}/products{}", category_id, query),
            None::<()>,
            false,
        )
        .await
    }

    // ========================================================================
    // Cart Endpoints
    // ========================================================================

    pub async fn get_cart() -> Result<Cart, String> {
        Self::request("GET", "/cart", None::<()>, true).await
    }

    pub async fn add_to_cart(product_id: uuid::Uuid, quantity: i32) -> Result<Cart, String> {
        let body = AddToCartRequest {
            product_id,
            quantity,
        };
        Self::request("POST", "/cart/items", Some(body), true).await
    }

    pub async fn update_cart_item(item_id: uuid::Uuid, quantity: i32) -> Result<Cart, String> {
        #[derive(Serialize)]
        struct UpdateRequest {
            quantity: i32,
        }
        Self::request(
            "PATCH",
            &format!("/cart/items/{}", item_id),
            Some(UpdateRequest { quantity }),
            true,
        )
        .await
    }

    pub async fn remove_from_cart(item_id: uuid::Uuid) -> Result<Cart, String> {
        Self::request("DELETE", &format!("/cart/items/{}", item_id), None::<()>, true).await
    }

    pub async fn clear_cart() -> Result<Cart, String> {
        Self::request("DELETE", "/cart", None::<()>, true).await
    }

    // ========================================================================
    // Orders Endpoints
    // ========================================================================

    pub async fn get_orders(page: Option<i64>) -> Result<PaginatedOrders, String> {
        let query = page.map_or(String::new(), |p| format!("?page={}", p));
        Self::request("GET", &format!("/orders{}", query), None::<()>, true).await
    }

    pub async fn get_order(id: uuid::Uuid) -> Result<Order, String> {
        Self::request("GET", &format!("/orders/{}", id), None::<()>, true).await
    }

    pub async fn create_order(request: CreateOrderRequest) -> Result<Order, String> {
        #[derive(Deserialize)]
        struct CreateOrderResponse {
            order: Order,
        }
        let response: CreateOrderResponse =
            Self::request("POST", "/orders", Some(request), true).await?;
        Ok(response.order)
    }

    // ========================================================================
    // Cures Endpoints
    // ========================================================================

    pub async fn get_cures(page: Option<i64>) -> Result<PaginatedCures, String> {
        let query = page.map_or(String::new(), |p| format!("?page={}", p));
        Self::request("GET", &format!("/cures{}", query), None::<()>, false).await
    }

    pub async fn get_cure_by_slug(slug: &str) -> Result<Cure, String> {
        Self::request("GET", &format!("/cures/slug/{}", slug), None::<()>, false).await
    }
}
