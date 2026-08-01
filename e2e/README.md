# E2E smoke tests (tauri-driver + WebdriverIO)

These drive the **real, compiled app** through WebDriver — not a mocked browser. On
Linux that means `tauri-driver` proxying to `WebKitWebDriver` (part of the
`webkit2gtk-4.1` package). This is the layer that catches things a unit/component test
never sees: does the app actually come up, or white-screen? Does a form submission
that's supposed to be fast actually stay fast, or silently hang?

## One-time setup

Everything that doesn't need root is already done in this repo (`tauri-driver` is
installed via cargo, WebdriverIO is an npm devDependency, config/specs are written).
Two system packages need root, which this sandbox didn't have — run these yourself:

```bash
sudo pacman -S webkit2gtk-4.1 xorg-server-xvfb
```

After installing, confirm the driver binary is actually present:

```bash
which WebKitWebDriver
```

If that comes back empty, `webkit2gtk-4.1`'s build on your system wasn't compiled with
WebDriver support — check whether a separate driver package exists for your
distro/version (on Arch it's normally bundled in the runtime package itself, but this
wasn't independently verified from this sandbox since even *checking* the package file
list required root).

## Running

```bash
npm run test:e2e        # headless, via xvfb-run -- what you want in CI or a script
npm run test:e2e:local  # runs against your real X session (a window will actually pop up)
```

Both build the debug Rust binary automatically before the suite starts (skip with
`E2E_SKIP_BUILD=1` if you just built it). To run against a release build instead
(closer to what you'd actually ship):

```bash
cargo build --release --manifest-path ../src-tauri/Cargo.toml
E2E_BINARY=../src-tauri/target/release/palworld-server-manager npm run test:e2e
```

## What's covered right now

- `app-launch.e2e.js` — the app reaches the dashboard, the sidebar renders, the page
  isn't blank, and basic navigation works. This is the exact class of bug found by hand
  this session (a white-screen crash from a Tauri API call outside a real Tauri
  context) — this test would have caught it automatically.
- `create-server.e2e.js` — regression test for the create-server hang bug: submitting
  the form must stop showing "Saving..." within 20 seconds, regardless of whether
  SteamCMD is installed or network is available. Before the fix this hung forever.

## What's *not* covered yet, and why

Server start/stop and the actual SteamCMD install flow aren't tested end-to-end here.
Both need a real Palworld dedicated server binary (or a good fake standing in for one)
to be meaningful, which is a bigger investment than a first smoke-test pass — worth
doing as a deliberate follow-up, not squeezed in as an afterthought.
