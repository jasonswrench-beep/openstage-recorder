// The words that differ on a Mac: keys in the window are written as Command and Option, the keys that work from any program as
// Control (the key the shortcut library really uses for Ctrl there), and the warnings are about VoiceOver, not the Windows key.
// Each test says which computer it means, so it gives the same answer on every computer.
import { test } from "node:test";
import assert from "node:assert/strict";
import { hotkeyWords, putAwayPlace } from "./platform.ts";
import { keyWarning, DEFAULT_HOTKEYS } from "./recorder.ts";
import { ariaWords, keyWords, macKeys, onMac } from "../../capture-timeline/src/keywords.ts";
import { COMMANDS } from "../../capture-timeline/src/commands.ts";

test("a Mac's web view is found from its user agent, and Node and Windows are not", () => {
  assert.equal(onMac({ userAgent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko)" }), true);
  assert.equal(onMac({ userAgent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Edg/131.0" }), false);
  assert.equal(onMac({ userAgent: "Node.js/22" }), false);
  assert.equal(onMac(undefined), false);
});

test("the keys that work from any program are Control on a Mac, and unchanged elsewhere", () => {
  assert.equal(hotkeyWords("Ctrl+Shift+F9", true), "Control+Shift+F9");
  assert.equal(hotkeyWords("CommandOrControl+Alt+R", true), "Command+Option+R");
  assert.equal(hotkeyWords("Super+F9", true), "Command+F9");
  assert.equal(hotkeyWords("ctrl + shift + f11", true), "Control+Shift+f11");
  assert.equal(hotkeyWords("Ctrl+Shift+F9", false), "Ctrl+Shift+F9");
  for (const k of DEFAULT_HOTKEYS) assert.ok(!/Ctrl/.test(hotkeyWords(k.keys, true)), k.keys);
});

test("keys in the window are Command and Option on a Mac; Ctrl+Space stays on Control; Alt text keeps its name", () => {
  assert.equal(keyWords("Ctrl+S", true), "Command+S");
  assert.equal(keyWords("Ctrl+Z, Ctrl+Y", true), "Command+Z, Command+Y");
  assert.equal(macKeys("Ctrl with the arrow keys"), "Command with the arrow keys");
  assert.equal(macKeys("Then Ctrl+Space adds the row"), "Then Control+Space adds the row");
  assert.equal(macKeys("Alt+X clears the marks"), "Option+X clears the marks");
  assert.equal(macKeys("holding Alt turns it off for one drag"), "holding Option turns it off for one drag");
  assert.equal(macKeys("Alt with the arrow keys resizes it"), "Option with the arrow keys resizes it");
  assert.equal(macKeys("Alt text: what the picture shows"), "Alt text: what the picture shows");
  assert.equal(keyWords("Ctrl+S", false), "Ctrl+S");
});

test("every editing command's key reads in a Mac's words, and aria-keyshortcuts names Meta for Command", () => {
  for (const c of COMMANDS) {
    assert.ok(!/\bCtrl\b|\bAlt\b/.test(macKeys(c.key)), c.key);
    assert.ok(!/\bControl\b/.test(ariaWords(c.aria, true)), c.aria);
  }
  assert.equal(ariaWords("Control+Z", true), "Meta+Z");
  assert.equal(ariaWords("Control+Space", true), "Control+Space");
  assert.equal(ariaWords("Control+Z", false), "Control+Z");
});

test("Option+X clears the marks on a Mac, where it types a symbol rather than an x", () => {
  const clear = COMMANDS.find((c) => c.id === "clear-stretch")!;
  const press = (key: string, code: string) => ({ key, code, altKey: true, shiftKey: false, ctrlKey: false, metaKey: false }) as unknown as KeyboardEvent;
  assert.equal(clear.match(press("≈", "KeyX")), true);
  assert.equal(clear.match(press("x", "KeyX")), true);
  assert.equal(clear.match(press("≈", "KeyC")), false);
});

test("on a Mac the warning is about VoiceOver's Control and Option, and the Command key is not warned about", () => {
  assert.match(keyWarning("Ctrl+Alt+R", true)!, /VoiceOver/);
  assert.equal(keyWarning("Super+F9", true), null);
  assert.equal(keyWarning("Ctrl+Shift+F9", true), null);
  assert.match(keyWarning("Win+R", false)!, /Windows keeps/);
  for (const k of DEFAULT_HOTKEYS) assert.equal(keyWarning(k.keys, true), null, k.keys);
});

test("the window is put away in the Dock on a Mac and the taskbar on Windows", () => {
  assert.equal(putAwayPlace(true), "the Dock");
  assert.equal(putAwayPlace(false), "the taskbar");
});
