from datetime import datetime, timezone
from typing import Any, Dict
from sqlalchemy import String, Text, Float, Boolean, DateTime, JSON, ForeignKey
from sqlalchemy.orm import Mapped, mapped_column
from app.models.base import Base


class IncidentDecisionModel(Base):
    """SQLAlchemy table model for persisted Laya Operational Decisions (Slice D)."""

    __tablename__ = "incident_decisions"

    id: Mapped[str] = mapped_column(String(64), primary_key=True)
    incident_id: Mapped[str] = mapped_column(
        String(32),
        ForeignKey("incidents.id", ondelete="CASCADE"),
        nullable=False,
        index=True
    )
    context_id: Mapped[str] = mapped_column(
        String(64),
        ForeignKey("incident_contexts.id", ondelete="CASCADE"),
        nullable=False,
        index=True
    )
    model_provider: Mapped[str] = mapped_column(String(64), nullable=False, default="laya_decision_engine")
    model_version: Mapped[str] = mapped_column(String(64), nullable=False, default="laya-v1.0")
    preset_version: Mapped[str] = mapped_column(String(32), nullable=False, default="v1.0")
    
    recommended_priority: Mapped[str] = mapped_column(String(32), nullable=False, index=True)
    recommended_routing: Mapped[str] = mapped_column(String(64), nullable=False, index=True)
    requires_approval: Mapped[bool] = mapped_column(Boolean, nullable=False, default=False)
    escalation_level: Mapped[str] = mapped_column(String(64), nullable=False, default="NONE")
    
    confidence: Mapped[float] = mapped_column(Float, nullable=False, default=0.95)
    reasoning: Mapped[str] = mapped_column(Text, nullable=False)
    structured_payload: Mapped[Dict[str, Any]] = mapped_column(JSON, nullable=False)
    
    created_at: Mapped[datetime] = mapped_column(
        DateTime(timezone=True),
        nullable=False,
        default=lambda: datetime.now(timezone.utc)
    )
