import uuid
import logging
import re
from fastapi import FastAPI
from app.config import laya_settings
from app.schemas.decision import OperationalDecisionRequest, LayaDecisionPayload

logger = logging.getLogger("laya")

app = FastAPI(
    title=laya_settings.PROJECT_NAME,
    version=laya_settings.VERSION,
    description="Dedicated Laya Operational Decision Engine Service Boundary (Slice D)"
)


@app.get("/health", summary="Laya Service Health Check")
async def health_check():
    return {
        "status": "healthy",
        "service": laya_settings.PROJECT_NAME,
        "version": laya_settings.VERSION,
        "environment": laya_settings.ENVIRONMENT,
        "primitives_supported": ["choice", "score", "noul"]
    }


@app.post("/api/v1/decision", response_model=LayaDecisionPayload, summary="Evaluate Typed Operational Decision")
async def evaluate_decision(request: OperationalDecisionRequest):
    """
    Evaluates typed operational decisions (Routing: choice, Priority: score, Approval: noul, Escalation: choice).
    Does NOT execute policy rules or mutate database records.
    """
    inp = request.structured_input or request.structured_state or request.context or {}
    category = str(inp.get("category_candidate") or "").upper()
    issue = str(inp.get("issue_candidate") or "").lower()
    raw_signal = str(inp.get("raw_signal") or request.raw_signal or "").lower()
    urgency_cues = inp.get("urgency_cues") or []
    words = set(re.findall(r"[a-z0-9]+", raw_signal))

    def has(*stems: str) -> bool:
        # Short stems ("ac") must be whole words so "back"/"place" don't match.
        return any((w == s) if len(s) <= 3 else w.startswith(s) for w in words for s in stems)

    # 1. Routing Decision (Primitive: CHOICE). Gemini category wins; keyword
    #    cues are only used when no category was extracted.
    if "ELECTRICAL" in category or (not category and has("spark", "electric", "power", "wiring", "bijli")):
        routing = "Electrical"
    elif "HVAC" in category or (not category and has("ac", "hvac", "cooling")):
        routing = "HVAC"
    elif "AV_IT" in category or "AV/IT" in category or (not category and has("projector", "display", "wifi")):
        routing = "AV_IT"
    elif "PLUMBING" in category or (not category and has("pipe", "plumb", "tap", "drain", "toilet")):
        routing = "Plumbing"
    else:
        routing = "General_Facilities"

    # 2. Priority & Urgency Decision (Primitive: SCORE 0..3)
    priority = "NORMAL"
    escalation = "NONE"
    requires_approval = False

    is_active_leak = "leak" in issue or has("leak", "burst", "flood", "paani") or any("leak" in str(c).lower() for c in urgency_cues)
    is_safety = has("spark", "fire", "smoke", "shock", "burning")
    is_urgent = bool(urgency_cues) or has("urgent", "emergency", "immediate", "jaldi")

    if routing == "Electrical" and is_safety:
        priority = "CRITICAL"
        escalation = "FACILITIES_MANAGER"
        requires_approval = True
    elif is_active_leak or routing == "Electrical" or is_urgent:
        priority = "HIGH"
        escalation = "SUPERVISOR"
        requires_approval = True

    decision_id = f"dec-laya-{uuid.uuid4().hex[:10]}"

    return LayaDecisionPayload(
        decision_id=decision_id,
        recommended_priority=priority,
        recommended_routing=routing,
        requires_approval=requires_approval,
        escalation_level=escalation,
        confidence=0.94,
        reasoning=f"Evaluated routing '{routing}' and priority '{priority}' based on operational state cues.",
        model_version="laya-v1.0",
        preset_version="v1.0"
    )
