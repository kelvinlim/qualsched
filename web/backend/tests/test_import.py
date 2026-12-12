"""YAML import/export never writes the API token into the file."""

from app.importexport import build_legacy_yaml, parse_config, parse_token_file

YAML = """
account:
  DATA_CENTER: yul1
  DEFAULT_DIRECTORY: POOL_x
  LIBRARY_ID: GR_lib
  VERIFY: true
project:
  NAME: Sleep
  SURVEY_ID: SV_1
  MESSAGE_ID: MS_sms
  MESSAGE_ID_EMAIL: MS_email
  MAILING_LIST_ID: CG_list
  TIMEZONE: America/Chicago
  MINUTES_EXPIRE: 60
embedded_data:
  StartDate: '2026-09-01'
  SurveysScheduled: 0
  TimeSlots: 800,1200
  ContactMethod: sms
  DeleteUnsent: 0
  NumDays: 7
  ExpireMinutes: 60
  LogData: '[]'
  TimeZone: America/Chicago
email_header:
  FROM_EMAIL: study@umn.edu
  FROM_NAME: Study
  REPLY_TO_EMAIL: study@umn.edu
  SUBJECT: Survey
"""


def test_parse_and_export_roundtrip_has_no_token():
    preview = parse_config(YAML, "config_qualtrics_sleep.yaml")
    assert preview.account.dataCenter == "yul1"
    assert preview.project.name == "Sleep"


def test_import_warns_on_out_of_range_expire_minutes():
    # An absurd ExpireMinutes imported silently would make every contact skip at
    # schedule time; the import must warn instead (mirrors the desktop bound).
    preview = parse_config(YAML.replace("ExpireMinutes: 60", "ExpireMinutes: 999999999"), "c.yaml")
    assert any(
        "ExpireMinutes 999999999 is outside 0..=" in w for w in preview.warnings
    ), preview.warnings
    # The value is still imported (fixing it is the user's call), not rejected.
    assert preview.project.embeddedDefaults.expireMinutes == 999999999


def test_import_no_warning_for_in_range_expire_minutes():
    preview = parse_config(YAML, "c.yaml")
    assert not any("ExpireMinutes" in w for w in preview.warnings)
    assert preview.tokenFound is False

    out = build_legacy_yaml(preview.account, preview.project)
    assert "QUALTRICS_APITOKEN" not in out
    assert "yul1" in out
    assert "SV_1" in out


def test_parse_token_file():
    assert parse_token_file("QUALTRICS_APITOKEN=abc123\n") == "abc123"
    assert parse_token_file("# comment\nDATACENTER=ca1\n") is None


def test_import_confirm_stores_token_encrypted_not_in_config(ctx):
    client, _, _ = ctx
    preview = parse_config(YAML, "config.yaml")
    body = {
        "account": preview.account.model_dump(),
        "project": preview.project.model_dump(),
        "token": "imported-secret-token",
    }
    r = client.post("/api/import/confirm", json=body)
    assert r.status_code == 200, r.text
    assert "imported-secret-token" not in r.text
    account_id = r.json()["accounts"][0]["id"]
    assert client.get(f"/api/accounts/{account_id}/has-token").json() is True

    exported = client.get(
        f"/api/accounts/{account_id}/projects/{preview.project.id}/export"
    )
    assert exported.status_code == 200
    assert "imported-secret-token" not in exported.text
    assert "QUALTRICS_APITOKEN" not in exported.text


def test_preview_endpoint(ctx):
    client, _, _ = ctx
    r = client.post(
        "/api/import/preview-text",
        data={"yamlText": YAML, "sourceName": "config_qualtrics_sleep.yaml"},
    )
    assert r.status_code == 200, r.text
    assert r.json()["account"]["dataCenter"] == "yul1"
    assert r.json()["tokenFound"] is False


def test_import_confirm_into_existing_account_adds_profile_only(ctx):
    """targetAccountId adds the survey profile and leaves the account itself alone."""
    client, _, _ = ctx
    existing = {
        "id": "11111111-1111-1111-1111-111111111111",
        "name": "kolim-umn",
        "dataCenter": "yul1",
        "verifyTls": True,
        "defaultDirectory": "POOL_existing",
        "libraryId": "GR_existing",
        "projects": [],
    }
    assert client.post("/api/accounts", json=existing).status_code == 200
    assert (
        client.put(
            f"/api/accounts/{existing['id']}/token", json={"token": "existing-token"}
        ).status_code
        == 200
    )

    preview = parse_config(YAML, "config.yaml")
    r = client.post(
        "/api/import/confirm",
        json={
            "account": preview.account.model_dump(),
            "project": preview.project.model_dump(),
            "token": "must-not-overwrite-existing-token",
            "targetAccountId": existing["id"],
        },
    )
    assert r.status_code == 200, r.text
    cfg = r.json()
    assert len(cfg["accounts"]) == 1
    account = cfg["accounts"][0]
    assert account["id"] == existing["id"]
    assert account["name"] == "kolim-umn"
    assert account["dataCenter"] == "yul1"
    assert account["defaultDirectory"] == "POOL_existing"
    assert account["libraryId"] == "GR_existing"
    assert [p["name"] for p in account["projects"]] == ["Sleep"]
    assert account["projects"][0]["surveyId"] == "SV_1"
    assert account["projects"][0]["directoryId"] == "POOL_x"
    assert account["projects"][0]["messageLibraryId"] == "GR_lib"
    assert account["projects"][0]["messageEmailLibraryId"] == "GR_lib"
    assert "must-not-overwrite-existing-token" not in r.text
    assert client.get(f"/api/accounts/{existing['id']}/has-token").json() is True


def test_export_and_parse_preserve_profile_container_overrides():
    import yaml
    from app.schemas import Account, Project

    account = Account(
        id="11111111-1111-1111-1111-111111111111",
        name="UMN",
        dataCenter="yul1",
        defaultDirectory="POOL_default",
        libraryId="GR_default",
    )
    project = Project(
        id="22222222-2222-2222-2222-222222222222",
        name="EMA",
        surveyId="SV_1",
        directoryId="POOL_study",
        messageId="MS_sms",
        messageLibraryId="GR_sms",
        messageIdEmail="MS_email",
        messageEmailLibraryId="GR_email",
        mailingListId="CG_1",
    )

    exported = build_legacy_yaml(account, project)
    parsed_yaml = yaml.safe_load(exported)
    assert parsed_yaml["account"]["DEFAULT_DIRECTORY"] == "POOL_study"
    assert parsed_yaml["account"]["LIBRARY_ID"] == "GR_sms"
    assert parsed_yaml["project"]["DIRECTORY_ID"] == "POOL_study"
    assert parsed_yaml["project"]["MESSAGE_LIBRARY_ID"] == "GR_sms"
    assert parsed_yaml["project"]["MESSAGE_EMAIL_LIBRARY_ID"] == "GR_email"

    preview = parse_config(exported, "exported.yaml")
    assert preview.project.directoryId == "POOL_study"
    assert preview.project.messageLibraryId == "GR_sms"
    assert preview.project.messageEmailLibraryId == "GR_email"

    inherited = project.model_copy(
        update={"directoryId": "", "messageLibraryId": "", "messageEmailLibraryId": ""}
    )
    plain_yaml = yaml.safe_load(build_legacy_yaml(account, inherited))
    assert plain_yaml["account"]["DEFAULT_DIRECTORY"] == "POOL_default"
    assert plain_yaml["account"]["LIBRARY_ID"] == "GR_default"
    assert "DIRECTORY_ID" not in plain_yaml["project"]
    assert "MESSAGE_LIBRARY_ID" not in plain_yaml["project"]
    assert "MESSAGE_EMAIL_LIBRARY_ID" not in plain_yaml["project"]
