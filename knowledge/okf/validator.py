import json
import sys
from pathlib import Path
from pydantic import BaseModel, Field
from typing import List, Dict, Any, Optional


class OKFProvenance(BaseModel):
    source: str
    last_updated: str
    author: Optional[str] = None


class OKFRelationship(BaseModel):
    rel: str
    target_id: str


class OKFItem(BaseModel):
    id: str
    type: str
    title: str
    description: Optional[str] = None
    metadata: Dict[str, Any]
    provenance: OKFProvenance
    relationships: List[OKFRelationship]


def validate_okf_file(filepath: Path) -> bool:
    """Validate a JSON file against OKF schema using Pydantic."""
    try:
        with open(filepath, "r", encoding="utf-8") as f:
            data = json.load(f)
        item = OKFItem(**data)
        print(f"✓ {filepath.name} is valid OKF ({item.type}: {item.id})")
        return True
    except Exception as e:
        print(f"✗ Validation failed for {filepath.name}: {e}")
        return False


if __name__ == "__main__":
    if len(sys.argv) > 1:
        target = Path(sys.argv[1])
    else:
        target = Path(__file__).parent / "examples" / "sample-asset.json"

    if validate_okf_file(target):
        sys.exit(0)
    else:
        sys.exit(1)
