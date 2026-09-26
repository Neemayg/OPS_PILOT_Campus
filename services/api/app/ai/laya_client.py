import logging
import httpx
import uuid
import re
from typing import Dict, Any
from app.core.config import settings
from app.schemas.decision import OperationalDecisionRecommendation

logger = logging.getLogger(__name__)


def _deterministic_laya_fallback(incident_id: str, structured_input: Dict[str, Any]) -> OperationalDecisionRecommendation:
    """
    Deterministic rule-based decision fallback used during unit tests or when Laya HTTP service is offline.
    """
    category = str(structured_input.get("category_candidate", "")).upper()
    raw_signal = str(structured_input.get("raw_signal", "")).lower()
    issue = str(structured_input.get("issue_candidate", "")).lower()
    urgency_cues = structured_input.get("urgency_cues", [])

    routing = "General_Facilities"
    if "HVAC" in category or "leak" in issue or "ac" in raw_signal:
        routing = "HVAC"
    elif "AV_IT" in category or "AV/IT" in category or "PROJECTOR" in raw_signal or "DISPLAY" in raw_signal or (re.search(r'\bAV\b', category) or re.search(r'\bIT\b', category)):
        routing = "AV_IT"
    elif "ELECTRICAL" in category or "power" in raw_signal:
        routing = "Electrical"
    elif "PLUMBING" in category or "water" in raw_signal:
        routing = "Plumbing"

    is_active_leak = "leak" in issue or any("leak" in c for c in urgency_cues) or "burst" in raw_signal
    is_power_outage = "power" in raw_signal or "sparks" in raw_signal

    if is_power_outage and "emergency" in raw_signal:
        priority = "CRITICAL"
        escalation = "FACILITIES_MANAGER"
        requires_approval = True
    elif is_active_leak or is_power_outage:
        priority = "HIGH"
        escalation = "SUPERVISOR"
        requires_approval = True
    else:
        priority = "NORMAL"
        escalation = "NONE"
        requires_approval = False

    decision_id = f"dec-laya-{uuid.uuid4().hex[:10]}"

    return OperationalDecisionRecommendation(
        decision_id=decision_id,
        recommended_priority=priority,
        recommended_routing=routing,
        requires_approval=requires_approval,
        escalation_level=escalation,
        confidence=0.94,
        reasoning=f"Deterministic Laya boundary evaluation for routing '{routing}' and priority '{priority}'."
    )


class LayaClient:
    """Client interface for Laya Operational Decision Engine Service."""

    def __init__(self, service_url: str = settings.LAYA_SERVICE_URL):
        self.service_url = service_url

    async def evaluate_decision(
        self, incident_id: str, context_id: str, structured_input: Dict[str, Any]
    ) -> OperationalDecisionRecommendation:
        """Invokes Laya decision service endpoint with fallback protection."""
        payload = {
            "incident_id": incident_id,
            "context_id": context_id,
            "structured_input": structured_input
        }

        try:
            async with httpx.AsyncClient(timeout=4.0) as client:
                resp = await client.post(f"{self.service_url}/api/v1/decision", json=payload)
                if resp.status_code == 200:
                    data = resp.json()
                    return OperationalDecisionRecommendation(
                        decision_id=data.get("decision_id", f"dec-laya-{uuid.uuid4().hex[:8]}"),
                        recommended_priority=data.get("recommended_priority", "NORMAL"),
                        recommended_routing=data.get("recommended_routing", "General_Facilities"),
                        requires_approval=data.get("requires_approval", False),
                        escalation_level=data.get("escalation_level", "NONE"),
                        confidence=data.get("confidence", 0.95),
                        reasoning=data.get("reasoning", "Laya HTTP decision service evaluation.")
                    )
                logger.warning(f"Laya service returned HTTP {resp.status_code}. Using fallback decision evaluator.")
        except Exception as e:
            logger.debug(f"Laya HTTP service unreachable ({e}). Using deterministic decision fallback.")

        return _deterministic_laya_fallback(incident_id, structured_input)
