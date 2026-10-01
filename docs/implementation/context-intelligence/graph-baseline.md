# OpsPilot Operational Graph Baseline

## 1. Graph Entity & Relationship Topology

OpsPilot represents operational knowledge as a relational graph connecting physical assets, locations, personnel, procedures, and historical events:

```text
 (Location: Science Hall) ◄─── PART_OF ─── (Location: Room 204)
                                                 ▲
                                                 │ LOCATED_IN
                                                 │
 (SOP: sop-hvac-leak-01) ◄── REQUIRES ─── (Asset: AC Unit Room 204)
                                                 │
                                                 ▼ AFFECTED_BY
                                         (Incident: OP-101)
                                                 │
                                                 ▼ PRODUCED
                                         (Outcome: RESOLVED)
```

---

## 2. Core Operational Entity Types

1. **Location**: Physical space (`Science Hall`, `Room 204`, `Substation A`).
2. **Asset**: Physical equipment (`AC Unit Room 204`, `Main Transformer`).
3. **Incident**: Signal event (`Water leak reported`).
4. **Task**: Work unit (`Inspect HVAC drain line`).
5. **Person / User**: Operator or technician (`Dr. Aris Thorne`, `Dave Miller`).
6. **Team**: Functional group (`HVAC`, `Electrical`, `Plumbing`).
7. **SOP / Policy**: Operational procedure (`sop-hvac-leak-01`, `pol-maint-01`).
8. **Outcome**: Verified resolution record.
