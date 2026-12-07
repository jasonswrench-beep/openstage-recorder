#!/bin/bash
# Double-click in the Finder to try choosing a part of the screen by dragging (the Mac version of capture/CHOOSE REGION.bat).
# It dims the main display: drag a rectangle, or move it with the arrow keys and change its size with Shift and the arrow keys,
# W for the whole display, Return to use it, Escape to cancel. It only says what was chosen; nothing is recorded.
cd "$(dirname "$0")/../capture" || exit 1
finish() { echo; read -n 1 -s -r -p "Press any key to close this window."; echo; exit "$1"; }
if ! xcode-select -p >/dev/null 2>&1; then
  echo "Apple's command line tools are not installed. A window will ask to install them: say Install, wait for it to finish, then double-click this again."
  xcode-select --install >/dev/null 2>&1
  finish 1
fi
[ -x "$HOME/.cargo/bin/cargo" ] && export PATH="$HOME/.cargo/bin:$PATH"
command -v cargo >/dev/null 2>&1 || { echo "Rust is not installed. Get it from rustup.rs (it shows one line to paste in Terminal), then double-click this again."; finish 1; }
echo "Choose a part of the main display. Building the recording program first (several minutes the first time)."
cargo build --release -p openstage-capture-cli || { echo; echo "THE RECORDING PROGRAM DID NOT BUILD. Copy the text above and send it to the AI assistant."; finish 1; }
echo
./target/release/openstage-capture pick-region --display 1 --plain
finish $?
