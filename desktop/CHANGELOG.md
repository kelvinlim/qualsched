# Changelog

All notable changes to QualSched are documented in this file.

## [0.2.9] - 2026-12-12

### Fixed
- An absurd `ExpireMinutes` value (e.g. a typo'd 999999999) no longer crashes the whole preview or raises a 500: it is now bounded at 366 days and the contact is skipped with a clear reason, matching the "one bad record never aborts the batch" contract. Import warns about the same out-of-range value up front.
- Removing a participant now cancels pending invitations for **both** delivery methods, not just the one `ContactMethod` resolves to. A contact scheduled while email was their method and later switched to SMS (or the reverse) no longer leaves the other method's invitations booked while removal reports success.
- Clearing a participant's email no longer fails the whole contact edit with an opaque Qualtrics error: an update that would leave no name, email, or phone is rejected up front with a clear message, and the stored record is untouched.
- Email-only projects no longer get refused at execute for lacking an SMS message: message templates are now checked per item against the methods the plan actually uses, so an email-only plan previews and sends fine.
- The preview/send UI no longer shows or sends a stale plan: a preview computed for one profile is discarded when the user switches profiles, and **Send** refuses a plan whose account/profile no longer matches. Slow loads and sends that land after a newer action are discarded instead of overwriting the newer state (contacts, distributions, accounts, projects, export, import wizard, and message previews included).
- Error messages no longer echo raw Qualtrics response text, which could carry participant data; a non-JSON or unexpected error body now yields a status-only message.
- **Hide PHI** now also masks account and study/profile names in the sidebars, export table, import wizard, and delete confirmations, per the toggle's own promise.
- The web preview now shows the multi-administration warning (more than one slot per day) that the desktop has always shown.

## [0.2.8] - 2026-11-23

### Added
- Cross-directory and cross-library search (**All directories** / **All libraries**) and a searchable container picker on **Survey profile** for mailing lists, SMS templates, and email templates, automatically pairing the chosen item's directory or library onto the profile when it differs from the account default.
- Per-profile container overrides (`directoryId`, `messageLibraryId`, `messageEmailLibraryId`) so a study's mailing list, SMS template, and email template can live in different Qualtrics directories or libraries.

### Changed
- Legacy YAML import into an existing account preserves differing directory/library IDs as profile overrides instead of discarding them, and YAML exports remain CLI-compatible while round-tripping per-profile container overrides.

## [0.2.7] - 2026-11-22

### Changed
- **Hide PHI** now also obscures the selected account name and survey profile/study name in the top bar (plus the signed-in user email in the web sidebar).

## [0.2.6] - 2026-11-22

### Added
- **Acquisition** search input above the table to filter rows by name, external reference (`extRef`), phone number (digits-normalized), and email address. When **Hide PHI** is enabled, the query is cleared and searching matches only `extRef` and `contactId`.
- Compact **Acquisition** heatmap legend above the table for **All complete (100%)**, **Partial**, **None completed (0%)**, **No surveys expected**, and **Scheduled**.

### Changed
- **Acquisition** partial day boxes (`1%–99%`) now use warm amber fill levels while `100%` completed days render in solid emerald green for clearer visual contrast, and multi-year week labels were widened (`5.8rem`) to prevent overlap.
- Checking **Active only** on **Acquisition** now filters to participants who are not marked `Inactive` and have at least one listed survey invitation during the current Monday–Sunday week.

## [0.2.5] - 2026-11-22

### Fixed
- Fixed Acquisition zero counts and cross-mailing-list unjoined invitations by reading per-invitation Qualtrics `stats.finished` on SMS (`distributions/sms`, filtered by `recipients.mailingListId`) and email (`distributions`) invitations (no response exports or answers downloaded), and reporting removed-contact invitations separately without marking active rows provisional.

### Changed
- Acquisition no longer starts downloading automatically on screen open or when switching accounts or profiles; it waits until the researcher clicks **Load** (or **Refresh**).
- Acquisition day boxes are now arranged in vertically stacked **Monday–Sunday** 7-column rows with weekend column highlighting and week-start labels so weekday and weekend patterns align vertically.

### Added
- Hover/focus day-detail popover on Acquisition boxes displaying the full local date, weekend badge, completion summary, and each prompt's local send time, method (`SMS` / `Email`), and status.

## [0.2.4] - 2026-11-22

### Fixed
- Acquisition export follows the datacenter host Qualtrics names with error code GRP_1, or in a proxy notice, and retries that host once. The sentence itself is not kept.
- Acquisition shows a short live status line while it loads: connecting, contacts, invitations, which survey is exporting, download, and counting. The line is a fixed phrase. Names, addresses, and Qualtrics ids are not included. A refresh only shows phrases from that load.
- Acquisition loading no longer restarts on every tick. The shared screen was aborting its own load and resetting the elapsed timer to 0:00.
- Loading controls show an indeterminate spinner and a cumulative elapsed time. It starts with the operation, keeps running through that operation's steps, and resets only when a new operation starts.
- Acquisition export errors name the stage (`start`, `poll`, `download`, or `parse`), the HTTP status, and a Qualtrics machine error code when one was returned. Polling stops after a fixed number of checks, and a response file larger than 32 MiB is discarded instead of kept in memory.
- Acquisition no longer sends guessed embedded-data field names to Qualtrics.
  Those names made the response export return HTTP 400, including on the
  fallbacks that still sent them.

### Added
- **Hide PHI** checkbox in the top bar: replaces participant names with `extRef` (falling back to Qualtrics contact ID), masks phone numbers, email addresses, and destinations, and locks/masks identity fields in the Contact editor. Defaults off and persists in `localStorage`.
- **Acquisition** screen: per-participant daily blocks of completed surveys versus
  invitations still listed in Qualtrics. Counts use finished responses with an exact
  contact id, not the fact that an invitation was sent. Active/inactive is a display
  flag only.

## [0.2.3] - 2026-08-30

### Added
- Desktop **Check for Updates…** in the application menu (macOS QualSched menu;
  Help on Windows and Linux). It opens What's new and checks GitHub; when a
  newer release is out, the download button offers this computer's installer
  rather than only the release page.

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
  (regex aliases), so the in-app changelog and user guide load in packaged builds.
- "What's new" only treats a GitHub release as an update when its semver is newer
  than the running version.

### Changed
- Import Config defaults "Import into" to the currently selected account after
  Read config. Create a new account remains an option.

### Added
- GitHub Actions CI: `npm ci`, check, desktop + web frontend builds, and ui tests.

## [0.2.0] - 2026-08-30

### Changed
- First monorepo release: shared `ui/`, desktop Tauri, and QualSched Web
  now ship under one version. Desktop was 0.1.12; web and ui were 0.1.0.

## [0.1.12] - 2026-08-27

### Changed
- Clicking a participant row on Contacts opens the existing editor and jumps to
  it. The checkbox, **Edit**, and **Remove** keep their own actions.

## [0.1.11] - 2026-08-26

### Added
- Windows releases now include an MSI installer alongside the NSIS `.exe`. The
  MSI is a per-machine install (administrator prompt) and, like the NSIS build,
  is unsigned until a signing certificate is added. Prefer the MSI if Defender
  flags the `.exe` — that is a known false positive for unsigned Tauri NSIS
  installers.

## [0.1.10] - 2026-08-25

### Changed
- SMS invitations now place the unique tag *before* the survey-link piped text,
  and no longer append HTML `&nbsp;`. Qualtrics' 24-hour duplicate check treats
  identical wording to the same number as one invitation; a tag after the link
  was ignored, which is why later same-day SMS slots were booked and then
  dropped. Email still uses the historical trailing suffix.
- The Schedule warning for several invitations a day now describes that
  24-hour same-wording rule and asks you to confirm a test participant receives
  every slot, rather than stating that only the first one will arrive.

## [0.1.9] - 2026-07-31

### Added
- **What's new**, at the foot of the sidebar: a panel showing this changelog, so
  the release notes for the version you are running are readable inside the app.
- The app checks for a newer release on GitHub when it starts. If one is out, the
  sidebar item carries its version number, and the panel shows that release's
  notes with a button to download it in your browser. The check is silent when it
  fails, so an offline start looks no different from an ordinary one; a **Check
  for updates** button in the panel reports what went wrong.
- After an update, the panel opens by itself the first time the new version runs.

## [0.1.8] - 2026-07-31

### Added
- **Export Config**, a new sidebar screen: saves the selected survey profile as a
  `config_qualtrics` YAML that another computer can import and the old command-line
  tool can still read. Your API token is never written to it — it stays in the
  credential store of the machine it was entered on.
- Exported files carry the profile name and the email sender details, both of which
  the format previously had no room for, and Import Config reads both back. A file
  from the command-line tool behaves exactly as before.
- Hovering a sidebar item now describes what the screen is for; a greyed-out item
  also says what is missing.

### Changed
- The sidebar item "Import old config" is now **Import Config**, since it reads
  files this app writes as well as the old tool's.

## [0.1.7] - 2026-07-30

### Added
- A **User guide** entry at the bottom of the sidebar, showing the full user
  guide inside the app. The guide is embedded into the app at build time, so it
  works offline and in packaged builds; its table-of-contents links scroll
  within the page, and it follows the system light/dark theme. Screenshots are
  omitted until they are written.

## [0.1.6] - 2026-07-30

### Added
- Import can add a survey profile to an account you already have, instead of
  always creating a new one. That account's API token, data center, contact
  directory and message library are left untouched, and the wizard warns when the
  file disagrees with the account or duplicates a profile already in it.
- Imported profiles are named after the file they came from rather than all
  arriving as "Imported project".
- A search box on Contacts and Distributions, filtering by name, phone number or
  email. Punctuation in phone numbers is ignored on both sides, so `612-555-1234`
  and `6125551234` find the same person.
- Distributions shows each recipient's phone and email.
- A breadcrumb at the top of every screen showing the account and survey profile in
  use, each linking to its screen. It replaces the context block that sat at the
  bottom of the sidebar.

### Fixed
- Bulk actions no longer touch rows a filter is hiding. Selecting every row, then
  ticking "Not yet sent only", previously cancelled the hidden ones too while the
  button and the confirmation dialog both reported a different number.

## [0.1.5] - 2026-07-30

### Changed
- Survey copies are no longer created or sent through. The 0.1.4 workaround for
  Qualtrics' one-invitation-a-day limit did not work in the field, so every slot
  of the day is booked against the profile's own survey again.
- A plan with more than one invitation a day now carries a warning on the
  Schedule screen and in the send confirmation, stating what Qualtrics will
  actually deliver.

### Fixed
- A profile with more time slots a day than it had survey copies scheduled only
  one invitation a day under 0.1.4; the whole plan is booked again.
- Sending with no survey selected POSTed an empty survey id instead of stopping.
- Distribution listing survives a survey copy the user has deleted in Qualtrics.
  One such copy previously emptied the whole Distributions screen and broke
  participant removal, which cancels pending invitations first.

### Notes for upgraders
- Copies created by 0.1.4 stay recorded so their pending invitations remain
  cancellable, and appear on the profile screen as "Leftover survey copies" with
  a **Forget these copies** button. Cancel anything still scheduled against them
  before deleting those surveys in Qualtrics.

## [0.1.4] - 2026-07-29

### Added
- Survey copies: a profile can create clones of its survey on demand from the
  profile screen, named after the original with `-c` suffixes.

### Fixed
- Multiple daily administrations now actually deliver. Qualtrics silently drops
  every invitation after the first for the same survey to the same contact each
  day, so slot *k* of each day now sends through survey copy *k*. A slot with no
  survey copy left is skipped with a reason rather than folded onto one already
  used.
- Distribution listing and cancellation span the survey copies, since a copy's
  invitation cannot be cancelled against the original's survey id.

## [0.1.3] - 2026-07-29

### Added
- User guide (`docs/USER_GUIDE.md`).
- macOS builds are signed and notarized in CI.

### Fixed
- The profile's time zone setting is now actually applied.

## [0.1.2] - 2026-07-29

### Added
- Apple Silicon macOS release built alongside the Windows installer in CI.
- Contact columns are sortable, with phone and email split into separate
  columns.

## [0.1.1] - 2026-07-29

### Added
- Local send times shown alongside scheduled distributions.

### Fixed
- Qualtrics contact writes no longer send fields the API rejects.

## [0.1.0] - 2026-07-29

### Added
- Initial release: QualSched desktop app for scheduling Qualtrics survey
  invitations by email or SMS, ported from the `qualtrics_util` Python CLI.
- Per-participant scheduling via Qualtrics embedded data, preview/execute
  contract, DST- and midnight-safe time windows, and YAML study-config import.
