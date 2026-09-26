from typing import Dict, Any, Optional
from pydantic import BaseModel, Field, ConfigDict


class OperationalDecisionRecommendation(BaseModel):
    """Structured decision output produced by Laya (Slice D)."""

    decision_id: str = Field(..., description="Unique decision evaluation ID")
    recommended_priority: str = Field(..., description="Proposed priority ('LOW', 'NORMAL', 'HIGH', 'CRITICAL')")
    recommended_routing: str = Field(..., description="Target operational team ('HVAC', 'Electrical', 'Plumbing', 'AV_IT', 'General_Facilities')")
    requires_approval: bool = Field(..., description="Binary probability recommendation: whether approval is required")
    escalation_level: str = Field(..., description="Proposed escalation level ('NONE', 'SUPERVISOR', 'FACILITIES_MANAGER', 'EMERGENCY')")
    confidence: float = Field(..., ge=0.0, le=1.0, description="Overall decision confidence score")
    reasoning: str = Field(..., description="Typed decision rationale")


class OperationalDecisionResponse(BaseModel):
    """API Response Envelope for Laya Operational Decision."""

    id: str = Field(..., description="Unique persistent decision record ID")
    incident_id: str = Field(..., description="Associated Incident ID")
    context_id: str = Field(..., description="Associated Operational Context Bundle ID")
    model_provider: str = Field("laya_decision_engine", description="Decision engine provider name")
    model_version: str = Field("laya-v1.0", description="Laya model version string")
    preset_version: str = Field("v1.0", description="Decision preset version string")
    recommendation: OperationalDecisionRecommendation = Field(..., description="Typed operational decision recommendation")
    created_at: str = Field(..., description="ISO 8601 UTC creation timestamp")

    model_config = ConfigDict(from_attributes=True)
