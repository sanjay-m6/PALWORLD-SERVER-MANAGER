import { describe, it, expect, beforeEach, vi } from 'vitest';
import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { ConfigEditor } from './ConfigEditor';
import { useAppStore } from '../../stores/useAppStore';
import { tauriCommands } from '../../lib/tauri';

// Regression coverage: saving a server's configuration used to leave the global
// `servers` store stale -- every other view reading from it (the Firewall tab's port
// cards, the server detail top bar's PORT/SLOTS display, etc.) kept showing whatever
// was loaded when the page was first opened, until the user navigated away and back.
// handleSave must refetch and push the updated server list into the store.
vi.mock('../../lib/tauri', async () => {
  const actual = await vi.importActual<typeof import('../../lib/tauri')>('../../lib/tauri');
  return {
    ...actual,
    tauriCommands: {
      ...actual.tauriCommands,
      getServerConfig: vi.fn().mockResolvedValue({
        publicPort: 8211,
        queryPort: 27015,
        rconPort: 25575,
        restApiPort: 8212,
        rconEnabled: true,
        restApiEnabled: true,
        serverPlayerMaxNum: 32,
      }),
      saveServerConfig: vi.fn().mockResolvedValue(undefined),
      getServers: vi.fn().mockResolvedValue([{ id: 1, name: 'Updated Name' }]),
    },
  };
});

beforeEach(() => {
  useAppStore.setState({ servers: [] });
  vi.mocked(tauriCommands.getServers).mockClear();
});

describe('ConfigEditor save', () => {
  it('refreshes the global servers store after a successful save', async () => {
    const user = userEvent.setup();
    render(<ConfigEditor serverId={1} />);

    const saveButton = await screen.findByRole('button', { name: /save configuration/i });
    await user.click(saveButton);

    await waitFor(() => expect(tauriCommands.getServers).toHaveBeenCalledTimes(1));
    expect(useAppStore.getState().servers).toEqual([{ id: 1, name: 'Updated Name' }]);
  });
});
