import uuid
import logging
from datetime import datetime, timezone
from typing import Optional
from sqlalchemy.ext.asyncio import AsyncSession
from sqlalchemy.future import select

from app.models.incident import IncidentModel
from app.models.context import IncidentContextModel
from app.models.audit import AuditEventModel
from app.schemas.understanding import IncidentUnderstanding
from app.services.incident import IncidentService
from app.services.understanding import UnderstandingService
from app.knowledge.registry import KnowledgeRegistry
from app.knowledge.context_builder import ContextBuilder

logger = logging.getLogger(__name__)

# Global Knowledge Registry Instance
global_registry = KnowledgeRegistry()
global_context_builder = ContextBuilder(global_registry)


class ContextService:
    """Service layer for Operational Context Engine & Context Persistence (Slice C)."""

    @staticmethod
    async def generate_context_for_incident(
        db: AsyncSession, incident_id: str
    ) -> Optional[IncidentContextModel]:
        """
        Retrieves incident and its Gemini understanding, resolves entities against OKF knowledge base,
        traverses relationship graph, and records evidence-backed operational context bundle and audit event.
        Does NOT execute decisions or transition workflow states.
        """
        # 1. Fetch Incident
        incident = await IncidentService.get_incident_by_id(db, incident_id)
        if not incident:
            return None

        # 2. Fetch or Generate Gemini Understanding
        und_record = await UnderstandingService.get_latest_understanding(db, incident_id)
        if not und_record:
            und_record = await UnderstandingService.generate_understanding_for_incident(db, incident_id)
            if not und_record:
                raise ValueError("Failed to generate prerequisite AI understanding for context assembly")

        understanding_payload = IncidentUnderstanding(**und_record.structured_payload)

        # 3. Assemble Operational Context Bundle
        bundle = global_context_builder.build_context(incident, understanding_payload)

        now = datetime.now(timezone.utc)
        context_id = f"ctx-{uuid.uuid4().hex[:12]}"

        # 4. Create Persistence Record
        context_record = IncidentContextModel(
            id=context_id,
            incident_id=incident.id,
            context_version=bundle.context_version,
            knowledge_version=bundle.knowledge_version,
            resolved_entities=[r.model_dump() for r in bundle.resolved_entities],
            relationships=bundle.relationships,
            relevant_facts=bundle.relevant_facts,
            procedures=bundle.procedures,
            policies=bundle.policies,
            people=bundle.people,
            assets=bundle.assets,
            history=bundle.history,
            evidence=[e.model_dump() for e in bundle.evidence],
            uncertainties=bundle.uncertainties,
            structured_payload=bundle.model_dump(),
            created_at=now
        )

        # 5. Create Audit Event
        audit_event = AuditEventModel(
            id=f"aud-{uuid.uuid4().hex[:12]}",
            event_type="CONTEXT_ASSEMBLED",
            resource_type="incident",
            resource_id=incident.id,
            actor_id="system:context_engine",
            timestamp=now,
            details={
                "action": "ASSEMBLE_CONTEXT",
                "context_id": context_id,
                "knowledge_version": bundle.knowledge_version,
                "resolved_count": len(bundle.resolved_entities),
                "evidence_count": len(bundle.evidence),
                "procedures_count": len(bundle.procedures),
                "policies_count": len(bundle.policies)
            }
        )

        # 6. Atomic DB Commit
        try:
            db.add(context_record)
            db.add(audit_event)
            await db.commit()
            await db.refresh(context_record)
            logger.info(f"Assembled Operational Context {context_id} for Incident {incident.id}")
            return context_record
        except Exception as e:
            await db.rollback()
            logger.error(f"Failed to record operational context for incident {incident.id}: {e}")
            raise e

    @staticmethod
    async def get_latest_context(
        db: AsyncSession, incident_id: str
    ) -> Optional[IncidentContextModel]:
        """Fetch latest stored context bundle for an incident."""
        stmt = (
            select(IncidentContextModel)
            .where(IncidentContextModel.incident_id == incident_id)
            .order_by(IncidentContextModel.created_at.desc())
        )
        res = await db.execute(stmt)
        return res.scalars().first()
