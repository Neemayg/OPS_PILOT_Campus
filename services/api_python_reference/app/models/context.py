from datetime import datetime, timezone
from typing import Any, Dict
from sqlalchemy import String, DateTime, JSON, ForeignKey
from sqlalchemy.orm import Mapped, mapped_column
from app.models.base import Base


class IncidentContextModel(Base):
    """SQLAlchemy table model for persisted Operational Context Bundles (Slice C)."""

    __tablename__ = "incident_contexts"

    id: Mapped[str] = mapped_column(String(64), primary_key=True)
    incident_id: Mapped[str] = mapped_column(
        String(32),
        ForeignKey("incidents.id", ondelete="CASCADE"),
        nullable=False,
        index=True
    )
    context_version: Mapped[str] = mapped_column(String(32), nullable=False, default="v1.0")
    knowledge_version: Mapped[str] = mapped_column(String(64), nullable=False)
    
    resolved_entities: Mapped[Dict[str, Any]] = mapped_column(JSON, nullable=False)
    relationships: Mapped[Dict[str, Any]] = mapped_column(JSON, nullable=False)
    relevant_facts: Mapped[Dict[str, Any]] = mapped_column(JSON, nullable=False)
    procedures: Mapped[Dict[str, Any]] = mapped_column(JSON, nullable=False)
    policies: Mapped[Dict[str, Any]] = mapped_column(JSON, nullable=False)
    people: Mapped[Dict[str, Any]] = mapped_column(JSON, nullable=False)
    assets: Mapped[Dict[str, Any]] = mapped_column(JSON, nullable=False)
    history: Mapped[Dict[str, Any]] = mapped_column(JSON, nullable=False)
    evidence: Mapped[Dict[str, Any]] = mapped_column(JSON, nullable=False)
    uncertainties: Mapped[Dict[str, Any]] = mapped_column(JSON, nullable=False)
    structured_payload: Mapped[Dict[str, Any]] = mapped_column(JSON, nullable=False)
    
    created_at: Mapped[datetime] = mapped_column(
        DateTime(timezone=True),
        nullable=False,
        default=lambda: datetime.now(timezone.utc)
    )
