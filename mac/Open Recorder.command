#!/bin/bash
# Double-click in the Finder to build OpenStage Recorder from this folder and open it (the Mac version of app/OPEN RECORDER.bat).
# Nothing is installed: everything is built inside this folder. Needs Apple's command line tools, Node.js and Rust.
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
echo "OpenStage Recorder: build and open from this folder. The first time takes several minutes; after that it opens quickly."
echo
echo "Step 1 of 3: the recording program."
(cd capture && cargo build --release -p openstage-capture-cli) || { echo; echo "THE RECORDING PROGRAM DID NOT BUILD. Copy the text above and send it to the AI assistant."; finish 1; }
cp capture/target/release/openstage-capture app/src-tauri/mac/openstage-capture-aarch64-apple-darwin || finish 1
echo
echo "Step 2 of 3: the window's pages."
cd app || finish 1
[ -d node_modules ] || npm install --no-audit --no-fund || { echo; echo "THAT DID NOT WORK. Copy the text above and send it to the AI assistant."; finish 1; }
npm run build || { echo; echo "THE PAGES DID NOT BUILD. Copy the text above and send it to the AI assistant."; finish 1; }
echo
echo "Step 3 of 3: the app, with its Mac settings."
npx tauri build --no-bundle --config src-tauri/tauri.mac.conf.json || { echo; echo "THE APP DID NOT BUILD. Copy the text above and send it to the AI assistant."; finish 1; }
echo
echo "Opening OpenStage Recorder. Started from here, the Mac asks to let Terminal record the screen (not OpenStage Recorder),"
echo "because Terminal started it. Close the Recorder's window to finish."
./src-tauri/target/release/openstage-recorder
finish $?
