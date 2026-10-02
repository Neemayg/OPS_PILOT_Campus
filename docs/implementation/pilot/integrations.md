# External System Integration Boundaries

## Active vs. Configuration-Dependent Boundaries

1. **Authentication / Identity**: Local session token validation (`LOCAL`). OIDC provider integration requires setting `OIDC_ISSUER_URL` and `OIDC_CLIENT_ID`.
2. **Email Delivery**: SMTP adapter (`NOT_CONFIGURED`). Falls back safely to In-App notification queue when credentials are absent.
3. **WhatsApp Business API**: Meta Cloud API adapter (`NOT_CONFIGURED`). Displays status on Admin Integration Control Center.
4. **SMS Gateway**: Twilio / SMS provider adapter (`NOT_CONFIGURED`).
5. **Evidence Object Storage**: `LocalEvidenceStorage` active with SHA-256 hash validation (`LOCAL`). S3 bucket integration ready when `S3_BUCKET` is supplied.
6. **Equipment BMS**: Boundary active in `READ_ONLY` mode. Hardware switch commands require explicit connected device acknowledgement.
