// SPDX-License-Identifier: Apache-2.0
/**
 * The keys as a Mac names them. The editing screens write each key once, the Windows way ("Ctrl+Z", "Alt+X"), and every handler that
 * takes Ctrl also takes Command (e.ctrlKey || e.metaKey), so on a Mac only the words change: Command for Ctrl, Option for the Alt key.
 * Ctrl+Space stays on Control, because Command+Space opens Spotlight (the handlers take either key there).
 * "Alt text" keeps its name.
 */

/**
 * True in a Mac's web view (Safari's engine, whose user agent always names the Macintosh). Read from the user agent only, so Node,
 * where the tests run, is never taken for a Mac and the tests give the same answers on every computer.
 */
export function onMac(nav: { userAgent?: string } | undefined = globalThis.navigator): boolean {
  return /Macintosh|Mac OS X/i.test(nav?.userAgent ?? "");
}

export const IS_MAC: boolean = onMac();

/** A key, or a sentence that names one, in a Mac's words. */
export function macKeys(text: string): string {
  return text
    .replace(/\bCtrl\+Space\b/g, "Control+Space")
    .replace(/\bCtrl\b/g, "Command")
    .replace(/\bAlt(?=\+| and | while | with | turns )/g, "Option");
}

/** The words for this computer: unchanged on Windows and Linux, in a Mac's words on a Mac. */
export function keyWords(text: string, mac = IS_MAC): string {
  return mac ? macKeys(text) : text;
}

/** How `aria-keyshortcuts` names a key written for Windows: Meta for Command on a Mac (Control+Space stays). */
export function ariaWords(aria: string, mac = IS_MAC): string {
  return mac && !/^Control\+Space$/.test(aria) ? aria.replace(/\bControl\b/g, "Meta") : aria;
}
