use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub host: String,
    pub port: u16,
    pub gemini_api_key: String,
    pub gemini_model: String,
    pub gemini_project_ids: Vec<String>,
    pub laya_service_url: String,
    pub knowledge_base_dir: String,
    pub auth_mode: String,
    pub oidc_issuer: String,
    pub oidc_audience: String,
    pub oidc_secret: String,
    pub whatsapp_verify_token: String,
    pub whatsapp_app_secret: String,
}

impl Config {
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();

        let database_url = env::var("DATABASE_URL")
            .unwrap_or_else(|_| "sqlite:///tmp/opspilot.db?mode=rwc".to_string());
        let host = env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let port = env::var("PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(8000);

        let gemini_api_key = env::var("GEMINI_API_KEY").unwrap_or_else(|_| "mock_key".to_string());
        let gemini_model =
            env::var("GEMINI_MODEL").unwrap_or_else(|_| "gemini-2.0-flash".to_string());

        let gemini_project_ids = env::var("GEMINI_PROJECT_IDS")
            .map(|s| s.split(',').map(|p| p.trim().to_string()).collect())
            .unwrap_or_else(|_| {
                vec![
                    "opspilot-core-prod-01".to_string(),
                    "opspilot-core-prod-02".to_string(),
                ]
            });

        let laya_service_url =
            env::var("LAYA_SERVICE_URL").unwrap_or_else(|_| "http://localhost:8001".to_string());

        let knowledge_base_dir =
            env::var("KNOWLEDGE_BASE_DIR").unwrap_or_else(|_| "../../knowledge/okf".to_string());

        let auth_mode = env::var("OPSPILOT_AUTH_MODE").unwrap_or_else(|_| "demo".to_string());
        let oidc_issuer = env::var("OIDC_ISSUER")
            .unwrap_or_else(|_| "https://auth.opspilot.internal/realms/opspilot".to_string());
        let oidc_audience =
            env::var("OIDC_AUDIENCE").unwrap_or_else(|_| "opspilot-api".to_string());
        let oidc_secret = env::var("OIDC_SECRET")
            .unwrap_or_else(|_| "opspilot-production-oidc-secret-key-2026".to_string());

        let whatsapp_verify_token = env::var("WHATSAPP_VERIFY_TOKEN")
            .unwrap_or_else(|_| "opspilot-whatsapp-verify-token".to_string());
        let whatsapp_app_secret = env::var("WHATSAPP_APP_SECRET")
            .unwrap_or_else(|_| "opspilot-whatsapp-app-secret-2026".to_string());

        Config {
            database_url,
            host,
            port,
            gemini_api_key,
            gemini_model,
            gemini_project_ids,
            laya_service_url,
            knowledge_base_dir,
            auth_mode,
            oidc_issuer,
            oidc_audience,
            oidc_secret,
            whatsapp_verify_token,
            whatsapp_app_secret,
        }
    }
}
