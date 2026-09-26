from typing import Optional, List
from pydantic import BaseModel, Field, ConfigDict
from datetime import datetime, timezone


class IncidentCreate(BaseModel):
    """Input payload for creating a new Incident (Slice A)."""

    raw_signal: str = Field(
        ...,
        min_length=3,
        description="Natural language or multimodal report describing the operational event",
        examples=["Room 204 ka AC leak kar raha hai"]
    )
    reporter_id: Optional[str] = Field(
        None,
        description="Optional reporter identifier",
        examples=["user-102"]
    )
    location_id: Optional[str] = Field(
        None,
        description="Optional location reference ID",
        examples=["room-204"]
    )
    asset_id: Optional[str] = Field(
        None,
        description="Optional asset reference ID",
        examples=["ac-204"]
    )

    # Forbid client-controlled status, identity, or internal state manipulation
    model_config = ConfigDict(extra="forbid")


class IncidentResponse(BaseModel):
    """Canonical Incident Representation Contract."""

    id: str = Field(..., description="Unique machine incident identifier (e.g. OP-849204)", examples=["OP-1001"])
    raw_signal: str = Field(..., description="Original raw report text")
    reporter_id: Optional[str] = Field(None, description="Reporter reference ID")
    location_id: Optional[str] = Field(None, description="Location reference ID")
    asset_id: Optional[str] = Field(None, description="Asset reference ID")
    status: str = Field("reported", description="Canonical state ('reported', 'triaged', etc.)")
    created_at: str = Field(..., description="ISO 8601 UTC creation timestamp")
    updated_at: str = Field(..., description="ISO 8601 UTC last update timestamp")

    model_config = ConfigDict(from_attributes=True)


class IncidentListResponse(BaseModel):
    """Paginated collection of incidents."""

    items: List[IncidentResponse]
    total: int
    page: int
    size: int
