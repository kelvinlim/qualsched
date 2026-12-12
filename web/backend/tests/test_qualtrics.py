"""QualtricsClient pagination and write helpers — no live Qualtrics."""

from app.qualtrics import QualtricsClient
from app import qualtrics as qmod


def test_get_elements_follows_next_page(monkeypatch):
    client = QualtricsClient("yul1", "tok")
    calls: list[str] = []

    def fake_get(path: str):
        calls.append(path)
        return {
            "result": {
                "elements": [{"contactId": "CID_1"}],
                "nextPage": "https://yul1.qualtrics.com/API/v3/page2",
            }
        }

    def fake_abs(url: str):
        calls.append(url)
        return {"result": {"elements": [{"contactId": "CID_2"}]}}

    monkeypatch.setattr(client, "get", fake_get)
    monkeypatch.setattr(client, "get_absolute", fake_abs)

    out = client.get_elements("directories/POOL/mailinglists/CG/contacts?includeEmbedded=true")
    assert [e["contactId"] for e in out] == ["CID_1", "CID_2"]
    assert calls[0].endswith("includeEmbedded=true")
    assert calls[1] == "https://yul1.qualtrics.com/API/v3/page2"


def test_get_elements_stops_on_empty_next_page(monkeypatch):
    client = QualtricsClient("yul1", "tok")

    def fake_get(_path: str):
        return {"result": {"elements": [{"contactId": "only"}], "nextPage": ""}}

    monkeypatch.setattr(client, "get", fake_get)
    assert [e["contactId"] for e in client.get_elements("directories/x/mailinglists/y/contacts")] == [
        "only"
    ]


def test_url_and_write_methods_exist():
    client = QualtricsClient("yul1", "tok")
    assert client.url("directories/x") == "https://yul1.qualtrics.com/API/v3/directories/x"
    assert hasattr(client, "post")
    assert hasattr(client, "put")
    assert hasattr(client, "delete")
    client.close()


def _mock_client(monkeypatch, status: int, text: str) -> QualtricsClient:
    import httpx

    from app import qualtrics as qmod

    client = qmod.QualtricsClient("yul1", "tok")

    def handler(_request):
        req = httpx.Request("GET", "https://yul1.qualtrics.com/API/v3/x")
        return httpx.Response(status, text=text, request=req)

    client._client = httpx.Client(transport=httpx.MockTransport(handler))
    return client


def test_non_json_error_body_is_never_echoed(monkeypatch):
    # An error response can carry participant data; the raw text must not reach
    # the browser through the error detail.
    client = _mock_client(monkeypatch, 500, "<html>oops participant@example.com</html>")
    try:
        client.get("x")
        raise AssertionError("expected QualtricsError")
    except qmod.QualtricsError as exc:
        assert exc.status == 502
        assert "non-JSON" in exc.message
        assert "participant@example.com" not in exc.message


def test_meta_less_json_error_does_not_fall_back_to_raw_text(monkeypatch):
    client = _mock_client(
        monkeypatch, 500, '{"unexpected": true, "email": "leak@example.com"}'
    )
    try:
        client.get("x")
        raise AssertionError("expected QualtricsError")
    except qmod.QualtricsError as exc:
        assert exc.status == 500
        assert "leak@example.com" not in exc.message
        assert "HTTP 500" in exc.message


def test_qualtrics_error_sentence_is_kept(monkeypatch):
    client = _mock_client(
        monkeypatch,
        400,
        '{"meta":{"httpStatus":"400 - Bad Request",'
        '"error":{"errorCode":"EE_1","errorMessage":"The survey does not exist"}}}',
    )
    try:
        client.get("x")
        raise AssertionError("expected QualtricsError")
    except qmod.QualtricsError as exc:
        assert exc.status == 400
        assert exc.message == "The survey does not exist"
        assert exc.code == "EE_1"
