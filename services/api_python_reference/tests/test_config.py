from app.core.config import Settings


def test_settings_initialization():
    settings = Settings(ENVIRONMENT="test")
    assert settings.PROJECT_NAME == "OpsPilot API"
    assert settings.ENVIRONMENT == "test"
    assert settings.API_V1_STR == "/api/v1"
