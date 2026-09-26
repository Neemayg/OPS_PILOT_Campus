from typing import Dict, Any, Optional
from pydantic import BaseModel, Field


class OperationalDecisionRequest(BaseModel):
    """Input payload for Laya Operational Decision Engine."""

    incident_id: str = Field(..., description="Unique incident ID")
    context_id: Optional[str] = Field(None, description="Associated Context Bundle ID")
    structured_input: Optional[Dict[str, Any]] = Field(
        None,
        description="Compact operational state containing raw signal, Gemini understanding, and resolved context"
    )
    raw_signal: Optional[str] = Field(None, description="Raw report text")
    context: Optional[Dict[str, Any]] = Field(None, description="Operational context bundle")
    structured_state: Optional[Dict[str, Any]] = Field(None, description="Structured state dictionary")


class LayaDecisionPayload(BaseModel):
    """Output typed operational decision contract from Laya service boundary (Slice D)."""

    decision_id: str = Field(..., description="Unique ID for this decision evaluation")
    recommended_priority: str = Field("NORMAL", description="Proposed priority ('LOW', 'NORMAL', 'HIGH', 'CRITICAL')")
    recommended_routing: str = Field("General_Facilities", description="Target operational team ('HVAC', 'Electrical', 'Plumbing', 'AV_IT', 'General_Facilities')")
    requires_approval: bool = Field(False, description="Binary probability recommendation: whether approval is required")
    escalation_level: str = Field("NONE", description="Escalation level ('NONE', 'SUPERVISOR', 'FACILITIES_MANAGER', 'EMERGENCY')")
    confidence: float = Field(0.95, ge=0.0, le=1.0, description="Overall decision confidence score")
    reasoning: str = Field(..., description="Typed decision rationale")
    model_version: str = Field("laya-v1.0", description="Laya model version string")
    preset_version: str = Field("v1.0", description="Decision preset/question version string")
