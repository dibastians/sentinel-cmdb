use axum::{extract::State, http::StatusCode, Json};
use serde_json::json;
use uuid::Uuid;

use crate::{
    auth::{hash_password, AuthUser},
    error::AppResult,
    models::{CreateUserRequest, UserPublic},
    routes::audit::write_audit,
    AppState,
};

pub async fn list_users(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> AppResult<Json<Vec<UserPublic>>> {
    auth_user.require_role(&["admin"])?;

    let users = sqlx::query_as::<_, UserPublic>(
        "SELECT id, email, full_name, role, department, is_active, created_at FROM users ORDER BY created_at DESC",
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(users))
}

pub async fn create_user(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Json(payload): Json<CreateUserRequest>,
) -> AppResult<(StatusCode, Json<UserPublic>)> {
    auth_user.require_role(&["admin"])?;

    let id = Uuid::new_v4();
    let password_hash = hash_password(&payload.password)?;

    let user = sqlx::query_as::<_, UserPublic>(
        r#"
        INSERT INTO users (id, email, full_name, password_hash, role, department)
        VALUES ($1, LOWER($2), $3, $4, $5, $6)
        RETURNING id, email, full_name, role, department, is_active, created_at
        "#,
    )
    .bind(id)
    .bind(payload.email.trim())
    .bind(payload.full_name.trim())
    .bind(password_hash)
    .bind(payload.role.trim())
    .bind(payload.department)
    .fetch_one(&state.pool)
    .await?;

    let _ = write_audit(
        &state.pool,
        Some(auth_user.id),
        Some(&auth_user.email),
        "USER_CREATED",
        "user",
        Some(&user.id.to_string()),
        json!({ "email": user.email, "role": user.role }),
    )
    .await;

    Ok((StatusCode::CREATED, Json(user)))
}
