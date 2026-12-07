# To carry back to OpenStage Author

Written 2026-10-24, at the project owner's request, for whoever works in `jasonswrench-beep/openstage-author` next (a person or a session).

OpenStage Recorder was built from a copy of OpenStage Author's recording engine, editing screens and recorder dialog (main, commit `01fc056`, 2026-10-23). Building it turned up three faults that are in OpenStage Author too, a few smaller things, and some changes that OpenStage Author may want. Everything below was found in that copy. **Check each item against OpenStage Author's current main first**, because main may have moved since.

Nothing in OpenStage Author has been changed from the Recorder's side, and nothing will be without the owner's yes. The Recorder's repository is `jasonswrench-beep/openstage-recorder`; the fixes are in its commit `2034037` and the commit after it.

How sure each item is: items 1 and 2 were read in the code and then shown by a browser check in the Recorder, against a pretend recorder. Item 3 was read in the code, and its fix is tested with unit tests and a browser check. **None of it has been run on Windows with the real recorder.** No screen reader has been used on any of it.

## Faults

### 1. A new edit of the newest recording can never be saved when an edit was saved before

**What an author sees.** They edit a recording and save. They record more into the same recording. They open it again, and are asked "Which edit do you want?". They choose "Start a new edit of the newest recording", change something and save. They are told "The edit saved before could not be copied to edit-before-take-N.json, so nothing was saved and nothing was changed on the disk." Every try gives the same answer. Nothing is lost, because the save refuses, but the new edit can never be saved.

**Why.** The dialog copies the older edit aside first (`editor/src/editrecording.ts`, `saveEdit`, lines 118 to 128, `toKeep`). The copy goes through `recordingFolder.writeText` (`editor/src/recordingfolder.ts`, lines 42 to 50), which returns false for any name except `edit.json`. The shell has only one command for writing, `recording_write_edit` (`editor/src-tauri/src/lib.rs`, line 2671, and `write_recording_edit_at`, line 2642), and it writes only `edit.json`.

**The fix used in the Recorder.** A second shell command that writes only `edit-before-take-<1 to 4 digits>.json`, checks the text is a JSON object of a sensible size, writes it whole or not at all, and **refuses to write over a copy that is already there**, so an older copy is never lost. Then `writeText` sends that one name to it. See the Recorder's `app/core/src/files.rs` (`kept_edit_name_ok`, `keep_recording_edit_at`, with tests), `app/src-tauri/src/lib.rs` (`recording_keep_edit`), `app/src/backend.ts`, `app/src/recordingfolder.ts` (`KEPT_EDIT`), and the browser check "a recording with a newer take asks which edit to open, and keeping the older edit lets the new one be saved" in `app/tools/browser-check.mjs`.

**Also:** `docs/capture/capture-project-format.md` did not list `edit-before-take-<n>.json` in the folder layout. The Recorder's copy of the format has one line for it.

### 2. "Make a video from this edit" can be refused, or can use an older edit

**What an author sees.** They open a recording that has never been edited and saved, change nothing, and press "Make a video from this edit". The video maker answers "There is no edit to export: ...edit.json does not exist". Or they start a new edit of the newest recording (so the edit on screen is new) and make a video without changing it: the video is made from the older `edit.json` still on disk.

**Why.** `makeVideo` saves only when `session.dirty` is true (`editor/src/editrecording.ts`, lines 152 to 156). A new edit made from the takes is not dirty, and the video maker reads `edit.json` (`capture/crates/openstage-capture-windows/src/render_cmd.rs`, `choose_edit`, reads the project's `edit.json` and refuses if it is missing).

**The fix used in the Recorder.** Remember whether `edit.json` on disk is the edit on the screen (`onDisk`, true only for an edit opened from `edit.json`, and after a successful save), and save first when it is dirty or `onDisk` is false. See the Recorder's `app/src/editview.ts` (`onDisk`, `saveEdit`, `makeVideo`) and the browser check "Make a video saves the edit first, shows progress, says it has no captions, and the focus moves to Show the video". The Recorder's pretend recorder now refuses a video when there is no saved edit, as the real one does, so the check would catch the fault coming back.

### 3. The loudness chosen when recording never reaches a video made from an edit

**What happens.** The recorder program can make your voice or the computer's sound louder or quieter in the mix (`--mic-gain-db`, `--system-gain-db`, whole decibels from -40 to 20). The format says these apply **only to the mix inside `screen.mp4`** (`docs/capture/capture-project-format.md`, section "Sound"; `take.json` keeps them as `mix` on the `screen.mp4` entry). But a video made from an edit is built from `mic.wav` and `system.wav`, as the volume of each clip, and a new edit made from a take gives every clip a volume of 0. So the choice affects what a player plays of the raw recording and nothing that is exported from the editor.

**Why it matters.** The recorder's own advice after a recording whose computer sound drowns the voice is to use `--system-gain-db`. An author who follows it and then edits and exports gets the unbalanced sound anyway, with no warning.

**Does OpenStage Author's recorder dialog have loudness boxes?** Not in the copy that was taken (the Recorder's two boxes are new there, in `app/src/capturesession.ts` and `app/src/recorderview.ts`). If OpenStage Author adds them, fault 3 applies from that moment. Either way, a new edit made from a take ignores `mix`.

**The fix used in the Recorder.** `TakeInfo` has an optional `mix`. `readProject` reads it from `take.json`. `editFromTakes` gives the microphone and computer-sound clips of a take that volume, if it is a whole decibel from -40 to 20, and adds a note ("Computer sound of take 1 is 19 decibels quieter than it was heard, as you set when recording. You can change it under Sound balance."). A take with no `mix`, or 0, gives clips as heard, and an edit already saved is left alone. See `capture-edit/src/fromTakes.ts` (and its test) and `capture-timeline/src/project.ts`.

**Also added, which OpenStage Author may want:** the owner asked for a way to balance voice and computer sound when editing. `EditSession.soundBalance(sound)` and `setSoundBalance(sound, text)` (in `capture-timeline/src/session.ts`, with `capture-timeline/test/balance.test.ts`) set every clip of the microphone, or of the computer's sound, as one undo step. The two boxes ("Your voice, in decibels", "The computer's sound, in decibels") are on the Recorder's editing page, `app/src/editview.ts`, not in the shared screens. OpenStage Author would put them wherever its editing dialog suits.

### 9. The editing preview plays no sound when the recording comes from another web address than the page

**What an author sees.** In the installed app, pressing Play in the editing screen shows the picture moving and plays no sound. Found on 2026-10-26, from the Recorder owner's first use of the installed Recorder. The recording itself had sound.

**Why.** `capture-timeline/src/preview-panel.ts` sends each sound clip through Web Audio (`createMediaElementSource`, so a clip can be louder than recorded). Chromium, which is the engine in Windows' web view, outputs silence from a media file at another web address (another origin) than the page unless the file was asked for with CORS. In the installed app the recordings are served by Tauri's file protocol at `asset.localhost` and the page is at `tauri.localhost`. A plain browser serving both from one address does not show the fault, and the pretend recordings in the browser checks had no sound, so no check saw it. Pictures are not sent through Web Audio, which is why they play.

**The fix used in the Recorder.** One line: `crossOrigin = "anonymous"` on each audio element before its address is set. Tauri's file protocol answers with `Access-Control-Allow-Origin` for the page's address (read in Tauri 2.12.5, `protocol/asset.rs`), so the request is allowed. See the Recorder's `capture-timeline/src/preview-panel.ts` and the browser check "pressing Play in the editing screen is heard", which serves a tone from a second address, presses Play, reads what reaches the speakers with an analyser, and fails on the old code (the loudest sample is exactly 0).

**OpenStage Author.** Its editing dialog uses the same preview, and serves recordings (and assets) with `b.mediaUrl`, which is the same file protocol, so it very probably has the same fault. Not tried.

**Status, 2026-11-01.** OpenStage Author made the same one-line fix in `7f6adf3` and wrote a muted check for it, `capture-timeline/tools/preview-sound-check.mjs`. This copy has taken that check.

## Smaller things

### 4. The recorder dialog's status line can lose a message

`editor/src/recorderdialog.ts`, line 72: `say` sets `status.textContent` to the messages joined, which replaces what was there. When the recorder says two things at once (for example a take is set aside, then the next take starts), a screen reader may announce only the second. The Recorder adds each thing as its own line (a `span` with `display: block`) and turns `aria-atomic` off, so the first is not lost. See `app/src/recorderview.ts`, `say`, and the browser check "starting again sets a take aside, keeps it, and says so". This is a reading of how live regions are meant to work. It has not been heard with a screen reader.

### 5. A wrong sentence when the recorder program is missing

`editor/src/recorderdialog.ts`, line 214: "The recorder program was not found, so only a practice recording could be tried." A practice recording uses the same program, so it cannot be tried either. The Recorder says so.

### 6. Two browser checks in `capture-timeline` fail on current code

They fail in OpenStage Author's own copy of `capture-timeline/tools/browser-check.mjs` as well as the Recorder's (73 pass, 2 fail), and did not pass before any change made here:

- "the tool bar is one Tab stop; the arrow keys, Home and End move along it; it has Undo, Redo, Copy, Paste, Split and two Deletes and the Add track menu": its expected list is out of date. The bar now holds Undo, Redo, Copy, Paste, Split, Delete, Delete close gap, Mark start, Mark end, Remove stretch, Remove close gap, Clear marks, Snap, Add track and Tracks.
- "the timeline exposes a listbox of clips grouped by track, one Tab stop, and two grips for the chosen clip": a check that a track's name box has a label counts only `label` and `aria-label`, not `aria-labelledby`, so a box that does have a name is reported as having none.

Neither is a fault in the screens. The checks need updating.

**Status, 2026-11-01.** OpenStage Author repaired both checks in `7f6adf3`, and this copy has taken that version of the check. Run on 2026-11-01 with Playwright 1.64.1: 73 of 74 passed as written, including both repaired checks. The 74th ("a folder that is not a recording is refused in words") called the Unix command `mkdir -p`, so it failed on plain Windows (ENOENT writing `holiday\notes.txt`). It now makes its folder with `mkdirSync(path, { recursive: true })`, in this copy and in OpenStage Author's, and all 75 checks pass in both.

### 7. The recorder's advice about sound is said as a problem, in a command line's words

The recorder program's findings about the balance of the voice and the computer's sound, and about the computer's sound not being heard, are `ok: false` checks or warnings, and the dialog says "Problem." for them. But they are advice: the recording is whole. They also name `--system-gain-db`, `mic.wav`, `system.wav` and `FIND SOUND OUTPUT.bat`, which mean nothing to an author using the window. The recorder says the balance twice (a check and a warning). The Recorder's `soundAdvice` in `app/src/capturesession.ts` says them once, as notes, in the app's own words, and keeps a silent microphone a problem. Not heard with a screen reader.

### 8. The Cover tool is announced as a "redaction"

The button says "Cover", but adding one announces `Added the redaction "Redaction" ... nobody can undo this redaction`, and the clip list names it "Redaction" (`capture-edit/src/items.ts`, `addRedact`). An author who has only seen "Cover" may not connect the two.

**Status, 2026-11-01.** OpenStage Author changed the words in `7f6adf3` ("cover" everywhere an author reads or hears it; the kind in the file is still `redact`), and this copy has taken the same words, with the tests that check them.

### 10. Other notes still name the recorder program's command line options

The note about the short sounds says "Turn them off with --cues off, or change the volume with --cue-volume", the volume note says "use --cue-volume", and the webcam note ends "Leave out --camera to record no webcam". The Recorder's `plainWords` in `app/src/capturesession.ts` puts these in the window's words. There may be others; any finding that ends by naming an option has the same problem.

### 11. From the security review of 2026-11-13: the encoder's throwaway file, and other companies' names in the tests

Changed in the Recorder's copy of `capture/` and `docs/capture/` for 0.1.0 alpha 4. OpenStage Author has the same code, so the same change belongs there.

- **The throwaway file.** `ScreenMedia::warm_encoder` (`capture/crates/openstage-capture-windows/src/record.rs`) makes `openstage-capture-warmup-<process number>.mp4` to wake the video encoder. OpenStage Author already writes a blank picture into it and puts it in its own working folder (`OPENSTAGE_WORK_DIR`). The Recorder's copy also removes it in a `Drop` guard (`RemoveOnDrop`), so a panic removes it too, and the new `remove_leftover_warmups()` removes any left by a recording program that was ended, from the temporary folder and the working folder, whenever the recording program starts (`main` in `capture/crates/openstage-capture-cli/src/main.rs`). A file whose recording program is still running is left alone; `process_running` in `win_windows.rs` asks Windows. Tests: `the_throwaway_file_gets_a_blank_picture_of_the_same_size_never_the_screen`, `the_throwaway_file_is_removed_even_when_making_it_panics`, `leftover_throwaway_files_of_ended_recorders_are_removed_and_nothing_else_is` and `a_running_process_is_told_from_one_that_has_ended`.
- **Names in the tests and documents.** A webcam brand became "USB Camera", a virtual camera's maker was dropped ("Virtual Camera"), a browser's window is `browser.exe` "... - Browser", and a word processor's window is `editor.exe` "... - Editor", in `webcam.rs`, `window.rs`, `pick_window.rs`, `report.rs`, `setup.rs`, `take.rs` and `docs/capture/` (the format, the protocol and the roadmap's records, which no longer name the owner's own webcam model or browser). The other five documents in `docs/capture/` took OpenStage Author's own rewording of 2026-11-13.

## Changes in the Recorder's copy of the shared folders that OpenStage Author may want

These are listed, with the reason for each, in `docs/recorder/EXTRACTED-FROM-OPENSTAGE.md` under "Changes made inside the copied folders". All are additions, and with nothing asked for the screens behave as they did.

- `callouts` on the editor: which callout kinds the bar under the picture offers. OpenStage Author does not need it; the Recorder offers Blur and Cover only.
- Webcam place: `setWebcamPlace` and two boxes in a webcam clip's form, "Webcam picture: where" and "how big". The edit model, the preview and the exporter could already place a webcam, but no screen set it.
- The loudness carried into a new edit, and the sound balance (item 3).
- Keys in a Mac's words (2026-12-06): `capture-timeline/src/keywords.ts` is new, and the clip list, the timeline, the item form, the picture frame and the stretch sentence pass the keys they show through it, so on a Mac they say Command and Option (and `aria-keyshortcuts` says Meta). Clear the stretch marks also matches Option+X by the key's place (`e.code`), because Option+X types "≈" on a Mac; a box of several lines takes Command+Enter too. On Windows nothing changes. OpenStage Author's own editor does the same in `editor/src/platform.ts` (commit cf7fb3e there), but its copy of `capture-timeline/` does not have this yet.
- A click on a button's words is noted as the button, not as "text" (2026-11-27). This one is in `openstage-core` already (commit f94df79), so OpenStage Author gets it by moving to the core's capture code, or by copying the two files `interactions.rs` and `win_interactions.rs` from there.

## Suggested order

1. Fault 9 (no sound in the preview), then fault 1 and fault 2, with the checks that show them, since an author can meet them now.
2. Fault 3, which also needs a decision about whether the recorder dialog should get loudness boxes.
3. Items 4 and 5, which are small.
4. Item 6, which restores two checks.
