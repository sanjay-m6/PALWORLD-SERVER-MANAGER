import React, { useEffect, useState } from 'react';
import { useAppStore } from '../../stores/useAppStore';
import { tauriCommands, formatBytes } from '../../lib/tauri';
import type { Backup } from '../../stores/useAppStore';
import { CustomSelect } from '../ui/CustomSelect';
import { open } from '@tauri-apps/plugin-dialog';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { join } from '@tauri-apps/api/path';
import { listen } from '@tauri-apps/api/event';
import { debugStep, debugLog } from '../../lib/debug';

/// Maps the backend's restore-progress stage identifiers to what the modal actually
/// shows -- one clear sentence describing what's happening right now, instead of a
/// single static "Restoring..." for the whole operation.
const RESTORE_STAGE_LABELS: Record<string, string> = {
  stopping: 'Stopping server...',
  validating: 'Validating backup archive...',
  clearing: 'Clearing existing files...',
  extracting: 'Restoring files...',
  completed: 'Restore complete!',
};

export const BackupsTab: React.FC<{ serverId: number }> = ({ serverId }) => {
  const { showNotification, servers, setServers } = useAppStore();
  const server = servers.find((s) => s.id === serverId);
  const isServerRunning = server?.status === 'running' || server?.status === 'online';
  const [backups, setBackups] = useState<Backup[]>([]);
  const [isCreating, setIsCreating] = useState(false);
  const [isImporting, setIsImporting] = useState(false);
  const [isExporting, setIsExporting] = useState<number | null>(null);
  const [label, setLabel] = useState('');

  const [autoBackupEnabled, setAutoBackupEnabled] = useState(false);
  const [autoBackupInterval, setAutoBackupInterval] = useState('6h');
  const [autoBackupRetention, setAutoBackupRetention] = useState(10);
  const [savingSettings, setSavingSettings] = useState(false);

  const [restoreTarget, setRestoreTarget] = useState<Backup | null>(null);
  const [restoreConfirmText, setRestoreConfirmText] = useState('');
  const [isRestoring, setIsRestoring] = useState(false);
  const [restoreStage, setRestoreStage] = useState<string | null>(null);

  const [deleteTarget, setDeleteTarget] = useState<Backup | null>(null);
  const [deleteConfirmText, setDeleteConfirmText] = useState('');
  const [isDeleting, setIsDeleting] = useState(false);

  const [exportConflict, setExportConflict] = useState<{ backup: Backup; destPath: string } | null>(null);

  useEffect(() => {
    loadBackups();
  }, [serverId]);

  // Live step-by-step progress from the backend's restore_backup command (see
  // commands/backup.rs) -- each phase (validating/clearing/extracting/completed)
  // emits its own event as it starts, instead of the whole restore being one opaque
  // black-box call with a single static "Restoring..." for the user to stare at.
  useEffect(() => {
    const unlisten = listen<{ serverId: number; stage: string }>('restore-progress', (event) => {
      if (event.payload.serverId !== serverId) return;
      debugLog(serverId, 'restore-progress event', event.payload);
      setRestoreStage(event.payload.stage);
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, [serverId]);

  useEffect(() => {
    const loadAutoBackupSettings = async () => {
      try {
        const enabledVal = await tauriCommands.getSetting(`auto_backup_enabled_${serverId}`);
        setAutoBackupEnabled(enabledVal === 'true');

        const intervalVal = await tauriCommands.getSetting(`auto_backup_interval_${serverId}`);
        setAutoBackupInterval(intervalVal || '6h');

        const retentionVal = await tauriCommands.getSetting(`auto_backup_retention_${serverId}`);
        setAutoBackupRetention(retentionVal ? parseInt(retentionVal) : 10);
      } catch (e) {
        console.error('Failed to load auto backup settings:', e);
      }
    };
    loadAutoBackupSettings();
  }, [serverId]);

  const loadBackups = async () => {
    try {
      const data = await tauriCommands.getBackups(serverId);
      setBackups(data);
    } catch (e: any) {
      showNotification('error', `Failed to load backups: ${e}`);
    }
  };

  const handleSaveSettings = async () => {
    setSavingSettings(true);
    try {
      await tauriCommands.setSetting(`auto_backup_enabled_${serverId}`, autoBackupEnabled ? 'true' : 'false');
      await tauriCommands.setSetting(`auto_backup_interval_${serverId}`, autoBackupInterval);
      await tauriCommands.setSetting(`auto_backup_retention_${serverId}`, autoBackupRetention.toString());
      showNotification('success', 'Automatic backup settings updated successfully.');
    } catch (e: any) {
      showNotification('error', `Failed to update auto backup settings: ${e}`);
    } finally {
      setSavingSettings(false);
    }
  };

  const handleCreate = async () => {
    setIsCreating(true);
    try {
      await tauriCommands.createBackup(serverId, label || undefined);
      showNotification('success', 'Backup created successfully');
      setLabel('');
      await loadBackups();
    } catch (e: any) {
      showNotification('error', `Backup failed: ${e}`);
    } finally {
      setIsCreating(false);
    }
  };

  const handleRequestRestore = (backup: Backup) => {
    setRestoreTarget(backup);
    setRestoreConfirmText('');
  };

  const handleCloseRestoreModal = () => {
    // Closing the dialog closes the dialog -- it doesn't cancel a restore already
    // in flight (there's no cancellation path into the backend for that). But it
    // must still reset isRestoring/restoreStage, otherwise a restore that never
    // resolves (or one from a previous, now-abandoned attempt) leaves isRestoring
    // stuck true forever: the next click of "Restore" on this backup would skip
    // straight past the RESTORE confirmation gate and reopen directly into the
    // (still stuck) progress view.
    setRestoreTarget(null);
    setRestoreConfirmText('');
    setIsRestoring(false);
    setRestoreStage(null);
  };

  const handleConfirmRestore = async () => {
    if (!restoreTarget || restoreConfirmText !== 'RESTORE') return;
    setIsRestoring(true);
    setRestoreStage(null);
    debugLog(serverId, 'handleConfirmRestore: starting', { serverId, backupId: restoreTarget.id, isServerRunning });
    try {
      // The backend refuses to restore into a running server's files (they'd be in
      // use), but silently failing on that check with no context is exactly what was
      // happening before -- confirming here just closed the dialog with no visible
      // effect, since nothing actually told the user their server needed stopping
      // first. Stop it ourselves, through the same graceful path the Stop button
      // uses, so restoring "just works" instead of erroring on a precondition the
      // user was never told about.
      //
      // Every step is wrapped in debugStep (logs to console + backend log file when
      // Debug Mode is on in Settings), and the restore itself reports its own
      // real-time phase via the "restore-progress" event (see the listener above),
      // shown live in the modal below instead of one static "Restoring..." message.
      if (isServerRunning) {
        setRestoreStage('stopping');
        await debugStep(serverId, 'stopServer', tauriCommands.stopServer(serverId, false));
        // The global servers store doesn't refresh on its own -- without this,
        // isServerRunning keeps reading the pre-stop "running" status from stale
        // store data. Harmless the first time (the stop already happened
        // regardless), but it meant clicking Restore again afterward re-showed
        // "Stopping server..." and re-ran the whole stop sequence against a server
        // that was already stopped, because the store never caught up.
        const updated = await debugStep(serverId, 'getServers (post-stop refresh)', tauriCommands.getServers());
        setServers(updated);
      }
      await debugStep(serverId, 'restoreBackup', tauriCommands.restoreBackup(serverId, restoreTarget.id));
      setRestoreStage('completed');
      showNotification(
        'success',
        isServerRunning
          ? 'Backup restored. The server was stopped to do this -- start it again when you\'re ready.'
          : 'Backup restored successfully.'
      );
      // Briefly leave "Restore complete!" visible before auto-closing, so it reads
      // as a confirmed, deliberate completion instead of the dialog just vanishing.
      await new Promise((resolve) => setTimeout(resolve, 1200));
      setRestoreTarget(null);
      setRestoreConfirmText('');
    } catch (e: any) {
      showNotification('error', `Restore failed: ${e}`);
    } finally {
      setIsRestoring(false);
      setRestoreStage(null);
    }
  };

  const handleRequestDelete = (backup: Backup) => {
    if (backup.isProtected) {
      showNotification('warning', 'This backup is protected. Remove protection first if you really want to delete it.');
      return;
    }
    setDeleteTarget(backup);
    setDeleteConfirmText('');
  };

  const handleConfirmDelete = async () => {
    if (!deleteTarget || deleteConfirmText !== 'DELETE') return;
    setIsDeleting(true);
    try {
      await tauriCommands.deleteBackup(deleteTarget.id);
      showNotification('success', 'Backup deleted');
      setDeleteTarget(null);
      setDeleteConfirmText('');
      await loadBackups();
    } catch (e: any) {
      showNotification('error', `Delete failed: ${e}`);
    } finally {
      setIsDeleting(false);
    }
  };

  const handleToggleProtected = async (backup: Backup) => {
    try {
      await tauriCommands.setBackupProtected(backup.id, !backup.isProtected);
      await loadBackups();
    } catch (e: any) {
      showNotification('error', `Failed to update backup protection: ${e}`);
    }
  };

  const handleExport = async (backup: Backup) => {
    setIsExporting(backup.id);
    try {
      // zip on Windows, tar.gz elsewhere -- whatever the platform's own tools open
      // by default, so a backup handed off to someone else doesn't require them to
      // have anything beyond what's already on their system.
      debugLog(serverId, 'handleExport: starting', { backupId: backup.id });
      const ext = await debugStep(serverId, 'defaultExportExtension', tauriCommands.defaultExportExtension()).catch(() => 'zip');
      const baseName = backup.label ? `PalServer_Backup_${backup.label.replace(/\s+/g, '_')}` : `PalServer_Backup_${backup.id}`;
      const fileName = `${baseName}.${ext}`;

      // Deliberately a directory picker, not the save-file dialog: on a real setup,
      // the save dialog reliably froze the ENTIRE app (OS-level "not responding").
      // The folder picker was confirmed to keep working in that same environment, so
      // we use it plus a generated filename instead of asking for a full file path.
      // The trade-off: we lose the save dialog's own built-in "this file already
      // exists" prompt, so we check for that ourselves below instead of silently
      // overwriting.
      const destDir = await debugStep(
        serverId,
        'open directory picker',
        open({ directory: true, multiple: false, title: 'Choose a folder to export this backup to' })
      );

      if (!destDir || typeof destDir !== 'string') {
        debugLog(serverId, 'handleExport: directory picker returned nothing -- treating as cancelled');
        return;
      }

      const destPath = await debugStep(serverId, 'join(destDir, fileName)', join(destDir, fileName));

      const alreadyExists = await debugStep(serverId, 'pathExists', tauriCommands.pathExists(destPath));
      if (alreadyExists) {
        debugLog(serverId, 'handleExport: destination already exists, asking before overwriting', destPath);
        setExportConflict({ backup, destPath });
        return;
      }

      await runExport(backup, destPath);
    } catch (e: any) {
      console.error('[BackupsTab] Export failed:', e);
      showNotification('error', `Export failed: ${e}`);
    } finally {
      setIsExporting(null);
      // Native dialogs on some Linux desktop/portal configurations can leave the
      // webview without focus after closing -- restore it defensively so
      // subsequent clicks in the app don't appear to silently do nothing.
      getCurrentWindow().setFocus().catch(() => {});
    }
  };

  /// The actual file copy, shared between the normal (no conflict) path and the
  /// "yes, overwrite it" confirmation from the conflict modal.
  const runExport = async (backup: Backup, destPath: string) => {
    showNotification('info', 'Exporting backup...');
    await debugStep(serverId, 'exportBackup', tauriCommands.exportBackup(backup.id, destPath));
    showNotification('success', `Backup exported to ${destPath}`);
  };

  const handleConfirmOverwriteExport = async () => {
    if (!exportConflict) return;
    const { backup, destPath } = exportConflict;
    setExportConflict(null);
    setIsExporting(backup.id);
    try {
      await runExport(backup, destPath);
    } catch (e: any) {
      console.error('[BackupsTab] Export failed:', e);
      showNotification('error', `Export failed: ${e}`);
    } finally {
      setIsExporting(null);
      getCurrentWindow().setFocus().catch(() => {});
    }
  };

  const handleImport = async () => {
    setIsImporting(true);
    try {
      const selected = await open({
        filters: [{
          name: 'Palworld Server Backup',
          extensions: ['zip']
        }],
        multiple: false
      });
      if (selected && typeof selected === 'string') {
        const importLabel = prompt('Enter a label for this imported backup:', 'Imported Migration');
        if (importLabel === null) {
          setIsImporting(false);
          return;
        }
        showNotification('info', 'Importing backup...');
        // @ts-ignore
        await tauriCommands.importBackup(serverId, selected, importLabel || undefined);
        showNotification('success', 'Backup imported successfully!');
        await loadBackups();
      }
    } catch (e: any) {
      showNotification('error', `Import failed: ${e}`);
    } finally {
      setIsImporting(false);
    }
  };

  return (
    <div className="p-5 overflow-y-auto h-full space-y-5">
      {/* Auto Backup Configuration */}
      <div className="glass-card p-4 space-y-4 relative z-20">
        <div className="flex items-center justify-between">
          <h3 className="text-xs font-semibold text-dark-300 uppercase tracking-wider">
            Automatic Backup System
          </h3>
          <button
            onClick={handleSaveSettings}
            disabled={savingSettings}
            className="btn-primary text-xs py-1.5 px-3"
          >
            {savingSettings ? 'Saving...' : 'Save Settings'}
          </button>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-3 gap-4 pt-2">
          {/* Toggle Switch */}
          <div className="flex items-center justify-between p-3 bg-dark-900/40 border border-dark-700/30 rounded-lg">
            <div>
              <span className="text-xs text-dark-200 font-semibold block">Enable Auto-Backup</span>
              <span className="text-[9px] text-dark-500">Run automatic backups in background</span>
            </div>
            <button
              onClick={() => setAutoBackupEnabled(!autoBackupEnabled)}
              className={`w-10 h-5 rounded-full transition-all relative ${
                autoBackupEnabled
                  ? 'bg-primary-500/30 border border-primary-500/50'
                  : 'bg-dark-700/50 border border-dark-600/30'
              }`}
            >
              <div
                className={`absolute top-0.5 w-4 h-4 rounded-full transition-all ${
                  autoBackupEnabled ? 'left-5 bg-primary-400' : 'left-0.5 bg-dark-500'
                }`}
              />
            </button>
          </div>

          {/* Backup Interval */}
          <div className="space-y-1.5 p-3 bg-dark-900/40 border border-dark-700/30 rounded-lg">
            <span className="text-xs text-dark-200 font-semibold block">Backup Interval</span>
            <CustomSelect
              options={[
                { value: '1h', label: 'Every hour (1h)' },
                { value: '6h', label: 'Every 6 hours (6h)' },
                { value: '12h', label: 'Every 12 hours (12h)' },
                { value: '24h', label: 'Daily (24h)' },
              ]}
              value={autoBackupInterval}
              onChange={setAutoBackupInterval}
              disabled={!autoBackupEnabled}
            />
          </div>

          {/* Retention Limit */}
          <div className="space-y-1.5 p-3 bg-dark-900/40 border border-dark-700/30 rounded-lg">
            <span className="text-xs text-dark-200 font-semibold block">Retention Limit</span>
            <input
              type="number"
              value={autoBackupRetention}
              onChange={(e) => setAutoBackupRetention(parseInt(e.target.value) || 10)}
              className="input-field text-xs w-full py-1 bg-dark-900 border border-dark-700/40 text-dark-100"
              min={1}
              max={100}
              disabled={!autoBackupEnabled}
            />
          </div>
        </div>
      </div>
      {/* Create backup */}
      <div className="glass-card p-4">
        <div className="flex items-center justify-between mb-3">
          <h3 className="text-xs font-semibold text-dark-300 uppercase tracking-wider">
            Create or Import Backup
          </h3>
          <button
            onClick={handleImport}
            disabled={isImporting}
            className="btn-ghost border border-dark-700/60 hover:border-dark-600 rounded-lg text-[10px] py-1.5 px-3 whitespace-nowrap flex items-center gap-1.5 transition-all"
          >
            <svg viewBox="0 0 20 20" fill="currentColor" className="w-3.5 h-3.5 text-primary-400">
              <path fillRule="evenodd" d="M3 17a1 1 0 011-1h12a1 1 0 110 2H4a1 1 0 01-1-1zM6.293 6.707A1 1 0 017.707 6.707L9 8.000V3a1 1 0 112 0v5.000l1.293-1.293a1 1 0 111.414 1.414l-3 3a1 1 0 01-1.414 0l-3-3a1 1 0 010-1.414z" clipRule="evenodd" />
            </svg>
            {isImporting ? 'Importing...' : 'Import Save (.zip)'}
          </button>
        </div>
        <div className="flex items-center gap-3">
          <input
            type="text"
            value={label}
            onChange={(e) => setLabel(e.target.value)}
            className="input-field text-xs flex-1"
            placeholder="Backup label (optional)"
          />
          <button
            onClick={handleCreate}
            disabled={isCreating}
            className="btn-primary text-xs whitespace-nowrap"
          >
            {isCreating ? 'Creating...' : 'Create Backup'}
          </button>
        </div>
      </div>

      {/* Backup list */}
      {backups.length === 0 ? (
        <div className="text-center py-12 text-dark-500 text-sm">
          No backups yet. Create your first backup above.
        </div>
      ) : (
        <div className="space-y-2">
          {backups.map((backup) => (
            <div key={backup.id} className="glass-card p-4 flex items-center justify-between">
              <div className="flex items-center gap-4">
                <div className="w-8 h-8 rounded-lg bg-primary-500/10 border border-primary-500/20 flex items-center justify-center">
                  <svg viewBox="0 0 20 20" fill="currentColor" className="w-4 h-4 text-primary-400">
                    <path d="M4 4a2 2 0 00-2 2v1h16V6a2 2 0 00-2-2H4z" />
                    <path fillRule="evenodd" d="M18 9H2v5a2 2 0 002 2h12a2 2 0 002-2V9zM4 13a1 1 0 011-1h1a1 1 0 110 2H5a1 1 0 01-1-1zm5-1a1 1 0 100 2h1a1 1 0 100-2H9z" clipRule="evenodd" />
                  </svg>
                </div>
                <div>
                  <div className="text-sm font-medium text-dark-200 flex items-center gap-2">
                    {backup.label || `Backup #${backup.id}`}
                    {backup.isProtected && (
                      <span className="text-[9px] font-black uppercase tracking-widest px-1.5 py-0.5 rounded border text-warning-400 bg-warning-500/10 border-warning-500/25 flex items-center gap-1">
                        <svg viewBox="0 0 20 20" fill="currentColor" className="w-2.5 h-2.5">
                          <path fillRule="evenodd" d="M10 1a4.5 4.5 0 00-4.5 4.5V9H5a2 2 0 00-2 2v6a2 2 0 002 2h10a2 2 0 002-2v-6a2 2 0 00-2-2h-.5V5.5A4.5 4.5 0 0010 1zm3 8V5.5a3 3 0 10-6 0V9h6z" clipRule="evenodd" />
                        </svg>
                        Protected
                      </span>
                    )}
                  </div>
                  <div className="flex items-center gap-3 text-[10px] text-dark-500 mt-0.5">
                    <span>{new Date(backup.createdAt).toLocaleString()}</span>
                    <span>{formatBytes(backup.size)}</span>
                    <span className="capitalize">{backup.backupType}</span>
                  </div>
                </div>
              </div>
              <div className="flex items-center gap-2">
                <button
                  onClick={() => handleToggleProtected(backup)}
                  title={backup.isProtected ? 'Remove protection (allows deletion)' : 'Protect this backup from deletion'}
                  className={`btn-ghost text-[10px] py-1 px-2 ${backup.isProtected ? 'text-warning-400 hover:text-warning-300' : 'text-dark-400 hover:text-dark-200'}`}
                >
                  {backup.isProtected ? 'Unprotect' : 'Protect'}
                </button>
                <button
                  onClick={() => handleExport(backup)}
                  disabled={isExporting === backup.id}
                  className="btn-ghost text-[10px] py-1 px-2 text-primary-400 hover:text-primary-300 disabled:opacity-50 disabled:cursor-wait"
                >
                  {isExporting === backup.id ? 'Exporting...' : 'Export'}
                </button>
                <button
                  onClick={() => handleRequestRestore(backup)}
                  className="btn-ghost text-[10px] py-1 px-2"
                >
                  Restore
                </button>
                <button
                  onClick={() => handleRequestDelete(backup)}
                  disabled={backup.isProtected}
                  title={backup.isProtected ? 'Protected backups cannot be deleted -- remove protection first' : 'Delete this backup'}
                  className="btn-ghost text-[10px] py-1 px-2 text-error-400 hover:text-error-300 disabled:opacity-30 disabled:cursor-not-allowed disabled:hover:text-error-400"
                >
                  Delete
                </button>
              </div>
            </div>
          ))}
        </div>
      )}

      {/* Restore Backup Confirmation -- themed to match the rest of the app instead
          of the OS's native yes/no dialog, and honest up front about what actually
          happens: restoring requires the server to be stopped (the backend refuses
          otherwise), so if it's currently running, this says so and this flow stops
          it for you rather than silently doing nothing and leaving the user to
          wonder why nothing happened. */}
      {restoreTarget && (
        <div className="fixed inset-0 z-50 flex items-center justify-center p-4">
          <div
            className="absolute inset-0 bg-dark-950/80 backdrop-blur-sm"
            onClick={handleCloseRestoreModal}
          />
          <div className="relative glass-card max-w-sm w-full border border-warning-500/20 bg-dark-900/60 p-6 shadow-2xl rounded-xl space-y-5 animate-scale-in">
            <div className="flex items-center gap-3 text-warning-400">
              <div className="flex-shrink-0 flex items-center justify-center w-10 h-10 rounded-full bg-warning-500/10 border border-warning-500/20">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" className="w-5 h-5">
                  <path strokeLinecap="round" strokeLinejoin="round" d="M16.023 9.348h4.992v-.001M2.985 19.644v-4.992m0 0h4.992m-4.993 0l3.181 3.183a8.25 8.25 0 0013.803-3.7M4.031 9.865a8.25 8.25 0 0113.803-3.7l3.181 3.182m0-4.991v4.99" />
                </svg>
              </div>
              <h2 className="text-sm font-bold text-dark-100 uppercase tracking-wider">
                Restore Backup
              </h2>
            </div>
            <p className="text-xs text-dark-300 leading-relaxed">
              Restoring <strong>{restoreTarget.label || `Backup #${restoreTarget.id}`}</strong> ({new Date(restoreTarget.createdAt).toLocaleString()}) will permanently overwrite the server's current save data and configuration with what's in this backup.
              {isServerRunning && (
                <>
                  <br /><br />
                  <span className="text-warning-400 font-semibold">This server is currently running.</span> It will be stopped first -- its files can't be safely replaced while it's live.
                </>
              )}
              <br /><br />
              <strong>This action cannot be undone.</strong>
            </p>
            {isRestoring ? (
              // Live, step-by-step status instead of a single static "Restoring...":
              // driven by setRestoreStage calls plus the "restore-progress" event
              // listener above, so this always reflects what's actually happening
              // right now rather than an opaque black box.
              <div className="flex items-center gap-3 py-2 px-3 bg-dark-950/50 border border-warning-500/20 rounded-lg">
                <svg className="w-4 h-4 text-warning-400 animate-spin shrink-0" viewBox="0 0 24 24" fill="none">
                  <circle cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="3" strokeDasharray="31.4 31.4" strokeLinecap="round" />
                </svg>
                <span className="text-xs text-warning-300 font-semibold">
                  {restoreStage ? (RESTORE_STAGE_LABELS[restoreStage] || restoreStage) : 'Starting...'}
                </span>
              </div>
            ) : (
              <div className="space-y-2">
                <label className="text-[10px] text-dark-400 font-bold uppercase tracking-wider">
                  Type <span className="text-warning-400 font-mono">RESTORE</span> to confirm:
                </label>
                <input
                  type="text"
                  value={restoreConfirmText}
                  onChange={(e) => setRestoreConfirmText(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter' && restoreConfirmText === 'RESTORE') {
                      handleConfirmRestore();
                    }
                  }}
                  className="input-field text-xs font-mono text-center w-full bg-dark-950 border-warning-500/25 focus:border-warning-500/40 focus:ring-1 focus:ring-warning-500/15"
                  placeholder="RESTORE"
                  autoFocus
                />
              </div>
            )}
            <div className="flex items-center justify-end gap-2.5 pt-2">
              <button
                onClick={handleCloseRestoreModal}
                className="btn-ghost px-4 py-2 text-xs font-semibold rounded-lg text-dark-400 hover:text-dark-200"
                title={isRestoring ? 'Closing this does not cancel an in-progress restore -- it just closes this dialog.' : undefined}
              >
                {isRestoring ? 'Close' : 'Cancel'}
              </button>
              {!isRestoring && (
                <button
                  onClick={handleConfirmRestore}
                  disabled={restoreConfirmText !== 'RESTORE'}
                  className="bg-warning-500/10 border border-warning-500/20 hover:bg-warning-500/20 text-warning-400 hover:text-warning-300 font-bold px-4 py-2 rounded-lg text-xs uppercase tracking-wider transition-all duration-200 disabled:opacity-40"
                >
                  Restore Backup
                </button>
              )}
            </div>
          </div>
        </div>
      )}

      {/* Delete Backup Confirmation -- a backup is a recovery safety net, not
          something to lose to a reflexive click. Requires deliberately typing DELETE,
          matching the same bar this app sets for wiping save data or resetting
          config, rather than a native OK/Cancel dialog that's easy to click through
          without reading. */}
      {deleteTarget && (
        <div className="fixed inset-0 z-50 flex items-center justify-center p-4">
          <div
            className="absolute inset-0 bg-dark-950/80 backdrop-blur-sm"
            onClick={() => { setDeleteTarget(null); setDeleteConfirmText(''); }}
          />
          <div className="relative glass-card max-w-sm w-full border border-error-500/20 bg-dark-900/60 p-6 shadow-2xl rounded-xl space-y-5 animate-scale-in">
            <div className="flex items-center gap-3 text-error-400">
              <div className="flex-shrink-0 flex items-center justify-center w-10 h-10 rounded-full bg-error-500/10 border border-error-500/20">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" className="w-5 h-5">
                  <path strokeLinecap="round" strokeLinejoin="round" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
                </svg>
              </div>
              <h2 className="text-sm font-bold text-dark-100 uppercase tracking-wider">
                Delete Backup
              </h2>
            </div>
            <p className="text-xs text-dark-300 leading-relaxed">
              <strong>{deleteTarget.label || `Backup #${deleteTarget.id}`}</strong> ({formatBytes(deleteTarget.size)}, {new Date(deleteTarget.createdAt).toLocaleString()}) will be permanently deleted.
              <br /><br />
              A backup is your recovery point if something goes wrong later -- a bad update, a corrupted save, an accidental wipe. Once it's deleted, that specific recovery point is gone for good.
              <br />
              <strong>This action cannot be undone.</strong>
            </p>
            <div className="space-y-2">
              <label className="text-[10px] text-dark-400 font-bold uppercase tracking-wider">
                Type <span className="text-error-400 font-mono">DELETE</span> to confirm:
              </label>
              <input
                type="text"
                value={deleteConfirmText}
                onChange={(e) => setDeleteConfirmText(e.target.value)}
                className="input-field text-xs font-mono text-center w-full bg-dark-950 border-error-500/25 focus:border-error-500/40 focus:ring-1 focus:ring-error-500/15"
                placeholder="DELETE"
                autoFocus
              />
            </div>
            <div className="flex items-center justify-end gap-2.5 pt-2">
              <button
                onClick={() => { setDeleteTarget(null); setDeleteConfirmText(''); }}
                className="btn-ghost px-4 py-2 text-xs font-semibold rounded-lg text-dark-400 hover:text-dark-200"
              >
                Cancel
              </button>
              <button
                onClick={handleConfirmDelete}
                disabled={deleteConfirmText !== 'DELETE' || isDeleting}
                className="bg-error-500/10 border border-error-500/20 hover:bg-error-500/20 text-error-400 hover:text-error-300 font-bold px-4 py-2 rounded-lg text-xs uppercase tracking-wider transition-all duration-200 disabled:opacity-40"
              >
                {isDeleting ? 'Deleting...' : 'Delete Backup'}
              </button>
            </div>
          </div>
        </div>
      )}

      {/* Export File Conflict -- the switch away from the native save-file dialog
          (see handleExport) lost its built-in overwrite prompt for free, so this
          replaces it explicitly rather than ever silently overwriting a backup
          file the user didn't realize was already there. */}
      {exportConflict && (
        <div className="fixed inset-0 z-50 flex items-center justify-center p-4">
          <div
            className="absolute inset-0 bg-dark-950/80 backdrop-blur-sm"
            onClick={() => setExportConflict(null)}
          />
          <div className="relative glass-card max-w-sm w-full border border-warning-500/20 bg-dark-900/60 p-6 shadow-2xl rounded-xl space-y-5 animate-scale-in">
            <div className="flex items-center gap-3 text-warning-400">
              <div className="flex-shrink-0 flex items-center justify-center w-10 h-10 rounded-full bg-warning-500/10 border border-warning-500/20">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" className="w-5 h-5">
                  <path strokeLinecap="round" strokeLinejoin="round" d="M12 9v3.75m-9.303 3.376c-.866 1.5.217 3.374 1.948 3.374h14.71c1.73 0 2.813-1.874 1.948-3.374L13.949 3.378c-.866-1.5-3.032-1.5-3.898 0L2.697 16.126zM12 15.75h.007v.008H12v-.008z" />
                </svg>
              </div>
              <h2 className="text-sm font-bold text-dark-100 uppercase tracking-wider">
                File Already Exists
              </h2>
            </div>
            <p className="text-xs text-dark-300 leading-relaxed">
              A file already exists at:
              <br />
              <span className="font-mono text-[11px] text-dark-200 break-all">{exportConflict.destPath}</span>
              <br /><br />
              Exporting here will <strong>permanently overwrite</strong> that existing file. This cannot be undone.
            </p>
            <div className="flex items-center justify-end gap-2.5 pt-2">
              <button
                onClick={() => setExportConflict(null)}
                className="btn-ghost px-4 py-2 text-xs font-semibold rounded-lg text-dark-400 hover:text-dark-200"
              >
                Cancel
              </button>
              <button
                onClick={handleConfirmOverwriteExport}
                className="bg-warning-500/10 border border-warning-500/20 hover:bg-warning-500/20 text-warning-400 hover:text-warning-300 font-bold px-4 py-2 rounded-lg text-xs uppercase tracking-wider transition-all duration-200"
              >
                Overwrite File
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
};
