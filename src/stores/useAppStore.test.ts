import { describe, it, expect, beforeEach, vi, afterEach } from 'vitest';
import { useAppStore, type Server, type LogLine } from './useAppStore';

function makeLogLine(message: string): LogLine {
  return { timestamp: new Date().toISOString(), level: 'info', message };
}

function makeServer(overrides: Partial<Server> = {}): Server {
  return {
    id: 1,
    name: 'Test Server',
    description: '',
    installPath: '/tmp/server',
    savePath: '',
    status: 'stopped',
    ports: { gamePort: 8211, queryPort: 27015, rconPort: 25575, restApiPort: 8212 },
    rconConfig: { enabled: true, password: '' },
    restApiConfig: { enabled: true, port: 8212 },
    maxPlayers: 32,
    adminPassword: '',
    serverPassword: null,
    isPublic: false,
    preset: 'Balanced',
    startupArgs: null,
    crossplayPlatforms: '[]',
    autoStart: false,
    autoRestartSchedule: null,
    createdAt: '',
    lastStarted: null,
    configJson: '{}',
    branch: 'public',
    host: '127.0.0.1',
    isRemote: false,
    autoRestart: true,
    runAsAdmin: false,
    optimizeRam: true,
    ...overrides,
  };
}

// Zustand stores are module-level singletons -- reset the fields each test touches
// so tests don't leak state into each other.
beforeEach(() => {
  useAppStore.setState({
    servers: [],
    serverLogs: {},
    notification: null,
    installStates: {},
    sidebarCollapsed: false,
  });
});

describe('setServers / updateServerStatus', () => {
  it('replaces the server list wholesale', () => {
    useAppStore.getState().setServers([makeServer({ id: 1 }), makeServer({ id: 2 })]);
    expect(useAppStore.getState().servers).toHaveLength(2);
  });

  it('updates only the targeted server, leaving others untouched', () => {
    useAppStore.getState().setServers([
      makeServer({ id: 1, status: 'stopped' }),
      makeServer({ id: 2, status: 'stopped' }),
    ]);

    useAppStore.getState().updateServerStatus(1, 'running');

    const servers = useAppStore.getState().servers;
    expect(servers.find((s) => s.id === 1)?.status).toBe('running');
    expect(servers.find((s) => s.id === 2)?.status).toBe('stopped');
  });
});

describe('addLogLine', () => {
  it('appends log lines per server id', () => {
    useAppStore.getState().addLogLine(1, makeLogLine('line one'));
    useAppStore.getState().addLogLine(1, makeLogLine('line two'));
    expect(useAppStore.getState().serverLogs[1].map((l) => l.message)).toEqual(['line one', 'line two']);
  });

  it('caps stored log lines at 500 per server, keeping the most recent', () => {
    for (let i = 0; i < 550; i++) {
      useAppStore.getState().addLogLine(1, makeLogLine(`line ${i}`));
    }
    const logs = useAppStore.getState().serverLogs[1];
    expect(logs).toHaveLength(500);
    expect(logs[0].message).toBe('line 50'); // the oldest 50 should have been dropped
    expect(logs[499].message).toBe('line 549');
  });

  it('clearLogs empties only the targeted server', () => {
    useAppStore.getState().addLogLine(1, makeLogLine('a'));
    useAppStore.getState().addLogLine(2, makeLogLine('b'));
    useAppStore.getState().clearLogs(1);
    expect(useAppStore.getState().serverLogs[1]).toEqual([]);
    expect(useAppStore.getState().serverLogs[2].map((l) => l.message)).toEqual(['b']);
  });
});

describe('showNotification / clearNotification', () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });
  afterEach(() => {
    vi.useRealTimers();
  });

  it('sets the notification', () => {
    useAppStore.getState().showNotification('success', 'It worked');
    expect(useAppStore.getState().notification).toEqual({ type: 'success', message: 'It worked' });
  });

  it('auto-clears the notification after 5 seconds', () => {
    useAppStore.getState().showNotification('error', 'Something failed');
    expect(useAppStore.getState().notification).not.toBeNull();

    vi.advanceTimersByTime(5000);
    expect(useAppStore.getState().notification).toBeNull();
  });

  it('does not clear a newer notification that replaced an older one before its timeout fired', () => {
    useAppStore.getState().showNotification('info', 'First');
    vi.advanceTimersByTime(2000);
    useAppStore.getState().showNotification('info', 'Second');

    // The first notification's timeout fires here (5s after it was shown), but the
    // message no longer matches, so it must not clobber the second notification.
    vi.advanceTimersByTime(3000);
    expect(useAppStore.getState().notification?.message).toBe('Second');
  });

  it('clearNotification clears immediately', () => {
    useAppStore.getState().showNotification('warning', 'Careful');
    useAppStore.getState().clearNotification();
    expect(useAppStore.getState().notification).toBeNull();
  });
});

describe('setInstallState speed/eta calculation', () => {
  it('initializes a server with no prior install state to sane defaults', () => {
    useAppStore.getState().setInstallState(1, { isInstalling: true, status: 'Downloading' });
    const state = useAppStore.getState().installStates[1];
    expect(state.isInstalling).toBe(true);
    expect(state.speed).toBe(0);
    expect(state.eta).toBeNull();
  });

  it('resets speed and eta to zero/null once the install finishes', () => {
    useAppStore.getState().setInstallState(1, { bytesDownloaded: 1000, bytesTotal: 10000 });
    useAppStore.getState().setInstallState(1, { status: 'finished' });
    const state = useAppStore.getState().installStates[1];
    expect(state.speed).toBe(0);
    expect(state.eta).toBeNull();
  });

  it('resets speed and eta to zero/null once the install fails', () => {
    useAppStore.getState().setInstallState(1, { bytesDownloaded: 1000, bytesTotal: 10000 });
    useAppStore.getState().setInstallState(1, { status: 'failed' });
    const state = useAppStore.getState().installStates[1];
    expect(state.speed).toBe(0);
    expect(state.eta).toBeNull();
  });

  it('keeps per-server install state independent', () => {
    useAppStore.getState().setInstallState(1, { status: 'Downloading' });
    useAppStore.getState().setInstallState(2, { status: 'Verifying' });
    expect(useAppStore.getState().installStates[1].status).toBe('Downloading');
    expect(useAppStore.getState().installStates[2].status).toBe('Verifying');
  });
});

describe('toggleSidebar', () => {
  it('flips the collapsed flag', () => {
    expect(useAppStore.getState().sidebarCollapsed).toBe(false);
    useAppStore.getState().toggleSidebar();
    expect(useAppStore.getState().sidebarCollapsed).toBe(true);
    useAppStore.getState().toggleSidebar();
    expect(useAppStore.getState().sidebarCollapsed).toBe(false);
  });
});

describe('setDebugMode', () => {
  it('updates the store and persists to localStorage', () => {
    useAppStore.getState().setDebugMode(true);
    expect(useAppStore.getState().debugMode).toBe(true);
    expect(localStorage.getItem('debug_mode')).toBe('true');

    useAppStore.getState().setDebugMode(false);
    expect(useAppStore.getState().debugMode).toBe(false);
    expect(localStorage.getItem('debug_mode')).toBe('false');
  });
});
