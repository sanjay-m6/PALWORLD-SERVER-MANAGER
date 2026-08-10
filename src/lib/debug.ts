import { invoke } from '@tauri-apps/api/core';
import { useAppStore } from '../stores/useAppStore';

function isDebugMode(): boolean {
  return useAppStore.getState().debugMode;
}

/// Forwards a message to the backend's own log file (startup.log in the app data
/// dir -- see main.rs's setup_logging), so debug traces survive on a production
/// build where the user doesn't have devtools open to read the browser console.
/// Fire-and-forget: logging must never itself become something that can hang or
/// throw into the caller's flow.
function logToBackend(message: string): void {
  invoke('log_frontend_debug', { message }).catch(() => {});
}

/// Pushes a line into the same in-app console the Logs tab renders (serverLogs in
/// useAppStore, fed by addLogLine). Without this, debug traces only ever reached the
/// browser devtools console or a log file the app has no way to view -- both
/// invisible unless you already knew to go look for them. Routing through here means
/// "turn on Debug Mode, then watch the Logs tab" actually shows something, live, in
/// the one place already being watched. Skipped when there's no server context
/// (serverId null) since serverLogs is keyed per-server.
function logToPanel(serverId: number | null, level: 'info' | 'error', message: string): void {
  if (serverId === null) return;
  useAppStore.getState().addLogLine(serverId, {
    timestamp: new Date().toLocaleTimeString('en-US', { hour12: false }),
    level,
    message: `[DEBUG] ${message}`,
  });
}

/// Verbose, step-by-step logging (console + backend log file + the server's Logs tab
/// console) for diagnosing slow or stuck operations. Gated behind the debugMode store
/// flag (Settings > Debug Mode) so normal operation stays quiet. Pass the relevant
/// server's id so the trace shows up in that server's Logs tab; pass null if there's
/// no server context for this message.
export function debugLog(serverId: number | null, ...args: unknown[]): void {
  if (!isDebugMode()) return;
  // eslint-disable-next-line no-console
  console.log('[DEBUG]', new Date().toISOString(), ...args);
  const message = args.map((a) => (typeof a === 'string' ? a : JSON.stringify(a))).join(' ');
  logToBackend(message);
  logToPanel(serverId, 'info', message);
}

/// Runs `promise`, logging its start/success when debug mode is on. No timeout is
/// enforced here -- an earlier version raced every step against a 30s cutoff, but
/// that turned out to be chasing a debugger artifact (VS Code's LLDB itself getting
/// stuck managing this app's ~78 OS threads, not a real hang in the app -- confirmed
/// by reproducing clean outside the debugger), so an arbitrary cutoff was more
/// likely to misfire on a genuinely slow operation (e.g. a large restore) than to
/// catch anything real.
///
/// Failures are always logged -- console, backend log file, AND the Logs tab
/// console -- regardless of whether debug mode is on, since that's exactly the
/// information needed to diagnose a real problem on a system that may not have had
/// debug mode enabled ahead of time.
export async function debugStep<T>(serverId: number | null, label: string, promise: Promise<T>): Promise<T> {
  const start = performance.now();
  debugLog(serverId, `-> starting: ${label}`);
  try {
    const result = await promise;
    debugLog(serverId, `<- completed: ${label} (${Math.round(performance.now() - start)}ms)`);
    return result;
  } catch (e) {
    const message = `FAILED after ${Math.round(performance.now() - start)}ms: ${label}: ${e}`;
    // eslint-disable-next-line no-console
    console.error('[DEBUG]', message, e);
    logToBackend(message);
    logToPanel(serverId, 'error', message);
    throw e;
  }
}
