# Official stable → signed candidate: disposable upgrade acceptance

Scope: this opt-in fixture supplements the .93/v11 test; it never runs on a personal device. It checks a real v3.0.2.14-created guest store in Android 15 and 16 separately. It does not install anything on the host phone, restore a baseline over an upgraded DB, publish an APK, or certify an upgrade from Linux tests.

The legacy v5 job/CLI/receipt names refer to the history codec generation, not the signed release's SQLite schema. Official asset 787046779 (pinned below), classes2.dex, com.ofairyo.gridtimer.data.AppStateDatabase: DATABASE_NAME=app_state.db, DATABASE_VERSION=7. Its tag's android_note_persist_preflight.rs applies v7 after the v5 codec and creates schema, digest and envelope guards. A v5 fixture, wrong partial predicate, missing index or a placeholder v7 stamp cannot pass the baseline. No migration or release is proved by inspecting the APK alone.

## Trust inputs before opening each clean AVD

Use a clean API 35 or 36 CI AVD with shell UID 0 and no TenRate installed. Use each matrix leg's own baseline directory and logs. Do not point adb at a physical device, connect a personal account, or import production/user data. Supply paths to trusted signed artifacts; the runner itself uses no network.
- Official release 456712848, asset 787046779, tag commit 1d218a4928f72dac44fb83b3514006044b55f250; tenfold_v3.0.2.14.apk, 25,682,453 bytes, SHA-256 9f568b28e69b95ef3176b2dfef0d97f5127b1069c8fe07b1a5412587089134a3, com.ofairyo.gridtimer, versionCode 30016.
- Pin the candidate commit, release-artifact job ID, original signed APK SHA-256 and versionName from an independent build receipt. Both APKs must bear exactly the original certificate (4ac7b86a600bbb3215a6187018c1442efcf3ffb25cdbeea0082cab81ef4d605f). Do not feed the candidate's own newly calculated hash as the independent receipt.
- Build the Linux host oracle in native/gridtimer_native: `cargo build --release --locked --offline -p android_history_fixture --features device-readback`. Set CANDIDATE_COMPARE to its absolute binary path.
- Prepare two distinct small, valid RGB PNG images (the old note picker is ImageOnly; Word is not a usable old-version image input) and compute LIVE_SHA and HISTORY_SHA from the source files before the old app imports them (not from exported files). Keep both source files in CI fixture inputs.
- Export OLD_APK, NEW_APK, NEW_SHA, NEW_VERSION, LIVE_SHA, HISTORY_SHA, CANDIDATE_COMPARE, ANDROID_SERIAL and BASELINE_DIR. The latter must be an absent absolute path inside the private runner scratch directory. GITHUB_ACTIONS is supplied by the actual CI environment. Requires Linux adb, aapt, apksigner, GNU coreutils, bash, a root-capable dedicated AVD, and read permission on the pinned artifacts.

## Run in order on each API

1. `bash tools/android_stable_v5_signed_upgrade.sh install-old`: checks matched packages, both signers and hashes; refuses any pre-existing app. Starts by installing only the old release; checks installed base.apk bytes.
2. Open the old release as an offline synthetic guest. Through the old UI, create a note containing the historical image. Save, exit and wait for an actual persisted historical snapshot. Create a separate note with the live image and save. Use only old app UI to make the historical reference disappear from the entire **current** state (including trash and nested note versions); keep the historical snapshot and its original media bytes. Keep a short screen/UI receipt with the fixture's title and size. If the old app removes the media or retains a current reference, the fixture is unsuitable. Do not bypass this by writing to the DB/media directory or changing the assertion.
3. `bash tools/android_stable_v5_signed_upgrade.sh baseline`: freezes old output, copies stopped DB plus sidecars and media twice and checks independently. Only authentic pre-chunk user_version=7 with all four release history index definitions with a current note and a physically retained, exclusively historical file qualifies. A failed baseline is not a device pass.
4. `bash tools/android_stable_v5_signed_upgrade.sh upgrade`: rechecks serial, boot, fingerprint, UID, original install time, both file receipts, baseline manifest and installed old APK before `adb install -r`. No uninstall, clear, downgrade, backup import or app restart is used to manufacture a match. Checks candidate base.apk, same identity, old DB still v7 with its original guard indexes, and exact data immediately after replacement.
5. `bash tools/android_stable_v5_signed_upgrade.sh open-check`: launches the installed app, requires a stopped process first, verifies the foreground package, waits for the old synthetic live note in the actual candidate’s Recent notes page without opening or editing it, stops it, then requires actual v11 schema plus candidate chunk tables/reference PK. Compares exact current row and every historical row by ID, metadata, digest, restored bytes; also reads and checks both on-disk media files. Preserve logs per API. To validate cold restart run open-check again. Do not make content edits during these no-write comparisons; legitimate change is a different test, not a reason to drop mismatched rows.
6. For any claimed low-space/interruption/retry result, retain independent UI evidence of the actual app operation, trigger, observed failure, released space, successful retry and a subsequent cold open. Use `check` for a stopped, already-opened DB readback only. A successful comparison cannot establish that an interruption occurred. The script never erases data to simulate pressure. Collect command exit statuses; any timeout, skipped leg, unverifiable identity, empty fixture, missing file, or mismatched row is FAILED/NOT VERIFIED.

## Interpretation

The check covers the supplied guest's current and historical snapshot bytes and two independently identified media files. It is not a complete filesystem consistency audit, benchmark, consumer phone test or proof that the app never changes any auxiliary store. It does not change existing v11, performance, Windows, crash recovery or publication gates. Do not report Android acceptance without real signed APK/UI receipts for **both** APIs. Keep frozen synthetic data and logs private by default; publish only required summaries.

Offline validation added: packed official-style v7 history compared to a raw successor; same-path comparisons, swapped/identical file hashes, missing schema after launch, missing or changed history, same-length live/historical file corruption must be rejected. The synthetic schema is never counted as an actual on-device migration.

## Automated device gate

The `stable-v5-upgrade` matrix in `android-release.yml` obtains the immutable stable release asset, the current workflow’s signed APK and signing receipt, and first-party local host oracle. It uses only the official old app UI and the disposable emulator’s photo picker to create and remove two synthetic note references. The checked-in Python driver only orchestrates UI and generates two small PNGs. Original stable import copies and hashes the image bytes without re-encoding. An unavailable picker, ambiguous UI, or unsuitable baseline is a failed gate. Actual pass requires both API jobs, baseline and post-install receipts, and two exact after-open checks per API. This does not test Word preservation, low-space recovery or interruption, and does not change publication permissions.

## Opt-in, old-APK-only diagnostic (separate, unscored)

The added `stable-v5-fixture-only.yml` job exercises the exact production old-fixture UI on clean API 35/36 emulators. It installs only the verified release v3.0.2.14 (asset 787046779); no candidate APK, signing keys, upgrade action, or SQLite oracle is consumed. It cannot satisfy an upgrade or release gate. Host tests: `python3 tools/test_stable_v5_preflight.py`.

After code review, use a branch named `verify/stable-v5-preflight-<label>` in the owner repo. Include the standalone, space-delimited subject marker `[old-v5-ui-preflight]` on the actual pushed tip, either as part of the normal candidate subject or as the complete message of a separate empty commit (no body). A candidate push can start the separate non-scoring old-only diagnostic and existing normal CI together; an empty marker commit on an existing branch changes no path in the normal signing workflow. Alternatively dispatch the new workflow on that branch if it has already been registered on the default branch. Do not run this on a PR, personal device, or signed-in emulator. No opt-in marker is included by merely applying this patch.

The ordinary fixture now takes at most four fresh dumps per read within 18 seconds (and never beyond a caller's wait deadline). Unique device paths prevent a late old dump from satisfying a later poll. Unknown command failures, wrong file acknowledgments, unexpected XML roots, absent or ambiguous picker controls still fail. Same-path image staging and the original exact resource selectors are retained. On API 36 only, an untagged Compose grid cell can also be selected in the focused system Photos/Albums screen: its displayed synthetic red/blue witness must match all 25 interior samples, the cell must be unique, and the scoped MediaStore URI must still contain the exact source PNG. If the bytes are indexed but neither selector can see the photo in two captures, at most one cancel/reopen is permitted, through the same signed old editor with the same synthetic title. All reads, the reopen, and selection discovery share one 30-second deadline. A visible tile alone never satisfies the post-upgrade oracle. Diagnostic capture introduces additional latency; it is separate from official acceptance.

In diagnostic mode, historical and live picker observations produce separate JSON receipts: source SHA, API and pinned old hash; focused package/activity, aggregate XML classes/resource IDs (no node text), exact visible thumbnail count, screenshot dimensions/bytes/SHA-256, and the exact fixture MediaStore row ID, MIME, size and URI byte hash versus the independent source PNG. Missing, ambiguous, stale and unparseable index results are distinct. Capture is sequential (not an atomic snapshot of all four sources). Raw synthetic screenshots and parsed XML stay in private temporary runner storage, are not uploaded, and disappear with the runner. Only the structural JSON is uploaded for three days. If capture fails or times out, missing data is not proof. A successful diagnostic only demonstrates the old fixture worked in this run; actual signed non-clearing installation, baseline and two after-open byte/content comparisons on both APIs remain mandatory.

The post-upgrade UI check does not equate a resumed Activity or a first draw with restoration: the candidate renders an intentionally inert startup shell before asynchronous workspace recovery. At most one tap per launch is allowed, confined to Notes on the verified five-item dock; no action on a note or its contents is performed. Two independent cold launches must each show the live title on the active notes page within 60 seconds of hierarchy observation. This supplements, and never replaces, the frozen DB/history/media checks. Host replays are not an Android upgrade pass.

### Diagnose the old UI without weakening upgrade acceptance

In the official v3.0.2.14 source (1d218a4), StickyNoteCollectionContent puts
notes below headers in a LazyColumn. NoteMoreActionsDialog puts Delete note
after eight options in another LazyColumn. The old driver cannot infer that a
row is missing from storage because it is absent from the visible hierarchy.
For either of these two exact actions, the fixture can make up to two swipes
within an identified old-app list. It taps only a visible exact title/action
whose clickable bounds contain the tap, within the existing 30-second budget.
The historical editor must expose the exact synthetic title as an editable field.
The destructive trash check is still confined to one synthetic archive row.
Neither fixture navigation nor a passed host replay is an upgrade result.

On a root connection closing at AVD startup, the driver rechecks the selected
serial, API, emulator property, boot UUID and uid before proceeding, within 35
seconds. It never resets the emulator, globally reconnects adb, clears data,
or treats a lost root acknowledgement as success. Only the initial fixture
preparation is retried; the real install -r and two cold launches are unchanged.

The old UI records every archive action by a fixed label. On first failure
only, both entry points attempt a fresh screenshot, focused window, and fresh
hierarchy, without tapping or retrying the failed input. The raw files stay in
the private runner directory. The public diagnostic output contains only the
validated screenshot digest/size, focused component, counted roles/IDs and
allowlisted fixture markers; no note text or arbitrary image descriptions.
The separate old-only probe still cannot pass the scored gate. The stable
upgrade checks two PNG generations and real DB contents. Word attachment
migration coverage belongs to its separately scored fixtures.
