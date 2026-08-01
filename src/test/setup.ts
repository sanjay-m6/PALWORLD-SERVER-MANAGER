import '@testing-library/jest-dom/vitest';
import { vi } from 'vitest';

// Global mocks for the Tauri JS API surface used across the frontend.
//
// None of this exists in a jsdom test environment -- there's no real Tauri-managed
// webview, so `window.__TAURI_INTERNALS__` (which the real @tauri-apps/api packages
// read from) is never injected. Without these mocks, any module that calls a Tauri
// API at import/module-evaluation time -- e.g. TitleBar.tsx's
// `const appWindow = getCurrentWindow()` at its top level, not inside a component --
// throws immediately and takes down the whole test file, the same crash this app hits
// when its compiled UI is loaded outside a real Tauri window (see TitleBar.tsx).
//
// Individual tests can still override any of these with their own `vi.mocked(...)`
// return values; this just guarantees every test starts from a working baseline
// instead of a hard crash.

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn().mockResolvedValue(undefined),
}));

// A single shared instance -- real Tauri's getCurrentWindow() always refers to the
// same window handle, and code under test (e.g. TitleBar.tsx) captures it once at
// module scope. Returning a fresh object per call here would make it impossible for
// a test to assert on calls that component made through its own captured reference.
const mockWindow = {
  isMaximized: vi.fn().mockResolvedValue(false),
  listen: vi.fn().mockResolvedValue(() => {}),
  minimize: vi.fn().mockResolvedValue(undefined),
  toggleMaximize: vi.fn().mockResolvedValue(undefined),
  close: vi.fn().mockResolvedValue(undefined),
  show: vi.fn().mockResolvedValue(undefined),
  setFocus: vi.fn().mockResolvedValue(undefined),
};

vi.mock('@tauri-apps/api/window', () => ({
  getCurrentWindow: vi.fn(() => mockWindow),
}));

vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn().mockResolvedValue(() => {}),
  emit: vi.fn().mockResolvedValue(undefined),
}));

vi.mock('@tauri-apps/api/app', () => ({
  getVersion: vi.fn().mockResolvedValue('0.0.0-test'),
}));

vi.mock('@tauri-apps/plugin-dialog', () => ({
  open: vi.fn().mockResolvedValue(null),
  save: vi.fn().mockResolvedValue(null),
  ask: vi.fn().mockResolvedValue(false),
}));

vi.mock('@tauri-apps/plugin-process', () => ({
  relaunch: vi.fn().mockResolvedValue(undefined),
}));

vi.mock('@tauri-apps/plugin-updater', () => ({
  check: vi.fn().mockResolvedValue(null),
}));
