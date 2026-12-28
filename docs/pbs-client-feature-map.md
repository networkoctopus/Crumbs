# Proxmox Backup Client Feature Map

This note maps `proxmox-backup-client` setup, options, and environment
variables into Crumbs UI surfaces. It is based on the Proxmox Backup Server
4.2.x client documentation and should be reviewed when the bundled client
version changes.


## Current Progress

The first usable milestone is a manual home-folder backup to PBS from a GNOME
Flatpak app. Restore should be available early enough that users can prove their
backups are useful.

Status legend:

- Done: implemented and covered by local tests or real PBS smoke tests.
- Partial: model or command support exists, but UI/executor/packaging work remains.
- Confirmed gap: the UI exposes or implies behavior that the implementation does not yet provide.
- Next: the next implementation slice.
- Later: deliberately deferred beyond the current improvement slices.

1. Core PBS correctness: Done for the current command surface
   - Done: retention modes are modeled as server-managed, client-managed, and disabled.
   - Done: client-managed retention uses positive counts only, so Crumbs cannot emit `--keep-* 0`.
   - Done: backup, prune, restore, pattern restore, snapshot list, snapshot files, status, and version command specs exist.
   - Done: metadata incremental backup, full restore, pattern restore, prune dry-run, and encrypted backup/restore were verified against a real PBS instance.
   - Done: `PBS_PASSWORD`, optional `PBS_ENCRYPTION_PASSWORD`, and profile-required `PBS_FINGERPRINT` are modeled as runtime credentials.
   - Done: unprivileged restores ignore archived ownership and extended attributes so portal-selected desktop destinations do not fail on metadata the sandbox cannot apply.
   - Later: add `login` only if Crumbs deliberately supports PBS ticket storage.

2. Profile persistence: Partial
   - Done: profile documents save and load as JSON.
   - Done: profiles have stable IDs and duplicate IDs are rejected.
   - Done: profile files contain no secrets.
   - Done: source folder, exclusions, namespace, backup ID, archive name, retention, change detection, and encryption settings serialize.
   - Done: app settings persist non-secret server fields and backup settings under the user config directory.
   - Done: saved servers and backups are loaded back into the home screen on startup.
   - Next: unify the early profile-store model and UI app-settings model around stable IDs.
   - Later: add version migrations beyond document version 1.

3. Secrets: Partial
   - Done: PBS passwords are stored through Secret Service and are not written to JSON settings.
   - Done: command execution retrieves saved PBS passwords from Secret Service and injects them into child process environments only.
   - Next: store API token secrets and encryption passwords with stable profile/server IDs.
   - Later: consider file-descriptor based password passing where PBS supports it.

4. Subprocess executor: Done for manual operations
   - Done: run `proxmox-backup-client` from `CommandSpec` without a shell.
   - Done: capture stdout, stderr, exit status, and elapsed time.
   - Done: return structured success/failure results.
   - Done: basic executor tests cover command execution and environment injection.
   - Done: support cancellation by terminating the running child process through a cancellation token.
   - Done: parse observed PBS output into compact activity status, progress, warning count, and estimates.
   - Done: stream output into the UI while commands are running.
   - Next: add operation-specific parsing for restore instead of passing restore output through the backup parser.

5. Flatpak packaging: Done for the current network-enabled build
   - Done: the app builds and installs as a Flatpak.
   - Done: the Flatpak builds Proxmox Backup Client 4.2.3 from pinned source commits for both `x86_64` and `aarch64`.
   - Done: both architectures are built from the same manifests and verified for the expected ELF architecture and client version.
   - Done: the bundled client uses an app-local `libfuse3` with a verified relative runtime path.
   - Done: the downstream index-reader fix supports Linux systems with 16 KiB pages without changing the PBS server or stored backup format.
   - Done: the installed Flatpak can run the bundled client and reach the direct PBS endpoint.
   - Done: stable and `.Devel` application IDs can be installed side by side from separate stable and testing repository locations.
   - Done: AppStream, desktop, and icon metadata are composed and verified during the build.
   - Done: source folders are read-only and restore destinations are granted through the folder picker instead of a broad writable filesystem permission.
   - Later: remove dev Cargo network access and add generated offline Cargo sources.

6. Setup UI: Partial
   - Done: first libadwaita form captures server, password, fingerprint, source folder, backup ID, archive name, and exclusions.
   - Done: backup and restore folders can be selected with GTK folder pickers instead of manual path entry.
   - Done: Check Server validates PBS access through the bundled client.
   - Done: the home screen is organized around PBS-shaped Servers, Backups, and Restore sections.
   - Done: the home screen uses Pika-inspired overview rows with icons and backup/server previews.
   - Done: Add Server opens a modal setup flow instead of expanding fields on the home page.
   - Done: named servers can be added repeatedly to the in-session server list, shown on the home page, and selected from Backup or Restore.
   - Done: Servers and Backups sections keep a full-width centered plus button at the bottom for adding more items.
   - Done: server and backup rows expose delete actions in the in-session lists.
   - Done: server, backup, and restore rows are activatable; clicking the row opens that item while trash stays as a separate suffix action.
   - Done: backup creation and restore entry are disabled while no server is configured.
   - Done: delete and cancel actions ask for confirmation before continuing.
   - Done: Backup targets open a detail view with Backup and Schedule tabs.
   - Done: backup settings can be saved repeatedly in-session so additional backup rows appear on the home page.
   - Done: non-secret server and backup fields are saved and restored between launches.
   - Done: PBS passwords are saved through Secret Service.
   - Next: replace the single repository-string field with structured authentication ID/username, server address, port, and datastore fields; construct and display the PBS repository string from them.
   - Next: migrate existing saved repository strings without losing stored server credentials.
   - Next: remove stale server-dialog wording that says Secret Service support is still pending.
   - Next: add API-token-specific labels/validation and encryption password handling.
   - Later: expand setup into a proper guided Pika/Deja Dup-style flow with namespace, encryption, and retention controls.

7. Manual backup UI: Partial
   - Done: first GUI provides Check Connection, Estimate, Dry Run, Back Up Now, and details.
   - Done: Backup controls now live in a dedicated Backup tab with server, source, archive, and exclusion groups.
   - Done: Backup and Restore actions expose confirmed Cancel controls for running operations.
   - Done: dry run and backup use metadata change detection and server-managed retention.
   - Done: raw PBS output is tucked into Details in the Backup tab while the main view shows compact status, progress, processed/uploaded amounts, and warnings.
   - Done: multiple source folders and archive names can be configured for one backup job.
   - Done: per-backup runtime state appears in the main view. Starting a backup from either the detail page or its play button shows progress in that backup row and finishes with success/failure/canceled status.
   - Done: activity phase text appears once, with metrics below the progress bar rather than a summary that repeats the phase.
   - Done: `BackupActivity::fraction()` drives determinate progress; the bar pulses only while progress is genuinely indeterminate.
   - Confirmed gap: PBS normally does not descend into mounted subdirectories because `--all-file-systems` defaults to false, but it reads the mount-point entry's metadata first. A mounted filesystem such as a UTM shared directory can therefore abort the backup when reading its xattrs returns `EPERM`.
   - Next: add a default-enabled Mounted Folders option to Suggested Exclusions. Detect mount points beneath each source at preflight/run time and generate PBS backup-root-relative exclusions, without persisting document-portal token paths.
   - Next: explain that disabling the suggestion retains mount-point entries but does not make PBS traverse their contents; any future mounted-filesystem backup support must be an explicit advanced option.
   - Next: show last successful backup time and last result in each backup row after the runtime state is persisted.
   - Next: run client-managed prune after successful backup when enabled.

8. Restore UI: Partial
   - Done: command specs and real PBS restore tests exist.
   - Done: snapshot list and snapshot file parsers are covered by local tests.
   - Done: first GUI slice lists snapshots, lists restorable pxar archives, accepts a restore destination, and restores all or selected paths.
   - Done: restore now combines server selection, snapshot browsing, archive selection, destination selection, and restore execution in one Restore page.
   - Done: restore destination can be selected with a GTK folder picker so Flatpak can grant the chosen output folder.
   - Done: restore has its own activity/progress/details section.
   - Done: archives refresh automatically when snapshots load or the selected snapshot changes, without success-toast spam or Activity panel noise.
   - Done: unprivileged restore commands ignore ownership and extended attributes by default while retaining normal permission handling.
   - Next: verify portal-granted restore destinations across host folders and document any sandbox limits.
   - Next: fix restore running feedback. The restore page must immediately show Running/Restoring, keep pulsing until useful CLI progress is available, and never fall back to Ready while the client is active.
   - Next: add restore-specific CLI parsing and automatically expose Details while output is the only useful progress feedback.
   - Next: move the Restore/Cancel action row down slightly so it is visually separated from the destination and selection controls.
   - Next: replace the unexplained free-text Path Patterns field with a browsable snapshot file/tree picker. Until that exists, either hide it under Advanced or label it as optional comma-separated paths/globs with examples and validation.
   - Next: surface restore failures and warnings in a friendlier summary.
   - Later: add encrypted/keyfile restore controls, namespace selection, and optional FUSE mounting.

9. Scheduler and monitor: Partial configuration only; backups are not scheduled yet
   - Done: the GUI has schedule enablement, hourly/daily/weekly/monthly frequency, preferred time/day, and battery controls.
   - Done: schedule settings are validated, saved with a backup, restored on startup, and summarized in the backup row.
   - Confirmed gap: enabling a schedule only saves configuration. There is no background monitor, due-task calculation, or automatic backup execution.
   - Confirmed gap: Crumbs does not request Background Portal permission, so GNOME does not show Crumbs as monitoring background tasks as it does for Pika.
   - Next: either disable the schedule switch until execution exists or clearly label it as inactive configuration so users are not led to expect backups.
   - Next: split reusable backup execution into app/common/monitor components, following Pika's model where appropriate.
   - Next: implement due-time calculation, single-instance locking, missed-run handling, and persistent last/next-run state.
   - Next: request Background Portal operation and verify GNOME's background-app indication when at least one schedule is enabled.
   - Next: run scheduled backups while the main window is closed and report success, warnings, failure, and authentication problems through notifications and activity history.
   - Later: add metered-network policy, retry/backoff, and richer battery behavior.

## Recommended Improvement Slices

These slices group related work so each change can be developed and tested on
its own branch before reaching `testing`.

### 1. Unified backup and restore operation feedback (Completed)

Introduce a shared operation-state model that identifies the affected backup,
operation type, phase, determinate/indeterminate progress, result, warnings, and
raw log. Bind the same state to the overview row and the detail page instead of
maintaining unrelated visual feedback.

Acceptance criteria:

- A backup started from a row play button immediately shows a blue progress bar
  in that same row.
- Opening the backup while it runs shows the same state and progress.
- Phase text is displayed once; metrics do not repeat it.
- Determinate PBS progress sets the bar fraction instead of being discarded.
- Restore changes from Ready to Restoring immediately and provides visible
  feedback even when the CLI supplies no percentage.
- Success, failure, and cancellation leave an unambiguous final state.

### 2. Backup exclusions and restore selection

Make Suggested Exclusions safe for home directories containing mounted folders,
polish the current restore layout, and replace Path Patterns with selection
models users can understand. Mounted folders should be detected dynamically so
portal paths are never stored as exclusion rules. A short interim restore
change may hide patterns under an Advanced section with examples; the complete
slice should browse catalog folders/files and generate safe PBS patterns
internally.

Acceptance criteria:

- Suggested Exclusions offers Mounted Folders and enables it by default for new
  and migrated backups.
- Each run detects mount points below every selected source and excludes the
  mount-point entry with a pattern relative to that backup root.
- UTM/virtiofs shared directories that deny xattr reads no longer abort a
  default home backup, and the generated exclusion is visible to the user.
- The UI explains that PBS already avoids traversing other filesystems by
  default and that this suggestion also omits the mount-point entry itself.
- The Restore button has clear vertical separation from the preceding fields.
- The default action restores the complete selected archive.
- Selecting particular paths does not require knowledge of PBS glob syntax.
- The confirmation summarizes snapshot, archive, selected paths, destination,
  overwrite behavior, and omitted ownership/xattrs.
- Selective hardlink restores are tested so excluding a hardlink target cannot
  produce a surprising unexplained failure.

### 3. Honest scheduling and background execution

First make the current UI truthful by disabling or explicitly marking schedule
enablement as inactive. Then implement the monitor, due-task calculation,
Background Portal integration, notifications, last/next-run persistence, and
scheduled execution as one coherent feature. This is the largest independent
slice and needs closed-window and reboot/login testing on GNOME.

Acceptance criteria:

- Enabling a schedule causes a backup to run without the main window being open.
- GNOME identifies Crumbs as permitted to run in the background.
- Only one instance of a backup job can run at a time.
- Missed, successful, warning, failed, and authentication-blocked runs are visible.
- Disabling the last schedule releases background operation when appropriate.

### 4. Structured server configuration

Replace the opaque repository entry with structured authentication ID/username,
server address, port, and datastore fields. Keep one internal formatter/parser
for the equivalent PBS repository string, and migrate existing settings plus
their Secret Service lookup identity.

Acceptance criteria:

- Existing saved servers and passwords continue to work after migration.
- IPv4, IPv6, hostnames, custom ports, realms, and API-token auth IDs round-trip.
- Validation errors identify the incorrect field rather than rejecting one
  combined string.
- The generated repository string remains visible for advanced users and
  diagnostics.

### 5. Persisted backup history and retention

After operation state is unified, persist last success, last attempt, duration,
warning/failure summary, and snapshot identity for overview display. Then wire
the existing retention model to run client-managed prune only after a successful
backup and make the policy/result visible in activity history.

## Real PBS Test Notes

A real PBS instance is configured locally for development in `local/pbs-test.env`.
The `local/` directory is ignored by git. A safe template lives at
`local.example/pbs-test.env.example`.

Verified against the direct PBS endpoint:

- `status --output-format json`
- metadata-mode initial backup
- metadata-mode no-change incremental backup
- metadata-mode changed-file incremental backup
- exclusion handling
- snapshot listing
- snapshot files listing
- full restore
- pattern restore
- GUI restore command wiring with snapshot/archive JSON parsing
- reproduction of the Flatpak xattr extraction failure and confirmation that `--ignore-xattrs true` advances past that metadata error
- prune dry-run
- encrypted backup and restore with an unprotected local test key

Packaging verification completed separately on both supported architectures:

- `x86_64` Crumbs and PBS client binaries
- `aarch64` Crumbs and PBS client binaries
- PBS client startup and `libfuse3` resolution inside the built Flatpak
- 16 KiB page-size dynamic-index reading on Asahi Linux

Known test caveat:

- The proxy endpoint on port 443 presents a different TLS fingerprint than the
  direct PBS endpoint, so the current test fingerprint works for the direct
  endpoint only.
- A deliberately narrow `.gitignore` pattern reached a separate PBS hardlink
  error because the selected hardlink's target was excluded. Full-archive and
  representative selective hardlink restores need explicit regression coverage.

## MVP Setup Fields

These should be first-class fields in the setup flow.

- Profile name
- Server address
- Port, defaulting to `8007`
- Datastore
- Authentication ID, supporting both `user@realm` and `user@realm!token`
- Password or API token secret, stored in Secret Service
- Certificate fingerprint, optional but important for self-signed PBS setups
- Namespace, optional
- Backup ID, defaulting to the local hostname or a user-friendly machine name
- Archive name, defaulting to `home`
- Source folder, defaulting to the user's home directory
- Exclusion list, seeded with desktop-safe defaults
- Encryption mode: encrypt, sign-only, or none
- Encryption password, required when using a password-protected client key

Crumbs should prefer constructing `--repository` from the structured fields for
predictability, but it should still be able to display the equivalent PBS
repository string:

```text
[[auth-id@]server[:port]:]datastore
```

## Backup Options

Friendly controls:

- Dry run: expose as a checkbox before starting a backup.
- Change detection mode: expose as an advanced selector.
  - `metadata` is a good default for desktop backups.
  - `data` is slower but more thorough.
  - `legacy` exists for compatibility.
- Include all mounted subdirectories: advanced checkbox for `--all-file-systems`.
- Include mounted path: advanced repeatable field for `--include-dev`.
- Chunk size: advanced numeric selector, constrained to powers of two from 64 to
  4096 KiB.
- Entries max: advanced numeric field for very large trees.
- Upload bandwidth limit: advanced size field for `--rate`.
- Burst limit: advanced size field for token bucket burst behavior.
- Backup type: keep internal as `host` for Crumbs.
- Backup time: keep internal, normally set by the client/current time.
- Output format: keep internal as JSON where Crumbs parses output.

Done: Crumbs can configure multiple source folders and emit one named `pxar`
archive specification for each source in a backup job, for example:

```text
home.pxar:/home/user
projects.pxar:/home/user/Projects
```

Later archive types:

- `pxar` for file trees
- `img` for block devices, likely outside the Flatpak-only MVP
- `conf` and `log` for specialized uploads

## Exclusions

PBS supports `.pxarexclude` files and repeated `--exclude` CLI patterns.
Done: Crumbs generates repeated `--exclude` arguments from saved backup rules.
The UI includes common exclusion presets and custom folder, file, and pattern
rules. Importing or managing `.pxarexclude` files remains a later enhancement.

Useful UI groups:

- Caches
- Trash
- Build artifacts
- Virtual machines and containers
- Downloads, optional because users disagree about this one
- Custom patterns

## Environment And Secrets

Secrets must never be stored in profile files or displayed in logs.

Runtime environment values Crumbs should inject:

- `PBS_PASSWORD`
- `PBS_ENCRYPTION_PASSWORD`
- `PBS_FINGERPRINT`
- `ALL_PROXY`, only if the user configures a proxy

Crumbs should avoid storing these in long-lived process environments. Prefer
per-child environment injection, and later consider file-descriptor based
variants if the executor grows that capability:

- `PBS_PASSWORD_FD`
- `PBS_ENCRYPTION_PASSWORD_FD`

Non-secret environment variables that can be represented as profile fields:

- `PBS_REPOSITORY`
- `PBS_SERVER`
- `PBS_PORT`
- `PBS_DATASTORE`
- `PBS_AUTH_ID`
- `PBS_NAMESPACE`

Crumbs should pass command-line arguments for these values rather than relying
on ambient environment, so command specs are self-contained and testable.

Debug logging:

- `PBS_LOG` controls client logging verbosity.
- `PXAR_LOG` controls pxar logging verbosity.

These belong in diagnostics/developer settings, not the normal setup flow.

## Connection Checks

Setup should validate a profile before saving it.

Useful commands:

- `version --output-format json`
- `status --output-format json`
- `login`, only if ticket storage is deliberately wanted

For a Flatpak desktop app, Crumbs should probably avoid relying on persistent
PBS login tickets for the MVP and instead use Secret Service plus per-command
environment injection.

## Retention And Prune

Retention should be separately enabled, like Pika's prune settings. Crumbs should support three retention modes:

- Server managed: Crumbs does not run prune. PBS datastore or prune-job policy handles retention.
- Client managed: Crumbs runs `proxmox-backup-client prune` for this backup group after successful backups.
- Disabled: no pruning is triggered by Crumbs, and the user has not told Crumbs that PBS handles it.

Server managed should be the safest default for users who already administer their PBS server. PBS supports datastore-level prune settings and dedicated prune jobs, including namespace scope and max-depth. Crumbs generally should not create or edit server prune jobs in the MVP because that requires broader server-management permissions and affects more than one desktop backup profile.

Client managed controls:

- Enable pruning after successful backup.
- Dry-run prune preview.
- Keep hourly.
- Keep last.
- Keep daily.
- Keep weekly.
- Keep monthly.
- Keep yearly.

PBS prune keep fields are positive counts. Crumbs should model disabled keep rules as `None` rather than emitting `--keep-* 0`.

The UI should offer presets first and advanced numeric fields second. It should also explain that pruning only removes snapshot metadata immediately; PBS garbage collection is what later frees unreferenced chunk data on the datastore.

## Restore Surface

Restore needs to be treated as a first-class workflow, not as a secondary detail of backups. The user should be able to prove that a backup is useful without leaving Crumbs.

MVP restore flow:

- List snapshots with `snapshot list --output-format json`.
- Filter by namespace, backup type, and backup ID.
- Show the archives contained in a selected snapshot with `snapshot files --output-format json`.
- Let the user choose an archive and a destination folder.
- Default to restoring into a newly created destination folder so existing files are not overwritten by accident.
- Run `restore <snapshot> <archive-name> <target>` and stream progress and errors.
- Offer a confirmation page even though restore itself does not have a `--dry-run` option.

Safety controls:

- Existing destination handling: expose `--allow-existing-dirs` as a checkbox with cautious wording.
- Overwrite behavior: keep `--overwrite` and more specific overwrite flags off by default.
- Ownership and permissions: unprivileged desktop restores ignore ownership and extended attributes by default. Later, offer advanced controls for permissions, ACLs, and device-node extraction errors.
- Pattern restore: expose repeated `--pattern` values when the user restores selected paths or glob matches instead of a full archive.
- Rate and burst limits: reuse the advanced network throttling controls from backups.

Archive inspection:

- `snapshot list` finds available snapshots.
- `snapshot files` lists top-level files in the snapshot, such as `home.pxar`, `catalog.pcat1`, and `index.json`.
- `restore <snapshot> index.json -` can retrieve machine-readable snapshot metadata via standard output.
- `catalog dump <snapshot>` can inspect the catalog, but its output is primarily useful for search and indexing rather than a polished file browser.

File-level restore:

- First implementation: restore selected paths with `restore --pattern`.
- Later implementation: use `catalog shell` behavior as a model for browsing, searching, selecting files, and restoring selected paths.
- Crumbs should hide shell-like terminology from the UI; present it as snapshots, folders, files, search, selected files, and restore destination.

Destination design:

- Default destination should be outside the original source tree, for example a folder chosen by the user under Downloads or a temporary restore folder.
- Restoring back into the original home folder should require an explicit confirmation and should keep overwrite options visible.
- The UI should summarize what will happen before starting: snapshot, archive, selected paths or full archive, destination, overwrite behavior, and metadata handling.

Later restore/browse features:

- Mount archives via FUSE, if Flatpak permissions and bundled tools allow it.
- Open mounted archives in the file manager.
- Unmount archives from Crumbs.
- Task log viewer.
- Task stop/cancel action.

FUSE mount flow, later:

- Create an app-owned mount point.
- Run `mount <snapshot> <archive-name> <mountpoint>`.
- Open the mount point read-only in the file manager.
- Track active mounts and expose an unmount action.
- Run `umount <mountpoint>` or the appropriate unmount command available in the Flatpak or runtime environment.

FUSE may be difficult in a Flatpak. The MVP should not depend on it; direct restore to a user-chosen folder is the safer first usable path.

## Flatpak Packaging Implications

Crumbs needs a deliberate answer for `proxmox-backup-client` availability.

Preferred path:

- Done: build and bundle `proxmox-backup-client` from reproducibly pinned source
  commits for each Flatpak architecture.
- Done: bundle required native runtime libraries and verify client startup in CI.

Fallback path:

- Use host integration only for development or advanced users.

Flatpak permissions likely needed for the MVP:

- Network access
- Read-only access to selected source folders
- Secret Service access
- Background portal access once scheduling exists

Full-system or block-device backups are outside a pure Flatpak MVP and would
require a privileged host helper or system service.
