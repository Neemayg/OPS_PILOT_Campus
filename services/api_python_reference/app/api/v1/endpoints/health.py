import logging
import httpx
from fastapi import APIRouter
from app.core.config import settings
from app.schemas.health import HealthResponse
from app.db.session import check_db_health
from app.ai.gemini import GeminiService

logger = logging.getLogger(__name__)

router = APIRouter()
gemini_service = GeminiService()


async def check_laya_health() -> dict:
    """Query Laya decision service health boundary."""
    try:
        async with httpx.AsyncClient(timeout=2.0) as client:
            resp = await client.get(f"{settings.LAYA_SERVICE_URL}/health")
            if resp.status_code == 200:
                return {"status": "healthy", "reachable": True, "details": resp.json()}
            return {"status": "unhealthy", "reachable": True, "http_status": resp.status_code}
    except Exception as e:
        logger.debug(f"Laya service reachability check failed: {e}")
        return {"status": "unreachable", "reachable": False, "error": str(e)}


@router.get("/health", response_model=HealthResponse, summary="System Health Check")
async def health_check():
    """Returns operational health diagnostics for OpsPilot services and dependencies."""
    db_status = await check_db_health()
    laya_status = await check_laya_health()
    gemini_status = await gemini_service.get_health_status()

    overall_status = "ok"
    if db_status.get("status") != "healthy" or not laya_status.get("reachable"):
        overall_status = "degraded"

    return HealthResponse(
        status=overall_status,
        service=settings.PROJECT_NAME,
        version=settings.VERSION,
        environment=settings.ENVIRONMENT,
        database=db_status,
        laya=laya_status,
        gemini_pool=gemini_status
    )
