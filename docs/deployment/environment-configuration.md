# Production Environment Configuration Guide

## `.env.example` Template

```env
# Server Configuration
HOST=0.0.0.0
PORT=8000
DATABASE_URL=sqlite:///var/lib/opspilot/opspilot.db?mode=rwc
DEMO_MODE=false

# Authentication Provider (local | oidc)
AUTH_PROVIDER=local
OIDC_ISSUER_URL=https://auth.stjude.edu/realms/campus
OIDC_CLIENT_ID=opspilot-control-plane
OIDC_CLIENT_SECRET=change-me-in-production
OIDC_AUDIENCE=opspilot-api

# SMTP Email Adapter (Optional)
SMTP_HOST=smtp.stjude.edu
SMTP_PORT=587
SMTP_USERNAME=opspilot-notifications@stjude.edu
SMTP_PASSWORD=smtp-secret-key
EMAIL_FROM=opspilot-noreply@stjude.edu

# WhatsApp Cloud API (Optional)
WHATSAPP_VERIFY_TOKEN=opspilot-verify-token-2026
WHATSAPP_APP_SECRET=meta-app-secret-key
WHATSAPP_API_KEY=meta-bearer-token

# SMS Gateway (Optional)
SMS_PROVIDER=twilio
TWILIO_SID=ACXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX

# S3 Compatible Evidence Storage (Optional)
S3_ENDPOINT=https://s3.us-east-1.amazonaws.com
S3_BUCKET=opspilot-evidence-prod
S3_ACCESS_KEY=AKIAIOSFODNN7EXAMPLE
S3_SECRET_KEY=wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY

# Gemini AI Advisory Engine
GEMINI_API_KEY=your-gemini-api-key
GEMINI_MODEL=gemini-2.0-flash
```

## Security Best Practices
- Never commit actual passwords or private keys to source control.
- In production, mount secrets using environment variable injection or Kubernetes Secrets / Docker Secrets.
