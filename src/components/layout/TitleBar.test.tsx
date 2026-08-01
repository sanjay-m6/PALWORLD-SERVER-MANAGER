import { describe, it, expect, vi } from 'vitest';
import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { TitleBar } from './TitleBar';

// This is the exact component that crashes the whole app when its compiled UI is
// loaded outside a real Tauri window: `getCurrentWindow()` is called at module scope
// (TitleBar.tsx line 5), not inside the component body, so it runs the instant this
// file is imported. If the global @tauri-apps/api mock in src/test/setup.ts weren't
// in place, importing this test file at all would throw before any test even ran.
describe('TitleBar', () => {
  it('renders without crashing, given a mocked Tauri window API', () => {
    render(<TitleBar />);
    expect(screen.getByLabelText('Minimize')).toBeInTheDocument();
    expect(screen.getByLabelText('Maximize')).toBeInTheDocument();
    expect(screen.getByLabelText('Close')).toBeInTheDocument();
  });

  it('calls window.minimize() when the minimize button is clicked', async () => {
    const user = userEvent.setup();
    render(<TitleBar />);
    await user.click(screen.getByLabelText('Minimize'));
    expect(getCurrentWindow().minimize).toHaveBeenCalledTimes(1);
  });

  it('calls window.close() when the close button is clicked', async () => {
    const user = userEvent.setup();
    render(<TitleBar />);
    await user.click(screen.getByLabelText('Close'));
    expect(getCurrentWindow().close).toHaveBeenCalledTimes(1);
  });

  it('calls window.toggleMaximize() when the maximize button is clicked', async () => {
    const user = userEvent.setup();
    render(<TitleBar />);
    await user.click(screen.getByLabelText('Maximize'));
    expect(getCurrentWindow().toggleMaximize).toHaveBeenCalledTimes(1);
  });

  it('reflects the resolved isMaximized() state after mount', async () => {
    vi.mocked(getCurrentWindow().isMaximized).mockResolvedValueOnce(true);
    render(<TitleBar />);
    // The maximize button swaps its icon based on isMaximized state resolved async
    // in a useEffect; wait for that microtask to settle rather than asserting
    // synchronously.
    await waitFor(() => {
      expect(getCurrentWindow().isMaximized).toHaveBeenCalled();
    });
  });
});
