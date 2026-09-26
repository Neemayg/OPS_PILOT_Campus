import uuid
import logging
from datetime import datetime, timezone
from typing import Optional, Tuple, List
from sqlalchemy.ext.asyncio import AsyncSession
from sqlalchemy.future import select
from sqlalchemy import func

from app.models.incident import IncidentModel
from app.models.audit import AuditEventModel
from app.schemas.incident import IncidentCreate
from app.domain.incident import generate_incident_id, INITIAL_INCIDENT_STATUS

logger = logging.getLogger(__name__)


class IncidentService:
    """Service layer for Incident management and audit trail persistence."""

    @staticmethod
    async def create_incident(db: AsyncSession, payload: IncidentCreate) -> IncidentModel:
        """
        Create a new Incident and associated Audit Event in an atomic database transaction.
        Server exclusively sets the canonical initial status ('reported').
        """
        incident_id = generate_incident_id()
        now = datetime.now(timezone.utc)

        incident = IncidentModel(
            id=incident_id,
            raw_signal=payload.raw_signal,
            reporter_id=payload.reporter_id,
            location_id=payload.location_id,
            asset_id=payload.asset_id,
            status=INITIAL_INCIDENT_STATUS,
            created_at=now,
            updated_at=now
        )

        audit_event = AuditEventModel(
            id=f"aud-{uuid.uuid4().hex[:12]}",
            event_type="INCIDENT_CREATED",
            resource_type="incident",
            resource_id=incident_id,
            actor_id=payload.reporter_id or "system",
            timestamp=now,
            details={
                "action": "CREATE_INCIDENT",
                "initial_status": INITIAL_INCIDENT_STATUS,
                "raw_signal_length": len(payload.raw_signal),
                "location_id": payload.location_id,
                "asset_id": payload.asset_id
            }
        )

        try:
            db.add(incident)
            db.add(audit_event)
            await db.commit()
            await db.refresh(incident)
            logger.info(f"Created Incident {incident.id} with canonical status '{INITIAL_INCIDENT_STATUS}'")
            return incident
        except Exception as e:
            await db.rollback()
            logger.error(f"Failed to create incident atomically: {e}")
            raise e

    @staticmethod
    async def get_incident_by_id(db: AsyncSession, incident_id: str) -> Optional[IncidentModel]:
        """Retrieve an Incident by its unique ID."""
        result = await db.execute(select(IncidentModel).where(IncidentModel.id == incident_id))
        return result.scalars().first()

    @staticmethod
    async def list_incidents(
        db: AsyncSession, page: int = 1, size: int = 20
    ) -> Tuple[List[IncidentModel], int]:
        """Retrieve paginated incidents ordered by created_at DESC."""
        offset = (page - 1) * size

        # Total count query
        count_res = await db.execute(select(func.count(IncidentModel.id)))
        total = count_res.scalar_one_or_none() or 0

        # Paginated items query
        stmt = (
            select(IncidentModel)
            .order_by(IncidentModel.created_at.desc())
            .offset(offset)
            .limit(size)
        )
        res = await db.execute(stmt)
        items = list(res.scalars().all())

        return items, total
