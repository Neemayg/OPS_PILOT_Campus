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


async def _decide(client, payload):
    response = await client.post("/api/v1/decision", json=payload)
    assert response.status_code == 200
    return response.json()


@pytest.mark.asyncio
async def test_laya_routing_uses_whole_words_and_category():
    async with AsyncClient(transport=ASGITransport(app=app), base_url="http://test") as client:
        # "back" must not be read as "ac": this is an electrical safety issue.
        d = await _decide(client, {"incident_id": "OP-1", "raw_signal": "Sparks from the socket near the back door"})
        assert d["recommended_routing"] == "Electrical"
        assert d["recommended_priority"] == "CRITICAL"

        # Gemini category in structured_input is authoritative.
        d = await _decide(client, {"incident_id": "OP-2", "structured_input": {
            "raw_signal": "Room 204 ka AC leak kar raha hai", "category_candidate": "HVAC",
            "issue_candidate": "AC Water Leakage", "urgency_cues": []}})
        assert d["recommended_routing"] == "HVAC"
        assert d["recommended_priority"] == "HIGH"

        d = await _decide(client, {"incident_id": "OP-3", "raw_signal": "Projector in lecture hall 3 shows no display"})
        assert d["recommended_routing"] == "AV_IT"
