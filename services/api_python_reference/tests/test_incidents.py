import pytest
from httpx import AsyncClient, ASGITransport
from sqlalchemy.future import select
from app.main import app
from app.models.audit import AuditEventModel
from tests.conftest import TestingSessionLocal


@pytest.mark.asyncio
async def test_create_incident_success():
    """Verify successful incident creation with server-enforced initial status 'reported'."""
    payload = {
        "raw_signal": "Room 204 ka AC leak kar raha hai",
        "reporter_id": "user-101",
        "location_id": "room-204",
        "asset_id": "ac-204"
    }

    async with AsyncClient(transport=ASGITransport(app=app), base_url="http://test") as client:
        response = await client.post("/api/v1/incidents", json=payload)
        assert response.status_code == 201
        data = response.json()

        assert data["id"].startswith("OP-")
        assert data["raw_signal"] == payload["raw_signal"]
        assert data["reporter_id"] == payload["reporter_id"]
        assert data["location_id"] == payload["location_id"]
        assert data["asset_id"] == payload["asset_id"]
        assert data["status"] == "reported"  # Canonical initial state
        assert "created_at" in data

        # Verify Audit Event in Database
        async with TestingSessionLocal() as session:
            stmt = select(AuditEventModel).where(
                AuditEventModel.resource_id == data["id"],
                AuditEventModel.event_type == "INCIDENT_CREATED"
            )
            res = await session.execute(stmt)
            audit_event = res.scalars().first()
            assert audit_event is not None
            assert audit_event.actor_id == payload["reporter_id"]
            assert audit_event.details["action"] == "CREATE_INCIDENT"


@pytest.mark.asyncio
async def test_create_incident_rejects_client_status():
    """Verify that clients cannot override status or supply extra fields."""
    payload = {
        "raw_signal": "Projector not working in Science Hall",
        "status": "RESOLVED",  # Forbidden client attempt to set status
        "id": "OP-9999"        # Forbidden client attempt to set ID
    }

    async with AsyncClient(transport=ASGITransport(app=app), base_url="http://test") as client:
        response = await client.post("/api/v1/incidents", json=payload)
        assert response.status_code == 422  # Unprocessable Entity / Validation Error


@pytest.mark.asyncio
async def test_create_incident_validation_error():
    """Verify missing required raw_signal fails with 422."""
    payload = {
        "reporter_id": "user-101"
    }

    async with AsyncClient(transport=ASGITransport(app=app), base_url="http://test") as client:
        response = await client.post("/api/v1/incidents", json=payload)
        assert response.status_code == 422


@pytest.mark.asyncio
async def test_get_incident_by_id():
    """Verify creating an incident and fetching it by ID."""
    payload = {"raw_signal": "Water pipe burst in Basement 2"}

    async with AsyncClient(transport=ASGITransport(app=app), base_url="http://test") as client:
        create_res = await client.post("/api/v1/incidents", json=payload)
        assert create_res.status_code == 201
        created = create_res.json()
        incident_id = created["id"]

        # Fetch incident
        get_res = await client.get(f"/api/v1/incidents/{incident_id}")
        assert get_res.status_code == 200
        fetched = get_res.json()
        assert fetched["id"] == incident_id
        assert fetched["raw_signal"] == payload["raw_signal"]
        assert fetched["status"] == "reported"


@pytest.mark.asyncio
async def test_get_nonexistent_incident_returns_404():
    """Verify fetching an unknown ID returns 404."""
    async with AsyncClient(transport=ASGITransport(app=app), base_url="http://test") as client:
        response = await client.get("/api/v1/incidents/OP-99999999")
        assert response.status_code == 404
        assert "not found" in response.json()["detail"]


@pytest.mark.asyncio
async def test_list_incidents_pagination():
    """Verify listing incidents with pagination and deterministic ordering."""
    async with AsyncClient(transport=ASGITransport(app=app), base_url="http://test") as client:
        # Create two incidents
        await client.post("/api/v1/incidents", json={"raw_signal": "Signal Alpha"})
        await client.post("/api/v1/incidents", json={"raw_signal": "Signal Beta"})

        response = await client.get("/api/v1/incidents?page=1&size=10")
        assert response.status_code == 200
        data = response.json()
        assert data["total"] == 2
        assert len(data["items"]) == 2
        assert data["page"] == 1
        assert data["size"] == 10
