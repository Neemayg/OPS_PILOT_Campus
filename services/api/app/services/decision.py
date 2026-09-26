import uuid
import logging
from datetime import datetime, timezone
from typing import Optional
from sqlalchemy.ext.asyncio import AsyncSession
from sqlalchemy.future import select

from app.models.incident import IncidentModel
from app.models.decision import IncidentDecisionModel
from app.models.audit import AuditEventModel
from app.schemas.understanding import IncidentUnderstanding
from app.knowledge.context_builder import OperationalContextBundle
from app.services.incident import IncidentService
from app.services.understanding import UnderstandingService
from app.services.context import ContextService
from app.ai.decision_input import DecisionInputBuilder
from app.ai.laya_client import LayaClient
from app.schemas.decision import OperationalDecisionRecommendation

logger = logging.getLogger(__name__)


class DecisionService:
    """Service layer for Laya Operational Decision Engine & Audit Persistence (Slice D)."""

    @staticmethod
    async def generate_decision_for_incident(
        db: AsyncSession, incident_id: str
    ) -> Optional[IncidentDecisionModel]:
        """
        Gathers Incident, Understanding, and Context, invokes Laya decision service,
        validates output, and atomically records decision recommendation and audit event.
        Does NOT alter incident workflow state or execute policy actions.
        """
        # 1. Fetch Incident
        incident = await IncidentService.get_incident_by_id(db, incident_id)
        if not incident:
            return None

        # 2. Check Prerequisite: Gemini Understanding
        und_record = await UnderstandingService.get_latest_understanding(db, incident_id)
        if not und_record:
            raise ValueError(f"Prerequisite missing: Incident '{incident_id}' requires Gemini understanding before decision evaluation.")

        understanding_payload = IncidentUnderstanding(**und_record.structured_payload)

        # 3. Check Prerequisite: Operational Context
        ctx_record = await ContextService.get_latest_context(db, incident_id)
        if not ctx_record:
            raise ValueError(f"Prerequisite missing: Incident '{incident_id}' requires operational context bundle before decision evaluation.")

        context_bundle = OperationalContextBundle(**ctx_record.structured_payload)

        # 4. Build Compact Operational State Input
        decision_input = DecisionInputBuilder.build_decision_input(
            incident, understanding_payload, context_bundle
        )

        # 5. Invoke Laya Client
        laya_client = LayaClient()
        laya_resp = await laya_client.evaluate_decision(incident.id, ctx_record.id, decision_input)

        now = datetime.now(timezone.utc)
        decision_id = f"dec-{uuid.uuid4().hex[:12]}"
        model_ver = "laya-v1.0"
        preset_ver = "v1.0"

        # 6. Create Persistence Record
        decision_record = IncidentDecisionModel(
            id=decision_id,
            incident_id=incident.id,
            context_id=ctx_record.id,
            model_provider="laya_decision_engine",
            model_version=model_ver,
            preset_version=preset_ver,
            recommended_priority=laya_resp.recommended_priority,
            recommended_routing=laya_resp.recommended_routing,
            requires_approval=laya_resp.requires_approval,
            escalation_level=laya_resp.escalation_level,
            confidence=laya_resp.confidence,
            reasoning=laya_resp.reasoning,
            structured_payload=laya_resp.model_dump(),
            created_at=now
        )

        # 7. Create Audit Event
        audit_event = AuditEventModel(
            id=f"aud-{uuid.uuid4().hex[:12]}",
            event_type="DECISION_GENERATED",
            resource_type="incident",
            resource_id=incident.id,
            actor_id="system:laya_engine",
            timestamp=now,
            details={
                "action": "GENERATE_DECISION",
                "decision_id": decision_id,
                "context_id": ctx_record.id,
                "model_version": model_ver,
                "recommended_priority": laya_resp.recommended_priority,
                "recommended_routing": laya_resp.recommended_routing,
                "requires_approval": laya_resp.requires_approval,
                "escalation_level": laya_resp.escalation_level,
                "confidence": laya_resp.confidence
            }
        )

        # 8. Atomic DB Commit
        try:
            db.add(decision_record)
            db.add(audit_event)
            await db.commit()
            await db.refresh(decision_record)
            logger.info(f"Generated Laya Decision {decision_id} for Incident {incident.id}")
            return decision_record
        except Exception as e:
            await db.rollback()
            logger.error(f"Failed to record decision for incident {incident.id}: {e}")
            raise e

    @staticmethod
    async def get_latest_decision(
        db: AsyncSession, incident_id: str
    ) -> Optional[IncidentDecisionModel]:
        """Fetch latest stored decision recommendation for an incident."""
        stmt = (
            select(IncidentDecisionModel)
            .where(IncidentDecisionModel.incident_id == incident_id)
            .order_by(IncidentDecisionModel.created_at.desc())
        )
        res = await db.execute(stmt)
        return res.scalars().first()
