import pytest
from httpx import AsyncClient, ASGITransport
from app.main import app


@pytest.mark.asyncio
async def test_laya_health():
    async with AsyncClient(transport=ASGITransport(app=app), base_url="http://test") as client:
        response = await client.get("/health")
        assert response.status_code == 200
        data = response.json()
        assert data["status"] == "healthy"
        assert "service" in data


@pytest.mark.asyncio
async def test_laya_decision_boundary():
    async with AsyncClient(transport=ASGITransport(app=app), base_url="http://test") as client:
        payload = {
            "incident_id": "OP-1001",
            "structured_state": {"location": "Room 204", "asset": "AC Unit"}
        }
        response = await client.post("/api/v1/decision", json=payload)
        assert response.status_code == 200
        data = response.json()
        assert "decision_id" in data
        assert "recommended_priority" in data
        assert "recommended_routing" in data
