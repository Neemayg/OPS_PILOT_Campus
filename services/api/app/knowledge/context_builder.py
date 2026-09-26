import logging
from typing import List, Dict, Any, Optional
from pydantic import BaseModel, Field

from app.models.incident import IncidentModel
from app.schemas.understanding import IncidentUnderstanding
from app.knowledge.registry import KnowledgeRegistry, KnowledgeItem
from app.knowledge.resolver import EntityResolver, EntityResolutionResult

logger = logging.getLogger(__name__)


class FactProvenance(BaseModel):
    source_id: str
    source_path: str
    source_version: str
    excerpt: str


class OperationalContextBundle(BaseModel):
    incident_id: str
    context_version: str = "v1.0"
    knowledge_version: str
    resolved_entities: List[EntityResolutionResult]
    relationships: List[Dict[str, str]]
    relevant_facts: List[Dict[str, Any]]
    procedures: List[Dict[str, Any]]
    policies: List[Dict[str, Any]]
    people: List[Dict[str, Any]]
    assets: List[Dict[str, Any]]
    history: List[Dict[str, Any]]
    evidence: List[FactProvenance]
    uncertainties: List[str]


class ContextBuilder:
    """
    Operational Context Builder.
    Reconstructs organizational operational context by combining incident signal,
    Gemini understanding, deterministic entity resolution, relationship graph traversal,
    provenance, and temporal metadata.
    """

    def __init__(self, registry: KnowledgeRegistry):
        self.registry = registry
        self.resolver = EntityResolver(registry)

    def build_context(
        self, incident: IncidentModel, understanding: IncidentUnderstanding
    ) -> OperationalContextBundle:
        """Assembles operational context bundle around an incident."""
        uncertainties = list(understanding.missing_information)
        resolved_entities: List[EntityResolutionResult] = []

        # 1. Resolve Location Candidate
        loc_res = self.resolver.resolve_location(understanding.location_candidate.raw)
        resolved_entities.append(loc_res)
        if loc_res.resolution_status != "resolved":
            uncertainties.append(f"Unresolved location candidate: '{understanding.location_candidate.raw}' ({loc_res.resolution_status})")

        # 2. Resolve Asset Candidate (constrained by resolved location if available)
        asset_res = self.resolver.resolve_asset(
            understanding.asset_candidate.raw,
            resolved_location_id=loc_res.resolved_entity_id
        )
        resolved_entities.append(asset_res)
        if asset_res.resolution_status != "resolved":
            uncertainties.append(f"Unresolved asset candidate: '{understanding.asset_candidate.raw}' ({asset_res.resolution_status})")

        # Gather graph connected knowledge items
        processed_ids = set()
        graph_relationships: List[Dict[str, str]] = []
        evidence_list: List[FactProvenance] = []
        
        assets_list = []
        procedures_list = []
        policies_list = []
        people_list = []
        history_list = []
        relevant_facts = [
            {"fact": f"User reported signal: '{incident.raw_signal}'", "type": "user_signal"},
            {"fact": f"Gemini category candidate: '{understanding.category_candidate}'", "type": "ai_candidate"},
            {"fact": f"Gemini issue candidate: '{understanding.issue_candidate}'", "type": "ai_candidate"}
        ]

        def _traverse_and_collect(item_id: str):
            if item_id in processed_ids:
                return
            processed_ids.add(item_id)

            item = self.registry.get_item(item_id)
            if not item:
                return

            # Add Evidence Provenance
            evidence_list.append(
                FactProvenance(
                    source_id=item.id,
                    source_path=item.source_path,
                    source_version=item.provenance.get("last_updated", "v1.0"),
                    excerpt=f"{item.title}: {item.description or ''}"
                )
            )

            # Categorize knowledge item
            if item.type == "asset":
                assets_list.append({
                    "id": item.id,
                    "title": item.title,
                    "brand": item.metadata.get("brand"),
                    "model": item.metadata.get("model"),
                    "status": item.metadata.get("status")
                })
            elif item.type == "procedure":
                if "historical_incident_id" in item.metadata:
                    history_list.append({
                        "id": item.id,
                        "title": item.title,
                        "summary": item.metadata.get("resolution_summary"),
                        "resolved_at": item.metadata.get("resolved_at")
                    })
                else:
                    procedures_list.append({
                        "id": item.id,
                        "title": item.title,
                        "sop_code": item.metadata.get("sop_code"),
                        "steps": item.metadata.get("steps", [])
                    })
            elif item.type == "policy":
                policies_list.append({
                    "id": item.id,
                    "title": item.title,
                    "policy_code": item.metadata.get("policy_code"),
                    "rules": item.metadata.get("rules", []),
                    "effective_from": item.metadata.get("effective_from"),
                    "effective_until": item.metadata.get("effective_until")
                })
            elif item.type == "person":
                people_list.append({
                    "id": item.id,
                    "title": item.title,
                    "role": item.metadata.get("role"),
                    "specialization": item.metadata.get("specialization")
                })

            # Traverse outgoing relationships
            for rel in item.relationships:
                target_id = rel.get("target_id")
                rel_type = rel.get("rel")
                if target_id and rel_type:
                    graph_relationships.append({
                        "subject": item.id,
                        "rel": rel_type,
                        "object": target_id
                    })
                    _traverse_and_collect(target_id)

            # Traverse incoming relationships (e.g. procedures/history referencing this asset)
            incoming = self.registry.get_relationships_to(item.id)
            for source_item, rel_type in incoming:
                graph_relationships.append({
                    "subject": source_item.id,
                    "rel": rel_type,
                    "object": item.id
                })
                _traverse_and_collect(source_item.id)

        # Start graph traversal from resolved location and asset
        if loc_res.resolved_entity_id:
            _traverse_and_collect(loc_res.resolved_entity_id)

        if asset_res.resolved_entity_id:
            _traverse_and_collect(asset_res.resolved_entity_id)

        # Match procedures by category candidate (e.g. AC Leakage SOP for HVAC)
        if understanding.category_candidate:
            for item in self.registry.items.values():
                if item.type == "procedure" and item.metadata.get("category") == understanding.category_candidate:
                    _traverse_and_collect(item.id)

        return OperationalContextBundle(
            incident_id=incident.id,
            context_version="v1.0",
            knowledge_version=self.registry.knowledge_version,
            resolved_entities=resolved_entities,
            relationships=graph_relationships,
            relevant_facts=relevant_facts,
            procedures=procedures_list,
            policies=policies_list,
            people=people_list,
            assets=assets_list,
            history=history_list,
            evidence=evidence_list,
            uncertainties=uncertainties
        )
