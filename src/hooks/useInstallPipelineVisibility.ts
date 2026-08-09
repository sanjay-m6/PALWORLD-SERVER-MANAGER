import { useEffect, useRef, useState } from 'react';

/// Drives the two visibility flags for the install/update pipeline UI (the "Active
/// Installation Dashboard" panel and the "Installation/Update Completed!" popup on top
/// of it) purely off `installState.isInstalling`/`stage` transitions -- no JSX, no
/// Tauri calls, so it's testable without mounting the rest of ServerDetail's
/// OverviewTab or mocking its many `tauriCommands` dependencies.
///
/// Extracted after a real bug here: dismissing the completion popup used to only
/// force `installState.stage` back to 'Preparing' without closing the dashboard panel
/// underneath it (nothing else auto-closed it), so it stayed stuck open forever
/// showing a manually-corrupted "Preparing" stage next to whatever progress value was
/// last received. `dismissCompletionModal` now simply closes both flags instead.
export interface InstallPipelineInstallState {
  isInstalling: boolean;
  stage?: string;
}

export interface InstallPipelineVisibility {
  showDashboard: boolean;
  showCompletionModal: boolean;
  /** Closes the completion popup AND the dashboard panel behind it. */
  dismissCompletionModal: () => void;
  /** Closes just the dashboard panel (the separate "Dismiss Dashboard" button). */
  dismissDashboard: () => void;
}

export function useInstallPipelineVisibility(
  installState: InstallPipelineInstallState,
  onCompleted?: () => void,
): InstallPipelineVisibility {
  const [showDashboard, setShowDashboard] = useState(false);
  const [showCompletionModal, setShowCompletionModal] = useState(false);
  const lastStage = useRef(installState.stage);
  const onCompletedRef = useRef(onCompleted);
  onCompletedRef.current = onCompleted;

  // Auto-open the dashboard whenever an install/update starts.
  useEffect(() => {
    if (installState.isInstalling) {
      setShowDashboard(true);
    }
  }, [installState.isInstalling]);

  // Pop the completion modal exactly once, on the transition into 'completed' --
  // not on every render where stage already happens to equal 'completed' (e.g. after
  // dismissal, which intentionally leaves stage as 'completed').
  useEffect(() => {
    if (lastStage.current !== 'completed' && installState.stage === 'completed') {
      setShowCompletionModal(true);
      onCompletedRef.current?.();
    }
    lastStage.current = installState.stage;
  }, [installState.stage]);

  const dismissCompletionModal = () => {
    setShowCompletionModal(false);
    setShowDashboard(false);
  };

  const dismissDashboard = () => setShowDashboard(false);

  return { showDashboard, showCompletionModal, dismissCompletionModal, dismissDashboard };
}
