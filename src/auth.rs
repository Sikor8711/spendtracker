use leptos::prelude::*;

#[server]
pub async fn request_magic_link(email:String) -> Result<(), ServerFnError> {
    use axum::Extension;
    use tower_sessions_sqlx_store::sqlx::SqlitePool;
    use rand::prelude::*;
    use hex;

    let Extension(pool): Extension<SqlitePool> = leptos_axum::extract().await?;
    let token_bytes: [u8; 32] = rand::rng().random();
    let token = hex::encode(token_bytes);

    let user_id = sqlx::query_scalar::<_, String>(
        "SELECT id FROM users WHERE email = ?"
        )
        .bind(&email)
        .fetch_optional(&pool)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()));

    let user_id = match user_id {
        Ok(Some(id)) => id,
        Ok(None) => {
            let id = hex::encode(rand::rng().random::<[u8; 16]>());
            sqlx::query("INSERT INTO users (id, email) VALUES (?, ?)")
                .bind(&id)
                .bind(&email)
                .execute(&pool)
                .await
                .map_err(|e| ServerFnError::new(e.to_string()))?;
            id
        },
        Err(e) => return Err(ServerFnError::new(e.to_string())),
    };

    let link_id = hex::encode(rand::rng().random::<[u8; 16]>());
    sqlx::query(
        "INSERT INTO magic_links (id, user_id, token, expires_at) VALUES (?,?,?, datetime('now', '+15 minutes'))"
        )
        .bind(&link_id)
        .bind(&user_id)
        .bind(&token)
        .execute(&pool)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    // TODO: Send email with lettre
    // for now log the link
    leptos::logging::log!("Magic link for {}: /auth/verify?token={}", email, token);
    Ok(())
}

#[server]
pub async fn verivy_magic_link(token: String) -> Result<bool, ServerFnError> {
    use axum::Extension;
    use tower_sessions::Session;
    use tower_sessions_sqlx_store::sqlx::SqlitePool;

    let Extension(pool): Extension<SqlitePool> = leptos_axum::extract().await?;
    let session: Session = leptos_axum::extract().await?;

    let result = sqlx::query_as::<_,(String, String)>(
        "SELECT id, user_id FROM magic_links WHERE token = ? AND used = FALSE and expires_at > datetime('now')"
        )
        .bind(&token)
        .fetch_optional(&pool)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    match result {
        Some((link_id, user_id)) => {
            sqlx::query("UPDATE magic_links SET used = TRUE WHERE id = ?")
                .bind(&link_id)
                .execute(&pool)
                .await
                .map_err(|e| ServerFnError::new(e.to_string()))?;

            session.insert("user_id", &user_id).await
                .map_err(|e| ServerFnError::new(e.to_string()))?;

            Ok(true)
        },
        None => Ok(false),
    }
}

#[server]
pub async fn get_current_user() -> Result<Option<String>, ServerFnError> {
    use axum::Extension;
    use tower_sessions::Session;
    use tower_sessions_sqlx_store::sqlx::SqlitePool;

    let Extension(pool): Extension<SqlitePool> = leptos_axum::extract().await?;
    let session: Session = leptos_axum::extract().await?;
    let user_id: Option<String> = session.get("user_id").await.map_err(|e| ServerFnError::new(e.to_string()))?;

    match user_id {
        Some(id) => {
            let email = sqlx::query_scalar::<_, String>(
                "SELECT email FROM users WHERE id = ?"
                )
                .bind(&id)
                .fetch_optional(&pool)
                .await
                .map_err(|e| ServerFnError::new(e.to_string()))?;
            Ok(email)
        }
        None => Ok(None),
    }
}
