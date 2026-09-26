import pytest
from httpx import AsyncClient, ASGITransport
from sqlalchemy.future import select
from app.main import app
from app.models.audit import AuditEventModel
from app.knowledge.registry import KnowledgeRegistry
from app.knowledge.resolver import EntityResolver
from tests.conftest import TestingSessionLocal


def test_knowledge_registry_and_resolver():
    """Verify registry loading and deterministic entity resolution."""
    registry = KnowledgeRegistry()
    assert len(registry.items) >= 10

    resolver = EntityResolver(registry)

    # 1. Location Resolution
    loc_res = resolver.resolve_location("Room 204")
    assert loc_res.resolution_status == "resolved"
    assert loc_res.resolved_entity_id == "okf:location:room-204"

    # 2. Location-Constrained Asset Resolution
    asset_res = resolver.resolve_asset("AC", resolved_location_id="okf:location:room-204")
    assert asset_res.resolution_status == "resolved"
    assert asset_res.resolved_entity_id == "okf:asset:ac-204"

    # 3. Unresolved Location
    unres_loc = resolver.resolve_location("Room 9999")
    assert unres_loc.resolution_status == "unresolved"


@pytest.mark.asyncio
async def test_assemble_context_endpoint_success():
    """Verify assembling operational context bundle around an incident."""
    payload = {
        "raw_signal": "Room 204 ka AC leak kar raha hai",
        "reporter_id": "user-301"
    }

    async with AsyncClient(transport=ASGITransport(app=app), base_url="http://test") as client:
        # 1. Create Incident
        create_res = await client.post("/api/v1/incidents", json=payload)
        assert create_res.status_code == 201
        incident_id = create_res.json()["id"]

        # 2. Assemble Context (automatically triggers Gemini understanding prerequisite)
        ctx_res = await client.post(f"/api/v1/incidents/{incident_id}/context")
        assert ctx_res.status_code == 200
        ctx_data = ctx_res.json()

        assert ctx_data["incident_id"] == incident_id
        assert "context" in ctx_data

        bundle = ctx_data["context"]
        assert len(bundle["resolved_entities"]) >= 2
        assert any(r["resolved_entity_id"] == "okf:location:room-204" for r in bundle["resolved_entities"])
        assert any(r["resolved_entity_id"] == "okf:asset:ac-204" for r in bundle["resolved_entities"])

        # Verify Procedures & Policies Attached
        assert len(bundle["procedures"]) >= 1
        assert any("SOP-HVAC-04" in p.get("sop_code", "") for p in bundle["procedures"])
        assert len(bundle["policies"]) >= 1
        assert any("POL-OPS-02" in p.get("policy_code", "") for p in bundle["policies"])

        # Verify Provenance Evidence Attached
        assert len(bundle["evidence"]) >= 2
        assert any("room-204.json" in e["source_path"] for e in bundle["evidence"])

        # 3. Retrieve Stored Context
        get_ctx_res = await client.get(f"/api/v1/incidents/{incident_id}/context")
        assert get_ctx_res.status_code == 200
        assert get_ctx_res.json()["id"] == ctx_data["id"]

        # 4. Verify Audit Event
        async with TestingSessionLocal() as session:
            stmt = select(AuditEventModel).where(
                AuditEventModel.resource_id == incident_id,
                AuditEventModel.event_type == "CONTEXT_ASSEMBLED"
            )
            res = await session.execute(stmt)
            audit_event = res.scalars().first()
            assert audit_event is not None
            assert audit_event.actor_id == "system:context_engine"
            assert audit_event.details["action"] == "ASSEMBLE_CONTEXT"
