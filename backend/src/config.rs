use std::env;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub database_url: String,
    pub jwt_secret: String,
    pub port: u16,
    pub cors_origin: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let database_url = env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/sentinel_cmdb".to_string());

        // Tanpa nilai bawaan: kunci yang tertulis di repo public bisa dipakai siapa saja
        // untuk membuat token admin palsu.
        let jwt_secret = env::var("JWT_SECRET").unwrap_or_default();
        assert!(
            jwt_secret.len() >= 32,
            "JWT_SECRET wajib diisi minimal 32 karakter acak. Lihat backend/.env.example."
        );

        let port = env::var("PORT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(8080);

        let cors_origin = env::var("CORS_ORIGIN")
            .unwrap_or_else(|_| "http://localhost:5173".to_string());

        Self {
            database_url,
            jwt_secret,
            port,
            cors_origin,
        }
    }
}
