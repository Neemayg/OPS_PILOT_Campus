import logging
from typing import List, Optional, Dict, Any
from pydantic import BaseModel, Field
from app.knowledge.registry import KnowledgeRegistry, KnowledgeItem

logger = logging.getLogger(__name__)


class EntityResolutionResult(BaseModel):
    candidate_raw: str
    entity_type: str
    resolved_entity_id: Optional[str] = None
    resolution_status: str = Field(..., description="'resolved', 'ambiguous', 'unresolved'")
    confidence: float = 0.0
    evidence: List[str] = Field(default_factory=list)
    ambiguous_candidates: List[str] = Field(default_factory=list)


class EntityResolver:
    """
    Deterministic Entity Resolver.
    Maps Gemini candidate phrases to confirmed OKF Knowledge Base entities.
    Employs exact ID matching -> alias matching -> location context constraints.
    Does NOT force resolution if ambiguity remains.
    """

    def __init__(self, registry: KnowledgeRegistry):
        self.registry = registry

    def resolve_location(self, raw_phrase: str) -> EntityResolutionResult:
        """Resolve location phrase candidate."""
        if not raw_phrase or raw_phrase == "Unspecified Location":
            return EntityResolutionResult(
                candidate_raw=raw_phrase,
                entity_type="location",
                resolution_status="unresolved",
                confidence=0.0,
                evidence=["no_location_phrase_provided"]
            )

        matches = self.registry.find_by_alias(raw_phrase)
        loc_matches = [m for m in matches if m.type == "location"]

        if len(loc_matches) == 1:
            item = loc_matches[0]
            return EntityResolutionResult(
                candidate_raw=raw_phrase,
                entity_type="location",
                resolved_entity_id=item.id,
                resolution_status="resolved",
                confidence=1.0,
                evidence=[f"exact_alias_match:{item.title}"]
            )
        elif len(loc_matches) > 1:
            return EntityResolutionResult(
                candidate_raw=raw_phrase,
                entity_type="location",
                resolution_status="ambiguous",
                confidence=0.5,
                evidence=["multiple_matching_location_candidates"],
                ambiguous_candidates=[m.id for m in loc_matches]
            )
        else:
            return EntityResolutionResult(
                candidate_raw=raw_phrase,
                entity_type="location",
                resolution_status="unresolved",
                confidence=0.0,
                evidence=["no_matching_okf_location"]
            )

    def resolve_asset(
        self, raw_phrase: str, resolved_location_id: Optional[str] = None
    ) -> EntityResolutionResult:
        """Resolve asset phrase candidate, optionally constrained by resolved location."""
        if not raw_phrase or raw_phrase == "Unspecified Asset":
            return EntityResolutionResult(
                candidate_raw=raw_phrase,
                entity_type="asset",
                resolution_status="unresolved",
                confidence=0.0,
                evidence=["no_asset_phrase_provided"]
            )

        matches = self.registry.find_by_alias(raw_phrase)
        asset_matches = [m for m in matches if m.type == "asset"]

        # If location is resolved, filter asset candidates located in that location
        if resolved_location_id and asset_matches:
            constrained_assets = []
            for asset in asset_matches:
                for rel in asset.relationships:
                    if rel.get("rel") == "LOCATED_IN" and rel.get("target_id") == resolved_location_id:
                        constrained_assets.append(asset)
            if len(constrained_assets) == 1:
                item = constrained_assets[0]
                return EntityResolutionResult(
                    candidate_raw=raw_phrase,
                    entity_type="asset",
                    resolved_entity_id=item.id,
                    resolution_status="resolved",
                    confidence=0.98,
                    evidence=[f"location_constrained_alias_match:{item.id}->{resolved_location_id}"]
                )

        if len(asset_matches) == 1:
            item = asset_matches[0]
            return EntityResolutionResult(
                candidate_raw=raw_phrase,
                entity_type="asset",
                resolved_entity_id=item.id,
                resolution_status="resolved",
                confidence=0.9,
                evidence=[f"exact_alias_match:{item.title}"]
            )
        elif len(asset_matches) > 1:
            return EntityResolutionResult(
                candidate_raw=raw_phrase,
                entity_type="asset",
                resolution_status="ambiguous",
                confidence=0.5,
                evidence=["multiple_matching_asset_candidates_without_location_constraint"],
                ambiguous_candidates=[m.id for m in asset_matches]
            )
        else:
            return EntityResolutionResult(
                candidate_raw=raw_phrase,
                entity_type="asset",
                resolution_status="unresolved",
                confidence=0.0,
                evidence=["no_matching_okf_asset"]
            )
