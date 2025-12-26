use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::{extract::State, http::StatusCode, Json};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::db::models::{NewUser, NewUserProfile, UpdateUser, User, UserProfile};
use crate::db::schema::{user_profiles, users};
use crate::errors::{AppError, AppResult};
use crate::middleware::{create_token, AuthUser};
use crate::AppState;

// ============================================================================
// DTOs (Data Transfer Objects)
// ============================================================================

#[derive(Debug, Deserialize, Validate)]
pub struct RegisterRequest {
    #[validate(email(message = "Email invalide"))]
    pub email: String,
    #[validate(length(min = 8, message = "Le mot de passe doit contenir au moins 8 caractères"))]
    pub password: String,
    #[validate(length(min = 1, message = "Le prénom est requis"))]
    pub first_name: String,
    #[validate(length(min = 1, message = "Le nom est requis"))]
    pub last_name: String,
    pub age: Option<i32>,
    pub gender: Option<String>,
    pub phone: Option<String>,
    pub newsletter_subscribed: Option<bool>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(email(message = "Email invalide"))]
    pub email: String,
    #[validate(length(min = 1, message = "Le mot de passe est requis"))]
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub access_token: String,
    pub token_type: String,
    pub user: UserResponse,
}

#[derive(Debug, Serialize)]
pub struct UserResponse {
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

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        UserResponse {
            id: user.id,
            email: user.email,
            first_name: user.first_name,
            last_name: user.last_name,
            age: user.age,
            gender: user.gender,
            phone: user.phone,
            address: user.address,
            city: user.city,
            postal_code: user.postal_code,
            country: user.country,
            newsletter_subscribed: user.newsletter_subscribed,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct UserProfileResponse {
    pub user: UserResponse,
    pub profile: Option<ProfileData>,
}

#[derive(Debug, Serialize)]
pub struct ProfileData {
    pub height_cm: Option<f64>,
    pub weight_kg: Option<f64>,
    pub allergies: Option<serde_json::Value>,
    pub medical_conditions: Option<String>,
    pub preferences: Option<serde_json::Value>,
}

impl From<UserProfile> for ProfileData {
    fn from(profile: UserProfile) -> Self {
        ProfileData {
            height_cm: profile.height_cm,
            weight_kg: profile.weight_kg,
            allergies: profile.allergies,
            medical_conditions: profile.medical_conditions,
            preferences: profile.preferences,
        }
    }
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateProfileRequest {
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub age: Option<i32>,
    pub gender: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
    pub newsletter_subscribed: Option<bool>,
    // Profile data
    pub height_cm: Option<f64>,
    pub weight_kg: Option<f64>,
    pub allergies: Option<serde_json::Value>,
    pub medical_conditions: Option<String>,
    pub preferences: Option<serde_json::Value>,
}

// ============================================================================
// HANDLERS
// ============================================================================

/// POST /api/auth/register
pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> AppResult<(StatusCode, Json<AuthResponse>)> {
    // Validation
    payload
        .validate()
        .map_err(|e| AppError::ValidationError(e.to_string()))?;

    let mut conn = state.pool.get()?;

    // Vérifier si l'email existe déjà
    let existing_user = users::table
        .filter(users::email.eq(&payload.email))
        .first::<User>(&mut conn)
        .optional()
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    if existing_user.is_some() {
        return Err(AppError::Conflict(
            "Un compte avec cet email existe déjà".to_string(),
        ));
    }

    // Hasher le mot de passe
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let password_hash = argon2
        .hash_password(payload.password.as_bytes(), &salt)?
        .to_string();

    // Créer l'utilisateur
    let new_user = NewUser {
        email: payload.email.clone(),
        password_hash,
        first_name: payload.first_name,
        last_name: payload.last_name,
        age: payload.age,
        gender: payload.gender,
        objectives: None,
        phone: payload.phone,
        address: None,
        city: None,
        postal_code: None,
        country: Some("France".to_string()),
        newsletter_subscribed: payload.newsletter_subscribed.unwrap_or(false),
    };

    let user: User = diesel::insert_into(users::table)
        .values(&new_user)
        .get_result(&mut conn)?;

    // Créer le profil utilisateur
    let new_profile = NewUserProfile {
        user_id: user.id,
        height_cm: None,
        weight_kg: None,
        allergies: None,
        medical_conditions: None,
        preferences: None,
    };

    diesel::insert_into(user_profiles::table)
        .values(&new_profile)
        .execute(&mut conn)?;

    // Générer le token JWT
    let token = create_token(user.id, &user.email, &state.config.jwt_secret)?;

    let response = AuthResponse {
        access_token: token,
        token_type: "Bearer".to_string(),
        user: user.into(),
    };

    Ok((StatusCode::CREATED, Json(response)))
}

/// POST /api/auth/login
pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> AppResult<Json<AuthResponse>> {
    // Validation
    payload
        .validate()
        .map_err(|e| AppError::ValidationError(e.to_string()))?;

    let mut conn = state.pool.get()?;

    // Trouver l'utilisateur
    let user = users::table
        .filter(users::email.eq(&payload.email))
        .filter(users::is_active.eq(true))
        .first::<User>(&mut conn)
        .optional()
        .map_err(|e| AppError::DatabaseError(e.to_string()))?
        .ok_or_else(|| AppError::AuthError("Email ou mot de passe incorrect".to_string()))?;

    // Vérifier le mot de passe
    let parsed_hash = PasswordHash::new(&user.password_hash)
        .map_err(|_| AppError::AuthError("Erreur de vérification du mot de passe".to_string()))?;

    Argon2::default()
        .verify_password(payload.password.as_bytes(), &parsed_hash)
        .map_err(|_| AppError::AuthError("Email ou mot de passe incorrect".to_string()))?;

    // Générer le token JWT
    let token = create_token(user.id, &user.email, &state.config.jwt_secret)?;

    let response = AuthResponse {
        access_token: token,
        token_type: "Bearer".to_string(),
        user: user.into(),
    };

    Ok(Json(response))
}

/// POST /api/auth/logout
pub async fn logout() -> AppResult<Json<serde_json::Value>> {
    // Dans une implémentation stateless JWT, le logout est géré côté client
    // On pourrait implémenter une blacklist de tokens ici si nécessaire
    Ok(Json(serde_json::json!({
        "message": "Déconnexion réussie"
    })))
}

/// GET /api/auth/profile
pub async fn get_profile(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> AppResult<Json<UserProfileResponse>> {
    let mut conn = state.pool.get()?;

    let user = users::table
        .find(auth_user.0.sub)
        .first::<User>(&mut conn)?;

    let profile = user_profiles::table
        .filter(user_profiles::user_id.eq(user.id))
        .first::<UserProfile>(&mut conn)
        .optional()?;

    Ok(Json(UserProfileResponse {
        user: user.into(),
        profile: profile.map(|p| p.into()),
    }))
}

/// PATCH /api/auth/profile
pub async fn update_profile(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Json(payload): Json<UpdateProfileRequest>,
) -> AppResult<Json<UserProfileResponse>> {
    let mut conn = state.pool.get()?;

    // Mettre à jour l'utilisateur
    let update_user = UpdateUser {
        first_name: payload.first_name,
        last_name: payload.last_name,
        age: payload.age,
        gender: payload.gender,
        objectives: None,
        phone: payload.phone,
        address: payload.address,
        city: payload.city,
        postal_code: payload.postal_code,
        country: payload.country,
        newsletter_subscribed: payload.newsletter_subscribed,
    };

    let user: User = diesel::update(users::table.find(auth_user.0.sub))
        .set(&update_user)
        .get_result(&mut conn)?;

    // Mettre à jour ou créer le profil
    let existing_profile = user_profiles::table
        .filter(user_profiles::user_id.eq(user.id))
        .first::<UserProfile>(&mut conn)
        .optional()?;

    let profile = if let Some(_existing) = existing_profile {
        diesel::update(user_profiles::table.filter(user_profiles::user_id.eq(user.id)))
            .set((
                user_profiles::height_cm.eq(payload.height_cm),
                user_profiles::weight_kg.eq(payload.weight_kg),
                user_profiles::allergies.eq(payload.allergies),
                user_profiles::medical_conditions.eq(payload.medical_conditions),
                user_profiles::preferences.eq(payload.preferences),
            ))
            .get_result::<UserProfile>(&mut conn)?
    } else {
        let new_profile = NewUserProfile {
            user_id: user.id,
            height_cm: payload.height_cm,
            weight_kg: payload.weight_kg,
            allergies: payload.allergies,
            medical_conditions: payload.medical_conditions,
            preferences: payload.preferences,
        };
        diesel::insert_into(user_profiles::table)
            .values(&new_profile)
            .get_result(&mut conn)?
    };

    Ok(Json(UserProfileResponse {
        user: user.into(),
        profile: Some(profile.into()),
    }))
}

/// GET /api/auth/me
pub async fn get_current_user(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> AppResult<Json<UserResponse>> {
    let mut conn = state.pool.get()?;

    let user = users::table
        .find(auth_user.0.sub)
        .first::<User>(&mut conn)?;

    Ok(Json(user.into()))
}
