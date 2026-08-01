// WebdriverIO config for driving the *real*, compiled Tauri app via tauri-driver +
// WebKitWebDriver (Linux) -- not a mocked browser. This is the layer that actually
// catches things like white-screen crashes or a hung UI, because it exercises the
// genuine native webview + the real Rust backend together, the same way a user does.
//
// Requires (see README.md in this directory for the one-time setup):
//   - `cargo install tauri-driver` (already done if you're reading this after setup)
//   - the `webkit2gtk-4.1` system package (provides WebKitWebDriver) on Linux
//   - a display: either a real X session, or Xvfb for headless/CI runs
//
// Run with: npm run test:e2e  (wraps this with xvfb-run automatically)
import { spawn } from 'node:child_process';
import { spawnSync } from 'node:child_process';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));

// Debug build by default -- much faster to compile locally than the LTO'd release
// profile. Override with E2E_BINARY to point at a release build (e.g. in CI right
// before shipping) if you want to validate the actual release artifact instead.
const defaultBinary = path.resolve(__dirname, '../src-tauri/target/debug/palworld-server-manager');
const binaryPath = process.env.E2E_BINARY || defaultBinary;

let tauriDriver;

export const config = {
  specs: ['./e2e/specs/**/*.e2e.js'],
  maxInstances: 1,
  capabilities: [
    {
      maxInstances: 1,
      'tauri:options': {
        application: binaryPath,
      },
    },
  ],
  reporters: ['spec'],
  framework: 'mocha',
  mochaOpts: {
    ui: 'bdd',
    timeout: 60000,
  },
  logLevel: 'warn',

  // Build the debug binary before the suite runs, so `application` above actually
  // exists. Skipped if E2E_SKIP_BUILD is set (e.g. you just built it yourself).
  onPrepare: () => {
    if (process.env.E2E_SKIP_BUILD) return;
    const result = spawnSync('cargo', ['build', '--manifest-path', path.resolve(__dirname, '../src-tauri/Cargo.toml')], {
      stdio: 'inherit',
    });
    if (result.status !== 0) {
      throw new Error('cargo build failed -- see output above');
    }
  },

  // tauri-driver proxies WebDriver requests to the native webview driver
  // (WebKitWebDriver on Linux). It must be running before a session starts.
  beforeSession: () => {
    tauriDriver = spawn('tauri-driver', [], {
      stdio: [null, process.stdout, process.stderr],
    });
    // Give tauri-driver a moment to bind its port before WebdriverIO tries to connect.
    return new Promise((resolve) => setTimeout(resolve, 1000));
  },

  afterSession: () => {
    if (tauriDriver) {
      tauriDriver.kill();
    }
  },
};
