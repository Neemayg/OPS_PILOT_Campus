import os
from typing import List, Optional
from pydantic import Field
from pydantic_settings import BaseSettings, SettingsConfigDict


class Settings(BaseSettings):
    """OpsPilot Central System Settings."""

    PROJECT_NAME: str = "OpsPilot API"
    VERSION: str = "0.1.0"
    API_V1_STR: str = "/api/v1"
    ENVIRONMENT: str = "development"
    DEBUG: bool = True

    # Server binding
    HOST: str = "0.0.0.0"
    PORT: int = 8000

    # Database Settings
    DATABASE_URL: str = Field(
        default="postgresql+asyncpg://opspilot:opspilot@localhost:5432/opspilot_dev",
        description="Async PostgreSQL connection string"
    )

    # Laya Service Boundary
    LAYA_SERVICE_URL: str = Field(
        default="http://localhost:8001",
        description="URL for Laya operational decision service"
    )

    # Gemini Active Model Configuration (Configurable, defaulting to gemini-2.0-flash)
    GEMINI_MODEL: str = Field(
        default="gemini-2.0-flash",
        description="Active Google Gemini model identifier"
    )

    # Gemini Capacity Pool
    # Collects GEMINI_KEY_01 through GEMINI_KEY_10 from env
    GEMINI_KEYS: List[str] = Field(default_factory=list)

    model_config = SettingsConfigDict(
        env_file=".env",
        env_file_encoding="utf-8",
        extra="ignore"
    )

    def model_post_init(self, __context):
        """Extract GEMINI_KEY_01 .. GEMINI_KEY_10 if GEMINI_KEYS is empty."""
        if not self.GEMINI_KEYS:
            keys = []
            for i in range(1, 11):
                key = os.getenv(f"GEMINI_KEY_{i:02d}") or os.getenv(f"GEMINI_API_KEY_PROJECT_{i:02d}")
                if key:
                    keys.append(key)
            self.GEMINI_KEYS = keys


settings = Settings()
