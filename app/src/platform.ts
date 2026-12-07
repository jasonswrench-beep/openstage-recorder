// SPDX-License-Identifier: Apache-2.0
// The few words that differ on a Mac (docs/MAC.md). Keys in this window answer to Command as well as Ctrl, so they are written as
// Command there (keyWords, from the editing screens). The keys that work from any program are different: the shortcut library reads
// "Ctrl" as the Control key on a Mac too, so they are written as Control, which is the key that really works (hotkeyWords).

import { IS_MAC, keyWords } from "../../capture-timeline/src/keywords.ts";

export { IS_MAC, keyWords };

/**
 * A key that works from any program, as written in a Mac's words: Control for Ctrl, Option for Alt, Command for Super, Meta, Win or
 * Cmd, and Command for CommandOrControl (which the shortcut library reads as Command on a Mac). Unchanged on Windows and Linux.
 */
export function hotkeyWords(keys: string, mac = IS_MAC): string {
  if (!mac) return keys;
  return keys
    .split("+")
    .map((part) => {
      const p = part.trim().toLowerCase().replace(/\s+/g, "");
      if (p === "commandorcontrol" || p === "cmdorctrl" || p === "cmd" || p === "command" || p === "super" || p === "meta" || p === "win" || p === "windows") return "Command";
      if (p === "ctrl" || p === "control") return "Control";
      if (p === "alt" || p === "option") return "Option";
      if (p === "shift") return "Shift";
      return part.trim();
    })
    .join("+");
}

/** Where the window goes when it is put away: the Dock on a Mac, the taskbar on Windows. */
export function putAwayPlace(mac = IS_MAC): string {
  return mac ? "the Dock" : "the taskbar";
}
