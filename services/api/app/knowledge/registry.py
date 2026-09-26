import json
import logging
import hashlib
from pathlib import Path
from typing import Dict, List, Optional, Any, Tuple
from pydantic import BaseModel

logger = logging.getLogger(__name__)


class KnowledgeItem(BaseModel):
    id: str
    type: str
    title: str
    description: Optional[str] = None
    metadata: Dict[str, Any]
    provenance: Dict[str, Any]
    relationships: List[Dict[str, Any]]
    source_path: str


class KnowledgeRegistry:
    """
    Registry for loading, indexing, and querying Open Knowledge Format (OKF v1) items.
    Maintains provenance and relationship indices without external graph database dependencies.
    """

    def __init__(self, knowledge_dir: Optional[Path] = None):
        if knowledge_dir is None:
            # Default to monorepo root knowledge/okf directory
            knowledge_dir = Path(__file__).parent.parent.parent.parent.parent / "knowledge" / "okf"

        self.knowledge_dir = knowledge_dir
        self.items: Dict[str, KnowledgeItem] = {}
        self.alias_index: Dict[str, str] = {}  # lowercase alias -> item_id
        self.type_index: Dict[str, List[str]] = {}  # type -> list of item_ids
        self.knowledge_version: str = "okf-v1.0"
        self._load_knowledge_base()

    def _load_knowledge_base(self):
        """Scans knowledge_dir and indexes all valid OKF JSON documents."""
        if not self.knowledge_dir.exists():
            logger.warning(f"Knowledge directory {self.knowledge_dir} does not exist.")
            return

        json_files = list(self.knowledge_dir.glob("**/*.json"))
        hasher = hashlib.md5()

        for filepath in json_files:
            if filepath.name == "schema.json":
                continue
            try:
                with open(filepath, "r", encoding="utf-8") as f:
                    content = f.read()
                    data = json.loads(content)
                    hasher.update(content.encode("utf-8"))

                item = KnowledgeItem(
                    id=data["id"],
                    type=data["type"],
                    title=data["title"],
                    description=data.get("description"),
                    metadata=data.get("metadata", {}),
                    provenance=data.get("provenance", {}),
                    relationships=data.get("relationships", []),
                    source_path=str(filepath.relative_to(self.knowledge_dir.parent.parent))
                )

                self.items[item.id] = item

                # Index by type
                if item.type not in self.type_index:
                    self.type_index[item.type] = []
                self.type_index[item.type].append(item.id)

                # Index by title & aliases
                self.alias_index[item.title.lower()] = item.id
                self.alias_index[item.id.lower()] = item.id
                
                aliases = item.metadata.get("aliases", [])
                for alias in aliases:
                    self.alias_index[alias.lower()] = item.id

            except Exception as e:
                logger.error(f"Failed to load OKF document {filepath}: {e}")

        self.knowledge_version = f"okf-v1-{hasher.hexdigest()[:8]}"
        logger.info(f"KnowledgeRegistry loaded {len(self.items)} items (Version: {self.knowledge_version})")

    def get_item(self, item_id: str) -> Optional[KnowledgeItem]:
        return self.items.get(item_id)

    def find_by_alias(self, phrase: str) -> List[KnowledgeItem]:
        """Find knowledge items matching a name or alias."""
        phrase_clean = phrase.strip().lower()
        
        # Exact alias match
        if phrase_clean in self.alias_index:
            item_id = self.alias_index[phrase_clean]
            return [self.items[item_id]]

        # Substring / fuzzy alias match
        matches = []
        for alias, item_id in self.alias_index.items():
            if phrase_clean in alias or alias in phrase_clean:
                matches.append(self.items[item_id])

        # Remove duplicates while preserving order
        seen = set()
        unique_matches = []
        for m in matches:
            if m.id not in seen:
                seen.add(m.id)
                unique_matches.append(m)
        return unique_matches

    def get_relationships_from(self, item_id: str) -> List[Dict[str, Any]]:
        item = self.get_item(item_id)
        return item.relationships if item else []

    def get_relationships_to(self, target_id: str) -> List[Tuple[KnowledgeItem, str]]:
        results = []
        for item in self.items.values():
            for rel in item.relationships:
                if rel.get("target_id") == target_id:
                    results.append((item, rel.get("rel")))
        return results
