from typing import Dict, Any, List
from pydantic import BaseModel, Field, ConfigDict
from app.knowledge.context_builder import OperationalContextBundle


class OperationalContextResponse(BaseModel):
    """API Response Envelope for Operational Context Bundle (Slice C)."""

    id: str = Field(..., description="Unique context bundle ID")
    incident_id: str = Field(..., description="Associated Incident ID")
    context_version: str = Field("v1.0", description="Context engine pipeline version")
    knowledge_version: str = Field(..., description="Version identifier of OKF knowledge base used")
    context: OperationalContextBundle = Field(..., description="Complete reconstructed operational context bundle")
    created_at: str = Field(..., description="ISO 8601 UTC creation timestamp")

    model_config = ConfigDict(from_attributes=True)
