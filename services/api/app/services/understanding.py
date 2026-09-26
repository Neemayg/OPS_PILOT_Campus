import uuid
import logging
from datetime import datetime, timezone
from typing import Optional
from sqlalchemy.ext.asyncio import AsyncSession
from sqlalchemy.future import select

from app.models.incident import IncidentModel
from app.models.understanding import IncidentUnderstandingModel
from app.models.audit import AuditEventModel
from app.ai.gemini import GeminiService, SYSTEM_PROMPT_VERSION
from app.schemas.understanding import IncidentUnderstandingResponse, IncidentUnderstanding

logger = logging.getLogger(__name__)


class UnderstandingService:
    """Service layer for Gemini AI Incident Understanding & Audit trail (Slice B)."""

    @staticmethod
    async def generate_understanding_for_incident(
        db: AsyncSession, incident_id: str
    ) -> Optional[IncidentUnderstandingModel]:
        """
        Retrieves incident, invokes Gemini capacity pool to analyze raw signal,
        validates output, and atomically records understanding and audit event.
        Does NOT alter canonical incident state or raw signal.
        """
        # 1. Locate Incident
        res = await db.execute(select(IncidentModel).where(IncidentModel.id == incident_id))
        incident = res.scalars().first()
        if not incident:
            return None

        # 2. Invoke Gemini Service
        gemini_service = GeminiService()
        understanding_payload, provider, version, project_id = (
            await gemini_service.understand_incident_signal(incident.id, incident.raw_signal)
        )

        now = datetime.now(timezone.utc)
        understanding_id = f"und-{uuid.uuid4().hex[:12]}"

        # 3. Create Persistence Record
        understanding_record = IncidentUnderstandingModel(
            id=understanding_id,
            incident_id=incident.id,
            model_provider=provider,
            model_version=version,
            project_id=project_id,
            prompt_version=SYSTEM_PROMPT_VERSION,
            summary=understanding_payload.summary,
            language=understanding_payload.language,
            category_candidate=understanding_payload.category_candidate,
            issue_candidate=understanding_payload.issue_candidate,
            location_candidate=understanding_payload.location_candidate.model_dump(),
            asset_candidate=understanding_payload.asset_candidate.model_dump(),
            structured_payload=understanding_payload.model_dump(),
            confidence=understanding_payload.confidence,
            created_at=now
        )

        # 4. Create Audit Event
        audit_event = AuditEventModel(
            id=f"aud-{uuid.uuid4().hex[:12]}",
            event_type="INCIDENT_UNDERSTOOD",
            resource_type="incident",
            resource_id=incident.id,
            actor_id="system:gemini",
            timestamp=now,
            details={
                "action": "UNDERSTAND_INCIDENT",
                "understanding_id": understanding_id,
                "model_provider": provider,
                "model_version": version,
                "project_id": project_id,
                "confidence": understanding_payload.confidence,
                "detected_language": understanding_payload.language
            }
        )

        # 5. Atomic DB Commit
        try:
            db.add(understanding_record)
            db.add(audit_event)
            await db.commit()
            await db.refresh(understanding_record)
            logger.info(f"Generated AI Understanding {understanding_id} for Incident {incident.id}")
            return understanding_record
        except Exception as e:
            await db.rollback()
            logger.error(f"Failed to record understanding for incident {incident.id}: {e}")
            raise e

    @staticmethod
    async def get_latest_understanding(
        db: AsyncSession, incident_id: str
    ) -> Optional[IncidentUnderstandingModel]:
        """Fetch latest stored understanding for an incident."""
        stmt = (
            select(IncidentUnderstandingModel)
            .where(IncidentUnderstandingModel.incident_id == incident_id)
            .order_by(IncidentUnderstandingModel.created_at.desc())
        )
        res = await db.execute(stmt)
        return res.scalars().first()
