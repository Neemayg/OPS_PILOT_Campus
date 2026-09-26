import logging
from dataclasses import dataclass
from typing import List, Optional, Dict, Any
from datetime import datetime, timezone

logger = logging.getLogger(__name__)


@dataclass
class GeminiCredential:
    project_id: str
    api_key: str
    request_count: int = 0
    error_count: int = 0
    last_used: Optional[str] = None
    is_active: bool = True


class GeminiCapacityPool:
    """
    Server-side Capacity Pool for managing Gemini API keys across projects.
    Executes Round-Robin balancing, tracks latency/errors, and handles fallback.
    """

    def __init__(self, api_keys: Optional[List[str]] = None):
        self.credentials: List[GeminiCredential] = []
        self._current_index: int = 0

        if api_keys:
            for idx, key in enumerate(api_keys, start=1):
                self.credentials.append(
                    GeminiCredential(
                        project_id=f"project-{idx:02d}",
                        api_key=key
                    )
                )

    def add_credential(self, project_id: str, api_key: str):
        self.credentials.append(GeminiCredential(project_id=project_id, api_key=api_key))

    def get_next_credential(self) -> Optional[GeminiCredential]:
        """Round-robin selection of active credential."""
        if not self.credentials:
            return None

        active_creds = [c for c in self.credentials if c.is_active]
        if not active_creds:
            logger.error("No active Gemini credentials available in capacity pool.")
            return None

        # Cycle index
        cred = active_creds[self._current_index % len(active_creds)]
        self._current_index = (self._current_index + 1) % len(active_creds)
        
        cred.request_count += 1
        cred.last_used = datetime.now(timezone.utc).isoformat()
        return cred

    def record_error(self, project_id: str, error_message: str):
        for cred in self.credentials:
            if cred.project_id == project_id:
                cred.error_count += 1
                logger.warning(f"Gemini credential {project_id} error: {error_message}")
                if cred.error_count > 10:
                    logger.error(f"Deactivating Gemini credential {project_id} due to repeated failures.")
                    cred.is_active = False

    def get_pool_status(self) -> Dict[str, Any]:
        return {
            "total_credentials": len(self.credentials),
            "active_credentials": sum(1 for c in self.credentials if c.is_active),
            "projects": [
                {
                    "project_id": c.project_id,
                    "active": c.is_active,
                    "requests": c.request_count,
                    "errors": c.error_count,
                    "last_used": c.last_used
                }
                for c in self.credentials
            ]
        }
