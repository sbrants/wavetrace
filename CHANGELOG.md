# Changelog

All notable changes to WaveTrace are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Fixed

- **False 0/min after wave 1800:** a zero is no longer recorded where your recent runs were earning coins. The last known rate is kept instead.
- **Changing the type of the run being scanned** now compares its coin/min with runs of the new type straight away.

---

## [0.4.27] — 2026-12-04

### Fixed

- **Coin/min stuck 1000x too high or too low:** a whole run could be recorded in the wrong unit (T or Q instead of q). Readings are now checked against your recent runs of the same type and tier (the last 5, up to 7 days old) at the same wave, so a wrong value corrects itself during the run.
- **First readings of a run:** the previous run's final rate no longer carries into the next run.
- **Coin OCR:** a visible q or Q is no longer read as T, and a total balance such as 8.09Q is no longer recorded as a rate.

### Security

- Updated dependencies with known vulnerabilities, including the zip library that reads backups and the platform-tools download.

---

## [0.4.26] — 2026-11-03

### Added

- **Settings > Rendering > Disable hardware acceleration (Windows).** A workaround for a stutter affecting the whole display while WaveTrace has focus, seen so far on one PC with G-SYNC on. WaveTrace may feel slower and use more CPU with it on, so it's off by default.

---

## [0.4.25] — 2026-11-02

### Fixed

- **Live views got slower the longer a run lasted.** The Dashboard on every new wave, and a live run selected or compared in History every couple of seconds, reloaded every recorded row for that run. A run selected in History also redrew all of them, even after switching to another tab. They now fetch only the rows added since the last refresh.
- **Clicking a coin/min point in select mode did nothing.** The highlight drawn on the point under the mouse was taking the click. Coin/min points can now be selected by clicking them.
- **Select mode in History could look stuck on a long run.** Turning it on froze the app for several seconds before the button even changed. That's gone with the paged tables below. Clicking a point on the chart also no longer scrolls the chart off screen, and a slightly shaky click no longer counts as a drag.
- **Dragging a rectangle on the chart could select the wrong points, or not start at all.** It worked out coin values from the run's own range rather than the chart's axis, so the selection didn't match the rectangle on any run whose coin/min stayed well above zero. Drags can now also start on top of a point.

### Changed

- **The coin/min, GC activation and wave skip tables in History now show 100 rows per page.** Clicking a point on the chart jumps to the page holding its row. "Select all" and the outlier selection still cover the whole run.

---

## [0.4.24] — 2026-10-27

### Changed

- **Game save pull now downloads `tool_export.json` instead of `playerInfo.dat`.** The game writes this JSON export for third-party tools next to its save, and it's readable without decoding the binary save. Timestamped copies are named `tool_export-YYYYMMDD-HHMMSS.json`. A pull is skipped if the file is incomplete (e.g. the game is still writing it), so a half-written export is never saved.
- **"Download save" is now "Download export"**, and Settings → Game save is now **Settings → Tool export**, since the file is no longer the game save itself.

---

## [0.4.23] — 2026-10-17

### Fixed

- **The Golden Combo bonus was missing once it grew past x1.** The scanner expected the bonus to always be a small fraction like `x0.05`, so it threw away readings like `x1.71` that big stacks now reach. In the past week, 85% of Golden Combo popups showed a bonus of x1 or more, and almost all of them were saved without it. The bonus is now read up to x5. Chance and stack count were not affected.
- **Some Golden Combo bonuses were saved as made-up whole numbers** such as `1`, `9` or `18`. These came from misread text, e.g. `x1.8` read without its decimal point. The bonus always shows two decimals, so a whole number is now ignored. Bonuses already saved this way stay in your history as they are.
- **The window couldn't come back if the whole WebView2 crashed, not just the page.** After about 13 hours, WebView2 itself ran out of memory, and reloading the page (added in 0.4.21) can't recover from that. The app now closes the dead window and opens a new one in the same place and size, staying in the tray if it was minimized there. Scanning isn't interrupted. The log notes it (`WebView2 browser process exited; rebuilding the window`). Reloads and rebuilds together are still limited to 3 within 10 minutes.

---

## [0.4.22] — 2026-10-08

### Fixed

- **Phone (ADB) capture read nothing when the game didn't fill the device's screen.** The Tower only runs in portrait. On a landscape display, such as an Android VM like ika in a maximized window, Android draws it as a narrow column with black bars on both sides. The scanner looked for the coin, wave and tier text in the wrong places and recorded nothing. Black bars around the game are now cropped off before reading. Settings → Preview capture shows the cropped frame.
- **One slow ADB screenshot could make the next ones slow too.** When the scanner gave up waiting for a screenshot, the screenshot kept running for up to 25 seconds and kept the device busy. Later screenshots had to wait behind it, so "Screen capture not responding" could keep coming back. The screenshot is now stopped at the moment the scanner gives up. Settings → Preview capture still waits up to 25 seconds.

### Added

- **On Linux Wayland desktops, Settings → Target window now explains why some windows are missing.** Only windows running through XWayland can be listed there. Emulators with a native Wayland window, such as ika, need **Phone (ADB)** capture instead.

---

## [0.4.21] — 2026-10-08

### Fixed

- **The window could go blank after running for a long time while the scanner kept going in the background.** After about 26 hours, the page inside the window ran out of memory and crashed, and nothing brought it back. The app now reloads the page automatically if it crashes or stops responding, and notes it in the log (`WebView2 renderer exited; reloading page`). Scanning and recording aren't interrupted. If the page crashes 3 times within 10 minutes, the app stops reloading it so it can't get stuck in a loop.

### Added

- **Memory use is now written to the log every 10 minutes** (`[UI:memory] JS heap …`), along with the number of elements on the page. The cause of the crash above hasn't been found yet: memory stayed small and steady in every test. These log lines will show what led up to the next crash, if there is one.

---

## [0.4.20] — 2026-10-06

### Fixed

- **Every window capture set up a brand-new screen-capture session, about 35–70ms per frame.** The scanner now keeps one capture session open on the game window and reads the newest frame from it, falling back to the previous method whenever the session can't answer (window closed, renamed or replaced, mid-resize). Measured side by side on the same emulator window: capture went from ~36ms to ~4–5ms per frame, backend CPU from ~8.7% to ~6.9% of a core, and OS file/driver calls from ~1,100 to ~460 per second. Frames are pixel-identical to before, so OCR is unaffected. The session asks Windows for at most ~10 frames a second, so the emulator's frame rate isn't affected (checked at 120 fps). The log notes when the session starts or stops (`capture session: …`).
- **The scanner also stopped listing every window on the desktop each tick:** once the game window is found, it's re-checked directly (still exists, same process, title still matches) instead.

### Changed

- **Tauri 2.12** (Rust crate and npm packages together), with notification, process and updater plugin updates.
- **Security:** rustls 0.23.45 (TLS 1.3 handshake advisory), plus npm dev-dependency advisories (`source-map-js`, `brace-expansion`).
- Fixed the three `react-hooks/exhaustive-deps` lint warnings in History.

---

## [0.4.19] — 2026-10-06

### Fixed

- **The UI used about a quarter of a CPU core during a run, even on a hidden tab.** The app re-rendered every page — including the hidden History and Settings pages and all of their charts — on every scanner tick (about once a second). History and Settings now only re-render when their own data changes, and charts only when their inputs do. Measured side by side during the same run: the UI went from ~23% to ~1% of a core, and its memory from ~385MB to ~207MB.
- **Charts drew far more points than the screen can show.** Charts are now thinned to their actual on-screen width: per pixel, only the highest and lowest point of each line is drawn (plus the endpoints and anything selected), so spikes and dips are preserved exactly. Box-selection still selects every underlying snapshot. Coin/min dots are no longer created at all when they aren't clickable or selected.
- **The run comparison rebuilt its data with a quadratic lookup** — about 12–47ms per rebuild, roughly once a second while a comparison was open. It's now linear, and only rebuilds when the compared data changes. The comparison's coin/min lines no longer animate on each live refresh, matching every other line.
- **WaveTrace kept launching `adb` in the background** — at least 9 times in 40 seconds — from two status checks (the header's save-pull button every 12s, and the hidden Settings page every 15s), each re-reading every device's Android ID with `adb shell`, which also starts a process inside the emulator. Device IDs are now cached (dropped as soon as the device goes offline, and after 5 minutes), Settings only checks while it's open, and the header checks every 60s plus when the window regains focus.
- **Every database query briefly took the database write lock.** Each query opens its own connection, and every connection re-ran the schema migration, including two steps that take the write lock (one added in v0.4.18) — so UI queries could queue behind the scanner's writes. The migration now runs once per database file per launch.

---

## [0.4.18] — 2026-10-06

### Fixed

- **WaveTrace used about a full CPU core for as long as a run was live.** Listing runs (the History table, and the compare view's refresh) computed every run's snapshot count, average coin/min and average Golden Combo caret by grouping the *entire* snapshots table — every run ever recorded — on each call. On a database with 1.3M snapshot rows that was ~350ms and a ~240MB read per call, and the compare view issued it twice per refresh with no time throttle (only the in-flight guard from v0.4.16), so it ran back to back: measured at ~580MB/s of database reads, half of it kernel time. These aggregates are now stored on each run and kept current by database triggers, so listing runs takes ~2ms regardless of history size. Existing runs are backfilled once on first launch (under a second). The compare view's live refresh is also throttled to once per 2.5s like the other History views, and only fetches the unfiltered run list when a compared run is hidden by the table's filter.
- **Typing a run comment could lose characters.** The comment field rendered straight from the runs list, which live reloads replace several times a second during a run; a reload that started before the latest keystroke was saved put older text back under the cursor. The field now keeps its own draft while focused and saves 600ms after you stop typing (or immediately on Enter / leaving the field).

---

## [0.4.17] — 2026-09-15

### Fixed

- **"Follow new run" could silently stop watching for the next run** — it derived which side of the comparison to replace from the compared runs' live `ended_at` status on every render, gated on at least one of them still being ongoing. But the scanner clears its "current run" the instant a run ends, and the *next* run can start anywhere from the same tick up to tens of seconds later (waiting on the game's end-of-run/home screen). If a background refresh landed in that gap and reflected the ended run's `ended_at`, both the outer gate and the derivation flipped false, tearing down the watch before the next run had even started — so the swap that "Follow new run" exists to make just never happened. It now captures which side to watch the moment it first sees an ongoing run, and keeps that until the swap actually occurs or a different comparison is selected.

---

## [0.4.16] — 2026-09-14

### Fixed

- **The app could pin the CPU and briefly freeze right as a run ended and the next began — the real cause, this time.** History's "compare 2 runs" live view (and, less severely, its single-run live view and Dashboard's live view) refreshed on every scanner tick with no check for whether the *previous* refresh had actually finished. Once the database grew large enough that a refresh routinely took longer than the gap between ticks — exactly the case on a database with a million-plus snapshot rows — new calls piled up completely unbounded: confirmed live at 68 simultaneous in-flight requests, each opening its own database connection and OS thread. The last three releases (v0.4.11, v0.4.12, v0.4.15) each fixed a real but smaller contributor on the scanner side; this was the actual mechanism behind "goes crazy and uses a lot of CPU." All three refresh paths now skip a tick rather than stack another request on top of one still running.

---

## [0.4.15] — 2026-09-14

### Fixed

- **The app could pin the CPU and briefly go completely unresponsive right as a run ended and the next began** — desktop toast notifications (run-ended, window-lost, coin-unavailable) called into WinRT's notification APIs directly on the scanner's per-tick thread, and wave-milestone notifications PNG-encoded the full captured frame there too. Neither has a bound on how long it can take, and both sit right on a path that already fires around a run boundary. All of this now runs on background threads, matching how ntfy publishing already worked, so nothing notification-related can stall scanning.

---

## [0.4.14] — 2026-09-13

*Supersedes v0.4.13, which was pulled: a packaging mistake left its Windows/Linux/Microsoft Store builds self-reporting as v0.4.12 (all the fixes below were correctly built in — only the version label was wrong), which could have kept the updater from offering it to anyone already on v0.4.12.*

### Fixed

- **The UI could still hang for a few seconds at a time even after v0.4.12** — most noticeably switching between History and Dashboard mid-run. The database was using SQLite's default rollback journal, where any write blocks every concurrent read (and vice versa) for the whole transaction. With the scanner writing almost continuously and History/compare issuing their own frequent background reads, that meant every one of them could end up queued behind another on a database that had grown past a million snapshot rows. Switched to WAL mode, which lets the scanner's writes and the UI's reads proceed without blocking each other.

---

## [0.4.12] — 2026-09-13

### Fixed

- **The app could look frozen for several seconds at a stretch, especially right as one run ended and the next began** — notification settings were being re-read from a fresh database connection on every single scanner tick (and again on every full-frame poll), the same anti-pattern behind v0.4.11's History fix but on an even hotter path. This starved the scanner's own event loop and any concurrent UI query for the DB. Settings are now cached in memory and only re-read when you actually save them.

---

## [0.4.11] — 2026-09-13

### Fixed

- **A newly started run could stay invisible in History no matter how many times you hit Refresh** — the tray icon's "Resume run" menu state was recomputed by opening a fresh database connection and querying it on every single scanner tick, even while the scanner was running (when the result can't change the menu). Under contention this could stall the scanner for 10–40+ seconds at a stretch and starve History's own refresh queries, which failed silently. That check now only runs while the scanner is stopped.

### Added

- **History's run list keeps an ongoing run's stats live** — duration, final wave, avg coin/min, and snapshot count now keep updating for a run already showing in the table, instead of freezing at whatever they were the moment it started.

---

## [0.4.10] — 2026-09-12

### Added

- **Settings now shows a hint for enabling ADB when no emulator is detected** — BlueStacks 5 (and most other Android emulators) ship with ADB turned off by default, which silently prevents WaveTrace from finding any device. The Game save section now walks through BlueStacks' Advanced settings toggle, including the instance restart it requires, when the emulator isn't showing up.

---

## [0.4.9] — 2026-09-12

### Fixed

- **Game save pull could fail with an ADB "DLL not found" error on every attempt and never recover**, even after WaveTrace redownloaded its ADB tools — a corrupted companion DLL (commonly from antivirus quarantine) was being cached as still working, so the broken copy kept getting reused. WaveTrace now detects this immediately and switches to a working ADB install (or downloads a fresh one) automatically.

---

## [0.4.8] — 2026-09-12

### Added

- **"Follow new run"** in History's comparison panel (on by default) — when the live run in a 2-run comparison ends and a different run starts, the comparison automatically swaps it in instead of going stale. A companion **"vs. previous run"** option pairs the new run against the run that just ended instead of the older reference run.

### Changed

- **Lead/lag band and the Smooth control in the comparison chart now apply to GC activations and wave jumps, not just coin/min.** Lead/lag band no longer requires coin/min to be visible — it follows whichever of coin/min, GC activations, or wave jumps is shown.
- The comparison chart's Smooth dropdown now offers up to 100 points (previously capped at 10) for noisier, longer runs.

---

## [0.4.7] — 2026-09-11

### Added

- **History's filters are now collapsible**, and — along with every chart display toggle (Coin/min, Wave jumps, GC activations, Lead/lag band) on both the Dashboard and History — remember their state across restarts.
- **The runs selected for comparison now persist across restarts** — reopening the app restores the same comparison instead of losing the selection.
- **Compare and single-run charts can be expanded to fill the window** via a new Expand button, for a closer look at dense data.

### Changed

- **Reworked History's toolbar and the comparison panel's controls into icon buttons** that collapse their text label (falling back to a tooltip) once the window is too narrow to show everything labeled, instead of wrapping into ragged multi-line rows or, in the comparison panel, running checkboxes and buttons off the edge of the window entirely.
- The runs table's checkbox column is back to its intended width — a global input style meant for text fields was also matching checkboxes, secretly giving every checkbox in the app an 80px-wide invisible hit area that `table-layout: auto` was expanding into. The Started column also no longer wraps its timestamp across three lines.
- Golden Combo activations, Wave jumps, and Coin/min now use icons matching their in-game look (a gold "C" badge, a skip-forward glyph, and a $ sign) instead of generic chart icons.

### Fixed

- **History didn't show a newly started run until you manually refreshed** — the runs list only reloaded on explicit actions, never on the scanner switching to a new run.
- **The run comparison could silently stop updating, get cleared, or "Compare" could stop responding** while an ongoing run was part of it — its background refresh looked up the compared runs through the table's active filter (so changing the filter could drop them from the comparison), and shared a staleness guard with the explicit "Compare selected" action (so a background refresh tick could make a fresh compare click's own result get silently discarded).
- **Tooltips could render off the top edge of the screen** when a chart was expanded to fill the window; they now flip to show below the control instead when there isn't room above it.

---

## [0.4.6] — 2026-09-07

### Fixed

- **Exporting CSV/ODS from History could freeze the app, or hang indefinitely, on a large run history** — the ODS sheet name for each run was disambiguated by appending "(2)", "(3)", etc. and then truncating the whole result to fit the 31-character sheet-name limit; once many runs shared the same date/type/tier/final-wave label (routine in a big farming history), later disambiguator numbers collapsed onto an already-used truncated string, and the search loop could spin forever chasing a name no truncation would ever produce. Separately, both CSV and ODS export ran synchronously on the UI thread and returned their entire file content through IPC as one large string — which froze the interface even once building the file itself was fast. Exports now build off the UI thread, save straight to the Downloads folder instead of round-tripping file content through the webview, and show a live progress bar so a big export doesn't look stuck.

### Changed

- **Backing up the database** now also writes straight to the Downloads folder instead of round-tripping through the webview, for the same reason as the export fix above.

---

## [0.4.5] — 2026-09-06

### Fixed

- **Coin/min getting stuck at roughly 1/1000th of its real value for the rest of a run** — a coin-rate crop blocked for several consecutive polls (e.g. an overlay sitting over it) OCRs as an explicit "0/min" each time, which can legitimately confirm the tracked rate at zero. Once that happened, the existing suffix-drop recovery and outlier protection both treated "no positive baseline" as nothing to validate against, so the next reading — even one off by an exact 1000x tier-drop misread — confirmed at face value instead of being caught, corrupting the rest of the run's history. The tracker now remembers the last positive confirmed rate through a zero crash and validates against it once real readings resume.

---

## [0.4.4] — 2026-09-03

### Added

- **Sortable columns in History** — the runs list and the run-detail tables (Coin/min, GC activations, Wave skips) now sort by clicking any column header, ascending/descending, with blank values sorted last.

---

## [0.4.3] — 2026-09-03

### Fixed

- **Coin/min dropping to roughly 1/1000th of its real value, then recovering** — once an account's rate crosses into q territory, OCR occasionally reads the digits correctly but drops the suffix letter itself (the glyph is thin and easy to miss). The parser's fallback for a missing suffix assumes "T" — right for most accounts, wrong by exactly one tier once the real rate has grown past it, e.g. a real "1.05q/min" read as "1.05T/min". Confirmed against a real account's log capture that the same misread can recur across several consecutive polls (a systematic glyph-read failure on that particular screen, not one-off noise), which is why the existing debounce protection couldn't reject it on its own. Recovery now happens before a reading ever reaches the debounce logic: a value off from the currently-confirmed rate by very close to an exact power of 1000 is rescaled back immediately.

---

## [0.4.2] — 2026-09-01

### Fixed

- **Farming runs sometimes tagged as dissonance** — the dissonance classification was the only run-tagging signal that committed from a single frame instead of requiring repeated agreement like tier/wave/coin/min already do, and once set it's sticky for the whole run — so one bad read anywhere during a farming run could permanently mislabel it. Now requires 2 consecutive agreeing polls. Also closed a likely source of those bad reads: the game's "Dissonant Echo" lab/menu screen (browsable mid-farm, not a run type) was guarded by matching the literal word "echo", but OCR routinely drops whole words — a dropped "Echo" could combine with an unrelated category word elsewhere on screen into a false dissonance tag.

### Changed

- **Dashboard** now notes that every run is saved automatically and stays viewable in History, next to the chart's snapshot count — several people didn't realize this and were manually screenshotting the chart before assuming it'd be lost.

---

## [0.4.1] — 2026-09-01

### Fixed

- **Coin/min misread as a multi-quadrillion spike, then written into a run's history** — investigation of a real account's scanner logs found OCR occasionally drops the decimal point on the coin-rate crop (e.g. "565.0T" read as "5650T", ~10x too large); the debounce meant to reject exactly this kind of single-frame outlier allowed up to a 50x jump through on just 2 matching frames, and its median window could mix samples from an already-superseded misread into the next reading's confirmation. Tightened the outlier band and scoped the median to the current reading's own streak. Separately, a static floor was rejecting genuine coin rates from 1q up to 30q/min as presumed misreads of the total balance — real accounts legitimately sustain rates in that range — so that floor is gone in favor of the same history-aware check. A stat unrelated to the coin balance (e.g. a "Defense Absolute" value on the Utility Upgrades overlay) could also get picked up as the balance when no `/min` or coin-icon line was present; that fallback no longer guesses on those panels.

### Changed

- **Settings save button** was at the bottom of a long scrolling page and easy to miss, so edits got silently lost. Settings now autosave (debounced) as you change them, with a small "Saving…/Saved" indicator pinned to the top of the panel instead of a button at the bottom.
- **History's coin/min outlier filter** (Below/Above) now accepts the same game-style shorthand it displays — `600T`, `1.5q`, `2Q` — instead of requiring the full number written out.

---

## [0.4.0] — 2026-08-26

### Added

- **Phone (ADB) capture source** — Settings → Capture source can now target a phone connected over USB instead of a PC window, so a run played on a real device can be monitored without an emulator. Pick "Phone (ADB)", select the device, and it reads wave, tier, coin rate, and Golden Combo the same way window capture does — no app install needed on the phone. Capture and OCR run concurrently, so the scanner samples the phone about as often as it samples a PC window despite each phone screenshot costing more to pull and read.

### Fixed

- **Golden Combo toasts went unread far more often than they should have, especially deep into a run** — the gate meant to skip battlefield-effects noise before attempting to read a Golden Combo toast was tuned against an easier, less visually loaded screen than what a heavily-upgraded late-game run actually shows. At that point it was silently discarding on the order of a third to nearly half of genuine toast reads before OCR ever ran on them — on the existing PC-window path too, not only the new phone one; it was just masked in aggregate data by a lot of easier, earlier-run samples. Raised, and unified across both capture sources.
- **Golden Combo's multiplier often recorded as missing even when the chance and activation count were read fine** — the multiplier sits at the end of the toast text, more exposed to a partial OCR miss than the fields before it, and once a wave's snapshot was saved with no successful read, that miss was permanent for that wave — even when a nearby poll just outside that wave's own window had already read it correctly. It's now recovered from that already-successful read when the activation count matches, instead of being lost.

---

## [0.3.15] — 2026-08-25

### Fixed

- **ADB save-pull got permanently stuck on a broken `adb.exe`** — WaveTrace only checked that `adb.exe` and its companion DLLs existed as files before trusting a copy, so a copy left non-functional by antivirus (DLL content quarantined/corrupted in place rather than deleted) or otherwise broken would still be picked and reused indefinitely — even after installing a working `adb` elsewhere (e.g. via `winget install --id Google.PlatformTools`) — since the working tree scan already stopped at the first "usable-looking" candidate. WaveTrace now actually runs `adb version` to confirm a candidate works before trusting it, so a broken copy is correctly skipped in favor of the next candidate or a fresh self-repair download. Also: adb failures with no output now include the process exit code instead of a bare "failed" message, for easier diagnosis.

---

## [0.3.13] — 2026-08-25

### Fixed

- **Console window flashing repeatedly, blocking the app** — A regression in 0.3.12's stricter ADB validation could make WaveTrace fall back to a `where adb` lookup on every 12-second game-save-status poll, and that lookup was missing a flag to keep it hidden — so a console window flashed on screen every few seconds, over and over, making the app unusable for anyone without a working `adb.exe` on hand. Fixed, along with the same missing flag on two other Windows shell-out helpers (open link, reveal in file manager).

---

## [0.3.12] — 2026-08-25

### Fixed

- **"AdbWinApi.dll was not found" system dialog** — A stray or antivirus-stripped `adb.exe` missing its companion DLLs could get picked over a working copy, and Windows would pop a blocking system error dialog every time WaveTrace relaunched it (e.g. the periodic game-save status check). ADB candidates are now validated for their companion DLLs before use, so a broken copy is skipped in favor of a working one or a fresh download, and the OS's default DLL-load error dialog is suppressed so any remaining failure surfaces as a normal in-app error instead.

---

## [0.3.11] — 2026-08-24

### Added

- **Preferred emulator picker for game save pull** — Settings → Game save can now list devices reachable via ADB and pick one to pull from, instead of relying on the emulator's ADB port alone. Matching prefers a stable per-instance fingerprint (Android ID, or AVD name for the stock Android Emulator) over the raw port, so the right emulator is still found even if you start multiple emulators in a different order than last time.

---

## [0.3.10] — 2026-08-20

### Added

- **Desktop notifications get the wave-milestone image too** — the game window + Dashboard chart (or History run comparison) that phone alerts already attach now shows on the desktop notification as well, via a new **Attach game screenshot to desktop notifications** toggle in Settings (on by default).

### Fixed

- **Wave-milestone screenshots stealing focus** — capturing the Dashboard/History chart for a wave-milestone alert needed the window unminimized (a minimized window's viewport collapses to 0×0), but it also called `SetForegroundWindow`, yanking focus and bringing WaveTrace to the front over whatever you were doing. It now only restores visibility, not focus.
- **"Account already open" looked like a crash** — opening a second window bound to an account that's already running still shows the same message, but no longer exits with a failure code — it's an expected condition, not a startup error.
- **Settings → Preview window needed a save first** — a freshly created account (or any unsaved window selection) had nothing saved to preview against and errored, even though the form already showed an auto-detected window. Preview now uses whatever's currently selected on screen, saved or not.

---

## [0.3.9] — 2026-08-19

### Fixed

- **History compare graph flipping between run selections** — clicking "Compare selected" after changing which runs were checked (e.g. comparing runs 1–3, then unchecking one and comparing again) could show a stale comparison: each click fetches chart data independently, and if an earlier click's fetch happened to resolve after a later click's, it silently overwrote the newer result. Only the most recently issued comparison can now update the chart.

---

## [0.3.8] — 2026-08-18

### Fixed

- **Scanner log write overhead** — every poll tick (about once a second, for as long as a run lasts) re-ran a one-time log-file migration check involving a dozen-plus disk lookups, instead of running it once per app launch. Long farming sessions were doing this needless work continuously in the background.
- **Dashboard/History chart refresh cost grew with run length** — refreshing the live chart during an active run re-read the entire snapshot history from the database twice (once for the chart points, again just to find +1 wave-jump markers), so the cost of every refresh grew the longer a run went on. It's now read once per refresh.

---

## [0.3.7] — 2026-08-16

### Added

- **Accounts** — add, color, rename, delete, and switch Tower logins. Each account has its own settings, target window, and run history. The header shows the active account's color (window title, top bar, and icon stripe match). **New window** starts a second WaveTrace instance so two accounts can be monitored at once; the same account cannot be open twice.

---

## [0.3.6] — 2026-08-10

### Fixed

- **Golden Combo miss when Exit Battle isn't on screen** — the fallback toast corridor sat high on the HUD (`y≈0.14`) while live Exit Battle locks sit ~0.35, so the band barely touched the toast and unanchored GC polls (cold start, folded menu with no prior lock, Exit line misread) had ~0% hits. The fallback now uses the same geometry as a typical Exit lock.
- **Flaky debug-package test on Linux CI** — parallel tests opening the app database could fail with `database is locked`; connections now wait up to 5s and the debug-package tests serialize.

---

## [0.3.5] — 2026-08-10

### Fixed

- **Scanning stopped seconds into a run on wide game windows** — the Golden Combo band is upscaled for OCR up to a 1000px cap, and capping it crashed instead for any crop already wider than that, i.e. every target window wider than ~1100px (a 1920px-wide emulator gives a 1728px band). The crash hit as soon as the toast corridor held a plausible amount of yellow, killing the scanner thread mid-run: polling stopped, the app kept reporting "scanning" over the last values it read, and pressing New run bought another few seconds. Wide bands are now OCR'd at their own size.
- **A crashing frame no longer stops the run** — a panic while processing one frame is logged and that frame is skipped, instead of unwinding the poll loop. If the scanner thread does end for any reason, the app now reports it as stopped rather than leaving a scanner that looks live and refuses to restart.
- **Settings OCR probe could take the app down** — a panic during the one-shot probe unwound into the Tauri event loop, which aborts the process (the app vanished and restarted); it is now reported as a failed probe.

---

## [0.3.4] — 2026-08-10

### Added

- **App version on every log line** — a support log routinely spans several builds (an update mid-session, or a tester going back to an older version); lines now carry `v0.3.4` so it's clear which build produced them.
- **"Not capturing" banner** — while a run is scanning but the game window can't be captured, the app says so instead of leaving the last read tier/wave/coin on screen looking live, and reports how long it has been that way. A minimized game window and an unresponsive screen capture each get their own status.
- **Panics reach the log** — a panicking background thread wrote to stderr, which a windowed build discards, so a scanner thread that died left no trace at all and the only symptom was "it stopped collecting data".
- **Stall watchdog** — a second thread reports which step of the poll loop stopped returning (capturing, OCR, state machine, database, notifications, UI event) instead of leaving a log that is indistinguishable from the app not running.

### Fixed

- **Scanner wedged by a hung screen capture** — window capture now runs on a helper thread with a 5s deadline, so a capture call that never returns no longer stops the scanner for good. Previously polling stopped dead seconds after starting a run while the app kept reporting "scanning", and only pressing New run again brought it back.
- **Silent capture outages** — polls that produced no frame were skipped without a log line, so an outage of any length was indistinguishable in the log from the app not running. The scanner now logs why capture is unavailable (window missing, minimized, enumeration failure, capture failure), restates it every minute, logs recovery with the outage duration, and records the raw OS state (visible/minimized/cloaked/rect) of any window matching the target title. Debug packages carry the same detail in `target-window.json`.
- **App screenshots in debug packages** — the window list used for game capture excludes our own process, so the app window was never in it and a title search matched anything mentioning "WaveTrace" (a File Explorer window open on the install folder, a browser on the releases page) — that unrelated window got captured instead. The app window is now located through its own on-screen rect.

---

## [0.3.3] — 2026-08-10

### Added

- **Chart Coin/min toggle** — Dashboard, History, and compare charts can hide the coin/min series the same way as wave jumps and GC activations (lead/lag band follows coin visibility).

---

## [0.3.2] — 2026-08-10

### Fixed

- **Empty OCR after Stop → New run** — WinRT/`OcrEngine` were process-global, so a restarted scanner thread skipped `RoInitialize` and reused a dead thread’s engine. Capture/preview still looked correct while every poll returned `lines=[]` and **Coin rate unavailable**.
- **Debug package from Settings** — switching back to the Settings tab no longer hangs screenshot capture (`Timed out waiting for the UI to switch tabs`); window capture is more tolerant when the game is in front.
- **Scanner stall on hung OCR** — Windows OCR recognize calls time out and cancel on the scanner thread instead of blocking forever.

---

## [0.3.1] — 2026-08-10

### Fixed

- **Startup freeze** — History `list_runs` and other mount-time DB/ADB work run off the UI thread; run averages use one snapshots aggregate instead of per-run correlated scans (could hitch after Golden Combo landed on large DBs).

---

## [0.3.0] — 2026-08-09

### Added

- **Golden Combo tracking** — reads the in-game toast and shows chance, activations (`^N`), and bonus on the live Dashboard; saves them per wave in History (editable table, chart series, run average, CSV/ODS export). Charts can toggle GC activations and wave jumps; History compare can overlay GC like wave jumps. Samples the toast more often between full HUD reads.

### Fixed

- **Wave jump display** — chart, History, and the live **Wave jump** stat use the observed wave increment for skip events (same as `+1` jumps). Banner OCR `×N` no longer replaces the jump size when it differs by ±1.
- **History live tables** — coin/min and Golden Combo tables refresh while an open run is selected.

### Changed

- **History compare** — wave jumps and GC activations overlays are off by default; **10 pts** smoothing and **lead/lag band** are on by default (when comparing exactly two runs).

---

## [0.2.45] — 2026-08-09

### Added

- **Discord support link** — header control after Settings (official Discord mark + label) opens the WaveTrace Discord channel; also listed in the README and privacy contact.

### Fixed

- **Defense dissonance icon detection** — HUD purple matching used a single bounding box of all purple pixels; defense screens include extra purple UI that inflated the crop past size limits. Connected-component blob picking restores defense (and keeps the other kinds working).

### Changed

- **Code cleanup** — removed unused Tauri commands/API wrappers and ntfy helpers, tightened Settings types, fixed History compare clear, and pruned shipped items from the future-capabilities doc.

---

## [0.2.44] — 2026-08-07

### Added

- **Game save options** — choose overwrite vs timestamped `playerInfo.dat`, custom save folder, and auto-pull on an interval (writes only when content hash changes; hides the header button while auto-pull is on).

### Fixed

- **Game save settings** — header button visibility updates immediately after Save.

---

## [0.2.43] — 2026-08-07

### Added

- **Download game save** — header button (when an emulator is reachable via ADB) pulls `playerInfo.dat` to Downloads. WaveTrace auto-manages Android platform-tools; Settings → Game save toggles the feature and optional ADB port.

---

## [0.2.42] — 2026-08-06

### Fixed

- **Coin/min unavailable alerts** — the optional N-second phone/desktop warning now also covers sustained unreadable OCR (crash, black screen, game minimized inside the emulator) and a missing game window during an active run, not only the total-coins HUD.

---

## [0.2.41] — 2026-07-24

### Added

- **Chart screenshots on wave milestone ntfy** — when Attach game capture is on, phone alerts include the game frame plus the Dashboard (or History compare) coin/min chart, captured after briefly focusing the app window.
- **Compare lead/lag shading** — two-run History compare fills the gap between newer and older coin/min series (green ahead / red behind).

### Fixed

- **Dissonance false positives** — utility upgrades and enemy health/attack workshop lines no longer tag a farming run as dissonance.

---

## [0.2.40] — 2026-07-22

### Added

- **PC shutdown/restart alerts** — best-effort phone/desktop notification when Windows is about to shut down or restart (e.g. updates). Toggle in Settings → Notifications → System (on by default).

### Changed

- **In-app error toasts** — replace blocking browser `alert()` with dismissible toasts (errors still logged to `wavetrace.log`).
- **In-app confirm dialogs** — History delete/combine actions and Settings backup restore use styled modals instead of browser `confirm()`.

---

## [0.2.39] — 2026-07-21

### Added

- **Event mission complete notifications** — desktop and ntfy alerts when OCR sees `EVENT MISSION COMPLETED` during a run (e.g. Stun 50,000 enemies…). Toggle in Settings → Notifications → In-game popups (on by default).
- **Desktop notifications toggle** — Settings → Notifications → Delivery can disable OS alerts while keeping ntfy phone alerts.
- **ntfy rate-limit warning** — HTTP 429 responses show a dismissible callout in Settings with guidance to reduce notification frequency (wave milestones, screenshots).

### Changed

- **Settings notifications layout** — split Background vs Notifications; grouped event toggles (run tracking, scanner health, in-game popups) with one-line descriptions; Delivery section separates desktop and phone channels.

---

## [0.2.38] — 2026-07-20

### Added

- **Lab research complete notifications** — desktop and ntfy alerts when OCR sees `Research Complete:` (e.g. `Starting Cash Lv.33`). Toggle in Settings → Background (on by default).
- **Coin/min unavailable alert** — optional notification after the game shows total coins instead of coins/min for a configurable number of seconds (same condition as the dashboard warning). Set the threshold in Settings → Background; leave empty to disable.

---

## [0.2.37] — 2026-07-19

### Fixed

- **ntfy wave-milestone flood** — resuming a run or catching up after a long pause no longer spams phone alerts for every missed milestone; milestone state is seeded from the last saved wave on resume, and at most one milestone alert is sent per snapshot.

---

## [0.2.36] — 2026-07-19

### Fixed

- **Wave milestone notifications** — phone/desktop alerts fire when a wave skip crosses a milestone (e.g. notify at 1,000 even if the snapshot lands on wave 1,003), not only on exact multiples.
- **Debug package on Windows** — Explorer opens reliably for log folder and generated zip (quoted paths); package still builds when screenshots fail.
- **Coin/min OCR on high-tier q rates** — `@ 58q/min` style rates on dissonance upgrade screens parse correctly again.

### Changed

- **Debug package contents** — zip now includes redacted settings, live scanner state, target-window OCR probe (configured + resolved target, tier/wave/coin, sample OCR lines, thumbnail capture), database summary (recent runs), visible window list, paths, and up to three log tails (8 MiB each).

---

## [0.2.35] — 2026-07-18

### Added

- **Phone notifications via ntfy** — Settings → Background can mirror run-ended, window-lost, and wave-milestone alerts to an [ntfy](https://ntfy.sh) topic on your phone. Enter a private topic (or full URL), enable the toggle, and use **Send test notification** to verify. Run-ended and wave-milestone ntfy messages include stats and can attach the game-window capture frame that was OCR'd for that poll (toggle **Attach game capture**; JPEG-compressed to stay under ntfy.sh size limits).
- **Dissonance run types** — runs are tagged as Attack, Defense, Utility, or Ultimate Weapons dissonance (in addition to farming and tournament). Detection uses the purple workshop icons beside Tier/Wave (sword, shield, star, triangle) with OCR text as a fallback.
- **Editable run type in History** — change a run's type from the History table dropdown (e.g. to fix a mis-tagged run).
- **Open log folder** — Settings → Advanced → **Open log folder** reveals `wavetrace.log` in Explorer (or the logs directory if the file does not exist yet).
- **UI errors in app log** — alerts and inline error messages from the UI are appended to `wavetrace.log` with a `[UI:…]` prefix for easier support debugging.
- **Debugging package** — Settings → Advanced → **Generate debugging package** saves a zip with `wavetrace.log`, system info, and screenshots of the Dashboard, History, and Settings tabs to your Downloads folder and opens Explorer with the file selected.

### Changed

- **History chart select mode** — single-run charts are view-only until **Select mode** is enabled; snapshot/skip rectangle selection and deletion are unchanged in the tables. Compare overlay wave skips are hidden by default (**Show wave jumps**).
- **Tab state preserved** — Dashboard, History, and Settings stay mounted when switching tabs so comparisons, filters, and selections survive tab changes.
- **Settings backup paths** — database and log paths now reflect Microsoft Store vs direct Windows/Mac installs.
- **App log file** — diagnostic log renamed from `scanner.log` to `wavetrace.log` (existing files are migrated on first access).

### Fixed

- **Settings external links** — ntfy help and other `https://` links open in the system browser (Tauri webviews do not navigate to external URLs).
- **ntfy attachment size** — optional screenshot toggle, JPEG compression under ntfy.sh limits, and a warning when wave-milestone notifications with images are more frequent than recommended (~every 1000 waves).
- **Settings layout** — remove duplicate body scrollbar on the settings page; embedded changelog keeps a bounded scroll area in Advanced.
- **New run on dissonance** — manual **New run** preserves dissonance/tournament hints and avoids WinRT OCR on the UI thread (fixes `RoInitialize` errors).

---

## [0.2.34] — 2026-06-29

### Changed

- **macOS Screen Recording guidance** — Settings and README now explain that ad-hoc-signed auto-updates can leave a stale macOS privacy entry. Users can recover by removing/re-adding WaveTrace in Screen Recording or running `tccutil reset ScreenCapture com.wavetrace.app`.
- **Region-based OCR** — implemented for macOS/Linux, full-frame Windows OCR remain on Windows.

---

## [0.2.33] — 2026-06-29

### Fixed

- **macOS empty chart / no data recorded** — the macOS OCR path now ships the high-accuracy `tessdata_best` model (was `tessdata_fast`) and preprocesses frames (grayscale, upscale of small phone-mirroring captures, contrast stretch) before Tesseract. The fast model garbled the HUD's Wave and coin/min fields (e.g. `Wave 20` → `Meve20`, `40.9T/min` → `TMIAS`), so the parser saw no wave/coin, no snapshots were stored, and the dashboard chart stayed on "No data yet" even though capture and the database were working.
- **Target window selection** — picking a window in Settings now captures that exact window by title (and app name), persisted across restarts. Title-substring normalization and emulator/browser heuristics apply only to auto-detect when no window was chosen (e.g. first run without visiting Settings).

---

## [0.2.32] — 2026-06-28

### Fixed

- **macOS window list empty** — request the **Screen Recording** permission on first launch and surface a Settings callout (with buttons to open the Screen Recording pane and recheck) when it's missing. Without the permission macOS returns empty window titles, so the target-window picker came up blank and capture couldn't read the game.
- **macOS DMG CI** — stage the DMG contents inside the build output dir instead of `$TMPDIR` and retry `hdiutil create` with backoff, to avoid intermittent `hdiutil: create failed - Resource busy` (Spotlight indexing race) seen on the Intel runner.

---

## [0.2.31] — 2026-06-28

### Changed

- **macOS DMG** — the disk image now includes an `/Applications` shortcut next to the app, so users get the standard drag-to-install layout instead of a bare `WaveTrace.app`.

---

## [0.2.30] — 2026-06-28

### Fixed

- **macOS launch failure** ([#4](https://github.com/sbrants/wavetrace/issues/4)) — re-sign the app bundle inside-out (each bundled dylib, then the executable, then the `.app`) after `install_name_tool` rewrites, instead of a single best-effort `codesign --deep` whose errors were swallowed. Stale ad-hoc signatures made Apple Silicon kill the app at launch. Signing now fails the build loudly and verifies with `codesign --verify --deep --strict`.

---

## [0.2.29] — 2026-06-28

### Changed

- **Chart sampling** — wave skips and snapshots are now sampled independently for the chart; `+1` jump markers are derived from the full snapshot series instead of the downsampled points, and both chart caps were raised to 5000 points so long runs show more detail

### Fixed

- **Screen capture after emulator restart** — a reused OS window handle no longer causes WaveTrace to capture and OCR the wrong window; the cached window is re-validated by title, so snapshots keep recording after the emulator is closed and reopened

---

## [0.2.28] — 2026-06-28

### Changed

- **Release CI** — `v*` tags must point to a commit on `main` before the Release workflow publishes assets
- **Chart downsampling** — server-side chart payload limit raised from 200 to 1000 points
- **Compare mode** — initial compare load uses chart-safe downsampled snapshots (same as live refresh)
- **Settings** — Background and Backup & restore now use the standard section styling; advanced toggle moved to the bottom and relabeled **Show advanced settings**

### Fixed

- **Compare mode** — comparing long runs no longer loads every snapshot into the WebView on first open

---

## [0.2.27] — 2026-06-27

### Added

- **Compare chart** — **Wave jumps** checkbox to hide the skip/jump overlay when comparing runs (absolute wave axis only)

---

## [0.2.26] — 2026-06-27

### Added

- **Contributor docs** — MIT [LICENSE](LICENSE), [CONTRIBUTING.md](CONTRIBUTING.md), [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md), [SECURITY.md](SECURITY.md), issue/PR templates, PR CI workflow, Dependabot
- **README** — badges and quick start for open-source contributors

### Changed

- **Dependabot** — group npm/Cargo minor and patch updates; ignore major bumps for manual review
- **Rust** — `tauri` 2.11.2 → 2.11.3, `tauri-build` 2.6.2 → 2.6.3, `uuid` 1.23.3 → 1.23.4
- **npm** — `@tauri-apps/api` 2.11.1, `@tauri-apps/cli` 2.11.2 → 2.11.3
- **GitHub Actions** — `actions/checkout` 4 → 7, `actions/setup-node` 4 → 6, `softprops/action-gh-release` 2 → 3

### Fixed

- **WebView out-of-memory on long runs** — dashboard and History no longer load every snapshot into the chart UI on each scanner tick; snapshots are downsampled server-side (200 points), live chart refresh is throttled, and a Reload button appears if the UI renderer crashes
- **Anchor-crop OCR** — `@ 3.48T`-style lines without `/min` parse as coin/min again (not total balance)
- **State machine snapshots** — wave-1 auto-start no longer clears debounced coin rate; spike misreads no longer flash on the dashboard before confirmation
- **CI** — retry Store MSIX build on flaky `crates.io` downloads

---

## [0.2.25] — 2026-06-26

### Added

- **Wave jump UX** — dashboard **Wave jump** stat shows `1` during normal play or `×N` / a larger value when a skip was detected; chart second axis and tooltips use **Wave jump** / **Jump** labels
- **Chart normal jumps** — plots `+1` between consecutive snapshots; larger values only when a recorded skip exists at that wave
- **`skip_multiplier` column** — stores banner `×N` separately from observed wave increment (`skipped_count`) for display vs analytics
- **`skipDisplay.ts`** — shared formatting for dashboard, chart, and History
- **Docs — skips vs jumps** — [Goal.md](Goal.md#skips-vs-jumps) and README explain wave jump vs wave skip

### Changed

- **Coin-rate warning** — compact header pill instead of a full-width banner (no layout shift); stat cards reserve hint row height for **last known** on Coin/min
- **History** — skip table column **Wave jump** shows plain numbers (banner multiplier when stored)

### Fixed

- **Capture gaps** — chart no longer plots false multi-wave jumps after scanner downtime or missed OCR

---

## [0.2.24] — 2026-06-26

### Added

- **Accessibility (phases A & B)** — focus-visible rings, live regions for scanner/warnings/updates, `aria-current` nav, sortable History headers with `aria-sort`, labeled filters and Settings fieldsets, scanner log labels; `eslint-plugin-jsx-a11y`; roadmap for phases C–E in `docs/accessibility.md`
- **Skip vs coin/min analytics** — History panel: Pearson correlation by lag, median % change after skips, breakdown by skip size (coin/min > 0.1T)
- **Offline analysis script** — `scripts/analyze_skip_coin.py` against `%APPDATA%\wavetrace\wavetrace.db`
- **Dev builds** — orange-bordered taskbar/tray icon and **WaveTrace (Dev)** window title

### Fixed

- **Intro Sprint wave skips** — trust multi-wave jumps when banner `xN` is missing or OCR'd ±1 off (e.g. x9 vs +10); fast debounce baseline; more banner typos (`Wave Skived`, etc.)

---

## [0.2.23] — 2026-06-13

### Added

- **Dashboard** — live **Waves skipped** stat (most recent skip count in the current run)
- **Scanner log rotation** — rotate `scanner.log` at 20 MiB; keep `scanner.log` + `.1`…`.9` (~200 MiB on disk)

### Fixed

- **Wave skip detection** — correlate `skipped_count` to actual wave increment; banner `×N` must match multi-wave jumps; lone banner only with `+1`
- **Resume false skips** — catch-up grace after resume; always re-sync wave from DB on resume so waves played while stopped are not counted as skips
- **CI** — retry Arch release build on flaky `crates.io` downloads (`CARGO_NET_RETRY`, up to 3 attempts)

---

## [0.2.22] — 2026-06-22

### Added

- **Wave skips** — detect in-game “Wave Skipped!” (with or without `×N`), store per run, and plot on a second Y-axis (line chart)
- **History** — select/delete wave skips separately from coin/min snapshots; clear selection; chart click/drag selection for snapshots

### Fixed

- **Single-wave skips** — latch banner across polls so `×1` skips (no multiplier) match when the wave number updates after the banner
- **Skip chart** — line returns to 0 between skip events; dots only in History edit mode

---

## [0.2.21] — 2026-06-21

### Fixed

- **CI** — TypeScript null check in History live-refresh guard (`selected` possibly null)

---

## [0.2.20] — 2026-06-21

### Added

- **History live charts** — compare view and single-run detail auto-refresh while a run is ongoing (poll + scanner events)

### Fixed

- **History selection** — snapshot picks for deletion no longer clear or jump on live refresh

---

## [0.2.19] — 2026-06-20

### Fixed

- **macOS launch crash** — rewrite `@rpath` references between bundled Frameworks dylibs to `@loader_path`; verify no Homebrew/`@rpath` deps remain at bundle time

---

## [0.2.18] — 2026-06-20

### Fixed

- **macOS launch crash** — bundle all Homebrew dylib dependencies (e.g. `libarchive`) into the app, not only Tesseract/Leptonica

---

## [0.2.17] — 2026-06-13

### Fixed

- **macOS CI** — fix bash quoting syntax error in `bundle-macos-deps.sh` (exit code 2)

---

## [0.2.16] — 2026-06-13

### Fixed

- **macOS CI** — simplify Tesseract bundling (always fetch tessdata, drop pipefail/dylib hard-fail)

---

## [0.2.15] — 2026-06-13

### Fixed

- **macOS CI** — download `eng.traineddata` when Homebrew omits it; detect app binary via Mach-O `file` probe

---

## [0.2.14] — 2026-06-13

### Fixed

- **macOS CI** — broaden Homebrew tessdata/dylib discovery and only require dylibs when the binary links them dynamically

---

## [0.2.13] — 2026-06-13

### Fixed

- **macOS CI** — rewrite Tesseract bundling without `dylibbundler` / fragile `find -perm`; manual dylib copy with safer `otool` handling

---

## [0.2.12] — 2026-06-13

### Fixed

- **macOS CI** — replace `find -perm +111` (illegal on BSD/macOS runners, exit code 2) with direct binary detection in `bundle-macos-deps.sh`

---

## [0.2.11] — 2026-06-13

### Added

- **macOS auto-update** — signed `.app.tar.gz` updater bundles for Apple Silicon and Intel; CI publishes unified `latest.json` for all platforms

### Changed

- Release CI assembles `latest.json` in a single job (avoids parallel upload races on Windows/Linux/macOS)

---

## [0.2.10] — 2026-06-19

### Fixed

- **macOS CI** — bundle Tesseract from correct Homebrew `share/tessdata` path; build Intel DMG on `macos-15-intel` instead of cross-compiling on arm64

---

## [0.2.9] — 2026-06-18

### Added

- **macOS builds** — Apple Silicon (`aarch64`) and Intel (`x86_64`) DMGs via CI; Tesseract OCR bundled in the app
- Screen Recording permission string and macOS entitlements for window capture
- `npm run tauri:macos:build` / `scripts/build-macos.sh` for local Mac builds

### Notes

- macOS DMGs are ad-hoc signed in CI; Gatekeeper may require right-click → Open until Developer ID notarization is configured
- In-app auto-update on macOS is not enabled yet (download new DMG from GitHub Releases)

---

## [0.2.8] — 2026-06-18

### Fixed

- **Microsoft Store** — Settings no longer labels Store installs as a dev build; shows Store-specific update guidance instead

---

## [0.2.7] — 2026-06-18

### Added

- **Local backup & restore** — export/import full database as a zip (Settings → Backup & restore); safety copy before restore
- **Header Exit** — quit completely when close-to-tray is enabled (next to scan controls)

---

## [0.2.6] — 2026-06-18

### Added

- **System tray** — icon with scanner status tooltip; menu for Show, New run, Resume, Stop, Quit
- **Close to tray** — closing the window hides to the tray (optional in Settings)
- **Desktop notifications** — run ended, game window lost, optional wave milestones (Settings → Background)
- [docs/future-capabilities.md](docs/future-capabilities.md) — roadmap reference for later releases

### Fixed

- Vite dev server esbuild target (`es2022`) so Recharts/d3 pre-bundling works with `tauri dev`

---

## [0.2.4] — 2026-06-15

### Added

- Reference game-mode fixtures committed (`fixtures/reference.json` + edge-case PNGs)
- `total_coin_2.png` in OCR regression suite

### Fixed

- `total_coin` detection when `/min` is absent (bare balance lines like `2.72q`)
- Corpus tests fail on missing capture PNGs instead of skipping them

### Changed

- All `fixtures/` paths removed from `.gitignore` — new fixture files are tracked automatically

---

## [0.2.3] — 2026-06-14

### Added

- OCR regression corpus in `fixtures/captured/` (live captures + `manifest.json` labels)

### Changed

- GitHub repo renamed to [`sbrants/wavetrace`](https://github.com/sbrants/wavetrace); updater endpoint updated
- Settings: polling interval and scanner log behind **Advanced** checkbox
- README refresh (repo links, corpus workflow, current UI)

### Removed

- Legacy `fixtures/expected.json` and seeded-corpus tooling

### Fixed

- Slimmer Rust deps: drop unused `tray-icon`, PNG-only `image`, `pollster` instead of `futures`
- Minor clippy cleanups

---

## [0.2.2] — 2026-06-14

### Fixed

- Release CI: correct Arch updater config path for `tauri build`

---

## [0.2.1] — 2026-06-14

### Added

- Embedded changelog in Settings (bundled from `CHANGELOG.md`)

### Fixed

- Release CI: run `npm ci` before `tauri-action` (Tauri CLI was missing on runners)
- Release CI: Arch job skips updater signing (raw binary only; AppImage handles Linux updates)

---

## [0.2.0] — 2026-06-14

### Added

- In-app auto-update (Windows NSIS, Linux AppImage) via GitHub Releases
- Settings → **Check for updates**; startup banner when a newer version exists
- Unified **Release** GitHub Actions workflow with signed `latest.json`

---

## [0.1.2] — 2026-06-14

First successful **Linux release** on GitHub Actions.

### Added

- **Linux downloads** on GitHub Releases: AppImage (Ubuntu 24.04 build) and Arch `x86_64` binary
- Arch packaging: `packaging/arch/PKGBUILD` and `scripts/build-arch.sh`

### Fixed

- AppImage CI: use Ubuntu 24.04 (PipeWire 1.0+ required by `xcap` / `libspa`)
- AppImage CI: add `lld` and `libgbm-dev` for Linux link step
- Arch CI: install `clang` so `bindgen` can find `libclang`

---

## [0.1.1] — 2026-06-14

### Fixed

- Linux CI: install `libpipewire-0.3-dev` and `libspa-0.2-dev` (required by `xcap` on Linux)

---

## [0.1.0] — 2026-06-14

First public release of **WaveTrace** — automatic per-wave tracker for *The Tower*.

### Added

- **Scanner** — watches the game/emulator window, OCRs Tier / Wave / Coin-per-minute, records a snapshot on each wave advance
- **Dashboard** — live HUD values and coin/min vs wave chart
- **History** — past runs with sorting, tier/wave/run-type filters, and **date range** filter
- **Resume run** — continue the last open run after stopping the scanner
- **Outlier cleanup** — delete bad snapshots from History (OCR glitches or manual mistakes)
- **Export** — filtered **CSV** (snapshots) and **ODS workbook** (runs + snapshots tables)
- **Chart screenshots** — copy or download PNG from Dashboard and History charts
- **Scanner log viewer** in Settings — tail `%APPDATA%/wavetrace/logs/scanner.log`
- **Run types** — farming vs tournament (`Tier N+`) tagging and filtering
- **Game mode warnings** — banner when the game shows total coin balance instead of `/min`
- **OCR regression corpus** — bundled and live-captured fixtures under `fixtures/captured/`
- **Linux OCR** — Tesseract on non-Windows (Windows uses built-in `Windows.Media.Ocr`)
- **Rebrand** to WaveTrace with oscilloscope icon; app data migrates from `towerrun/` → `wavewatch/` → `wavetrace/`

### Changed

- OCR pipeline uses full-frame scan + line classification (removed anchor/region templates)
- Settings UI simplified (removed in-app OCR test capture)

### Fixed

- Release webview loads correctly (`base: "./"` in Vite config for Tauri bundles)
