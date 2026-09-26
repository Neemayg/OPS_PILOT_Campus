import logging
from fastapi import APIRouter, Depends, HTTPException, status, Query
from sqlalchemy.ext.asyncio import AsyncSession

from app.db.session import get_db
from app.schemas.incident import IncidentCreate, IncidentResponse, IncidentListResponse
from app.schemas.understanding import IncidentUnderstandingResponse, IncidentUnderstanding
from app.schemas.context import OperationalContextResponse
from app.schemas.decision import OperationalDecisionResponse, OperationalDecisionRecommendation
from app.knowledge.context_builder import OperationalContextBundle
from app.services.incident import IncidentService
from app.services.understanding import UnderstandingService
from app.services.context import ContextService
from app.services.decision import DecisionService

logger = logging.getLogger(__name__)

router = APIRouter()


def _format_incident_response(incident) -> IncidentResponse:
    return IncidentResponse(
        id=incident.id,
        raw_signal=incident.raw_signal,
        reporter_id=incident.reporter_id,
        location_id=incident.location_id,
        asset_id=incident.asset_id,
        status=incident.status,
        created_at=incident.created_at.isoformat(),
        updated_at=incident.updated_at.isoformat()
    )


def _format_understanding_response(rec) -> IncidentUnderstandingResponse:
    return IncidentUnderstandingResponse(
        id=rec.id,
        incident_id=rec.incident_id,
        model_provider=rec.model_provider,
        model_version=rec.model_version,
        project_id=rec.project_id,
        prompt_version=rec.prompt_version,
        understanding=IncidentUnderstanding(**rec.structured_payload),
        created_at=rec.created_at.isoformat()
    )


def _format_context_response(rec) -> OperationalContextResponse:
    return OperationalContextResponse(
        id=rec.id,
        incident_id=rec.incident_id,
        context_version=rec.context_version,
        knowledge_version=rec.knowledge_version,
        context=OperationalContextBundle(**rec.structured_payload),
        created_at=rec.created_at.isoformat()
    )


def _format_decision_response(rec) -> OperationalDecisionResponse:
    payload = rec.structured_payload
    return OperationalDecisionResponse(
        id=rec.id,
        incident_id=rec.incident_id,
        context_id=rec.context_id,
        model_provider=rec.model_provider,
        model_version=rec.model_version,
        preset_version=rec.preset_version,
        recommendation=OperationalDecisionRecommendation(
            decision_id=payload.get("decision_id", rec.id),
            recommended_priority=rec.recommended_priority,
            recommended_routing=rec.recommended_routing,
            requires_approval=rec.requires_approval,
            escalation_level=rec.escalation_level,
            confidence=rec.confidence,
            reasoning=rec.reasoning
        ),
        created_at=rec.created_at.isoformat()
    )


@router.post(
    "",
    response_model=IncidentResponse,
    status_code=status.HTTP_201_CREATED,
    summary="Create New Operational Incident",
    description="Submits a raw operational signal and initializes an incident in canonical 'reported' state."
)
async def create_incident(
    payload: IncidentCreate,
    db: AsyncSession = Depends(get_db)
):
    """
    Submits a real-world operational incident report.
    Enforces initial canonical state 'reported' server-side.
    """
    try:
        incident = await IncidentService.create_incident(db, payload)
        return _format_incident_response(incident)
    except Exception as e:
        logger.error(f"Error creating incident: {e}")
        raise HTTPException(
            status_code=status.HTTP_500_INTERNAL_SERVER_ERROR,
            detail="Failed to record operational incident"
        )


@router.get(
    "/{id}",
    response_model=IncidentResponse,
    status_code=status.HTTP_200_OK,
    summary="Retrieve Incident by ID",
    description="Fetches an existing incident by its unique canonical identifier (e.g. OP-849204)."
)
async def get_incident(
    id: str,
    db: AsyncSession = Depends(get_db)
):
    """Fetches incident details by unique ID."""
    incident = await IncidentService.get_incident_by_id(db, id)
    if not incident:
        raise HTTPException(
            status_code=status.HTTP_404_NOT_FOUND,
            detail=f"Incident '{id}' not found"
        )
    return _format_incident_response(incident)


@router.get(
    "",
    response_model=IncidentListResponse,
    status_code=status.HTTP_200_OK,
    summary="List Operational Incidents",
    description="Returns a paginated collection of operational incidents ordered by creation time descending."
)
async def list_incidents(
    page: int = Query(1, ge=1, description="Page number"),
    size: int = Query(20, ge=1, le=100, description="Items per page"),
    db: AsyncSession = Depends(get_db)
):
    """Lists incidents with deterministic pagination."""
    items, total = await IncidentService.list_incidents(db, page=page, size=size)
    formatted_items = [_format_incident_response(item) for item in items]
    return IncidentListResponse(
        items=formatted_items,
        total=total,
        page=page,
        size=size
    )


@router.post(
    "/{id}/understand",
    response_model=IncidentUnderstandingResponse,
    status_code=status.HTTP_200_OK,
    summary="Generate Gemini Structured Understanding (Slice B)",
    description="Analyzes the incident raw signal using Gemini capacity pool and produces a validated structured understanding."
)
async def understand_incident(
    id: str,
    db: AsyncSession = Depends(get_db)
):
    """
    Executes AI understanding on raw signal.
    Does NOT alter canonical incident state or execute decisions.
    """
    rec = await UnderstandingService.generate_understanding_for_incident(db, id)
    if not rec:
        raise HTTPException(
            status_code=status.HTTP_404_NOT_FOUND,
            detail=f"Incident '{id}' not found"
        )
    return _format_understanding_response(rec)


@router.get(
    "/{id}/understand",
    response_model=IncidentUnderstandingResponse,
    status_code=status.HTTP_200_OK,
    summary="Retrieve Latest Gemini Understanding",
    description="Fetches the latest stored structured understanding for the specified incident."
)
async def get_latest_understanding(
    id: str,
    db: AsyncSession = Depends(get_db)
):
    """Fetches latest stored understanding."""
    rec = await UnderstandingService.get_latest_understanding(db, id)
    if not rec:
        raise HTTPException(
            status_code=status.HTTP_404_NOT_FOUND,
            detail=f"No understanding found for Incident '{id}'"
        )
    return _format_understanding_response(rec)


@router.post(
    "/{id}/context",
    response_model=OperationalContextResponse,
    status_code=status.HTTP_200_OK,
    summary="Assemble Operational Context Bundle (Slice C)",
    description="Reconstructs organizational context around an incident using OKF entity resolution, relationship traversal, SOPs, policies, and provenance."
)
async def assemble_context(
    id: str,
    db: AsyncSession = Depends(get_db)
):
    """
    Assembles evidence-backed operational context bundle.
    Does NOT execute decisions or alter incident workflow state.
    """
    try:
        rec = await ContextService.generate_context_for_incident(db, id)
        if not rec:
            raise HTTPException(
                status_code=status.HTTP_404_NOT_FOUND,
                detail=f"Incident '{id}' not found"
            )
        return _format_context_response(rec)
    except HTTPException:
        raise
    except Exception as e:
        logger.error(f"Context assembly failed for incident {id}: {e}")
        raise HTTPException(
            status_code=status.HTTP_500_INTERNAL_SERVER_ERROR,
            detail=f"Failed to assemble operational context: {str(e)}"
        )


@router.get(
    "/{id}/context",
    response_model=OperationalContextResponse,
    status_code=status.HTTP_200_OK,
    summary="Retrieve Latest Operational Context Bundle",
    description="Fetches the latest stored operational context bundle for the specified incident."
)
async def get_latest_context(
    id: str,
    db: AsyncSession = Depends(get_db)
):
    """Fetches latest stored context bundle."""
    rec = await ContextService.get_latest_context(db, id)
    if not rec:
        raise HTTPException(
            status_code=status.HTTP_404_NOT_FOUND,
            detail=f"No operational context found for Incident '{id}'"
        )
    return _format_context_response(rec)


@router.post(
    "/{id}/decision",
    response_model=OperationalDecisionResponse,
    status_code=status.HTTP_200_OK,
    summary="Evaluate Laya Operational Decision (Slice D)",
    description="Evaluates typed operational decisions (Priority: score, Routing: choice, Approval: noul, Escalation: choice) over incident understanding and operational context."
)
async def evaluate_decision(
    id: str,
    db: AsyncSession = Depends(get_db)
):
    """
    Generates typed operational decision recommendation.
    Does NOT alter canonical incident state, dispatch tasks, or execute policy actions.
    """
    try:
        rec = await DecisionService.generate_decision_for_incident(db, id)
        if not rec:
            raise HTTPException(
                status_code=status.HTTP_404_NOT_FOUND,
                detail=f"Incident '{id}' not found"
            )
        return _format_decision_response(rec)
    except HTTPException:
        raise
    except ValueError as ve:
        raise HTTPException(
            status_code=status.HTTP_422_UNPROCESSABLE_ENTITY,
            detail=str(ve)
        )
    except Exception as e:
        logger.error(f"Decision evaluation failed for incident {id}: {e}")
        raise HTTPException(
            status_code=status.HTTP_500_INTERNAL_SERVER_ERROR,
            detail=f"Failed to evaluate operational decision: {str(e)}"
        )


@router.get(
    "/{id}/decision",
    response_model=OperationalDecisionResponse,
    status_code=status.HTTP_200_OK,
    summary="Retrieve Latest Operational Decision",
    description="Fetches the latest stored decision recommendation for the specified incident."
)
async def get_latest_decision(
    id: str,
    db: AsyncSession = Depends(get_db)
):
    """Fetches latest stored decision recommendation."""
    rec = await DecisionService.get_latest_decision(db, id)
    if not rec:
        raise HTTPException(
            status_code=status.HTTP_404_NOT_FOUND,
            detail=f"No operational decision found for Incident '{id}'"
        )
    return _format_decision_response(rec)
