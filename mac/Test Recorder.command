#!/bin/bash
# Double-click in the Finder to run every test of OpenStage Recorder on this Mac: the recording program's, the app's Rust and
# TypeScript tests, as GitHub's Mac does. Nothing is recorded and nothing of yours is changed. Needs Apple's command line tools, Node.js and Rust.
cd "$(dirname "$0")/.." || exit 1
finish() { echo; read -n 1 -s -r -p "Press any key to close this window."; echo; exit "$1"; }
if ! xcode-select -p >/dev/null 2>&1; then
  echo "Apple's command line tools are not installed. A window will ask to install them: say Install, wait for it to finish, then double-click this again."
  xcode-select --install >/dev/null 2>&1
  finish 1
fi
[ -x "$HOME/.cargo/bin/cargo" ] && export PATH="$HOME/.cargo/bin:$PATH"
command -v cargo >/dev/null 2>&1 || { echo "Rust is not installed. Get it from rustup.rs (it shows one line to paste in Terminal), then double-click this again."; finish 1; }
command -v node >/dev/null 2>&1 || { echo "Node.js is not installed. Get the macOS installer from nodejs.org, then double-click this again."; finish 1; }
echo "OpenStage Recorder: run all the tests. Leave the mouse and keyboard alone for a few minutes."
echo
failed=""
echo "Step 1 of 3: the recording program's tests (the first time builds it, which takes several minutes)."
(cd capture && cargo test --workspace --no-fail-fast) || failed="$failed recording-program"
echo
echo "Step 2 of 3: the app's Rust tests."
(cd app/core && cargo test) || failed="$failed app-rust"
echo
echo "Step 3 of 3: the app's TypeScript tests."
(cd app && { [ -d node_modules ] || npm install --no-audit --no-fund; } && npm run typecheck && npm test) || failed="$failed app-typescript"
echo
if [ -n "$failed" ]; then
  echo "SOME TESTS FAILED:$failed. Copy the text above and send it to the AI assistant."
  echo "(Two sound tests depend on timing and can fail on a busy Mac; if only they fail, run this again.)"
  finish 1
fi
echo "ALL GOOD. Every test passed on this Mac."
finish 0
