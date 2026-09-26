from app.ai.pool import GeminiCapacityPool


def test_gemini_capacity_pool_round_robin():
    keys = ["key-01", "key-02", "key-03"]
    pool = GeminiCapacityPool(api_keys=keys)
    status = pool.get_pool_status()
    assert status["total_credentials"] == 3
    assert status["active_credentials"] == 3

    # Test round robin sequence
    c1 = pool.get_next_credential()
    c2 = pool.get_next_credential()
    c3 = pool.get_next_credential()
    c4 = pool.get_next_credential()

    assert c1.project_id == "project-01"
    assert c2.project_id == "project-02"
    assert c3.project_id == "project-03"
    assert c4.project_id == "project-01"


def test_gemini_capacity_pool_error_handling():
    pool = GeminiCapacityPool(api_keys=["key-01"])
    for _ in range(11):
        pool.record_error("project-01", "Rate limit exceeded")

    status = pool.get_pool_status()
    assert status["projects"][0]["active"] is False
    assert pool.get_next_credential() is None
