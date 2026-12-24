use axum::{extract::State, Json};
use serde_json::json;

use crate::{
    auth::{issue_jwt, verify_password, AuthUser},
    error::{AppError, AppResult},
    models::{LoginRequest, LoginResponse, UserPublic, UserRow},
    routes::audit::write_audit,
    AppState,
};

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> AppResult<Json<LoginResponse>> {
    let user: UserRow = sqlx::query_as(
        "SELECT id, email, full_name, password_hash, role, department, is_active FROM users WHERE LOWER(email) = LOWER($1)",
    )
    .bind(payload.email.trim())
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("Email atau password salah".into()))?;

    if !user.is_active {
        return Err(AppError::Forbidden("Akun dinonaktifkan".into()));
    }

    if !verify_password(&payload.password, &user.password_hash) {
        return Err(AppError::Unauthorized("Email atau password salah".into()));
    }

    let token = issue_jwt(
        user.id,
        &user.email,
        &user.full_name,
        &user.role,
        &state.config.jwt_secret,
    )?;

    let _ = write_audit(
        &state.pool,
        Some(user.id),
        Some(&user.email),
        "AUTH_LOGIN",
        "user",
        Some(&user.id.to_string()),
        json!({ "role": user.role }),
    )
    .await;

    let public_user = sqlx::query_as::<_, UserPublic>(
        "SELECT id, email, full_name, role, department, is_active, created_at FROM users WHERE id = $1",
    )
    .bind(user.id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(LoginResponse {
        token,
        user: public_user,
    }))
}

pub async fn me(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> AppResult<Json<UserPublic>> {
    let user = sqlx::query_as::<_, UserPublic>(
        "SELECT id, email, full_name, role, department, is_active, created_at FROM users WHERE id = $1",
    )
    .bind(auth_user.id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(user))
}
