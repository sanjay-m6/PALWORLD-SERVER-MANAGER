import { describe, it, expect, vi } from 'vitest';
import { act, renderHook } from '@testing-library/react';
import { useInstallPipelineVisibility, type InstallPipelineInstallState } from './useInstallPipelineVisibility';

// Regression coverage for the "update pipeline gets stuck open" bug: dismissing the
// completion popup used to only force installState.stage back to 'Preparing' without
// closing the dashboard panel behind it (nothing else auto-closed it), so it stayed
// visibly stuck open forever showing a manually-corrupted "Preparing" stage next to
// whatever progress value was last received -- sometimes "Downloading", sometimes
// 100%, depending on what tick happened to be last-received before dismissal.
describe('useInstallPipelineVisibility', () => {
  it('opens the dashboard when an install/update starts', () => {
    const { result, rerender } = renderHook(
      (installState: InstallPipelineInstallState) => useInstallPipelineVisibility(installState),
      { initialProps: { isInstalling: false, stage: 'stopped' } },
    );
    expect(result.current.showDashboard).toBe(false);

    rerender({ isInstalling: true, stage: 'preparing' });
    expect(result.current.showDashboard).toBe(true);
  });

  it('pops the completion modal exactly once, on the transition into "completed"', () => {
    const { result, rerender } = renderHook(
      (installState: InstallPipelineInstallState) => useInstallPipelineVisibility(installState),
      { initialProps: { isInstalling: true, stage: 'downloading' } },
    );
    expect(result.current.showCompletionModal).toBe(false);

    rerender({ isInstalling: false, stage: 'completed' });
    expect(result.current.showCompletionModal).toBe(true);

    // A further re-render that still reports 'completed' (e.g. an unrelated parent
    // re-render) must not re-trigger it after the user already dismissed it.
    act(() => result.current.dismissCompletionModal());
    rerender({ isInstalling: false, stage: 'completed' });
    expect(result.current.showCompletionModal).toBe(false);
  });

  it('the actual bug: dismissing the completion modal also closes the dashboard, not just the popup', () => {
    const { result, rerender } = renderHook(
      (installState: InstallPipelineInstallState) => useInstallPipelineVisibility(installState),
      { initialProps: { isInstalling: true, stage: 'downloading' } },
    );
    rerender({ isInstalling: false, stage: 'completed' });
    expect(result.current.showDashboard).toBe(true);
    expect(result.current.showCompletionModal).toBe(true);

    act(() => result.current.dismissCompletionModal());

    expect(result.current.showCompletionModal).toBe(false);
    expect(result.current.showDashboard).toBe(false);
  });

  it('the separate manual "Dismiss Dashboard" button closes only the dashboard', () => {
    const { result, rerender } = renderHook(
      (installState: InstallPipelineInstallState) => useInstallPipelineVisibility(installState),
      { initialProps: { isInstalling: true, stage: 'failed' } },
    );
    rerender({ isInstalling: false, stage: 'failed' });
    expect(result.current.showDashboard).toBe(true);

    act(() => result.current.dismissDashboard());
    expect(result.current.showDashboard).toBe(false);
  });

  it('calls onCompleted exactly once when the transition into "completed" happens', () => {
    const onCompleted = vi.fn();
    const { rerender } = renderHook(
      (installState: InstallPipelineInstallState) => useInstallPipelineVisibility(installState, onCompleted),
      { initialProps: { isInstalling: true, stage: 'downloading' } },
    );
    expect(onCompleted).not.toHaveBeenCalled();

    rerender({ isInstalling: false, stage: 'completed' });
    expect(onCompleted).toHaveBeenCalledTimes(1);

    // Re-rendering with the same 'completed' stage must not call it again.
    rerender({ isInstalling: false, stage: 'completed' });
    expect(onCompleted).toHaveBeenCalledTimes(1);
  });
});
