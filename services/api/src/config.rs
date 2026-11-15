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
    pub uploads_dir: String,
    pub auth_mode: String,
    pub auth_provider: String,
    pub oidc_issuer: String,
    pub oidc_audience: String,
    pub oidc_secret: String,
    pub oidc_client_id: String,
    pub smtp_host: Option<String>,
    pub smtp_port: u16,
    pub smtp_username: Option<String>,
    pub smtp_password: Option<String>,
    pub email_from: String,
    pub whatsapp_verify_token: String,
    pub whatsapp_app_secret: String,
    pub whatsapp_api_key: Option<String>,
    pub sms_provider: Option<String>,
    pub twilio_sid: Option<String>,
    pub s3_endpoint: Option<String>,
    pub s3_bucket: Option<String>,
    pub s3_access_key: Option<String>,
    pub s3_secret_key: Option<String>,
}

impl Config {
    /// Reads configuration from process environment variables only.
    /// The server binary loads `.env` at startup (see main.rs) so tests stay
    /// offline unless they set variables themselves.
    pub fn from_env() -> Self {

        let database_url = env::var("DATABASE_URL")
            .unwrap_or_else(|_| "sqlite://./data/opspilot.db?mode=rwc".to_string());
        let host = env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let port = env::var("PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(8000);

        let gemini_api_key = env::var("GEMINI_API_KEY")
            .or_else(|_| env::var("GEMINI_KEY_01"))
            .ok()
            .filter(|k| !k.trim().is_empty())
            .unwrap_or_else(|| "mock_key".to_string());
        let gemini_model =
            env::var("GEMINI_MODEL").unwrap_or_else(|_| "gemini-2.5-flash".to_string());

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

        let uploads_dir = env::var("UPLOADS_DIR").unwrap_or_else(|_| "./uploads".to_string());

        let auth_mode = env::var("OPSPILOT_AUTH_MODE").unwrap_or_else(|_| "demo".to_string());
        let auth_provider = env::var("AUTH_PROVIDER").unwrap_or_else(|_| "local".to_string());
        let oidc_issuer = env::var("OIDC_ISSUER")
            .or_else(|_| env::var("OIDC_ISSUER_URL"))
            .unwrap_or_else(|_| "https://auth.opspilot.internal/realms/opspilot".to_string());
        let oidc_audience =
            env::var("OIDC_AUDIENCE").unwrap_or_else(|_| "opspilot-api".to_string());
        let oidc_secret = env::var("OIDC_SECRET")
            .unwrap_or_else(|_| "opspilot-production-oidc-secret-key-2026".to_string());
        let oidc_client_id = env::var("OIDC_CLIENT_ID")
            .unwrap_or_else(|_| "opspilot-client".to_string());

        let smtp_host = env::var("SMTP_HOST").ok();
        let smtp_port = env::var("SMTP_PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(587);
        let smtp_username = env::var("SMTP_USERNAME").ok();
        let smtp_password = env::var("SMTP_PASSWORD").ok();
        let email_from = env::var("EMAIL_FROM").unwrap_or_else(|_| "noreply@opspilot.internal".to_string());

        let whatsapp_verify_token = env::var("WHATSAPP_VERIFY_TOKEN")
            .unwrap_or_else(|_| "opspilot-whatsapp-verify-token".to_string());
        let whatsapp_app_secret = env::var("WHATSAPP_APP_SECRET")
            .unwrap_or_else(|_| "opspilot-whatsapp-app-secret-2026".to_string());
        let whatsapp_api_key = env::var("WHATSAPP_API_KEY").ok();

        let sms_provider = env::var("SMS_PROVIDER").ok();
        let twilio_sid = env::var("TWILIO_SID").ok();

        let s3_endpoint = env::var("S3_ENDPOINT").ok();
        let s3_bucket = env::var("S3_BUCKET").ok();
        let s3_access_key = env::var("S3_ACCESS_KEY").ok();
        let s3_secret_key = env::var("S3_SECRET_KEY").ok();

        Config {
            database_url,
            host,
            port,
            gemini_api_key,
            gemini_model,
            gemini_project_ids,
            laya_service_url,
            knowledge_base_dir,
            uploads_dir,
            auth_mode,
            auth_provider,
            oidc_issuer,
            oidc_audience,
            oidc_secret,
            oidc_client_id,
            smtp_host,
            smtp_port,
            smtp_username,
            smtp_password,
            email_from,
            whatsapp_verify_token,
            whatsapp_app_secret,
            whatsapp_api_key,
            sms_provider,
            twilio_sid,
            s3_endpoint,
            s3_bucket,
            s3_access_key,
            s3_secret_key,
        }
    }
}
