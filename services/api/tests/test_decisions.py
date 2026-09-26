import pytest
from httpx import AsyncClient, ASGITransport
from sqlalchemy.future import select
from app.main import app
from app.models.audit import AuditEventModel
from tests.conftest import TestingSessionLocal


@pytest.mark.asyncio
async def test_evaluate_decision_success():
    """Verify full decision pipeline: Incident -> Understand -> Context -> Laya Decision."""
    payload = {
        "raw_signal": "Room 204 ka AC leak kar raha hai",
        "reporter_id": "user-401"
    }

    async with AsyncClient(transport=ASGITransport(app=app), base_url="http://test") as client:
        # 1. Create Incident
        create_res = await client.post("/api/v1/incidents", json=payload)
        assert create_res.status_code == 201
        incident_id = create_res.json()["id"]

        # 2. Understand
        await client.post(f"/api/v1/incidents/{incident_id}/understand")

        # 3. Context
        await client.post(f"/api/v1/incidents/{incident_id}/context")

        # 4. Evaluate Decision
        dec_res = await client.post(f"/api/v1/incidents/{incident_id}/decision")
        assert dec_res.status_code == 200
        dec_data = dec_res.json()

        assert dec_data["incident_id"] == incident_id
        assert dec_data["model_provider"] == "laya_decision_engine"
        assert "recommendation" in dec_data

        rec = dec_data["recommendation"]
        assert rec["recommended_routing"] == "HVAC"
        assert rec["recommended_priority"] in ["HIGH", "NORMAL"]
        assert isinstance(rec["requires_approval"], bool)
        assert rec["confidence"] > 0.8

        # 5. Verify Incident Workflow State Unchanged
        inc_res = await client.get(f"/api/v1/incidents/{incident_id}")
        assert inc_res.status_code == 200
        assert inc_res.json()["status"] == "reported"  # Unchanged canonical status

        # 6. Retrieve Latest Decision
        get_dec_res = await client.get(f"/api/v1/incidents/{incident_id}/decision")
        assert get_dec_res.status_code == 200
        assert get_dec_res.json()["id"] == dec_data["id"]

        # 7. Verify Audit Event
        async with TestingSessionLocal() as session:
            stmt = select(AuditEventModel).where(
                AuditEventModel.resource_id == incident_id,
                AuditEventModel.event_type == "DECISION_GENERATED"
            )
            res = await session.execute(stmt)
            audit_event = res.scalars().first()
            assert audit_event is not None
            assert audit_event.actor_id == "system:laya_engine"
            assert audit_event.details["action"] == "GENERATE_DECISION"


@pytest.mark.asyncio
async def test_decision_missing_prerequisites_fails():
    """Verify 422 Unprocessable Entity error when attempting decision without context."""
    payload = {"raw_signal": "Projector not working in Science Hall"}

    async with AsyncClient(transport=ASGITransport(app=app), base_url="http://test") as client:
        # Create Incident only (without understand/context)
        create_res = await client.post("/api/v1/incidents", json=payload)
        incident_id = create_res.json()["id"]

        # Directly attempt decision -> expect 422
        dec_res = await client.post(f"/api/v1/incidents/{incident_id}/decision")
        assert dec_res.status_code == 422
        assert "Prerequisite missing" in dec_res.json()["detail"]


@pytest.mark.asyncio
async def test_decision_nonexistent_incident_404():
    """Verify 404 for non-existent incident ID."""
    async with AsyncClient(transport=ASGITransport(app=app), base_url="http://test") as client:
        response = await client.post("/api/v1/incidents/OP-99999999/decision")
        assert response.status_code == 404
