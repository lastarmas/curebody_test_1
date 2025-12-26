use axum::{
    extract::{Path, Query, State},
    Json,
};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::models::{Cure, CureProduct, Product};
use crate::db::schema::{cure_products, cures, products};
use crate::errors::{AppError, AppResult};
use crate::AppState;

// ============================================================================
// DTOs
// ============================================================================

#[derive(Debug, Deserialize)]
pub struct CuresQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub objective: Option<String>,
    pub difficulty: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CureResponse {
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
    pub products: Option<Vec<CureProductResponse>>,
}

#[derive(Debug, Serialize)]
pub struct CureProductResponse {
    pub day_number: i32,
    pub quantity: i32,
    pub instructions: Option<String>,
    pub product: ProductSummary,
}

#[derive(Debug, Serialize)]
pub struct ProductSummary {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub price: String,
    pub image_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CuresListResponse {
    pub data: Vec<CureResponse>,
    pub page: i64,
    pub per_page: i64,
    pub total: i64,
    pub total_pages: i64,
}

// ============================================================================
// HANDLERS
// ============================================================================

/// GET /api/cures
pub async fn list_cures(
    State(state): State<AppState>,
    Query(query): Query<CuresQuery>,
) -> AppResult<Json<CuresListResponse>> {
    let mut conn = state.pool.get()?;

    let page = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(12).min(50);
    let offset = (page - 1) * per_page;

    let mut base_query = cures::table
        .filter(cures::is_active.eq(true))
        .into_boxed();

    if let Some(difficulty) = &query.difficulty {
        base_query = base_query.filter(cures::difficulty_level.eq(difficulty));
    }

    let total: i64 = cures::table
        .filter(cures::is_active.eq(true))
        .count()
        .get_result(&mut conn)?;

    let cures_list: Vec<Cure> = base_query
        .order(cures::created_at.desc())
        .offset(offset)
        .limit(per_page)
        .load(&mut conn)?;

    let data: Vec<CureResponse> = cures_list
        .into_iter()
        .map(|cure| CureResponse {
            id: cure.id,
            name: cure.name,
            slug: cure.slug,
            description: cure.description,
            duration_days: cure.duration_days,
            difficulty_level: cure.difficulty_level,
            objectives: cure.objectives,
            benefits: cure.benefits,
            image_url: cure.image_url,
            price: cure.price.to_string(),
            products: None, // Pas de produits dans la liste
        })
        .collect();

    let total_pages = (total as f64 / per_page as f64).ceil() as i64;

    Ok(Json(CuresListResponse {
        data,
        page,
        per_page,
        total,
        total_pages,
    }))
}

/// GET /api/cures/:id
pub async fn get_cure(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> AppResult<Json<CureResponse>> {
    let mut conn = state.pool.get()?;

    let cure = cures::table
        .filter(cures::id.eq(id))
        .filter(cures::is_active.eq(true))
        .first::<Cure>(&mut conn)
        .optional()?
        .ok_or_else(|| AppError::NotFound("Cure non trouvée".to_string()))?;

    // Charger les produits de la cure
    let cure_products_list: Vec<(CureProduct, Product)> = cure_products::table
        .inner_join(products::table)
        .filter(cure_products::cure_id.eq(cure.id))
        .order(cure_products::day_number.asc())
        .load(&mut conn)?;

    let products_response: Vec<CureProductResponse> = cure_products_list
        .into_iter()
        .map(|(cp, product)| CureProductResponse {
            day_number: cp.day_number,
            quantity: cp.quantity,
            instructions: cp.instructions,
            product: ProductSummary {
                id: product.id,
                name: product.name,
                slug: product.slug,
                price: product.price.to_string(),
                image_url: product.image_url,
            },
        })
        .collect();

    Ok(Json(CureResponse {
        id: cure.id,
        name: cure.name,
        slug: cure.slug,
        description: cure.description,
        duration_days: cure.duration_days,
        difficulty_level: cure.difficulty_level,
        objectives: cure.objectives,
        benefits: cure.benefits,
        image_url: cure.image_url,
        price: cure.price.to_string(),
        products: Some(products_response),
    }))
}

/// GET /api/cures/slug/:slug
pub async fn get_cure_by_slug(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> AppResult<Json<CureResponse>> {
    let mut conn = state.pool.get()?;

    let cure = cures::table
        .filter(cures::slug.eq(&slug))
        .filter(cures::is_active.eq(true))
        .first::<Cure>(&mut conn)
        .optional()?
        .ok_or_else(|| AppError::NotFound("Cure non trouvée".to_string()))?;

    let cure_products_list: Vec<(CureProduct, Product)> = cure_products::table
        .inner_join(products::table)
        .filter(cure_products::cure_id.eq(cure.id))
        .order(cure_products::day_number.asc())
        .load(&mut conn)?;

    let products_response: Vec<CureProductResponse> = cure_products_list
        .into_iter()
        .map(|(cp, product)| CureProductResponse {
            day_number: cp.day_number,
            quantity: cp.quantity,
            instructions: cp.instructions,
            product: ProductSummary {
                id: product.id,
                name: product.name,
                slug: product.slug,
                price: product.price.to_string(),
                image_url: product.image_url,
            },
        })
        .collect();

    Ok(Json(CureResponse {
        id: cure.id,
        name: cure.name,
        slug: cure.slug,
        description: cure.description,
        duration_days: cure.duration_days,
        difficulty_level: cure.difficulty_level,
        objectives: cure.objectives,
        benefits: cure.benefits,
        image_url: cure.image_url,
        price: cure.price.to_string(),
        products: Some(products_response),
    }))
}

/// GET /api/cures/objectives
pub async fn list_objectives() -> AppResult<Json<serde_json::Value>> {
    Ok(Json(serde_json::json!({
        "objectives": [
            {"id": "detox", "name": "Détox", "description": "Purifier et détoxifier l'organisme"},
            {"id": "beauty", "name": "Beauté", "description": "Améliorer l'éclat de la peau et des cheveux"},
            {"id": "immunity", "name": "Immunité", "description": "Renforcer les défenses naturelles"},
            {"id": "weight_loss", "name": "Minceur", "description": "Accompagner la perte de poids"},
            {"id": "wellness", "name": "Bien-être", "description": "Favoriser l'équilibre et la sérénité"},
            {"id": "energy", "name": "Énergie", "description": "Booster la vitalité au quotidien"}
        ]
    })))
}
