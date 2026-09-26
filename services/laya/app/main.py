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
    category = str(inp.get("category_candidate", "")).upper()
    issue = str(inp.get("issue_candidate", "")).lower()
    raw_signal = str(inp.get("raw_signal", request.raw_signal or "")).lower()
    urgency_cues = inp.get("urgency_cues", [])

    # 1. Routing Decision (Primitive: CHOICE)
    routing = "General_Facilities"
    if "HVAC" in category or "leak" in issue or "ac" in raw_signal:
        routing = "HVAC"
    elif "AV_IT" in category or "AV/IT" in category or "PROJECTOR" in raw_signal or "DISPLAY" in raw_signal or (re.search(r'\bAV\b', category) or re.search(r'\bIT\b', category)):
        routing = "AV_IT"
    elif "ELECTRICAL" in category or "power" in raw_signal or "light" in raw_signal:
        routing = "Electrical"
    elif "PLUMBING" in category or "water" in raw_signal or "pipe" in raw_signal:
        routing = "Plumbing"

    # 2. Priority & Urgency Decision (Primitive: SCORE 0..3)
    priority = "NORMAL"
    escalation = "NONE"
    requires_approval = False

    is_active_leak = "leak" in issue or "burst" in raw_signal or any("leak" in c for c in urgency_cues)
    is_power_outage = "power" in raw_signal or "sparks" in raw_signal

    if is_power_outage and "emergency" in raw_signal:
        priority = "CRITICAL"
        escalation = "FACILITIES_MANAGER"
        requires_approval = True
    elif is_active_leak or is_power_outage:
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
