# Double-click scripts for a Mac

The Mac versions of the scripts you would run yourself on a Mac (the owner's choice 8a, 2026-12-06): open the Recorder from
this folder, run its tests, and try choosing a region by dragging. Building the release `.dmg` is done by GitHub
(`.github/workflows/mac.yml`), so there is no build script here.

- **Open Recorder.command** builds the recording program, the window's pages and the app, and opens it with its Mac settings.
  Started this way, the Mac asks to let **Terminal** record the screen, because Terminal started it; the installed app from the
  `.dmg` asks for itself.
- **Test Recorder.command** runs the recording program's tests and the app's Rust and TypeScript tests, as GitHub's Mac does.
- **Choose Region.command** shows the region picker on the main display and says what was chosen. Nothing is recorded.

Each needs Apple's command line tools (the script asks the Mac to install them) and Rust (rustup.rs); the first two need
Node.js (nodejs.org) too. Each says what is missing. The first run takes several minutes.

If the Mac says a script "cannot be opened", Control-click it in the Finder, choose Open, then Open again. That happens when
the folder came from a downloaded ZIP; a folder fetched with git is not asked about.

Not yet run on a real Mac.
