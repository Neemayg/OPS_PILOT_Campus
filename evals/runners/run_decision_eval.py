import json
import sys
from pathlib import Path

# Add services/api to pythonpath
sys.path.insert(0, str(Path(__file__).parent.parent.parent / "services" / "api"))

from app.ai.laya_client import _deterministic_laya_fallback


def run_decision_evaluation():
    eval_file = Path(__file__).parent.parent / "datasets" / "operational_decision_eval.json"
    with open(eval_file, "r", encoding="utf-8") as f:
        cases = json.load(f)

    total = len(cases)
    routing_correct = 0
    priority_correct = 0
    approval_correct = 0
    escalation_correct = 0

    print(f"=== Running Laya Decision Engine Evaluation Suite ({total} cases) ===")

    for case in cases:
        inp = {
            "category_candidate": case["category_candidate"],
            "issue_candidate": case["issue_candidate"],
            "raw_signal": case["raw_signal"],
            "urgency_cues": case.get("urgency_cues", [])
        }

        res = _deterministic_laya_fallback(case["eval_id"], inp)

        r_ok = res.recommended_routing == case["expected_routing"]
        p_ok = res.recommended_priority == case["expected_priority"]
        a_ok = res.requires_approval == case["expected_requires_approval"]
        e_ok = res.escalation_level == case["expected_escalation"]

        if r_ok: routing_correct += 1
        if p_ok: priority_correct += 1
        if a_ok: approval_correct += 1
        if e_ok: escalation_correct += 1

        status_icon = "✓" if (r_ok and p_ok and a_ok and e_ok) else "✗"
        print(f"[{status_icon}] {case['eval_id']} ({case['description']})")
        print(f"    Routing: {res.recommended_routing} (Expected: {case['expected_routing']})")
        print(f"    Priority: {res.recommended_priority} (Expected: {case['expected_priority']})")
        print(f"    Approval: {res.requires_approval} (Expected: {case['expected_requires_approval']})")
        print(f"    Escalation: {res.escalation_level} (Expected: {case['expected_escalation']})\n")

    print(f"==================================================")
    print(f"Routing Accuracy  : {routing_correct}/{total} ({routing_correct/total*100:.1f}%)")
    print(f"Priority Accuracy : {priority_correct}/{total} ({priority_correct/total*100:.1f}%)")
    print(f"Approval Accuracy : {approval_correct}/{total} ({approval_correct/total*100:.1f}%)")
    print(f"Escalation Accuracy: {escalation_correct}/{total} ({escalation_correct/total*100:.1f}%)")
    print(f"==================================================")

    return (routing_correct == total and priority_correct == total)


if __name__ == "__main__":
    success = run_decision_evaluation()
    sys.exit(0 if success else 1)
