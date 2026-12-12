use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};
use uuid::Uuid;

use crate::config::{Account, AppConfig, Project};
use crate::error::{AppError, AppResult};
use crate::import;
use crate::keychain;
use crate::state::AppState;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreview {
    pub account: Account,
    pub project: Project,
    pub warnings: Vec<String>,
    /// Whether a token was found alongside the config, so the UI knows to prompt.
    pub token_found: bool,
}

#[tauri::command]
pub async fn preview_legacy_import(
    yaml_text: String,
    token_text: Option<String>,
    source_name: Option<String>,
) -> AppResult<ImportPreview> {
    let source = source_name
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("config.yaml");
    let mut imported = import::parse_config(&yaml_text, source)?;

    let mut token_found = false;
    if let Some(text) = token_text.as_deref().filter(|p| !p.trim().is_empty()) {
        match import::parse_token_file(text) {
            Some(_) => token_found = true,
            None => imported.warnings.push(
                "The token file has no QUALTRICS_APITOKEN line; enter the token by hand.".into(),
            ),
        }
    }

    Ok(ImportPreview {
        account: imported.account,
        project: imported.project,
        warnings: imported.warnings,
        token_found,
    })
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmImport {
    pub account: Account,
    pub project: Project,
    /// Token typed by the user, if any.
    pub token: Option<String>,
    /// Token file to read the token from instead.
    pub token_path: Option<String>,
    /// When set, the profile joins this existing account instead of creating one. The
    /// file's account block is discarded, and the account's stored token is neither read
    /// nor written — importing a profile must not be able to break a working connection.
    #[serde(default)]
    pub target_account_id: Option<Uuid>,
}

/// Adds an imported profile to an account that already exists, leaving everything else
/// about that account alone.
///
/// Preserves the imported file's directory/library onto the profile when joining an
/// existing account whose own defaults differ.
fn preserve_imported_containers(
    target: &Account,
    source_account: &Account,
    project: &mut Project,
) {
    let file_dir = source_account.default_directory.trim();
    let target_dir = target.default_directory.trim();
    if project.directory_id.trim().is_empty()
        && !file_dir.is_empty()
        && !file_dir.eq_ignore_ascii_case(target_dir)
    {
        project.directory_id = file_dir.to_string();
    }

    let file_lib = source_account.library_id.trim();
    let target_lib = target.library_id.trim();
    if !file_lib.is_empty() && !file_lib.eq_ignore_ascii_case(target_lib) {
        if project.message_library_id.trim().is_empty() {
            project.message_library_id = file_lib.to_string();
        }
        if project.message_email_library_id.trim().is_empty() {
            project.message_email_library_id = file_lib.to_string();
        }
    }
}

/// Mirrors `config_cmds::save_project`'s find-then-push, including the replace-on-matching-id
/// case: a resubmitted preview carries the project id it was given at preview time, and a
/// blind push would leave a second copy that `iter().find()` can never reach.
fn add_project_to_account(
    cfg: &mut AppConfig,
    account_id: Uuid,
    source_account: Option<&Account>,
    mut project: Project,
) -> AppResult<()> {
    let target = cfg
        .accounts
        .iter_mut()
        .find(|a| a.id == account_id)
        .ok_or_else(|| AppError::NotFound("that account no longer exists".into()))?;
    if let Some(source) = source_account {
        preserve_imported_containers(target, source, &mut project);
    }
    match target.projects.iter_mut().find(|p| p.id == project.id) {
        Some(existing) => *existing = project,
        None => target.projects.push(project),
    }
    Ok(())
}

#[tauri::command]
pub async fn confirm_legacy_import(
    app: AppHandle,
    state: State<'_, AppState>,
    request: ConfirmImport,
) -> AppResult<AppConfig> {
    let ConfirmImport {
        mut account,
        mut project,
        token,
        token_path,
        target_account_id,
    } = request;

    // The wizard lets the time zone be edited before importing; without this the edit
    // would change only the scheduler's fallback and not what new participants are
    // stamped with.
    project.reconcile_embedded_defaults();

    // Deliberately ahead of everything below: joining an existing account must not read
    // the token file, touch the keychain, or drop that account's live client, none of
    // which have anything to do with adding a survey profile.
    if let Some(account_id) = target_account_id {
        return state
            .update_config(&app, |cfg| {
                add_project_to_account(cfg, account_id, Some(&account), project)
            })
            .await;
    }

    let token = match token.filter(|t| !t.trim().is_empty()) {
        Some(t) => Some(t),
        None => match token_path.as_deref().filter(|p| !p.trim().is_empty()) {
            Some(path) => {
                let text = std::fs::read_to_string(path)
                    .map_err(|e| AppError::Import(format!("cannot read {path}: {e}")))?;
                import::parse_token_file(&text)
            }
            None => None,
        },
    };

    // Store the token first: an account saved without one looks connected but is not.
    if let Some(token) = token {
        keychain::set_token(account.id, token.trim())?;
    }

    account.projects = vec![project];
    let account_id = account.id;
    let cfg = state
        .update_config(&app, |cfg| {
            cfg.accounts.push(account);
            Ok(())
        })
        .await?;
    state.invalidate_client(account_id).await;
    Ok(cfg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{EmailHeader, EmbeddedDefaults, DEFAULT_MINUTES_EXPIRE, DEFAULT_TIMEZONE};

    fn project(name: &str) -> Project {
        Project {
            id: Uuid::new_v4(),
            name: name.into(),
            survey_id: String::new(),
            message_id: String::new(),
            message_id_email: String::new(),
            mailing_list_id: String::new(),
            directory_id: String::new(),
            message_library_id: String::new(),
            message_email_library_id: String::new(),
            timezone: DEFAULT_TIMEZONE.into(),
            minutes_expire: DEFAULT_MINUTES_EXPIRE,
            email_header: EmailHeader::default(),
            embedded_defaults: EmbeddedDefaults::default(),
            survey_copies: Vec::new(),
            copies_source_survey_id: String::new(),
        }
    }

    fn config_with_one_account() -> (AppConfig, Uuid) {
        let account = Account {
            id: Uuid::new_v4(),
            name: "VA".into(),
            data_center: "gov1".into(),
            verify_tls: false,
            default_directory: "POOL_1".into(),
            library_id: "GR_1".into(),
            projects: vec![project("Already here")],
        };
        let id = account.id;
        (
            AppConfig {
                version: crate::config::CONFIG_VERSION,
                accounts: vec![account],
            },
            id,
        )
    }

    // The whole point of importing into an existing account: it gains a profile and
    // nothing else about it moves. Its token lives in the keychain and is never touched
    // on this path, which is why the command returns before the token handling.
    #[test]
    fn adding_a_profile_leaves_the_account_alone() {
        let (mut cfg, account_id) = config_with_one_account();

        add_project_to_account(&mut cfg, account_id, None, project("Imported")).unwrap();

        assert_eq!(cfg.accounts.len(), 1, "no second account");
        let account = &cfg.accounts[0];
        assert_eq!(account.name, "VA");
        assert_eq!(account.data_center, "gov1");
        assert_eq!(account.default_directory, "POOL_1");
        assert_eq!(account.library_id, "GR_1");
        assert!(!account.verify_tls, "the gov1 TLS setting must survive");
        let names: Vec<&str> = account.projects.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Already here", "Imported"]);
    }

    #[test]
    fn adding_to_an_unknown_account_is_not_found() {
        let (mut cfg, _) = config_with_one_account();
        let err = add_project_to_account(&mut cfg, Uuid::new_v4(), None, project("Imported"))
            .unwrap_err();
        assert!(matches!(err, AppError::NotFound(_)));
    }

    // Pressing Import twice on one preview resubmits the same project id. A blind push
    // would leave a second copy that nothing can ever reach.
    #[test]
    fn re_importing_the_same_preview_replaces_rather_than_duplicates() {
        let (mut cfg, account_id) = config_with_one_account();
        let mut imported = project("Imported");

        add_project_to_account(&mut cfg, account_id, None, imported.clone()).unwrap();
        imported.name = "Imported, renamed".into();
        add_project_to_account(&mut cfg, account_id, None, imported).unwrap();

        assert_eq!(cfg.accounts[0].projects.len(), 2);
        assert_eq!(cfg.accounts[0].projects[1].name, "Imported, renamed");
    }

    // The wizard omits targetAccountId entirely when creating a new account.
    #[test]
    fn a_request_without_a_target_account_still_deserializes() {
        let json = r#"{
            "account": {
                "id": "0e6f9a1c-1f8e-4a3e-9f7a-2b3c4d5e6f70",
                "name": "VA",
                "dataCenter": "gov1",
                "defaultDirectory": "POOL_1",
                "libraryId": "GR_1"
            },
            "project": {
                "id": "0e6f9a1c-1f8e-4a3e-9f7a-2b3c4d5e6f71",
                "name": "Imported",
                "surveyId": "SV_1",
                "messageId": "MS_1",
                "mailingListId": "CG_1"
            }
        }"#;
        let request: ConfirmImport = serde_json::from_str(json).expect("should deserialize");
        assert!(request.target_account_id.is_none());
        assert!(request.token.is_none());
    }

    #[test]
    fn adding_a_profile_preserves_differing_containers_from_source_account() {
        let (mut cfg, account_id) = config_with_one_account();
        let source = Account {
            id: Uuid::new_v4(),
            name: "Other".into(),
            data_center: "gov1".into(),
            verify_tls: false,
            default_directory: "POOL_2".into(),
            library_id: "GR_2".into(),
            projects: Vec::new(),
        };

        add_project_to_account(&mut cfg, account_id, Some(&source), project("Imported")).unwrap();

        let target = &cfg.accounts[0];
        assert_eq!(target.default_directory, "POOL_1");
        assert_eq!(target.library_id, "GR_1");
        let added = &target.projects[1];
        assert_eq!(added.directory_id, "POOL_2");
        assert_eq!(added.message_library_id, "GR_2");
        assert_eq!(added.message_email_library_id, "GR_2");

        // Explicit project overrides survive, and matching containers remain inherited ("").
        let mut explicit = project("Explicit");
        explicit.directory_id = "POOL_explicit".into();
        let matching_source = Account {
            default_directory: "pool_1".into(),
            library_id: "gr_1".into(),
            ..source
        };
        add_project_to_account(&mut cfg, account_id, Some(&matching_source), explicit).unwrap();
        let saved = &cfg.accounts[0].projects[2];
        assert_eq!(saved.directory_id, "POOL_explicit");
        assert_eq!(saved.message_library_id, "");
        assert_eq!(saved.message_email_library_id, "");
    }

    // An absurd ExpireMinutes imported silently would make every contact skip at
    // schedule time; the import must warn instead (mirrors the scheduler bound).
    #[test]
    fn import_warns_on_out_of_range_expire_minutes() {
        let yaml = r#"
account:
  DATA_CENTER: yul1
project:
  NAME: Sleep
  SURVEY_ID: SV_1
embedded_data:
  ExpireMinutes: 999999999
"#;
        let imported = crate::import::parse_config(yaml, "c.yaml").unwrap();
        assert!(
            imported
                .warnings
                .iter()
                .any(|w| w.contains("ExpireMinutes 999999999 is outside 0..=")),
            "{:?}",
            imported.warnings
        );
        // The value is still imported (fixing it is the user's call), not rejected.
        assert_eq!(imported.project.embedded_defaults.expire_minutes, 999999999);
    }

    #[test]
    fn import_does_not_warn_for_in_range_expire_minutes() {
        let yaml = r#"
account:
  DATA_CENTER: yul1
project:
  NAME: Sleep
  SURVEY_ID: SV_1
embedded_data:
  ExpireMinutes: 60
"#;
        let imported = crate::import::parse_config(yaml, "c.yaml").unwrap();
        assert!(!imported.warnings.iter().any(|w| w.contains("ExpireMinutes")));
    }
}
