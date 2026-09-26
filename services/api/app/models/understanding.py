from datetime import datetime, timezone
from typing import Any, Dict
from sqlalchemy import String, Text, Float, DateTime, JSON, ForeignKey
from sqlalchemy.orm import Mapped, mapped_column
from app.models.base import Base


class IncidentUnderstandingModel(Base):
    """SQLAlchemy table model for AI Incident Understanding outputs (Slice B)."""

    __tablename__ = "incident_understandings"

    id: Mapped[str] = mapped_column(String(64), primary_key=True)
    incident_id: Mapped[str] = mapped_column(
        String(32),
        ForeignKey("incidents.id", ondelete="CASCADE"),
        nullable=False,
        index=True
    )
    model_provider: Mapped[str] = mapped_column(String(64), nullable=False, default="google_gemini")
    model_version: Mapped[str] = mapped_column(String(64), nullable=False, default="gemini-1.5-flash")
    project_id: Mapped[str] = mapped_column(String(64), nullable=False, default="project-01")
    prompt_version: Mapped[str] = mapped_column(String(32), nullable=False, default="v1.0")
    
    summary: Mapped[str] = mapped_column(Text, nullable=False)
    language: Mapped[str] = mapped_column(String(16), nullable=False, default="en")
    category_candidate: Mapped[str | None] = mapped_column(String(64), nullable=True, index=True)
    issue_candidate: Mapped[str | None] = mapped_column(String(128), nullable=True)
    
    location_candidate: Mapped[Dict[str, Any]] = mapped_column(JSON, nullable=False)
    asset_candidate: Mapped[Dict[str, Any]] = mapped_column(JSON, nullable=False)
    structured_payload: Mapped[Dict[str, Any]] = mapped_column(JSON, nullable=False)
    
    confidence: Mapped[float] = mapped_column(Float, nullable=False, default=0.95)
    created_at: Mapped[datetime] = mapped_column(
        DateTime(timezone=True),
        nullable=False,
        default=lambda: datetime.now(timezone.utc)
    )
