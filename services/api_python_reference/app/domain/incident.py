import random
import string

INITIAL_INCIDENT_STATUS = "reported"
VALID_STATUSES = {
    "reported",
    "triaged",
    "contextualized",
    "assigned",
    "in_progress",
    "verified",
    "resolved",
    "closed"
}


def generate_incident_id() -> str:
    """Generate canonical machine identifier for Incident (e.g. OP-849204)."""
    digits = "".join(random.choices(string.digits, k=6))
    return f"OP-{digits}"
