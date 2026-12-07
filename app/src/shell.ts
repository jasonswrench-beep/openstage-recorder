// SPDX-License-Identifier: Apache-2.0
// The parts of the window around the screens (main.ts): the word in the navy bar that says what the recorder is doing, and the Help tab.
// The word is pure and tested here (shell.test.ts); the Help tab is words and a table of keys, made from the same list of keys the recorder
// uses (recorder.ts), so it can never list a key that does not work, and the Check for updates button (updates.ts).

import { h } from "../../capture-timeline/src/dom.ts";
import type { Phase } from "./capturesession.ts";
import type { QuickPhase } from "./quickrecord.ts";
import { hotkeyWords, IS_MAC, keyWords } from "./platform.ts";
import { DEFAULT_HOTKEYS } from "./recorder.ts";
import { pageButtonText, parseUpdateAnswer, releaseWords } from "./updates.ts";

/** What the Help tab's Updates section needs from the shell (backend.ts). */
export interface UpdateChecks {
  recorderRelease(): Promise<string>;
  checkForUpdates(): Promise<string>;
  openReleasePage(url: string): Promise<void>;
}

/**
 * What the recorder is doing, in a word or two, for the bar at the top. Always words, never a colour or a dot alone. A quick recording's
 * video being made, or ready, is said over the plain recording's state, because that is what the person is waiting for.
 */
export function appStateWords(recording: Phase, quick: QuickPhase): string {
  if (quick === "making") return "Making the video";
  if (quick === "ready") return "Video ready";
  switch (recording) {
    case "starting": return "Starting";
    case "countdown": return "Counting down";
    case "recording": return "Recording";
    case "paused": return "Paused";
    case "stopping": return "Finishing";
    case "finished": return "Finished";
    case "failed": return "Did not finish";
    default: return "Ready";
  }
}

/** The keys that work while recording, from any program, and what each does (the start key is listed on its own: it is off until switched on). */
export function recordingKeys(): { keys: string; does: string }[] {
  return DEFAULT_HOTKEYS.filter((k) => k.id !== "start").map((k) => ({ keys: k.keys, does: k.label }));
}

/** The key that starts a quick recording from any program, once it is switched on in Settings. */
export function startKeys(): { keys: string; does: string }[] {
  return DEFAULT_HOTKEYS.filter((k) => k.id === "start").map((k) => ({ keys: k.keys, does: "Start a quick recording with the choices on the Record screen (switch it on in Settings first)" }));
}

/** The keys of the window itself and of the editing screen. */
export const WINDOW_KEYS: readonly { keys: string; does: string }[] = [
  { keys: "Left, Right, Home, End", does: "On the tabs (Record, Recordings, Settings, Help), go to another tab and show it" },
  { keys: "Tab, Shift+Tab", does: "Go to the next or the previous box or button" },
  { keys: "Arrow keys", does: "Among the three cards of what to record, choose another" },
  { keys: "Enter or Space", does: "Open or close one of the More choices sections" },
  { keys: "F6", does: "In the editing screen, go between the preview, the timeline and the clip list" },
  { keys: "Space", does: "In the editing screen, play or pause" },
  { keys: "Ctrl+S", does: "In the editing screen, save the edit" },
  { keys: "Ctrl+Z, Ctrl+Y", does: "In the editing screen, undo and redo" },
];

/**
 * The Help tab's Updates section: which release this copy is, and a button that asks, once, whether a newer one is published. Notify only:
 * the answer is said in words, and a newer release's page opens in the person's own browser only if they press the second button.
 */
export function updatesSection(u: UpdateChecks): HTMLElement {
  const copy = h("p", { class: "rv-note", id: "update-copy" }, "This copy is OpenStage Recorder.");
  void u.recorderRelease().then((r) => { copy.textContent = `This copy is OpenStage Recorder ${releaseWords(r)}.`; }, () => undefined);
  const said = h("p", { class: "rv-status app-update-said", id: "update-said", role: "status", "aria-atomic": "true" });
  const check = h("button", { type: "button", class: "os-cl-button", id: "update-check" }, "Check for updates");
  const open = h("button", { type: "button", class: "os-cl-button rv-primary", id: "update-open" }, "Open the releases page");
  open.hidden = true;
  let page: string | undefined;
  let checking = false;
  check.addEventListener("click", () => {
    // The button is only marked busy, never disabled: a disabled button loses keyboard focus, and a keyboard or screen reader user would be
    // dropped at the top of the window. A second press while the first is still running is answered in words and does nothing.
    if (checking) { said.textContent = "Still checking. Please wait a moment."; return; }
    checking = true;
    check.setAttribute("aria-disabled", "true");
    open.hidden = true;
    page = undefined;
    said.textContent = "Checking...";
    void u.checkForUpdates()
      .then((raw) => parseUpdateAnswer(raw), (err: unknown) => parseUpdateAnswer(JSON.stringify({ state: "error", message: err instanceof Error ? err.message : String(err) })))
      .then((a) => {
        said.textContent = a.message;
        page = a.url;
        if (page !== undefined) {
          open.textContent = pageButtonText(a);
          open.hidden = false;
        }
      })
      .finally(() => { checking = false; check.removeAttribute("aria-disabled"); });
  });
  open.addEventListener("click", () => {
    if (page === undefined) return;
    void u.openReleasePage(page).catch((err: unknown) => { said.textContent = err instanceof Error ? err.message : String(err); });
  });
  return h("section", { class: "app-updates", "aria-labelledby": "updates-title" },
    h("h3", { id: "updates-title" }, "Updates"),
    copy,
    h("p", { class: "rv-note" }, "Check for updates asks GitHub, once, whether a newer version of OpenStage Recorder is published. It happens only when you press the button. Nothing about you or your recordings is sent, and nothing is downloaded or installed: if there is a newer version, you can open its page in your browser, and running its setup updates this copy and keeps your recordings and settings."),
    h("div", { class: "rv-actions app-update-buttons" }, check, open),
    said);
}

/** The words of the About section, apart from the version, which is read from the program. */
export const ABOUT_LINES: readonly string[] = [
  "Made by the OpenStage Author project and published by Jason Wrench, who signs each release.",
  "Free and open source under the Apache License 2.0. The licence and the notices for the parts it uses from others are in LICENSE.txt and NOTICE.txt, in the folder the program is installed in.",
  "Its source code is published at github.com/jasonswrench-beep/openstage-recorder.",
  "No account, no server: recordings stay on this computer and are never sent anywhere.",
];

/** About OpenStage Recorder: which copy this is, who makes it, its licence and where its source is. */
export function aboutSection(u?: Pick<UpdateChecks, "recorderRelease">): HTMLElement {
  const copy = h("p", { class: "rv-note", id: "about-copy" }, "OpenStage Recorder.");
  void u?.recorderRelease().then((r) => { copy.textContent = `OpenStage Recorder ${releaseWords(r)}.`; }, () => undefined);
  return h("section", { class: "app-about", "aria-labelledby": "about-title" },
    h("h3", { id: "about-title" }, "About OpenStage Recorder"),
    copy,
    ...ABOUT_LINES.map((line) => h("p", { class: "rv-note" }, line)));
}

/** The Help tab: the keys, in two tables, a few words about the app, Check for updates, and About. */
const WINDOWS_KEYS_NOTE = "A key another program already uses cannot work: the recorder says so when it starts, Settings says so for the start key, and the buttons always work. If closing the window keeps OpenStage Recorder in the notification area (a choice in Settings), Windows+B goes to the notification area from the keyboard, and Quit in its icon's menu ends it.";

/** The same note on a Mac: the F keys of a Mac laptop need fn, and the recorder's icon is in the menu bar, not a notification area. */
export const MAC_KEYS_NOTE = "A key another program already uses cannot work: the recorder says so when it starts, Settings says so for the start key, and the buttons always work. On a Mac laptop's keyboard, hold fn as well to press F9 to F12, unless the Keyboard part of System Settings is set to use them as standard function keys. If closing the window keeps OpenStage Recorder in the menu bar (a choice in Settings), Control+F8 goes to the menu bar's icons from the keyboard (with Keyboard navigation on in System Settings), and Quit in its icon's menu ends it.";

export function helpScreen(updates?: UpdateChecks): HTMLElement {
  const table = (caption: string, rows: readonly { keys: string; does: string }[], words: (keys: string) => string) =>
    h("table", { class: "app-keys" },
      h("caption", {}, caption),
      h("thead", {}, h("tr", {}, h("th", { scope: "col" }, "Keys"), h("th", { scope: "col" }, "What they do"))),
      h("tbody", {}, ...rows.map((r) => h("tr", {}, h("td", {}, words(r.keys)), h("td", {}, keyWords(r.does))))));
  return h("div", { class: "rv-section app-help" },
    h("h2", { id: "help-title" }, "Help"),
    h("p", { class: "rv-note" }, "OpenStage Recorder records your screen, your voice and the computer's sound, with an optional webcam, and has a simple editor for what you record. Everything stays on this computer: there is no account and your recordings are never sent anywhere. The only time it goes online is when you press Check for updates, below. It is free and open source (Apache 2.0)."),
    table("While recording, from any program", recordingKeys(), (k) => hotkeyWords(k)),
    table("When no recording is going, from any program", startKeys(), (k) => hotkeyWords(k)),
    table("In this window", WINDOW_KEYS, (k) => keyWords(k)),
    h("p", { class: "rv-note" }, IS_MAC ? MAC_KEYS_NOTE : WINDOWS_KEYS_NOTE),
    ...(updates ? [updatesSection(updates)] : []),
    aboutSection(updates));
}

/** The time of a recording as a clock shows it: 00:02:34. For the large clock while recording, which is only to look at. */
export function clockText(ms: number): string {
  const total = Math.max(0, Math.floor(ms / 1000));
  const two = (n: number) => String(n).padStart(2, "0");
  return `${two(Math.floor(total / 3600))}:${two(Math.floor((total % 3600) / 60))}:${two(total % 60)}`;
}
