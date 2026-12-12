# Changelog

All notable changes to QualSched Web are documented in this file.

## [Unreleased]

## [0.2.9] - 2026-12-12

### Fixed
- An absurd `ExpireMinutes` value (e.g. a typo'd 999999999) no longer raises an `OverflowError` 500: it is now bounded at 366 days and the contact is skipped with a clear reason, matching the "one bad record never aborts the batch" contract. Import warns about the same out-of-range value up front.
- The preview now includes the multi-administration warning (more than one slot per day) that the desktop has always shown; it previously hardcoded an empty warning list.
- Removing a participant now cancels pending invitations for **both** delivery methods, not just the one `ContactMethod` resolves to. A contact scheduled while email was their method and later switched to SMS (or the reverse) no longer leaves the other method's invitations booked while removal reports success.
- Clearing a participant's email no longer fails the whole contact edit with an opaque Qualtrics error: an update that would leave no name, email, or phone is rejected up front with a clear message, and no PUT goes out.
- Email-only projects no longer get refused at execute for lacking an SMS message: message templates are now checked per item against the methods the plan actually uses, so an email-only plan previews and sends fine.
- Execute no longer double-books: an item whose contact already has an unsent invitation for the survey fails with a clear reason instead of a second identical invitation. The existing-distribution listing is fetched once per method per run instead of once per item.
- Error messages no longer echo raw Qualtrics response text, which could carry participant data; a non-JSON or unexpected error body now yields a status-only message.
- The per-execute message cache is capped (16 distinct templates, oldest evicted first) so a long plan cycling many templates no longer pins unbounded message bodies in memory.
- The bookkeeping-failure message now states the real consequence of a failed `SurveysScheduled` write: a re-run resends every invitation in the plan, including the ones already booked.

## [0.2.8] - 2026-11-23

### Added
- Cross-directory and cross-library lookup aggregation (`*`) plus a searchable container picker on **Survey profile** for mailing lists, SMS templates, and email templates, automatically pairing the chosen item's directory or library onto the profile when it differs from the account default.
- Per-profile container overrides (`directoryId`, `messageLibraryId`, `messageEmailLibraryId`) on `SurveyProfile` (via Alembic migration `0002_profile_container_overrides`) so a study's mailing list, SMS template, and email template can live in different Qualtrics directories or libraries.

### Changed
- Legacy YAML import into an existing account preserves differing directory/library IDs as profile overrides instead of discarding them, and YAML exports stay CLI-compatible while round-tripping per-profile container overrides.

## [0.2.7] - 2026-11-22

### Changed
- Shared **Hide PHI** toggle now also obscures the selected account name and survey profile/study name in the top bar and the signed-in user email in the web sidebar.

## [0.2.6] - 2026-11-22

### Added
- **Acquisition** `AcquisitionRow` now includes in-memory `email` and `phone` fields so the shared UI search filter can match by name, reference, phone, and email (excluded from search when **Hide PHI** is active).

### Changed
- Shared **Acquisition** UI updates: distinct amber-partial vs solid-emerald `100%` heatmap colors with legend, wider multi-year week labels, and **Active only** filtering to non-`Inactive` participants with current-week survey invitations.

## [0.2.5] - 2026-11-22

### Fixed
- Fixed Acquisition zero counts and cross-mailing-list unjoined invitations by reading per-invitation Qualtrics `stats.finished` on SMS (`distributions/sms`, filtered by `recipients.mailingListId`) and email (`distributions`) invitations instead of starting response exports, and reporting removed-contact invitations separately without marking active rows provisional.

### Changed
- Acquisition waits until the researcher clicks **Load** / **Refresh** rather than fetching on screen open or profile change, and groups day boxes into vertically stacked Monday–Sunday 7-day rows with weekend highlighting and week-start labels.

### Added
- Hover/focus day-detail popover and per-prompt schedule/status details (`PromptDetail`) on Acquisition rows (`DayCell.prompts`).

## [0.2.4] - 2026-11-22

### Added
- **Hide PHI** UI support and `extRef`/`contactId` fields on Schedule, Distributions, and Acquisition responses.
- Acquisition route: server-side response export reduced to completion counts.
  No new database tables and no participant rows stored.

## [0.2.3] - 2026-08-30

### Changed
- Shared version bump with desktop. What's new download still opens the GitHub
  release page on web (desktop now offers this computer's installer).

## [0.2.2] - 2026-08-30

### Added
- Accounts: Load from Qualtrics picker for Message library ID (GR_/UR_), same as
  Contact directory.

### Changed
- All Load from Qualtrics lists sort by name (case-insensitive); unnamed items last.
- Sidebar: Survey profile and Import Config stay disabled until a usable account
  is selected (non-empty data center). A blank New account draft does not count.

### Fixed
- Survey profile: + Add profile actually opens a blank form you can type into
  and Save (the new profile is added to the account). Existing profiles auto-open
  if none was selected.

## [0.2.1] - 2026-08-30

### Fixed
- Production Vite builds resolve `@qualsched/changelog?raw` and `@qualsched/guide?raw`
  (regex aliases).
- "What's new" only treats a GitHub release as an update when its semver is newer
  than the running version.

### Changed
- Import Config defaults "Import into" to the currently selected account after
  Read config. Create a new account remains an option.

### Added
- GitHub Actions CI: `npm ci`, check, desktop + web frontend builds, and ui tests.

## [0.2.0] - 2026-08-30

### Added
- Public Privacy Policy and Terms of Service pages (`/privacy`, `/terms`) for
  Google OAuth branding. They render without sign-in. Console URLs and “skip the
  logo” note in `deploy/README.md` §4.
- Desktop QualSched logo (`kelvinlim/qualsched` `src-tauri/icons`) on the login
  screen, sidebar, and browser tab.

### Changed
- First monorepo release with desktop QualSched. Shared `ui/`, desktop, and
  web now use the same version. Web was 0.1.0.
- Researcher Google OAuth is a **dedicated** QualSched Cloud project (External,
  In production, openid/email/profile only). Do not reuse wearable-hub
  `fitbitdata-499001` (Testing 100-user cap + Health scopes). Console steps in
  `deploy/README.md` §4.

## [0.1.0] - 2026-08-28

### Added
- lnpitask deploy files (Podman Quadlets + host nginx snippet + `scripts/deploy.sh`),
  mirroring wearable-hub. Prefix `/qualsched`, host ports 8050/8060 (tictech
  already uses 8030/8040), backend + frontend only. Host checklist in
  `deploy/README.md`. Researcher allowlist is `SUPERADMIN_EMAILS`, `users` rows, and `ALLOWED_EMAIL_DOMAINS`
  (`umn.edu` on lnpitask; not `gmail.com`); see `deploy/README.md` §4b.
- `ALLOWED_EMAIL_DOMAINS` auto-provisions regular researchers on first Google
  login (`umn.edu` on lnpitask; subdomains included). Gmail stays explicit
  (`SUPERADMIN_EMAILS` / `users` row). Do not add `gmail.com`.
- Production frontend image builds with Vite `base: /qualsched/` so the browser
  requests assets and `/api` `/auth` under that prefix. Local vite/compose stay
  at `/`. Host nginx still strips `/qualsched/`.

### Changed
- MariaDB is the intended production/dev database, matching wearable-hub:
  external host `cnc3.med.umn.edu`, new schema/user `qualsched` (not
  `wearable_hub`). Local compose still starts its own MariaDB sidecar (`db`).
  SQLite is tests-only (plus an explicit escape hatch), not the default first-run.
  Alembic owns the schema; `create_all` is not used against MariaDB.

### Added
- Contacts screen talks to the Qualtrics mailing list (list, add, edit, remove, fill
  missing embedded defaults). Participant PHI is proxied live and never stored.
- Missing directory ID, mailing list ID, or API token returns HTTP 400 with a clear
  reason instead of an empty list that looks like "no participants."
- Schedule preview and execute: compute a NumDays × TimeSlots plan in each contact's
  timezone and book one Qualtrics distribution per participant × day × slot. The plan
  is not stored. Missing token, data center, directory, mailing list, survey id, or
  message id returns HTTP 400 rather than an empty plan.
- Distributions list and cancel: live Qualtrics invitations for the profile survey
  (and leftover 0.1.4 clones), filtered by SMS or email. Unsent rows can be cancelled.
  Removing a contact cancels their unsent invitations first and reports the count.

### Notes
- Schedule progress SSE and delete-progress SSE are still no-ops.

## [0.0.1] - 2026-08-27

### Added
- Milestone 1 skeleton: Svelte 5 UI ported from desktop QualSched, FastAPI backend
  patterned on wearable-hub ops (Fernet, Google allowlist, MariaDB).
- Accounts screen stores Qualtrics data-center metadata and a Fernet-encrypted API
  token. The browser never receives the token.
- Survey profile CRUD. Schedule / Distributions are not wired yet; those screens
  stay honest about it.
- Docker Compose: MariaDB + backend `:8030` + frontend `:8040`.
- Documented local dev-login when Google OAuth client ids are unset.
