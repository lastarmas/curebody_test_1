use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use bigdecimal::BigDecimal;

use crate::db::models::{Category, NewProduct, Product};
use crate::db::schema::{categories, products};
use crate::errors::{AppError, AppResult};
use crate::middleware::AuthUser;
use crate::AppState;

// ============================================================================
// DTOs
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct ProductsQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub category: Option<String>,
    pub search: Option<String>,
    pub min_price: Option<f64>,
    pub max_price: Option<f64>,
    pub featured: Option<bool>,
    pub sort_by: Option<String>,
    pub order: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ProductResponse {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub description: String,
    pub short_description: Option<String>,
    pub price: String,
    pub compare_at_price: Option<String>,
    pub quantity: i32,
    pub category_id: Option<Uuid>,
    pub category: Option<CategoryResponse>,
    pub image_url: Option<String>,
    pub images: Option<serde_json::Value>,
    pub tags: Option<serde_json::Value>,
    pub is_active: bool,
    pub is_featured: bool,
    pub rating: Option<f64>,
    pub reviews_count: i32,
}

#[derive(Debug, Serialize)]
pub struct CategoryResponse {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub image_url: Option<String>,
    pub is_active: bool,
}

impl From<Category> for CategoryResponse {
    fn from(cat: Category) -> Self {
        CategoryResponse {
            id: cat.id,
            name: cat.name,
            slug: cat.slug,
            description: cat.description,
            image_url: cat.image_url,
            is_active: cat.is_active,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub page: i64,
    pub per_page: i64,
    pub total: i64,
    pub total_pages: i64,
}

#[derive(Debug, Deserialize)]
pub struct CreateProductRequest {
    pub name: String,
    pub slug: Option<String>,
    pub description: String,
    pub short_description: Option<String>,
    pub price: f64,
    pub compare_at_price: Option<f64>,
    pub sku: Option<String>,
    pub quantity: i32,
    pub category_id: Option<Uuid>,
    pub image_url: Option<String>,
    pub images: Option<serde_json::Value>,
    pub tags: Option<serde_json::Value>,
    pub is_featured: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct CreateCategoryRequest {
    pub name: String,
    pub slug: Option<String>,
    pub description: Option<String>,
    pub image_url: Option<String>,
    pub parent_id: Option<Uuid>,
    pub display_order: Option<i32>,
}

// ============================================================================
// HANDLERS - Products
// ============================================================================

/// GET /api/products
pub async fn list_products(
    State(state): State<AppState>,
    Query(query): Query<ProductsQuery>,
) -> AppResult<Json<PaginatedResponse<ProductResponse>>> {
    let mut conn = state.pool.get()?;

    let page = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(12).min(100);
    let offset = (page - 1) * per_page;

    // Construire la requête de base
    let mut base_query = products::table
        .filter(products::is_active.eq(true))
        .into_boxed();

    // Filtrer par catégorie
    if let Some(cat_slug) = &query.category {
        let category = categories::table
            .filter(categories::slug.eq(cat_slug))
            .first::<Category>(&mut conn)
            .optional()?;

        if let Some(cat) = category {
            base_query = base_query.filter(products::category_id.eq(cat.id));
        }
    }

    // Filtrer par recherche
    if let Some(search) = &query.search {
        let search_pattern = format!("%{}%", search.to_lowercase());
        base_query = base_query.filter(
            products::name.ilike(&search_pattern)
                .or(products::description.ilike(&search_pattern))
        );
    }

    // Filtrer par featured
    if let Some(featured) = query.featured {
        base_query = base_query.filter(products::is_featured.eq(featured));
    }

    // Compter le total
    let total: i64 = products::table
        .filter(products::is_active.eq(true))
        .count()
        .get_result(&mut conn)?;

    // Appliquer la pagination
    let products_list: Vec<Product> = base_query
        .order(products::created_at.desc())
        .offset(offset)
        .limit(per_page)
        .load(&mut conn)?;

    // Charger les catégories associées
    let category_ids: Vec<Uuid> = products_list
        .iter()
        .filter_map(|p| p.category_id)
        .collect();

    let categories_map: std::collections::HashMap<Uuid, Category> = categories::table
        .filter(categories::id.eq_any(&category_ids))
        .load::<Category>(&mut conn)?
        .into_iter()
        .map(|c| (c.id, c))
        .collect();

    // Construire la réponse
    let data: Vec<ProductResponse> = products_list
        .into_iter()
        .map(|p| {
            let category = p.category_id
                .and_then(|cid| categories_map.get(&cid).cloned())
                .map(|c| c.into());

            ProductResponse {
                id: p.id,
                name: p.name,
                slug: p.slug,
                description: p.description,
                short_description: p.short_description,
                price: p.price.to_string(),
                compare_at_price: p.compare_at_price.map(|p| p.to_string()),
                quantity: p.quantity,
                category_id: p.category_id,
                category,
                image_url: p.image_url,
                images: p.images,
                tags: p.tags,
                is_active: p.is_active,
                is_featured: p.is_featured,
                rating: p.rating,
                reviews_count: p.reviews_count,
            }
        })
        .collect();

    let total_pages = (total as f64 / per_page as f64).ceil() as i64;

    Ok(Json(PaginatedResponse {
        data,
        page,
        per_page,
        total,
        total_pages,
    }))
}

/// GET /api/products/:id
pub async fn get_product(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<ProductResponse>> {
    let mut conn = state.pool.get()?;

    let product = products::table
        .filter(products::id.eq(id))
        .filter(products::is_active.eq(true))
        .first::<Product>(&mut conn)
        .optional()?
        .ok_or_else(|| AppError::NotFound("Produit non trouvé".to_string()))?;

    let category = if let Some(cid) = product.category_id {
        categories::table
            .find(cid)
            .first::<Category>(&mut conn)
            .optional()?
            .map(|c| c.into())
    } else {
        None
    };

    Ok(Json(ProductResponse {
        id: product.id,
        name: product.name,
        slug: product.slug,
        description: product.description,
        short_description: product.short_description,
        price: product.price.to_string(),
        compare_at_price: product.compare_at_price.map(|p| p.to_string()),
        quantity: product.quantity,
        category_id: product.category_id,
        category,
        image_url: product.image_url,
        images: product.images,
        tags: product.tags,
        is_active: product.is_active,
        is_featured: product.is_featured,
        rating: product.rating,
        reviews_count: product.reviews_count,
    }))
}

/// GET /api/products/slug/:slug
pub async fn get_product_by_slug(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> AppResult<Json<ProductResponse>> {
    let mut conn = state.pool.get()?;

    let product = products::table
        .filter(products::slug.eq(&slug))
        .filter(products::is_active.eq(true))
        .first::<Product>(&mut conn)
        .optional()?
        .ok_or_else(|| AppError::NotFound("Produit non trouvé".to_string()))?;

    let category = if let Some(cid) = product.category_id {
        categories::table
            .find(cid)
            .first::<Category>(&mut conn)
            .optional()?
            .map(|c| c.into())
    } else {
        None
    };

    Ok(Json(ProductResponse {
        id: product.id,
        name: product.name,
        slug: product.slug,
        description: product.description,
        short_description: product.short_description,
        price: product.price.to_string(),
        compare_at_price: product.compare_at_price.map(|p| p.to_string()),
        quantity: product.quantity,
        category_id: product.category_id,
        category,
        image_url: product.image_url,
        images: product.images,
        tags: product.tags,
        is_active: product.is_active,
        is_featured: product.is_featured,
        rating: product.rating,
        reviews_count: product.reviews_count,
    }))
}

/// GET /api/products/featured
pub async fn get_featured_products(
    State(state): State<AppState>,
) -> AppResult<Json<Vec<ProductResponse>>> {
    let mut conn = state.pool.get()?;

    let products_list: Vec<Product> = products::table
        .filter(products::is_active.eq(true))
        .filter(products::is_featured.eq(true))
        .order(products::created_at.desc())
        .limit(8)
        .load(&mut conn)?;

    let category_ids: Vec<Uuid> = products_list
        .iter()
        .filter_map(|p| p.category_id)
        .collect();

    let categories_map: std::collections::HashMap<Uuid, Category> = categories::table
        .filter(categories::id.eq_any(&category_ids))
        .load::<Category>(&mut conn)?
        .into_iter()
        .map(|c| (c.id, c))
        .collect();

    let data: Vec<ProductResponse> = products_list
        .into_iter()
        .map(|p| {
            let category = p.category_id
                .and_then(|cid| categories_map.get(&cid).cloned())
                .map(|c| c.into());

            ProductResponse {
                id: p.id,
                name: p.name,
                slug: p.slug,
                description: p.description,
                short_description: p.short_description,
                price: p.price.to_string(),
                compare_at_price: p.compare_at_price.map(|p| p.to_string()),
                quantity: p.quantity,
                category_id: p.category_id,
                category,
                image_url: p.image_url,
                images: p.images,
                tags: p.tags,
                is_active: p.is_active,
                is_featured: p.is_featured,
                rating: p.rating,
                reviews_count: p.reviews_count,
            }
        })
        .collect();

    Ok(Json(data))
}

// ============================================================================
// HANDLERS - Categories
// ============================================================================

/// GET /api/categories
pub async fn list_categories(
    State(state): State<AppState>,
) -> AppResult<Json<Vec<CategoryResponse>>> {
    let mut conn = state.pool.get()?;

    let categories_list: Vec<Category> = categories::table
        .filter(categories::is_active.eq(true))
        .order(categories::display_order.asc())
        .load(&mut conn)?;

    let data: Vec<CategoryResponse> = categories_list
        .into_iter()
        .map(|c| c.into())
        .collect();

    Ok(Json(data))
}

/// GET /api/categories/:id
pub async fn get_category(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<CategoryResponse>> {
    let mut conn = state.pool.get()?;

    let category = categories::table
        .filter(categories::id.eq(id))
        .first::<Category>(&mut conn)
        .optional()?
        .ok_or_else(|| AppError::NotFound("Catégorie non trouvée".to_string()))?;

    Ok(Json(category.into()))
}

/// GET /api/categories/slug/:slug
pub async fn get_category_by_slug(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> AppResult<Json<CategoryResponse>> {
    let mut conn = state.pool.get()?;

    let category = categories::table
        .filter(categories::slug.eq(&slug))
        .first::<Category>(&mut conn)
        .optional()?
        .ok_or_else(|| AppError::NotFound("Catégorie non trouvée".to_string()))?;

    Ok(Json(category.into()))
}

/// GET /api/categories/:id/products
pub async fn get_category_products(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Query(query): Query<ProductsQuery>,
) -> AppResult<Json<PaginatedResponse<ProductResponse>>> {
    let mut conn = state.pool.get()?;

    // Vérifier que la catégorie existe
    let category = categories::table
        .find(id)
        .first::<Category>(&mut conn)
        .optional()?
        .ok_or_else(|| AppError::NotFound("Catégorie non trouvée".to_string()))?;

    let page = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(12).min(100);
    let offset = (page - 1) * per_page;

    let total: i64 = products::table
        .filter(products::category_id.eq(id))
        .filter(products::is_active.eq(true))
        .count()
        .get_result(&mut conn)?;

    let products_list: Vec<Product> = products::table
        .filter(products::category_id.eq(id))
        .filter(products::is_active.eq(true))
        .order(products::created_at.desc())
        .offset(offset)
        .limit(per_page)
        .load(&mut conn)?;

    let data: Vec<ProductResponse> = products_list
        .into_iter()
        .map(|p| ProductResponse {
            id: p.id,
            name: p.name,
            slug: p.slug,
            description: p.description,
            short_description: p.short_description,
            price: p.price.to_string(),
            compare_at_price: p.compare_at_price.map(|pr| pr.to_string()),
            quantity: p.quantity,
            category_id: p.category_id,
            category: Some(CategoryResponse::from(category.clone())),
            image_url: p.image_url,
            images: p.images,
            tags: p.tags,
            is_active: p.is_active,
            is_featured: p.is_featured,
            rating: p.rating,
            reviews_count: p.reviews_count,
        })
        .collect();

    let total_pages = (total as f64 / per_page as f64).ceil() as i64;

    Ok(Json(PaginatedResponse {
        data,
        page,
        per_page,
        total,
        total_pages,
    }))
}
