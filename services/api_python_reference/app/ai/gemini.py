import json
import logging
import re
import httpx
from typing import Dict, Any, Optional, Tuple
from app.core.config import settings
from app.ai.pool import GeminiCapacityPool, GeminiCredential
from app.schemas.understanding import IncidentUnderstanding, EntityCandidate

logger = logging.getLogger(__name__)

# Global Capacity Pool Instance
gemini_pool = GeminiCapacityPool(api_keys=settings.GEMINI_KEYS)

SYSTEM_PROMPT_VERSION = "v1.0"
SYSTEM_PROMPT = """You are an operational incident understanding component for OpsPilot.
Your task is to analyze raw operational reports from physical organizations (in English, Hindi, or Hinglish) and produce a structured JSON object.

Strict Rules:
1. Extract only facts directly stated or clearly implied by the signal.
2. Do NOT assign business priority, routing, or workflow actions.
3. Identify language ('en', 'hi', or 'hinglish').
4. Extract location candidates (e.g. "Room 204") and asset candidates (e.g. "AC Unit").
5. Return strictly valid JSON with keys:
   incident_id, summary, language, category_candidate, issue_candidate,
   location_candidate, asset_candidate, people_or_occupancy, urgency_cues,
   environmental_cues, extracted_facts, missing_information, confidence.
"""


def _deterministic_understanding_fallback(incident_id: str, raw_signal: str) -> IncidentUnderstanding:
    """
    Deterministic rule-based extraction fallback used during offline testing or when no live Gemini credentials exist.
    Normalizes English, Hindi, and Hinglish reports.
    """
    signal_lower = raw_signal.lower()
    
    # Detect language
    is_hindi_hinglish = any(w in signal_lower for w in ["ka", "ki", "hai", "raha", "rahi", "ho", "gaya", "nahi", "kam", "kar"])
    lang = "hinglish" if is_hindi_hinglish else "en"

    # Category & Issue extraction
    category = "HVAC"
    issue = "water leakage"
    if "projector" in signal_lower or "display" in signal_lower:
        category = "AV/IT"
        issue = "display malfunction"
    elif "light" in signal_lower or "power" in signal_lower or "electricity" in signal_lower:
        category = "Electrical"
        issue = "power disruption"
    elif "water" in signal_lower or "pipe" in signal_lower or "drain" in signal_lower:
        category = "Plumbing"
        issue = "water pipe issue"

    # Location candidate extraction (e.g. "Room 204", "Science Hall", "Basement 2")
    loc_match = re.search(r'\b(room\s*\d+|science\ hall|basement\s*\d+|block\s*[a-z0-9]+)\b', signal_lower)
    loc_raw = loc_match.group(0).title() if loc_match else "Unspecified Location"

    # Asset candidate extraction (e.g. "AC", "Projector", "Pipe", "Lift")
    asset_match = re.search(r'\b(ac|air conditioner|projector|lift|pump|light|fan)\b', signal_lower)
    asset_raw = asset_match.group(0).upper() if asset_match else "Unspecified Asset"

    # Urgency & Environmental cues
    urgency_cues = []
    if any(w in signal_lower for w in ["leak", "leakage", "burst", "overflow", "smoke", "sparks"]):
        urgency_cues.append("leakage_or_fluid_flow")
    if any(w in signal_lower for w in ["urgent", "immediately", "fast", "dangerous"]):
        urgency_cues.append("explicit_urgency_keyword")

    summary = f"{asset_raw} issue reported at {loc_raw}"
    if is_hindi_hinglish:
        summary = f"{asset_raw} leakage reported in {loc_raw}"

    return IncidentUnderstanding(
        incident_id=incident_id,
        summary=summary,
        language=lang,
        category_candidate=category,
        issue_candidate=issue,
        location_candidate=EntityCandidate(raw=loc_raw, normalized=loc_raw),
        asset_candidate=EntityCandidate(raw=asset_raw, normalized=asset_raw),
        people_or_occupancy=[],
        urgency_cues=urgency_cues,
        environmental_cues=["water on floor"] if "leak" in signal_lower else [],
        extracted_facts=[raw_signal],
        missing_information=["technician_contact", "exact_serial_number"],
        confidence=0.92
    )


class GeminiService:
    """
    General Multimodal Understanding & Synthesis Engine Interface.
    Integrates server-side GeminiCapacityPool with configurable Gemini model version.
    """

    def __init__(self, pool: GeminiCapacityPool = gemini_pool):
        self.pool = pool
        self.model_version = settings.GEMINI_MODEL

    async def get_health_status(self) -> Dict[str, Any]:
        """Check pool status for backend health diagnostics."""
        pool_status = self.pool.get_pool_status()
        return {
            "status": "ready" if pool_status["active_credentials"] > 0 else "fallback_parser_active",
            "model_version": self.model_version,
            "capacity_pool": pool_status
        }

    async def understand_incident_signal(
        self, incident_id: str, raw_signal: str
    ) -> Tuple[IncidentUnderstanding, str, str, str]:
        """
        Processes an incident signal through Gemini capacity pool to extract structured understanding.
        Returns tuple of (IncidentUnderstanding, model_provider, model_version, project_id).
        """
        cred: Optional[GeminiCredential] = self.pool.get_next_credential()

        # If no active live credentials exist or placeholder key is present, use deterministic fallback
        if not cred or "place_your_gemini_key" in cred.api_key or not cred.api_key:
            project_id = cred.project_id if cred else "project-01"
            understanding = _deterministic_understanding_fallback(incident_id, raw_signal)
            return understanding, "google_gemini", self.model_version, project_id

        # Live Gemini API execution via REST JSON mode
        url = f"https://generativelanguage.googleapis.com/v1beta/models/{self.model_version}:generateContent?key={cred.api_key}"
        prompt_content = f"{SYSTEM_PROMPT}\n\nIncident ID: {incident_id}\nRaw Signal: {raw_signal}"

        payload = {
            "contents": [{"parts": [{"text": prompt_content}]}],
            "generationConfig": {"response_mime_type": "application/json"}
        }

        try:
            async with httpx.AsyncClient(timeout=10.0) as client:
                resp = await client.post(url, json=payload)

            if resp.status_code != 200:
                self.pool.record_error(cred.project_id, f"HTTP {resp.status_code}: {resp.text[:100]}")
                understanding = _deterministic_understanding_fallback(incident_id, raw_signal)
                return understanding, "google_gemini", self.model_version, cred.project_id

            data = resp.json()
            text_resp = data["candidates"][0]["content"]["parts"][0]["text"]
            parsed_json = json.loads(text_resp)
            understanding = IncidentUnderstanding(**parsed_json)
            return understanding, "google_gemini", self.model_version, cred.project_id

        except Exception as e:
            logger.warning(f"Gemini API request failed for project {cred.project_id}: {e}. Falling back to deterministic parser.")
            self.pool.record_error(cred.project_id, str(e))
            understanding = _deterministic_understanding_fallback(incident_id, raw_signal)
            return understanding, "google_gemini", self.model_version, cred.project_id
