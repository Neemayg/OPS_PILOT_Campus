import logging
from typing import Dict, Any
from app.models.incident import IncidentModel
from app.schemas.understanding import IncidentUnderstanding
from app.knowledge.context_builder import OperationalContextBundle

logger = logging.getLogger(__name__)


class DecisionInputBuilder:
    """
    Decision Input Builder (Slice D).
    Assembles a compact, deterministic operational state from Incident,
    Gemini Understanding, and Operational Context for Laya decision evaluation.
    """

    @staticmethod
    def build_decision_input(
        incident: IncidentModel,
        understanding: IncidentUnderstanding,
        context_bundle: OperationalContextBundle
    ) -> Dict[str, Any]:
        """Produces compact, normalized JSON operational state."""
        return {
            "incident_id": incident.id,
            "raw_signal": incident.raw_signal,
            "summary": understanding.summary,
            "language": understanding.language,
            "category_candidate": understanding.category_candidate,
            "issue_candidate": understanding.issue_candidate,
            "location_candidate": understanding.location_candidate.model_dump(),
            "asset_candidate": understanding.asset_candidate.model_dump(),
            "urgency_cues": understanding.urgency_cues,
            "environmental_cues": understanding.environmental_cues,
            "extracted_facts": understanding.extracted_facts,
            "missing_information": understanding.missing_information,
            "resolved_entities": [r.model_dump() for r in context_bundle.resolved_entities],
            "procedures": [p.get("title") for p in context_bundle.procedures if "title" in p],
            "policies": [p.get("title") for p in context_bundle.policies if "title" in p],
            "uncertainties": context_bundle.uncertainties
        }
