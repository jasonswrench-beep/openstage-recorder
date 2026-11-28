# OpenStage Recorder

[Roadmap & Feature Requests](https://app.productbridge.io/widget/784db895-cb64-45f4-9bde-4645df4aa083?tab=roadmap)

A light, free screen recorder for Windows. Apache-2.0.

You pick what to record: an app (one window), a screen, or part of a screen. It records your microphone and the computer's sound, and the webcam if you choose. A simple editor lets you cut the recording up, add transitions, blur part of the picture, zoom in, and highlight the cursor. It saves an MP4. Captions are made outside the program to start with.

It has no courses, slides, quizzes or publishing. It is its own product, made by the OpenStage Author project. The recorder that sits inside OpenStage Author is called OpenScreen; this one is OpenStage Recorder.

## Where this stands

**The app is written for everything in the first scope, and has been tried on Windows only as far as the Record screen.** The recording engine and the editing parts were taken from OpenStage Author. On top of them there is a window (`app/`) with the Record screen (choose an app, a screen or part of a screen, start, pause, mark, stop) and an editing screen for a recording (cut, transitions, blur, cover, zoom, text and shapes, where the webcam sits, balance of your voice and the computer's sound, save, make an MP4 that says plainly it has no captions, make only the sound as a WAV file, save one picture of the video as a PNG, and show where the mouse pointer is in a video or picture when the recording noted the mouse). The sound file, the picture and the pointer have been checked by unit tests and in a browser with a pretend recorder, and the recorder's side was tried on a made-up project; none of the three has been run from the window on Windows, and nobody has listened to a sound file or looked at a picture made this way. The window was run once on a Windows computer (2026-10-23), where it made a real 13.6 second recording of a screen, a microphone and the computer's sound. **The editing screen and the video maker have not been run on Windows**, only in a browser against a pretend recorder. No screen reader has been used on any of it.

| Part | What it is | State |
|---|---|---|
| `capture/` | The recording program (`openstage-capture`), the exporter, the Windows parts, the double-click test scripts and the rule checker. Rust | Run on a Windows computer in OpenStage's work; see `capture/README.md` for exactly what passed |
| `capture-edit/` | The edit model: clips, trim, split, join, transitions, blur, zoom, undo and redo, in plain words. TypeScript, no runtime dependencies | Tested by scripts |
| `capture-timeline/` | The editing screens: clip list, timeline, preview, opening and saving. TypeScript and plain DOM | Tested by scripts and in a browser. **Not heard with a screen reader by me**; see its README |
| `docs/capture/` | The documents the engine was built from: the protocol, the two file formats, the brief, the requirements, the roadmap | Written for OpenStage Capture, which is wider than this product. Read them as background |
| `app/` | The window: the Record screen (TypeScript), a thin Tauri shell (Rust) and the rules it keeps (`app/core`, Rust, tested without a window). Includes a pretend recorder so the screens can be tried and checked in a browser. Double-click `app\RUN CHECKS.bat` to run its type check, unit tests and browser check (the browser check needs Playwright, which is free but not part of this program; the script says so if it is missing) | The Rust rules and the web checks pass on Linux. On 2026-10-23 the owner built and ran it on Windows and made one real recording with it; the recorder's own checks passed for the picture and the microphone. Not yet tried: choosing one window or part of a screen, the webcam, a long recording, the keys with another program in front, a keyboard or screen reader pass |
| `docs/recorder/` | This product: the plan, the manifest of what was copied and from where, what the app took from OpenStage Author, and decision records | New |

**The look changed on 2026-11-10** to the one the OpenStage products now share: a navy bar, tabs for Record, Recordings, Settings and Help, the Record screen as numbered steps, a card for each recording, and a bar at the top of the editing screen. Nothing it does changed. It was checked in a browser with the pretend recorder, not on Windows; `docs/recorder/plan.md` ("The new look") says what moved where.

The layout and the paths of the first four are the same as in OpenStage Author on purpose, so a fix made in one place can be carried to the other by comparing like with like.

## What is not built yet

Releases are signed by the publisher, Jason Wrench, and are pre-releases: nobody but its maker has used it yet. What each release changed, and what has not been tried: `docs/recorder/RELEASE-NOTES.md`. How the installer is built and signed: `docs/recorder/INSTALLER-AND-SIGNING.md`. `docs/recorder/plan.md` says what each is and the order.

## Quick record

On the Record screen, **Quick record** starts a recording at once with the choices on the screen (a sentence under the button says what they are), and when you stop it, it makes the video and copies the video's path, ready to paste into a message. The icon in the notification area can start and stop it too, with the window out of the way, and so can Ctrl+Shift+F9 from any program once you switch that on in Settings. Settings can also make closing the window keep the program in the notification area. None of this has been tried on Windows yet. How it works and what was left out: `docs/recorder/plan.md`.

## Trying it

On Windows, double-click one of these, in the `app` folder. Both ask before they download anything.

- `OPEN RECORDER PREVIEW.bat` shows the Record screen in your web browser with a pretend recorder. Nothing real is recorded. Use it to try the screen with a keyboard or a screen reader.
- `OPEN RECORDER.bat` builds the app and the recording program the first time, then opens the real thing. It was run once, on 2026-10-23, and built and opened the app.
- `BUILD INSTALLER.bat` builds one installer file, named like `OpenStage Recorder_0.1.0_x64-setup.exe`, in `app\installer`, which installs the app for your own user with no administrator password. A copy you build yourself is not signed, so Windows will show a blue "Windows protected your PC" box the first time; the signed release is on the Releases page. A build at GitHub also makes an unsigned portable folder you can unzip and double-click with nothing to install, and both can be downloaded from the Actions page (steps in `docs/recorder/INSTALLER-AND-SIGNING.md`, with what to check).

## Checking it

The same checks as in OpenStage, run from this folder:

- `python -I capture/tools/check_rules.py` (on Windows `python`, not `python3`): licences of the Rust libraries, no FFmpeg, file headers, no em dashes, batch file rules.
- Rust: `cargo test --workspace` in `capture/` (needs `rust-setup.bat` first on a Windows computer without Rust on the PATH).
- TypeScript: `tsc` and `node --test "test/*.test.ts"` in `capture-edit/` and `capture-timeline/`.
- The app: in `app/`, `npm install`, then `npx tsc --noEmit`, `node --test src/*.test.ts`, `npm run build` and `node tools/browser-check.mjs` (needs Playwright); `cargo test` in `app/core`; `python -I app/tools/check_app_licences.py` for the licences of the app's libraries.
- The owner's own copy only: `python -I app/tools/check_commit_identity.py`, before commits are pushed (the author, the committer and the message).

`capture/README.md` lists the double-click scripts for Windows.

## Code signing policy

In force since 0.1.0 alpha 3. Every release is signed by the publisher, Jason Wrench, and every signature is timestamped. The policy, the team roles and the privacy policy are in [docs/recorder/CODE-SIGNING-POLICY.md](docs/recorder/CODE-SIGNING-POLICY.md).

## Check for updates

The Help tab has a **Check for updates** button. Only when it is pressed, the program asks GitHub's list of this project's releases whether a newer version is published, and says so; nothing is downloaded or installed, and nothing about you or your recordings is sent. It can be turned off on a computer. See [docs/recorder/UPDATE-CHECK.md](docs/recorder/UPDATE-CHECK.md).

## Shared pieces and what counts as installed

The OpenStage and Prism apps follow one rule for finding things on the computer:

- **Shared pieces live in one fixed folder each, directly under `%ProgramData%`** (found with Windows' known-folder call, not from the environment): the GPU Voice Pack in `%ProgramData%\GPU Voice Pack`, and voice models (speech recognition, voice detection, speaker models and voices) in `%ProgramData%\Voice Models`. Every app and both hubs (OpenStage Hub and Prism Hub) look for them there and nowhere else. A piece counts as installed only when its files are there and its folder can be changed only by the account that installed it, SYSTEM and the Administrators.
- **Apps are found where they are installed**: in Windows' installed apps list, or in the app's own per-user folder (`%LOCALAPPDATA%\<app name>`). Never on `PATH`.
- **Runtimes ship inside the app's own installer** (Node.js, Python, a speech engine). Nothing has to be installed separately, and an installed app never falls back to a copy it finds on `PATH`.

OpenStage Recorder uses no shared pieces. Its capture program ships inside its installer.

## Licence

Apache License 2.0. See `LICENSE` and `NOTICE`.
