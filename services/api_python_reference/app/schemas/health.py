from typing import Dict, Any, Optional
from pydantic import BaseModel, Field
from datetime import datetime, timezone


class HealthResponse(BaseModel):
    """System Health Endpoint Response Contract."""

    status: str = Field(..., description="Overall system health status ('ok', 'degraded', 'error')")
    service: str = Field("OpsPilot API", description="Service identifier")
    version: str = Field(..., description="Service version string")
    timestamp: str = Field(
        default_factory=lambda: datetime.now(timezone.utc).isoformat(),
        description="ISO 8601 UTC timestamp"
    )
    environment: str = Field(..., description="Active runtime environment")
    database: Dict[str, Any] = Field(..., description="Database connection health")
    laya: Dict[str, Any] = Field(..., description="Laya service boundary status")
    gemini_pool: Dict[str, Any] = Field(..., description="Gemini capacity pool state")
