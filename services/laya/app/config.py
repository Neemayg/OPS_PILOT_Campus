from pydantic_settings import BaseSettings, SettingsConfigDict


class LayaSettings(BaseSettings):
    """Laya Decision Service Settings."""

    PROJECT_NAME: str = "Laya Operational Decision Engine"
    VERSION: str = "0.1.0"
    HOST: str = "0.0.0.0"
    PORT: int = 8001
    ENVIRONMENT: str = "development"

    model_config = SettingsConfigDict(
        env_file=".env",
        env_file_encoding="utf-8",
        extra="ignore"
    )


laya_settings = LayaSettings()
