import { describe, it, expect, beforeEach, vi } from 'vitest';
import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { open } from '@tauri-apps/plugin-dialog';
import { BackupsTab } from './BackupsTab';
import { tauriCommands } from '../../lib/tauri';
import { useAppStore, type Server } from '../../stores/useAppStore';

// join() normally resolves via IPC to the Rust side for platform-correct path
// separators; a plain "/" join is fine for asserting on the call args in a test.
vi.mock('@tauri-apps/api/path', () => ({
  join: vi.fn((...parts: string[]) => Promise.resolve(parts.join('/'))),
}));

// Captures whatever callback BackupsTab registers for 'restore-progress' so tests
// can simulate the backend emitting real-time restore phase events.
let restoreProgressCallback: ((event: { payload: { serverId: number; stage: string } }) => void) | undefined;
vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn((eventName: string, callback: any) => {
    if (eventName === 'restore-progress') {
      restoreProgressCallback = callback;
    }
    return Promise.resolve(() => {});
  }),
}));

// Regression coverage for the backup-safety hardening: (1) deleting a backup now
// requires deliberately typing DELETE, matching the same bar this app sets for
// wiping save data or resetting config, instead of a native OK/Cancel dialog that's
// easy to click through without reading; (2) a protected backup's Delete button must
// be genuinely blocked in the UI, not just rejected server-side; (3) restoring into a
// running server now actually stops it first and says so up front, instead of the
// confirmation just closing with no visible effect and no explanation.
vi.mock('../../lib/tauri', async () => {
  const actual = await vi.importActual<typeof import('../../lib/tauri')>('../../lib/tauri');
  return {
    ...actual,
    tauriCommands: {
      ...actual.tauriCommands,
      getBackups: vi.fn(),
      getSetting: vi.fn().mockResolvedValue(null),
      deleteBackup: vi.fn().mockResolvedValue(undefined),
      setBackupProtected: vi.fn().mockResolvedValue(undefined),
      restoreBackup: vi.fn().mockResolvedValue(undefined),
      stopServer: vi.fn().mockResolvedValue(undefined),
      exportBackup: vi.fn().mockResolvedValue(undefined),
      defaultExportExtension: vi.fn().mockResolvedValue('tar.gz'),
      pathExists: vi.fn().mockResolvedValue(false),
      getServers: vi.fn().mockResolvedValue([]),
    },
  };
});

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
  } as Server;
}

const unprotectedBackup = {
  id: 1,
  serverId: 1,
  backupType: 'manual',
  filePath: '/backups/1/backup_a.zip',
  size: 1024,
  includesConfigs: true,
  includesSaves: true,
  verified: false,
  createdAt: new Date().toISOString(),
  label: 'Before risky change',
  notes: null,
  isProtected: false,
  status: 'completed',
  hash: null,
};

const protectedBackup = {
  ...unprotectedBackup,
  id: 2,
  label: 'My only good backup',
  isProtected: true,
};

beforeEach(() => {
  vi.mocked(tauriCommands.getBackups).mockResolvedValue([unprotectedBackup, protectedBackup]);
  vi.mocked(tauriCommands.deleteBackup).mockClear();
  vi.mocked(tauriCommands.restoreBackup).mockClear().mockResolvedValue(undefined);
  vi.mocked(tauriCommands.stopServer).mockClear();
  vi.mocked(tauriCommands.exportBackup).mockClear();
  vi.mocked(tauriCommands.pathExists).mockClear().mockResolvedValue(false);
  vi.mocked(tauriCommands.getServers).mockClear().mockResolvedValue([makeServer({ status: 'stopped' })]);
  vi.mocked(open).mockReset().mockResolvedValue(null);
  restoreProgressCallback = undefined;
  useAppStore.setState({ servers: [makeServer()] });
});

describe('BackupsTab delete safety', () => {
  it('requires typing DELETE before the confirm button becomes enabled', async () => {
    const user = userEvent.setup();
    render(<BackupsTab serverId={1} />);

    const deleteButtons = await screen.findAllByRole('button', { name: 'Delete' });
    await user.click(deleteButtons[0]); // the unprotected backup

    const confirmButton = await screen.findByRole('button', { name: /delete backup/i });
    expect(confirmButton).toBeDisabled();

    const input = screen.getByPlaceholderText('DELETE');
    await user.type(input, 'delete'); // wrong case must not satisfy it
    expect(confirmButton).toBeDisabled();

    await user.clear(input);
    await user.type(input, 'DELETE');
    expect(confirmButton).not.toBeDisabled();

    await user.click(confirmButton);
    await waitFor(() => expect(tauriCommands.deleteBackup).toHaveBeenCalledWith(unprotectedBackup.id));
  });

  it('blocks deleting a protected backup from the UI without calling the backend', async () => {
    const user = userEvent.setup();
    render(<BackupsTab serverId={1} />);

    await screen.findAllByRole('button', { name: 'Delete' });
    const protectedRow = screen.getByText('My only good backup').closest('.glass-card') as HTMLElement;
    const protectedDeleteButton = within(protectedRow).getByRole('button', { name: 'Delete' });

    expect(protectedDeleteButton).toBeDisabled();

    await user.click(protectedDeleteButton);
    expect(tauriCommands.deleteBackup).not.toHaveBeenCalled();
    // No confirmation modal should have opened either.
    expect(screen.queryByPlaceholderText('DELETE')).not.toBeInTheDocument();
  });

  it('toggling protection calls setBackupProtected with the right target state', async () => {
    const user = userEvent.setup();
    render(<BackupsTab serverId={1} />);

    await screen.findAllByRole('button', { name: 'Delete' });
    const unprotectedRow = screen.getByText('Before risky change').closest('.glass-card') as HTMLElement;
    const protectButton = within(unprotectedRow).getByRole('button', { name: 'Protect' });

    await user.click(protectButton);
    expect(tauriCommands.setBackupProtected).toHaveBeenCalledWith(unprotectedBackup.id, true);
  });
});

describe('BackupsTab restore safety', () => {
  it('stops a running server before restoring, and says so in the confirmation', async () => {
    useAppStore.setState({ servers: [makeServer({ status: 'running' })] });
    const user = userEvent.setup();
    render(<BackupsTab serverId={1} />);

    const restoreButtons = await screen.findAllByRole('button', { name: 'Restore' });
    await user.click(restoreButtons[0]);

    // The actual bug: the user had no idea the server would need to be stopped.
    expect(screen.getByText(/currently running/i)).toBeInTheDocument();

    const input = screen.getByPlaceholderText('RESTORE');
    await user.type(input, 'RESTORE');
    const confirmButton = screen.getByRole('button', { name: /restore backup/i });
    await user.click(confirmButton);

    await waitFor(() => expect(tauriCommands.restoreBackup).toHaveBeenCalledWith(1, unprotectedBackup.id));
    // Must stop the server BEFORE attempting the restore, not after/never.
    const stopOrder = vi.mocked(tauriCommands.stopServer).mock.invocationCallOrder[0];
    const restoreOrder = vi.mocked(tauriCommands.restoreBackup).mock.invocationCallOrder[0];
    expect(stopOrder).toBeLessThan(restoreOrder);
  });

  it('refreshes the global servers store after stopping, so a second Restore click does not redundantly stop an already-stopped server', async () => {
    // The actual reported bug: after a successful stop, the global `servers` store
    // was never refreshed, so isServerRunning kept reading the stale pre-stop
    // "running" status -- clicking Restore again re-showed "Stopping server..." and
    // re-ran the whole stop sequence against a server that was already stopped.
    useAppStore.setState({ servers: [makeServer({ status: 'running' })] });
    vi.mocked(tauriCommands.getServers).mockResolvedValue([makeServer({ status: 'stopped' })]);
    const user = userEvent.setup();
    render(<BackupsTab serverId={1} />);

    const restoreButtons = await screen.findAllByRole('button', { name: 'Restore' });
    await user.click(restoreButtons[0]);
    await user.type(screen.getByPlaceholderText('RESTORE'), 'RESTORE');
    await user.click(screen.getByRole('button', { name: /restore backup/i }));

    await waitFor(() => expect(tauriCommands.stopServer).toHaveBeenCalledTimes(1));
    await waitFor(() => expect(tauriCommands.getServers).toHaveBeenCalled());
    // The store must actually reflect the refreshed (stopped) status now.
    await waitFor(() => expect(useAppStore.getState().servers[0].status).toBe('stopped'));
  });

  it('does not attempt to stop an already-stopped server', async () => {
    useAppStore.setState({ servers: [makeServer({ status: 'stopped' })] });
    const user = userEvent.setup();
    render(<BackupsTab serverId={1} />);

    const restoreButtons = await screen.findAllByRole('button', { name: 'Restore' });
    await user.click(restoreButtons[0]);

    expect(screen.queryByText(/currently running/i)).not.toBeInTheDocument();

    const input = screen.getByPlaceholderText('RESTORE');
    await user.type(input, 'RESTORE');
    await user.click(screen.getByRole('button', { name: /restore backup/i }));

    await waitFor(() => expect(tauriCommands.restoreBackup).toHaveBeenCalled());
    expect(tauriCommands.stopServer).not.toHaveBeenCalled();
  });

  it('requires typing RESTORE before the confirm button is enabled', async () => {
    const user = userEvent.setup();
    render(<BackupsTab serverId={1} />);

    const restoreButtons = await screen.findAllByRole('button', { name: 'Restore' });
    await user.click(restoreButtons[0]);

    const confirmButton = screen.getByRole('button', { name: /restore backup/i });
    expect(confirmButton).toBeDisabled();

    await user.type(screen.getByPlaceholderText('RESTORE'), 'restore');
    expect(confirmButton).toBeDisabled();
  });

  it('shows live step-by-step progress from restore-progress events, then auto-closes on completion', async () => {
    // The two things asked for: (1) clear messages that each step is actually
    // happening, driven by the backend's own real-time progress events rather than
    // one static "Restoring..."; (2) the dialog closing itself once truly done,
    // instead of the user having to click out of it.
    let resolveRestore: () => void;
    vi.mocked(tauriCommands.restoreBackup).mockReturnValue(
      new Promise((resolve) => { resolveRestore = () => resolve(undefined); })
    );

    const user = userEvent.setup();
    render(<BackupsTab serverId={1} />);

    const restoreButtons = await screen.findAllByRole('button', { name: 'Restore' });
    await user.click(restoreButtons[0]);
    await user.type(screen.getByPlaceholderText('RESTORE'), 'RESTORE');
    await user.click(screen.getByRole('button', { name: /restore backup/i }));

    await waitFor(() => expect(tauriCommands.restoreBackup).toHaveBeenCalled());
    expect(restoreProgressCallback).toBeDefined();

    // Simulate the backend emitting real progress while the restore is in flight.
    restoreProgressCallback!({ payload: { serverId: 1, stage: 'validating' } });
    expect(await screen.findByText('Validating backup archive...')).toBeInTheDocument();

    restoreProgressCallback!({ payload: { serverId: 1, stage: 'extracting' } });
    expect(await screen.findByText('Restoring files...')).toBeInTheDocument();

    // An event for a DIFFERENT server must be ignored.
    restoreProgressCallback!({ payload: { serverId: 999, stage: 'validating' } });
    expect(screen.getByText('Restoring files...')).toBeInTheDocument();

    resolveRestore!();
    expect(await screen.findByText('Restore complete!')).toBeInTheDocument();

    // The dialog must close itself shortly after -- no click required.
    await waitFor(() => expect(screen.queryByText('Restore complete!')).not.toBeInTheDocument(), { timeout: 3000 });
  });
});

// The hang-safety-net mechanism (debugStep, formerly a local withTimeout) has its
// own dedicated, fast unit tests in src/lib/debug.test.ts -- no need to duplicate
// timeout-mechanics tests here.

describe('BackupsTab export', () => {
  // Regression coverage: exporting used to open the native save-file dialog
  // (plugin-dialog's save()), which on a real setup reliably froze the entire app
  // (OS-level "not responding") after this app had shown a native elevation prompt
  // earlier in the session -- while the folder picker (open()) kept working fine in
  // that exact scenario. Export now uses the folder picker plus a generated
  // filename instead, specifically to avoid the API that was observed to hang.
  it('uses the directory picker, not the save-file dialog, and builds the destination path from a generated filename', async () => {
    vi.mocked(open).mockResolvedValue('/home/user/Documents');
    const user = userEvent.setup();
    render(<BackupsTab serverId={1} />);

    const exportButtons = await screen.findAllByRole('button', { name: 'Export' });
    await user.click(exportButtons[0]);

    await waitFor(() => expect(tauriCommands.exportBackup).toHaveBeenCalled());

    // Confirms a directory-picker call shape (not a save-file call with filters).
    expect(open).toHaveBeenCalledWith(expect.objectContaining({ directory: true }));
    expect(tauriCommands.exportBackup).toHaveBeenCalledWith(
      unprotectedBackup.id,
      '/home/user/Documents/PalServer_Backup_Before_risky_change.tar.gz'
    );
  });

  it('does nothing if the folder picker is cancelled', async () => {
    vi.mocked(open).mockResolvedValue(null);
    const user = userEvent.setup();
    render(<BackupsTab serverId={1} />);

    const exportButtons = await screen.findAllByRole('button', { name: 'Export' });
    await user.click(exportButtons[0]);

    await waitFor(() => expect(open).toHaveBeenCalled());
    expect(tauriCommands.exportBackup).not.toHaveBeenCalled();
  });

  // Regression coverage: switching away from the native save-file dialog lost its
  // built-in "this file already exists" overwrite prompt for free. This must never
  // silently overwrite an existing backup file -- the user has to explicitly say so.
  it('shows a conflict warning instead of silently overwriting when the destination file already exists', async () => {
    vi.mocked(open).mockResolvedValue('/home/user/Documents');
    vi.mocked(tauriCommands.pathExists).mockResolvedValue(true);
    const user = userEvent.setup();
    render(<BackupsTab serverId={1} />);

    const exportButtons = await screen.findAllByRole('button', { name: 'Export' });
    await user.click(exportButtons[0]);

    expect(await screen.findByText('File Already Exists')).toBeInTheDocument();
    expect(tauriCommands.exportBackup).not.toHaveBeenCalled();
  });

  it('proceeds with the export once the user explicitly confirms overwriting', async () => {
    vi.mocked(open).mockResolvedValue('/home/user/Documents');
    vi.mocked(tauriCommands.pathExists).mockResolvedValue(true);
    const user = userEvent.setup();
    render(<BackupsTab serverId={1} />);

    const exportButtons = await screen.findAllByRole('button', { name: 'Export' });
    await user.click(exportButtons[0]);
    await screen.findByText('File Already Exists');

    await user.click(screen.getByRole('button', { name: /overwrite file/i }));

    await waitFor(() => expect(tauriCommands.exportBackup).toHaveBeenCalledWith(
      unprotectedBackup.id,
      '/home/user/Documents/PalServer_Backup_Before_risky_change.tar.gz'
    ));
  });

  it('does not export if the user cancels the overwrite conflict warning', async () => {
    vi.mocked(open).mockResolvedValue('/home/user/Documents');
    vi.mocked(tauriCommands.pathExists).mockResolvedValue(true);
    const user = userEvent.setup();
    render(<BackupsTab serverId={1} />);

    const exportButtons = await screen.findAllByRole('button', { name: 'Export' });
    await user.click(exportButtons[0]);
    await screen.findByText('File Already Exists');

    await user.click(screen.getByRole('button', { name: 'Cancel' }));

    expect(screen.queryByText('File Already Exists')).not.toBeInTheDocument();
    expect(tauriCommands.exportBackup).not.toHaveBeenCalled();
  });
});
