# OpenStage Recorder on a Mac

Started 2026-12-06, following `C:\Dev\Mac-Port-Research\MAC-PORT-PLAN.md` and the owner's answers of 2026-12-05. Apple silicon Macs only (arm64), macOS 13 or later. Nothing here has run on a real Mac yet: it builds, and its tests pass, on a GitHub Mac. What to try is in `TESTING-TODO.md`.

## Where each part comes from

* **The recording program** (`capture/`) has a Mac side, written first in `openstage-core` (commits `a2feb88`, `23c68d7`, `549e694`, `0b173c2` and `fcc8709` there, tagged `capture-v0.2.0` at `ff02d63`) and copied here unchanged. It uses Apple's own frameworks through the objc2 bindings (Zlib OR Apache-2.0 OR MIT): ScreenCaptureKit for the screen, a window and the Mac's own sound; AVFoundation for the microphone, the camera, writing the MP4 and reading it back; Core Graphics event taps and the Accessibility tree for the interaction notes and for choosing a window by clicking it; Core Text and ImageIO for the export. FFmpeg is still not used. The crate keeps its old name, `openstage-capture-windows`.
* **The app** (`app/`) needed little: Check for updates uses the curl that comes with macOS instead of Windows' HTTPS code (`UPDATE-CHECK.md`), and stopping a recording that will not stop uses `kill -KILL` (on a Mac the recording program takes a polite request to end as "stop and save").
* **The bundle**: `app/src-tauri/tauri.mac.conf.json`, used only by the Mac build. It makes `OpenStage Recorder.app` and a `.dmg`. The recording program goes inside the app beside the app's own program (Tauri's "external binary"), so it is signed the same way and the app finds it where it finds it on Windows. `app/src-tauri/mac/Info.plist` has the words the Mac shows when it asks for the microphone and the camera; `app/src-tauri/mac/Entitlements.plist` lets both programs use the microphone and the camera under the hardened runtime.

## What the Mac asks the person to allow

| What | When | Where it is allowed |
|---|---|---|
| Screen and System Audio Recording | The first recording of a screen or a window, and recording the Mac's own sound | System Settings, Privacy and Security, Screen and System Audio Recording |
| Microphone | The first recording with a microphone | Asked in a box the first time |
| Camera | The first recording with the camera | Asked in a box the first time |
| Accessibility | Interaction notes that name what was clicked, and choosing a window by clicking it | System Settings, Privacy and Security, Accessibility |
| Input Monitoring | Interaction notes of keys, and Escape to cancel choosing a window | System Settings, Privacy and Security, Input Monitoring |

Without Accessibility or Input Monitoring a recording still works: the notes leave out what they cannot see, and the recording program says so. A window can always be chosen from the list.

## Differences from Windows, on purpose

* In the interaction notes, Mac keys are written as their Windows equivalents, so a recording reads the same in OpenStage Author on either system. Command is written as the Windows key. A key pressed with Option that types a character (such as Option+E) is left out, as typed characters are. Nothing typed into a password field is noted.
* **Keys are written in a Mac's words.** In the window and the editing screens, Ctrl is written as Command and Alt as Option, because those keys answer to Command as well as Control (Control+Space stays, because Command+Space opens Spotlight; "Alt text" keeps its name). The keys that work from any program (Ctrl+Shift+F9 to F12 on Windows) are written as Control+Shift+F9 and so on, because the shortcut library reads "Ctrl" as the Control key on a Mac too, so Control is the key that really works. `aria-keyshortcuts` says Meta for Command, so VoiceOver names the Mac key. The words are changed where they are shown (`app/src/platform.ts`, `capture-timeline/src/keywords.ts`); what is stored, and the keys the author types in Settings, are unchanged.
* Option with a letter types a symbol on a Mac (Option+X gives "≈"), so Clear the stretch marks (Alt+X, Option+X) also reads which key was pressed, not only the character. A box of several lines takes Command+Enter as well as Control+Enter.
* On a Mac the warning about a recording key is about VoiceOver, whose commands start with Control and Option held together, not about the Windows key. The help's note says to hold fn for F9 to F12 on a Mac laptop's keyboard, and that Control+F8 reaches the menu bar's icons. The start key's sentence says the window goes to the Dock.
* **A region** (added 2026-12-06, not yet run on a real Mac). While a part of the screen is recorded, the same orange frame as on Windows is shown just outside it; it lets clicks through and is left out of the video. **Choose it by dragging on the screen** (on Windows too) dims the chosen screen and shows the rectangle: drag it, or move it with the arrow keys (Option for 1 pixel), change its size with Shift and the arrow keys, W for the whole screen, Return to use it and Escape to cancel. VoiceOver is told the rectangle after every change. On Windows the picker also has a small window of the four numbers; on a Mac it has a line of words at the top instead, and the four boxes in the Recorder's own window are the way to type them. The picker shows its words in a band at the top of the screen, which takes the mouse there: start a drag below it.

## Building it

GitHub builds it: `.github/workflows/mac.yml` ("Mac app").

* Every push to `main` that changes the app or the recording program makes an **unsigned check build**: the tests, then the app, then a check that the recording program is inside it, is for Apple silicon and starts, and that the Info.plist has the microphone and camera words.
* **Run workflow** with the tag box empty makes a **signed and notarized test build** of `main`, kept on the run's page as `OpenStage-Recorder-test-<commit>-mac-apple-silicon.dmg`. No release is touched.
* **Run workflow** with a release tag makes a signed, notarized build of exactly that tag and attaches it to that tag's **draft** release (making a draft if there is none). It never publishes, and never changes a published release. The owner is asked before any Mac release is published (`RELEASING.md`).

Signing uses the four repository secrets `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_ID` and `APPLE_PASSWORD` (set 2026-12-05). The signing identity and team ID (5TXPT7BQN2) are read from the certificate. The release build sets `OPENSTAGE_RELEASE` from the tag, so Check for updates knows which release the copy is.
