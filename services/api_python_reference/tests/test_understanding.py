import pytest
from httpx import AsyncClient, ASGITransport
from sqlalchemy.future import select
from app.main import app
from app.models.audit import AuditEventModel
from tests.conftest import TestingSessionLocal


@pytest.mark.asyncio
async def test_understand_incident_success_hinglish():
    """Verify Gemini understanding on Hindi/Hinglish signal without mutating incident status or raw signal."""
    payload = {
        "raw_signal": "Room 204 ka AC leak kar raha hai",
        "reporter_id": "user-201"
    }

    async with AsyncClient(transport=ASGITransport(app=app), base_url="http://test") as client:
        # 1. Create Incident
        create_res = await client.post("/api/v1/incidents", json=payload)
        assert create_res.status_code == 201
        incident = create_res.json()
        incident_id = incident["id"]

        # 2. Invoke Understand Endpoint
        und_res = await client.post(f"/api/v1/incidents/{incident_id}/understand")
        assert und_res.status_code == 200
        und_data = und_res.json()

        assert und_data["incident_id"] == incident_id
        assert und_data["model_provider"] == "google_gemini"
        assert "gemini" in und_data["model_version"]
        assert "project_id" in und_data
        
        understanding = und_data["understanding"]
        assert understanding["language"] in ["hinglish", "hi", "en"]
        assert understanding["category_candidate"] == "HVAC"
        assert understanding["location_candidate"]["raw"] == "Room 204"
        assert understanding["asset_candidate"]["raw"] == "AC"
        assert understanding["confidence"] > 0.8

        # 3. Verify Original Incident Unchanged
        inc_res = await client.get(f"/api/v1/incidents/{incident_id}")
        assert inc_res.status_code == 200
        inc_data = inc_res.json()
        assert inc_data["raw_signal"] == payload["raw_signal"]
        assert inc_data["status"] == "reported"  # Unchanged canonical status

        # 4. Verify Audit Event Created
        async with TestingSessionLocal() as session:
            stmt = select(AuditEventModel).where(
                AuditEventModel.resource_id == incident_id,
                AuditEventModel.event_type == "INCIDENT_UNDERSTOOD"
            )
            res = await session.execute(stmt)
            audit_event = res.scalars().first()
            assert audit_event is not None
            assert audit_event.actor_id == "system:gemini"
            assert audit_event.details["action"] == "UNDERSTAND_INCIDENT"


@pytest.mark.asyncio
async def test_get_latest_understanding():
    """Verify retrieving latest stored understanding for an incident."""
    payload = {"raw_signal": "Projector display in Science Hall is flickering continuously"}

    async with AsyncClient(transport=ASGITransport(app=app), base_url="http://test") as client:
        # Create & Understand
        create_res = await client.post("/api/v1/incidents", json=payload)
        incident_id = create_res.json()["id"]

        post_und_res = await client.post(f"/api/v1/incidents/{incident_id}/understand")
        assert post_und_res.status_code == 200
        posted_id = post_und_res.json()["id"]

        # Retrieve Latest
        get_und_res = await client.get(f"/api/v1/incidents/{incident_id}/understand")
        assert get_und_res.status_code == 200
        get_data = get_und_res.json()
        assert get_data["id"] == posted_id
        assert get_data["understanding"]["category_candidate"] == "AV/IT"


@pytest.mark.asyncio
async def test_understand_nonexistent_incident_returns_404():
    """Verify 404 error when trying to understand a non-existent incident."""
    async with AsyncClient(transport=ASGITransport(app=app), base_url="http://test") as client:
        response = await client.post("/api/v1/incidents/OP-99999999/understand")
        assert response.status_code == 404
