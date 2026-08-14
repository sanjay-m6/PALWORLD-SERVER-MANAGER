import React, { useEffect, useState, useRef } from 'react';
import { useAppStore, type Player } from '../../stores/useAppStore';
import { tauriCommands, getStatusColor, formatUptime, formatBytes } from '../../lib/tauri';
import { SponsorBanner } from '../ui/SponsorBanner';
import { useI18nStore } from '../../lib/i18n';
import { RunningPal } from '../ui/RunningPal';
import { open, save } from '@tauri-apps/plugin-dialog';
import { PerformanceChart } from '../ui/PerformanceChart';

// Pre-defined stagger-delay classes for the server grid entrance animation.
// Bounded/literal (not template-interpolated) so Tailwind's JIT scanner can find them at build time.
const CARD_STAGGER_DELAY_CLASSES = [
  '[animation-delay:400ms]', '[animation-delay:475ms]', '[animation-delay:550ms]', '[animation-delay:625ms]',
  '[animation-delay:700ms]', '[animation-delay:775ms]', '[animation-delay:850ms]', '[animation-delay:925ms]',
  '[animation-delay:1000ms]', '[animation-delay:1075ms]', '[animation-delay:1150ms]', '[animation-delay:1225ms]',
  '[animation-delay:1300ms]', '[animation-delay:1375ms]', '[animation-delay:1450ms]', '[animation-delay:1525ms]',
  '[animation-delay:1600ms]', '[animation-delay:1675ms]', '[animation-delay:1750ms]', '[animation-delay:1825ms]',
];

// Custom SVGs for stats & actions
const ServerStackIcon = () => (
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="w-5 h-5 text-cyan-400">
    <rect width="20" height="8" x="2" y="2" rx="2" />
    <rect width="20" height="8" x="2" y="14" rx="2" />
    <line x1="6" x2="6.01" y1="6" y2="6" />
    <line x1="6" x2="6.01" y1="18" y2="18" />
    <line x1="10" x2="14" y1="6" y2="6" />
    <line x1="10" x2="14" y1="18" y2="18" />
  </svg>
);

const ActivePulseIcon = () => (
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round" strokeLinejoin="round" className="w-5 h-5 text-emerald-400">
    <path d="M22 12h-4l-3 9L9 3l-3 9H2" />
  </svg>
);

const CpuIcon = () => (
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="w-5 h-5 text-primary-400">
    <rect width="16" height="16" x="4" y="4" rx="2" />
    <rect width="6" height="6" x="9" y="9" rx="1" />
    <path d="M9 1v3M15 1v3M9 20v3M15 20v3M20 9h3M20 15h3M1 9h3M1 15h3" />
  </svg>
);

const RamIcon = () => (
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="w-5 h-5 text-warning-400">
    <path d="M6 19v2M10 19v2M14 19v2M18 19v2M8 11V9M12 11V9M16 11V9" />
    <rect x="3" y="3" width="18" height="12" rx="2" />
  </svg>
);

const PlayIcon = () => (
  <svg viewBox="0 0 24 24" fill="currentColor" className="w-3.5 h-3.5 mr-1.5">
    <polygon points="5 3 19 12 5 21 5 3" />
  </svg>
);

const StopIcon = () => (
  <svg viewBox="0 0 24 24" fill="currentColor" className="w-3.5 h-3.5 mr-1.5">
    <rect x="4" y="4" width="16" height="16" rx="2" />
  </svg>
);

const ShieldIcon = () => (
  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.5" strokeLinecap="round" strokeLinejoin="round" className="w-3.5 h-3.5 mr-1.5">
    <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z" />
  </svg>
);

export const Dashboard: React.FC = () => {
  const { t } = useI18nStore();
  const {
    servers,
    setServers,
    setCurrentView,
    setSelectedServerId,
    setActiveServerTab,
    showNotification,
    installStates,
    setInstallState,
  } = useAppStore();

  const [installStatesMap, setInstallStatesMap] = useState<Record<number, boolean>>({});

  const [systemInfo, setSystemInfo] = useState<any>(null);
  const [cpuHistory, setCpuHistory] = useState<{ value: number; timestamp: number }[]>([]);
  const [ramHistory, setRamHistory] = useState<{ value: number; timestamp: number }[]>([]);
  const [serverStats, setServerStats] = useState<Record<number, any>>({});
  
  // Real-time ticking uptime state
  const [uptimes, setUptimes] = useState<Record<number, number>>({});

  // Dialog / Drawer states
  const [activeConsoleServerId, setActiveConsoleServerId] = useState<number | null>(null);
  const [consoleCommand, setConsoleCommand] = useState('');
  const [consoleLogs, setConsoleLogs] = useState<string[]>([]);
  const [consoleLoading, setConsoleLoading] = useState(false);

  // Mod compatibility warning states
  const [showModWarningModal, setShowModWarningModal] = useState(false);
  const [outdatedModsList, setOutdatedModsList] = useState<any[]>([]);
  const [pendingStartAction, setPendingStartAction] = useState<(() => Promise<void>) | null>(null);
  const [warningServerId, setWarningServerId] = useState<number | null>(null);

  const [activePlayersServerId, setActivePlayersServerId] = useState<number | null>(null);
  const [playersList, setPlayersList] = useState<any[]>([]);
  const [playersLoading, setPlayersLoading] = useState(false);

  const [isDeleteModalOpen, setIsDeleteModalOpen] = useState(false);
  const [serverToDelete, setServerToDelete] = useState<any | null>(null);
  const [serverToStop, setServerToStop] = useState<any | null>(null);
  const [deleteFiles, setDeleteFiles] = useState(false);
  const [backupFirst, setBackupFirst] = useState(true);

  const consoleEndRef = useRef<HTMLDivElement>(null);

  const handleDeleteServer = (server: any) => {
    setServerToDelete(server);
    setDeleteFiles(false);
    setBackupFirst(true);
    setIsDeleteModalOpen(true);
  };

  const handleConfirmDelete = async () => {
    if (!serverToDelete) return;
    setIsDeleteModalOpen(false);
    try {
      await tauriCommands.deleteServer(
        serverToDelete.id,
        serverToDelete.isRemote ? false : backupFirst,
        serverToDelete.isRemote ? false : deleteFiles
      );
      showNotification(
        'success',
        serverToDelete.isRemote
          ? 'Server connection removed'
          : deleteFiles
          ? 'Server and installation files deleted'
          : 'Server profile deleted'
      );
      loadServers();
    } catch (e: any) {
      showNotification('error', `Delete failed: ${e}`);
    } finally {
      setServerToDelete(null);
    }
  };

  // Cloning states
  const [cloningServer, setCloningServer] = useState<any | null>(null);
  const [cloneName, setCloneName] = useState('');
  const [cloneInstallPath, setCloneInstallPath] = useState('');
  const [isCloning, setIsCloning] = useState(false);

  const handleCloneServerPrompt = (server: any) => {
    setCloningServer(server);
    setCloneName(`${server.name} - Clone`);
    setCloneInstallPath(`${server.installPath.replace(/\s+/g, '_')}_clone`);
  };

  const handleBrowseClonePath = async () => {
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        defaultPath: cloneInstallPath || undefined,
      });
      if (selected && typeof selected === 'string') {
        setCloneInstallPath(selected);
      }
    } catch (err) {
      console.error('Failed to open directory dialog:', err);
    }
  };

  const handleExecuteClone = async () => {
    if (!cloningServer) return;
    if (!cloneName.trim()) {
      showNotification('error', 'Please enter a name for the clone');
      return;
    }
    if (!cloneInstallPath.trim()) {
      showNotification('error', 'Please enter/select a destination path');
      return;
    }
    if (/\s/.test(cloneInstallPath)) {
      showNotification('error', 'Spaces are not allowed in the destination path due to SteamCMD limitations. Please remove spaces or use underscores (_).');
      return;
    }

    setIsCloning(true);
    try {
      showNotification('info', `Cloning server "${cloningServer.name}" to "${cloneName}"...`);
      const newServer = await tauriCommands.cloneServer(cloningServer.id, cloneName.trim(), cloneInstallPath.trim());
      showNotification('success', `Successfully cloned server to "${newServer.name}"! Please check the Config tab to review the PalWorldSettings.ini configurations (ports, server name, passwords).`);
      
      // Refresh servers in the store
      const updated = await tauriCommands.getServers();
      setServers(updated);
      
      // Close the modal
      setCloningServer(null);
    } catch (err: any) {
      showNotification('error', `Failed to clone server: ${err}`);
    } finally {
      setIsCloning(false);
    }
  };

  // Load servers and stats on mount
  useEffect(() => {
    loadServers();
    loadSystemInfo();
    refreshStats();
    
    const statsInterval = setInterval(refreshStats, 8000);
    const systemInterval = setInterval(loadSystemInfo, 10000);
    
    // Smooth 1s ticker for uptimes
    const uptimeTicker = setInterval(() => {
      setUptimes((prev) => {
        const next: Record<number, number> = { ...prev };
        Object.keys(next).forEach((key) => {
          const id = Number(key);
          next[id] = (next[id] || 0) + 1;
        });
        return next;
      });
    }, 1000);

    return () => {
      clearInterval(statsInterval);
      clearInterval(systemInterval);
      clearInterval(uptimeTicker);
    };
  }, []);

  // Auto scroll console
  useEffect(() => {
    if (consoleEndRef.current) {
      consoleEndRef.current.scrollIntoView({ behavior: 'smooth' });
    }
  }, [consoleLogs]);

  // Auto-refresh Dashboard players list while modal is open
  useEffect(() => {
    if (activePlayersServerId === null) return;

    const interval = setInterval(async () => {
      try {
        const data = await tauriCommands.getPlayerList(activePlayersServerId);
        setPlayersList(data || []);
      } catch (e) {
        console.error("Failed to auto-refresh dashboard players list:", e);
      }
    }, 10000); // 10s interval

    return () => clearInterval(interval);
  }, [activePlayersServerId]);

  const loadServers = async () => {
    try {
      const data = await tauriCommands.getServers();
      setServers(data);
      
      const map: Record<number, boolean> = {};
      await Promise.all(
        data.map(async (s) => {
          try {
            const installed = await tauriCommands.checkServerInstalled(s.installPath);
            map[s.id] = installed;
          } catch (_) {
            map[s.id] = false;
          }
        })
      );
      setInstallStatesMap(map);
    } catch (e: any) {
      showNotification('error', `Failed to load servers: ${e}`);
    }
  };

  const handleInstallServer = async (serverId: number, installPath: string, branch: string) => {
    setInstallState(serverId, {
      isInstalling: true,
      progress: 0,
      status: 'starting',
      log: `Downloading Palworld Dedicated Server via SteamCMD (Branch: ${branch})...\n`,
      speed: 0,
      eta: null,
    });
    try {
      showNotification('info', 'Starting Palworld server installation...');
      const result = await tauriCommands.installPalworldServer(installPath, branch);
      setInstallState(serverId, (prev) => ({
        log: prev.log + result + '\n✓ Installation finished successfully!',
      }));
      showNotification('success', 'Server installed successfully via SteamCMD');
      setInstallStatesMap((prev) => ({ ...prev, [serverId]: true }));
    } catch (e: any) {
      setInstallState(serverId, (prev) => ({
        log: prev.log + `\n✗ Error: ${e}`,
      }));
      showNotification('error', `Installation failed: ${e}`);
    } finally {
      setInstallState(serverId, {
        isInstalling: false,
      });
    }
  };

  const loadSystemInfo = async () => {
    try {
      const info = await tauriCommands.getSystemInfo();
      setSystemInfo(info);

      const now = Date.now();
      setCpuHistory((prev) => {
        if (prev.length === 0) {
          return Array(5).fill(null).map((_, i) => ({
            value: info.cpuUsage,
            timestamp: now - (5 - i) * 10000
          }));
        }
        const next = [...prev, { value: info.cpuUsage, timestamp: now }];
        return next.slice(-60);
      });

      setRamHistory((prev) => {
        if (prev.length === 0) {
          return Array(5).fill(null).map((_, i) => ({
            value: info.usedMemoryMb / 1024,
            timestamp: now - (5 - i) * 10000
          }));
        }
        const next = [...prev, { value: info.usedMemoryMb / 1024, timestamp: now }];
        return next.slice(-60);
      });
    } catch (_) {}
  };

  const refreshStats = async () => {
    const store = useAppStore.getState();
    const stats: Record<number, any> = {};
    const newUptimes: Record<number, number> = {};

    for (const server of store.servers) {
      if (server.isRemote) continue;
      try {
        const status = await tauriCommands.getServerStatus(server.id);
        stats[server.id] = status;
        if (status.uptimeSeconds) {
          newUptimes[server.id] = status.uptimeSeconds;
        }
        
        // Self-heal/update store status if mismatched
        if (status.isRunning) {
          if (server.status === 'starting' || server.status === 'restarting' || server.status === 'stopped' || server.status === 'crashed') {
            store.updateServerStatus(server.id, 'running');
          }
        } else if (!status.isRunning) {
          if (server.status === 'running' || server.status === 'online') {
            store.updateServerStatus(server.id, 'stopped');
          } else if (server.status === 'starting' || server.status === 'restarting') {
            // Self-heal stuck starting/restarting states after 20 seconds
            const lastStartedTime = server.lastStarted ? new Date(server.lastStarted).getTime() : 0;
            const timeSinceStart = Date.now() - lastStartedTime;
            if (timeSinceStart > 20000) {
              store.updateServerStatus(server.id, 'stopped');
            }
          }
        }
      } catch (_) {}
    }
    setServerStats(stats);
    setUptimes(newUptimes);
  };

  // Global Multi-Server Actions
  const handleStartAll = async () => {
    const stopped = servers.filter(
      (s) => s.status !== 'running' && s.status !== 'online' && s.status !== 'starting'
    );
    if (stopped.length === 0) {
      showNotification('info', 'All servers are already running.');
      return;
    }
    showNotification('info', `Starting ${stopped.length} server(s)...`);
    const errors: string[] = [];
    for (const s of stopped) {
      try {
        await tauriCommands.startServer(s.id);
      } catch (err: any) {
        errors.push(`${s.name}: ${err}`);
      }
    }
    if (errors.length > 0) {
      showNotification('error', `Failed to start: ${errors.join(', ')}`);
    } else {
      showNotification('success', 'All servers started successfully.');
    }
    await loadServers();
  };

  const handleStopAll = async () => {
    const running = servers.filter(
      (s) => s.status === 'running' || s.status === 'online' || s.status === 'starting' || s.status === 'restarting'
    );
    if (running.length === 0) {
      showNotification('info', 'No servers are currently running.');
      return;
    }
    if (!confirm(`Are you sure you want to stop all ${running.length} running/starting server(s)?`)) return;
    showNotification('info', `Stopping ${running.length} server(s)...`);
    for (const s of running) {
      try {
        await tauriCommands.stopServer(s.id, false);
      } catch (err) {
        console.error(err);
      }
    }
    await loadServers();
  };

  const handleFirewallAll = async () => {
    showNotification('info', 'Allocating and validating ports in firewall rules...');
    for (const s of servers) {
      try {
        await tauriCommands.setupFirewallRules(s.id);
      } catch (err) {
        console.error(err);
      }
    }
    showNotification('success', 'Firewall rules updated for all server ports.');
  };

  const checkModCompatibilityAndRun = async (serverId: number, action: () => Promise<void>) => {
    try {
      const compats = await tauriCommands.checkModCompatibility(serverId);
      const outdated = compats.filter((m: any) => m.status === 'outdated');
      if (outdated.length > 0) {
        setOutdatedModsList(outdated);
        setWarningServerId(serverId);
        setPendingStartAction(() => action);
        setShowModWarningModal(true);
      } else {
        await action();
      }
    } catch (e) {
      // Fallback: start server anyway if compatibility check fails
      await action();
    }
  };

  // Card Level Operations
  const handleStartServer = async (serverId: number) => {
    checkModCompatibilityAndRun(serverId, async () => {
      try {
        await tauriCommands.startServer(serverId);
        showNotification('success', 'Server starting...');
        await loadServers();
      } catch (e: any) {
        showNotification('error', `Start failed: ${e}`);
      }
    });
  };

  const handleStopServer = (serverId: number) => {
    const s = servers.find((srv) => srv.id === serverId);
    if (s) {
      setServerToStop(s);
    }
  };

  const executeStopServer = async (serverId: number) => {
    try {
      await tauriCommands.stopServer(serverId, false);
      showNotification('success', 'Server stopped successfully.');
      await loadServers();
    } catch (e: any) {
      showNotification('error', `Stop failed: ${e}`);
    }
  };

  const handleRestartServer = async (serverId: number) => {
    try {
      await tauriCommands.restartServer(serverId);
      showNotification('success', 'Restarting server...');
      await loadServers();
    } catch (e: any) {
      showNotification('error', `Restart failed: ${e}`);
    }
  };

  const handleCreateQuickBackup = async (serverId: number) => {
    try {
      showNotification('info', 'Creating backup...');
      await tauriCommands.createBackup(serverId, 'Dashboard Quick Backup');
      showNotification('success', 'Backup created successfully!');
    } catch (e: any) {
      showNotification('error', `Backup failed: ${e}`);
    }
  };

  const handleImportServerMigration = async () => {
    try {
      const zipPath = await open({
        filters: [{
          name: 'Server Migration Package',
          extensions: ['zip']
        }],
        multiple: false,
        title: 'Select Server Migration Zip File'
      });
      if (zipPath && typeof zipPath === 'string') {
        const destPath = await open({
          directory: true,
          multiple: false,
          title: 'Select Destination Folder to Restore Server files'
        });
        if (destPath && typeof destPath === 'string') {
          showNotification('info', 'Importing server migration package... This may take a minute.');
          // @ts-ignore
          await tauriCommands.importServerMigration(zipPath, destPath);
          showNotification('success', 'Server node and save files imported successfully!');
          await loadServers();
        }
      }
    } catch (e: any) {
      showNotification('error', `Import migration failed: ${e}`);
    }
  };

  const handleExportServerMigration = async (server: any) => {
    try {
      const destPath = await save({
        filters: [{
          name: 'Server Migration Package',
          extensions: ['zip']
        }],
        defaultPath: `PalServer_Migration_${server.name.replace(/\s+/g, '_')}.zip`
      });
      if (destPath) {
        showNotification('info', 'Exporting entire server saves and configs... This may take a moment.');
        // @ts-ignore
        await tauriCommands.exportServerMigration(server.id, destPath);
        showNotification('success', 'Server migration package exported successfully!');
      }
    } catch (e: any) {
      showNotification('error', `Export migration failed: ${e}`);
    }
  };

  const handleSingleFirewallRules = async (serverId: number) => {
    try {
      showNotification('info', 'Allocating port in Windows Firewall...');
      await tauriCommands.setupFirewallRules(serverId);
      showNotification('success', 'Firewall rules successfully allocated!');
    } catch (e: any) {
      showNotification('error', `Firewall allocation failed: ${e}`);
    }
  };

  // Quick Preset Profile Apply
  const handleApplyPreset = async (serverId: number, preset: string) => {
    try {
      showNotification('info', `Applying ${preset} preset profile...`);
      await tauriCommands.applyPreset(serverId, preset);
      showNotification('success', `Applied ${preset} preset profile!`);
      await loadServers();
    } catch (e: any) {
      showNotification('error', `Failed to apply preset: ${e}`);
    }
  };

  // RCON Console Dialog handlers
  const openConsole = async (serverId: number) => {
    if (activeConsoleServerId === serverId) {
      showNotification('info', 'Console is already open for this server.');
      return;
    }
    const server = servers.find((s) => s.id === serverId);
    if (!server) return;
    const isRunning = server.isRemote || server.status === 'running' || server.status === 'online';
    if (!isRunning) {
      showNotification('error', 'Cannot connect to console because the server is not running.');
      return;
    }

    setActiveConsoleServerId(serverId);
    setConsoleLogs(['Connecting to RCON console...']);
    setConsoleLoading(true);
    try {
      const res = await tauriCommands.rconConnect(serverId);
      if (res && res.success === false) {
        setConsoleLogs((prev) => [...prev, `❌ Connection failed: ${res.message}`]);
      } else {
        setConsoleLogs((prev) => [...prev, '✓ Connected to RCON server.', 'Type a command (e.g. Broadcast Welcome!) or Broadcast message below.']);
      }
    } catch (e: any) {
      setConsoleLogs((prev) => [...prev, `❌ Connection failed: ${e}`]);
    } finally {
      setConsoleLoading(false);
    }
  };

  const closeConsole = async () => {
    if (activeConsoleServerId !== null) {
      try {
        await tauriCommands.rconDisconnect(activeConsoleServerId);
      } catch (_) {}
    }
    setActiveConsoleServerId(null);
    setConsoleLogs([]);
  };

  const handleSendConsoleCommand = async () => {
    if (!consoleCommand.trim() || activeConsoleServerId === null) return;
    const cmd = consoleCommand.trim();
    setConsoleLogs((prev) => [...prev, `> ${cmd}`]);
    setConsoleCommand('');
    try {
      const response = await tauriCommands.rconSendCommand(activeConsoleServerId, cmd);
      setConsoleLogs((prev) => [...prev, response || 'Command executed successfully (no output).']);
    } catch (e: any) {
      setConsoleLogs((prev) => [...prev, `Error: ${e}`]);
    }
  };

  const handleSendBroadcast = async () => {
    if (!consoleCommand.trim() || activeConsoleServerId === null) return;
    const msg = consoleCommand.trim();
    setConsoleLogs((prev) => [...prev, `📢 Broadcast: ${msg}`]);
    setConsoleCommand('');
    try {
      await tauriCommands.broadcastMessage(activeConsoleServerId, msg);
      setConsoleLogs((prev) => [...prev, 'Broadcast sent successfully.']);
    } catch (e: any) {
      setConsoleLogs((prev) => [...prev, `Broadcast Error: ${e}`]);
    }
  };

  // Player Drawer Handlers
  const openPlayersList = async (serverId: number) => {
    setActivePlayersServerId(serverId);
    setPlayersLoading(true);
    setPlayersList([]);
    try {
      await tauriCommands.rconConnect(serverId);
      const players = await tauriCommands.getPlayerList(serverId);
      setPlayersList(players || []);
    } catch (e: any) {
      showNotification('error', `Failed to fetch online player list: ${e}`);
    } finally {
      setPlayersLoading(false);
    }
  };

  const handleKickPlayer = async (player: Player) => {
    if (activePlayersServerId === null) return;
    const identifier = player.steamId && player.steamId.trim() && player.steamId.trim() !== '0'
      ? player.steamId.trim()
      : player.playerUid.trim();
    if (!confirm(`Are you sure you want to kick player "${player.name}"?`)) return;
    try {
      const res = await tauriCommands.kickPlayer(activePlayersServerId, identifier);
      if (res && res.success === false) {
        showNotification('error', `Kick failed: ${res.message}`);
      } else {
        showNotification('success', `Player "${player.name}" kicked.`);
      }
      // Refresh list
      const players = await tauriCommands.getPlayerList(activePlayersServerId);
      setPlayersList(players || []);
    } catch (e: any) {
      showNotification('error', `Kick failed: ${e}`);
    }
  };

  const handleBanPlayer = async (player: Player) => {
    if (activePlayersServerId === null) return;
    const identifier = player.steamId && player.steamId.trim() && player.steamId.trim() !== '0'
      ? player.steamId.trim()
      : player.playerUid.trim();
    if (!confirm(`Are you sure you want to ban player "${player.name}"?`)) return;
    try {
      const res = await tauriCommands.banPlayer(activePlayersServerId, identifier);
      if (res && res.success === false) {
        showNotification('error', `Ban failed: ${res.message}`);
      } else {
        showNotification('success', `Player "${player.name}" banned.`);
      }
      // Refresh list
      const players = await tauriCommands.getPlayerList(activePlayersServerId);
      setPlayersList(players || []);
    } catch (e: any) {
      showNotification('error', `Ban failed: ${e}`);
    }
  };

  const openServerDetail = (id: number) => {
    setSelectedServerId(id);
    setActiveServerTab('overview');
    setCurrentView('server-detail');
  };

  const runningCount = servers.filter(
    (s) => s.status === 'running' || s.status === 'online'
  ).length;

  return (
    <div className="flex-1 overflow-y-auto p-6 space-y-6 animate-fade-in text-slate-100">
      
      {/* Header */}
      <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
        <div>
          <div className="flex items-center gap-3">
            <h1 className="text-2xl font-extrabold tracking-tight text-white">{t('nav.dashboard')}</h1>
            <span className="px-2.5 py-0.5 rounded-full text-[10px] font-bold font-mono bg-cyan-500/10 text-cyan-400 border border-cyan-500/20">
              {servers.length} {servers.length === 1 ? 'Node' : 'Nodes'} • {runningCount} Active
            </span>
          </div>
          <p className="text-xs text-slate-400 mt-1">
            Global control center and orchestrator for dedicated Palworld servers.
          </p>
        </div>
        <div className="flex items-center gap-2.5">
          <button
            onClick={handleImportServerMigration}
            className="btn-secondary rounded-xl text-xs py-2 px-4 whitespace-nowrap flex items-center gap-2 transition-all font-semibold"
          >
            <svg viewBox="0 0 20 20" fill="currentColor" className="w-4 h-4 text-cyan-400">
              <path fillRule="evenodd" d="M3 17a1 1 0 011-1h12a1 1 0 110 2H4a1 1 0 01-1-1zM6.293 6.707A1 1 0 017.707 6.707L9 8.000V3a1 1 0 112 0v5.000l1.293-1.293a1 1 0 111.414 1.414l-3 3a1 1 0 01-1.414 0l-3-3a1 1 0 010-1.414z" clipRule="evenodd" />
            </svg>
            <span>Import Server</span>
          </button>
          <button
            onClick={() => setCurrentView('create-server')}
            className="btn-primary flex items-center gap-2 px-5 py-2 text-xs font-bold rounded-xl"
          >
            <span>+ {t('nav.createServer')}</span>
          </button>
        </div>
      </div>

      <SponsorBanner />

      {/* Global Toolbar Control Panel */}
      <div className="cyber-dock flex flex-col md:flex-row items-start md:items-center justify-between gap-4 border-l-4 border-l-cyan-400 animate-slide-in [animation-delay:50ms]">
        <div>
          <h3 className="text-xs font-extrabold text-slate-100 uppercase tracking-wider flex items-center gap-2">
            <span className="w-2 h-2 rounded-full bg-cyan-400 animate-pulse shadow-sm shadow-cyan-400" />
            Multi-Server Command Hub
          </h3>
          <p className="text-[11px] text-slate-400 mt-0.5">Orchestrate lifecycle states and firewall rules across all configured server nodes.</p>
        </div>
        <div className="flex items-center gap-2 flex-wrap text-slate-100">
          <button
            onClick={handleStartAll}
            className="btn-success text-[10px] px-4 py-2 font-bold uppercase tracking-wider flex items-center gap-1.5 shadow-sm"
          >
            <PlayIcon /> Start All
          </button>
          <button
            onClick={handleStopAll}
            className="btn-danger text-[10px] px-4 py-2 font-bold uppercase tracking-wider flex items-center gap-1.5 shadow-sm"
          >
            <StopIcon /> Stop All
          </button>
          <button
            onClick={handleFirewallAll}
            className="btn-secondary text-[10px] px-4 py-2 font-bold uppercase tracking-wider flex items-center gap-1.5"
          >
            <ShieldIcon /> Configure Firewall
          </button>
        </div>
      </div>

      {/* Quick Stats Panel */}
      <div className="grid grid-cols-2 lg:grid-cols-4 gap-3.5">
        {/* Total Servers */}
        <div className="glass-card p-3.5 border border-white/[0.07] bg-slate-900/40 flex flex-col justify-between relative overflow-hidden group hover:border-cyan-500/40 transition-all duration-200 animate-slide-in [animation-delay:100ms]">
          <div className="absolute -right-4 -bottom-4 w-20 h-20 bg-cyan-500/5 rounded-full blur-xl pointer-events-none group-hover:bg-cyan-500/10 transition-all duration-300" />
          <div className="flex items-center justify-between mb-2">
            <span className="text-[10px] font-extrabold text-slate-400 uppercase tracking-wider">
              {t('dashboard.totalServers')}
            </span>
            <div className="w-7 h-7 rounded-lg bg-cyan-500/10 border border-cyan-500/20 text-cyan-400 flex items-center justify-center shadow-sm shadow-cyan-500/10 group-hover:scale-110 transition-transform duration-200">
              <ServerStackIcon />
            </div>
          </div>
          <div className="flex items-baseline justify-between mt-auto pt-1">
            <div className="text-2xl font-black bg-gradient-to-r from-cyan-200 to-cyan-400 bg-clip-text text-transparent font-mono tracking-tight">
              {servers.length}
            </div>
            <span className="text-[9px] font-semibold text-cyan-400 bg-cyan-500/10 px-2 py-0.5 rounded-md border border-cyan-500/20 font-mono">
              Configured
            </span>
          </div>
        </div>

        {/* Active Servers */}
        <div className="glass-card p-3.5 border border-white/[0.07] bg-slate-900/40 flex flex-col justify-between relative overflow-hidden group hover:border-emerald-500/40 transition-all duration-200 animate-slide-in [animation-delay:175ms]">
          <div className="absolute -right-4 -bottom-4 w-20 h-20 bg-emerald-500/5 rounded-full blur-xl pointer-events-none group-hover:bg-emerald-500/10 transition-all duration-300" />
          <div className="flex items-center justify-between mb-2">
            <span className="text-[10px] font-extrabold text-slate-400 uppercase tracking-wider">
              {t('dashboard.activeServers')}
            </span>
            <div className="w-7 h-7 rounded-lg bg-emerald-500/10 border border-emerald-500/20 text-emerald-400 flex items-center justify-center shadow-sm shadow-emerald-500/10 group-hover:scale-110 transition-transform duration-200">
              <ActivePulseIcon />
            </div>
          </div>
          <div className="flex items-baseline justify-between mt-auto pt-1">
            <div className="text-2xl font-black bg-gradient-to-r from-emerald-200 to-emerald-400 bg-clip-text text-transparent font-mono tracking-tight flex items-center gap-1.5">
              {runningCount}
              {runningCount > 0 && <span className="w-1.5 h-1.5 rounded-full bg-emerald-400 animate-pulse inline-block" />}
            </div>
            <span className={`text-[9px] font-semibold px-2 py-0.5 rounded-md border font-mono ${
              runningCount > 0 
                ? 'text-emerald-400 bg-emerald-500/10 border-emerald-500/25' 
                : 'text-slate-400 bg-slate-800/40 border-white/[0.06]'
            }`}>
              {runningCount > 0 ? 'Online' : 'Stopped'}
            </span>
          </div>
        </div>

        {/* Global CPU Usage */}
        <div className="glass-card p-3.5 border border-white/[0.07] bg-slate-900/40 flex flex-col justify-between relative overflow-hidden group hover:border-cyan-500/40 transition-all duration-200 animate-slide-in [animation-delay:250ms]">
          <div className="absolute -right-4 -bottom-4 w-20 h-20 bg-cyan-500/5 rounded-full blur-xl pointer-events-none group-hover:bg-cyan-500/10 transition-all duration-300" />
          <div className="flex items-center justify-between mb-2">
            <span className="text-[10px] font-extrabold text-slate-400 uppercase tracking-wider">
              {t('dashboard.cpuUsage')}
            </span>
            <div className="w-7 h-7 rounded-lg bg-cyan-500/10 border border-cyan-500/20 text-cyan-400 flex items-center justify-center shadow-sm shadow-cyan-500/10 group-hover:scale-110 transition-transform duration-200">
              <CpuIcon />
            </div>
          </div>
          <div className="flex items-baseline justify-between mt-auto pt-1">
            <div className="text-2xl font-black bg-gradient-to-r from-cyan-200 to-cyan-400 bg-clip-text text-transparent font-mono tracking-tight">
              {systemInfo ? `${systemInfo.cpuUsage.toFixed(0)}%` : '—'}
            </div>
            <span className="text-[9px] font-semibold text-slate-400 bg-slate-800/40 px-2 py-0.5 rounded-md border border-white/[0.06] font-mono">
              Host Load
            </span>
          </div>
        </div>

        {/* System RAM Load */}
        <div className="glass-card p-3.5 border border-white/[0.07] bg-slate-900/40 flex flex-col justify-between relative overflow-hidden group hover:border-amber-500/40 transition-all duration-200 animate-slide-in [animation-delay:325ms]">
          <div className="absolute -right-4 -bottom-4 w-20 h-20 bg-amber-500/5 rounded-full blur-xl pointer-events-none group-hover:bg-amber-500/10 transition-all duration-300" />
          <div className="flex items-center justify-between mb-2">
            <span className="text-[10px] font-extrabold text-slate-400 uppercase tracking-wider">
              {t('dashboard.ramUsage')}
            </span>
            <div className="w-7 h-7 rounded-lg bg-amber-500/10 border border-amber-500/20 text-amber-400 flex items-center justify-center shadow-sm shadow-amber-500/10 group-hover:scale-110 transition-transform duration-200">
              <RamIcon />
            </div>
          </div>
          <div className="flex items-baseline justify-between mt-auto pt-1">
            <div className="text-2xl font-black bg-gradient-to-r from-amber-200 to-amber-400 bg-clip-text text-transparent font-mono tracking-tight">
              {systemInfo
                ? `${(systemInfo.usedMemoryMb / 1024).toFixed(1)} GB`
                : '—'}
            </div>
            {systemInfo ? (
              <span className="text-[9px] font-semibold text-slate-400 bg-slate-800/40 px-2 py-0.5 rounded-md border border-white/[0.06] font-mono">
                / {(systemInfo.totalMemoryMb / 1024).toFixed(1)} GB Total
              </span>
            ) : (
              <span className="text-[9px] font-semibold text-slate-500 bg-slate-800/40 px-2 py-0.5 rounded-md border border-white/[0.06] font-mono">
                System RAM
              </span>
            )}
          </div>
        </div>
      </div>

      {/* System Live Performance Charts */}
      {systemInfo && (
        <div className="grid grid-cols-1 md:grid-cols-2 gap-4 animate-slide-in [animation-delay:350ms]">
          <PerformanceChart
            data={cpuHistory}
            label="System CPU Load"
            currentValue={`${systemInfo.cpuUsage.toFixed(0)}`}
            unit="%"
            color="#06b6d4"
            maxValue={100}
          />
          <PerformanceChart
            data={ramHistory}
            label="System RAM Load"
            currentValue={`${(systemInfo.usedMemoryMb / 1024).toFixed(1)}`}
            unit="GB"
            color="#f59e0b"
            maxValue={systemInfo.totalMemoryMb / 1024}
          />
        </div>
      )}

      {/* Server Grid */}
      {servers.length === 0 ? (
        <div className="glass-card flex flex-col items-center justify-center py-20 bg-slate-900/30 border border-white/[0.06]">
          <div className="w-16 h-16 rounded-2xl bg-cyan-500/10 border border-cyan-500/20 flex items-center justify-center mb-4 text-cyan-400 shadow-lg shadow-cyan-500/10">
            <ServerStackIcon />
          </div>
          <h3 className="text-base font-bold text-slate-200 mb-1">
            No Dedicated Servers Configured
          </h3>
          <p className="text-xs text-slate-400 mb-5 max-w-sm text-center">
            Create or register your first server node to start managing deployments, configuration presets, backups, and live RCON commands.
          </p>
          <button
            onClick={() => setCurrentView('create-server')}
            className="btn-primary text-xs font-bold px-6 py-2.5 rounded-xl flex items-center gap-2"
          >
            <svg viewBox="0 0 20 20" fill="currentColor" className="w-4 h-4">
              <path fillRule="evenodd" d="M10 3a1 1 0 011 1v5h5a1 1 0 110 2h-5v5a1 1 0 11-2 0v-5H4a1 1 0 110-2h5V4a1 1 0 011-1z" clipRule="evenodd" />
            </svg>
            Deploy New Server
          </button>
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-5">
          {servers.map((server, index) => {
            const stats = serverStats[server.id];
            const isActive =
              server.status === 'running' || server.status === 'online';
            const uptimeSecs = uptimes[server.id];
            const installState = installStates[server.id];

            return (
              <div
                key={server.id}
                onClick={() => openServerDetail(server.id)}
                className={`glass-card server-card-hover p-5 flex flex-col justify-between border relative overflow-hidden cursor-pointer hover:shadow-2xl active:scale-[0.995] animate-slide-in ${
                  isActive ? 'border-cyan-500/40 bg-slate-900/60 hover:border-cyan-400/70 shadow-cyan-500/5' : 'border-white/[0.07] bg-slate-900/40 hover:border-white/[0.15]'
                } ${CARD_STAGGER_DELAY_CLASSES[Math.min(index, CARD_STAGGER_DELAY_CLASSES.length - 1)]}`}
              >
                {/* Active server decorative accent */}
                {isActive && <div className="active-pulse-glowing-glow" />}

                {/* Mini start/stop overlay */}
                {(server.status === 'starting' || server.status === 'stopping' || server.status === 'restarting' || server.status === 'updating') && (
                  <div className="absolute inset-0 z-20 flex flex-col items-center justify-center bg-slate-950/90 backdrop-blur-md animate-fade-in p-4 text-center select-none">
                    <RunningPal 
                      size={64} 
                      variant={server.status === 'stopping' ? 'sleeping' : 'running'}
                      label={
                        server.status === 'starting' ? 'Starting...' :
                        server.status === 'stopping' ? 'Stopping...' :
                        server.status === 'restarting' ? 'Restarting...' :
                        'Updating...'
                      }
                    />
                  </div>
                )}
                <div className="relative z-10">
                  {/* Top line Info */}
                  <div className="flex items-start justify-between mb-4">
                    <div className="flex flex-col min-w-0 pr-2">
                      <div className="flex items-center gap-2.5">
                        <span className={`status-dot ${getStatusColor(server.status)} ${isActive ? 'pulse-status-green' : ''}`} />
                        <span className="text-sm font-bold text-white hover:text-cyan-400 transition-colors cursor-pointer truncate max-w-[180px]">
                          {server.name}
                        </span>
                      </div>
                      <p className="text-[11px] text-slate-400 mt-1 truncate max-w-[200px]" title={server.description || undefined}>
                        {server.description || 'Palworld dedicated server node'}
                      </p>
                    </div>

                    {/* Quick Preset Selector */}
                    {server.isRemote ? (
                      <span className="flex items-center gap-1 text-[9px] bg-cyan-500/10 text-cyan-400 border border-cyan-500/25 px-2 py-0.5 rounded-full font-bold uppercase tracking-wider">
                        Remote
                      </span>
                    ) : (
                      <select
                        value={server.preset}
                        onClick={(e) => e.stopPropagation()}
                        onChange={(e) => handleApplyPreset(server.id, e.target.value)}
                        className="bg-slate-950/70 border border-white/[0.1] hover:border-cyan-500/50 text-[10px] text-slate-200 font-bold px-2.5 py-1 rounded-lg focus:outline-none focus:border-cyan-400 cursor-pointer transition-colors"
                      >
                        <option value="Balanced">Balanced</option>
                        <option value="Casual">Casual</option>
                        <option value="PvP">PvP</option>
                        <option value="Hardcore">Hardcore</option>
                        <option value="Performance">Performance</option>
                      </select>
                    )}
                  </div>

                  {/* Info table chips */}
                  <div className="grid grid-cols-2 gap-2 mb-4 pb-3 border-b border-white/[0.06]">
                    <div className="meta-chip">
                      <span className="text-slate-400 font-semibold uppercase tracking-wider block text-[8px]">{server.isRemote ? 'Remote Host' : 'Ports (Game/Query/RCON)'}</span>
                      <span className="text-slate-200 font-mono font-bold text-[10px] truncate block max-w-[130px] mt-0.5" title={server.isRemote ? `${server.host}:${server.ports.gamePort}` : `Game: ${server.ports.gamePort}, Query: ${server.ports.queryPort || 27015}, RCON: ${server.ports.rconPort}`}>
                        {server.isRemote ? server.host : `${server.ports.gamePort}/${server.ports.queryPort || 27015}/${server.ports.rconPort}`}
                      </span>
                    </div>
                    <div className="meta-chip">
                      <span className="text-slate-400 font-semibold uppercase tracking-wider block text-[8px]">Max Players</span>
                      <span className="text-slate-200 font-bold text-[10px] mt-0.5">{server.maxPlayers} Slots</span>
                    </div>
                    <div className="meta-chip">
                      <span className="text-slate-400 font-semibold uppercase tracking-wider block text-[8px]">Lifecycle State</span>
                      <span className={`${
                        installState && installState.isInstalling
                          ? 'text-cyan-400 animate-pulse font-bold'
                          : installStatesMap[server.id] === false && !server.isRemote
                          ? 'text-rose-400 font-mono font-bold'
                          : 'text-slate-200'
                      } capitalize font-bold text-[10px] mt-0.5`}>
                        {server.isRemote
                          ? 'Remote Connection'
                          : installState && installState.isInstalling
                          ? installState.status
                          : installStatesMap[server.id] === false
                          ? 'Not Installed'
                          : server.status}
                      </span>
                    </div>
                    <div className="meta-chip">
                      <span className="text-slate-400 font-semibold uppercase tracking-wider block text-[8px]">Real Uptime</span>
                      <span className="text-slate-200 font-mono font-bold text-[10px] mt-0.5">
                        {uptimeSecs !== undefined ? formatUptime(uptimeSecs) : '—'}
                      </span>
                    </div>
                  </div>

                  {/* Resource Monitors */}
                  {isActive && stats && !server.isRemote && (
                    <div className="space-y-2.5 mb-4 p-2.5 rounded-xl bg-slate-950/40 border border-white/[0.04]">
                      {/* CPU Bar */}
                      <div>
                        <div className="flex items-center justify-between text-[10px] text-slate-300 mb-1">
                          <span className="font-semibold">CPU Overhead</span>
                          <span className="font-bold text-cyan-400 font-mono">{(stats.cpuUsage || 0).toFixed(1)}%</span>
                        </div>
                        <div className="w-full bg-slate-800 rounded-full h-1.5 overflow-hidden">
                          <div
                            className="bg-gradient-to-r from-cyan-500 to-cyan-300 h-full rounded-full transition-all duration-300"
                            style={{ width: `${Math.min(stats.cpuUsage || 0, 100)}%` }}
                          />
                        </div>
                      </div>

                      {/* RAM Bar */}
                      <div>
                        <div className="flex items-center justify-between text-[10px] text-slate-300 mb-1">
                          <span className="font-semibold">RAM Allocation</span>
                          <span className="font-bold text-amber-400 font-mono">{stats.memoryMb || 0} MB</span>
                        </div>
                        <div className="w-full bg-slate-800 rounded-full h-1.5 overflow-hidden">
                          <div
                            className="bg-gradient-to-r from-amber-500 to-amber-300 h-full rounded-full transition-all duration-300"
                            style={{ width: `${Math.min(((stats.memoryMb || 0) / 10240) * 100, 100)}%` }}
                          />
                        </div>
                      </div>
                    </div>
                  )}
                </div>

                {/* Grid controls */}
                <div className="space-y-2 pt-2 border-t border-white/[0.06] relative z-10">
                  {server.isRemote ? (
                    <div className="flex gap-2 w-full">
                      <button
                        onClick={(e) => {
                          e.stopPropagation();
                          openServerDetail(server.id);
                        }}
                        className="btn-primary flex-1 py-2 text-[10px] font-bold uppercase tracking-wider rounded-xl"
                      >
                        Manage Connection
                      </button>
                      <button
                        onClick={(e) => {
                          e.stopPropagation();
                          handleDeleteServer(server);
                        }}
                        className="px-3 py-2 rounded-xl border border-rose-500/30 hover:border-rose-500/60 hover:bg-rose-500/10 text-rose-400 hover:text-rose-300 transition-all duration-200 active:scale-95 flex items-center justify-center"
                        title="Remove Remote Connection"
                      >
                        <svg viewBox="0 0 20 20" fill="currentColor" className="w-4 h-4">
                          <path fillRule="evenodd" d="M9 2a1 1 0 00-.894.553L7.382 4H4a1 1 0 000 2v10a2 2 0 002 2h8a2 2 0 002-2V6a1 1 0 100-2h-3.382l-.724-1.447A1 1 0 0011 2H9zM7 8a1 1 0 012 0v6a1 1 0 11-2 0V8zm5-1a1 1 0 00-1-1v6a1 1 0 102 0V8a1 1 0 00-1-1z" clipRule="evenodd" />
                        </svg>
                      </button>
                    </div>
                  ) : installState && installState.isInstalling ? (
                    <div className="space-y-1.5 py-1 px-1" onClick={(e) => e.stopPropagation()}>
                      <div className="flex justify-between items-center text-[10px]">
                        <span className="text-cyan-400 font-bold capitalize animate-pulse">{installState.status}</span>
                        <span className="text-slate-200 font-mono font-bold">{installState.progress?.toFixed(1)}%</span>
                      </div>
                      <div className="w-full bg-slate-800 rounded-full h-2 overflow-hidden">
                        <div
                          className="bg-cyan-400 h-full rounded-full transition-all duration-300"
                          style={{ width: `${installState.progress || 0}%` }}
                        />
                      </div>
                      <div className="flex justify-between items-center text-[8px] text-slate-400 font-mono">
                        {installState.speed > 0 ? (
                          <span>{formatBytes(installState.speed)}/s</span>
                        ) : (
                          <span />
                        )}
                        {installState.eta !== null && installState.eta > 0 && (
                          <span>ETA: {formatUptime(installState.eta)}</span>
                        )}
                      </div>
                    </div>
                  ) : (
                    <>
                      {/* Primary Power State Toggle / Install Trigger */}
                      <div className="flex gap-2">
                        {installStatesMap[server.id] === false ? (
                          <button
                            onClick={(e) => {
                              e.stopPropagation();
                              handleInstallServer(server.id, server.installPath, server.branch);
                            }}
                            className="btn-primary w-full py-2 text-[10px] font-bold uppercase tracking-wider rounded-xl"
                          >
                            Install Server (SteamCMD)
                          </button>
                        ) : isActive ? (
                          <>
                            <button
                              onClick={(e) => {
                                e.stopPropagation();
                                handleStopServer(server.id);
                              }}
                              className="btn-danger flex-1 py-2 text-[10px] font-bold uppercase tracking-wider rounded-xl flex items-center justify-center gap-1.5"
                            >
                              <StopIcon /> {t('dashboard.stop')}
                            </button>
                            <button
                              onClick={(e) => {
                                e.stopPropagation();
                                handleRestartServer(server.id);
                              }}
                              className="btn-secondary flex-1 py-2 text-[10px] font-bold uppercase tracking-wider rounded-xl flex items-center justify-center gap-1.5"
                            >
                              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.5" className="w-3.5 h-3.5">
                                <path strokeLinecap="round" strokeLinejoin="round" d="M16.023 9.348h4.992v-.001M2.985 19.644v-4.992m0 0h4.992m-4.993 0 3.181 3.183a8.25 8.25 0 0 0 13.803-3.7M4.031 9.865a8.25 8.25 0 0 1 13.803-3.7l3.181 3.182m0-4.991v4.99" />
                              </svg>
                              {t('dashboard.restart')}
                            </button>
                          </>
                        ) : (
                          <button
                            onClick={(e) => {
                              e.stopPropagation();
                              handleStartServer(server.id);
                            }}
                            className="btn-success w-full py-2.5 text-xs font-black uppercase tracking-wider rounded-xl flex items-center justify-center gap-2 shadow-lg shadow-emerald-500/15"
                            disabled={server.status === 'starting'}
                          >
                            <PlayIcon />
                            {server.status === 'starting' ? 'Starting...' : t('dashboard.start')}
                          </button>
                        )}
                      </div>

                      {/* Secondary Quick Action Console Buttons */}
                      {isActive && (
                        <div className="grid grid-cols-3 gap-1.5">
                          <button
                            onClick={(e) => {
                              e.stopPropagation();
                              openConsole(server.id);
                            }}
                            className="btn-secondary py-1.5 text-[10px] font-semibold text-center rounded-lg"
                            title="Broadcast & RCON commands"
                          >
                            {t('dashboard.console')}
                          </button>
                          <button
                            onClick={(e) => {
                              e.stopPropagation();
                              openPlayersList(server.id);
                            }}
                            className="btn-secondary py-1.5 text-[10px] font-semibold text-center rounded-lg"
                            title="View online player inventory"
                          >
                            {t('nav.players')}
                          </button>
                          <button
                            onClick={(e) => {
                              e.stopPropagation();
                              handleCreateQuickBackup(server.id);
                            }}
                            className="btn-secondary py-1.5 text-[10px] font-semibold text-center rounded-lg"
                            title="Take manual backup snapshot"
                          >
                            {t('nav.backups')}
                          </button>
                        </div>
                      )}

                      {/* Stopped Quick Actions */}
                      {!isActive && (
                        <div className="grid grid-cols-2 gap-1.5">
                          <button
                            onClick={(e) => {
                              e.stopPropagation();
                              openServerDetail(server.id);
                            }}
                            className="btn-secondary py-1.5 text-[10px] font-semibold text-center rounded-lg"
                          >
                            {t('dashboard.manage')}
                          </button>
                          <button
                            onClick={(e) => {
                              e.stopPropagation();
                              handleSingleFirewallRules(server.id);
                            }}
                            className="btn-secondary py-1.5 text-[10px] font-semibold text-center rounded-lg"
                          >
                            {t('nav.firewall')}
                          </button>
                          <button
                            onClick={(e) => {
                              e.stopPropagation();
                              handleExportServerMigration(server);
                            }}
                            className="btn-secondary py-1.5 text-[10px] font-semibold text-cyan-400 hover:text-cyan-300 text-center rounded-lg"
                            title="Export entire server save and config data for migration"
                          >
                            Export
                          </button>
                          <button
                            onClick={(e) => {
                              e.stopPropagation();
                              handleDeleteServer(server);
                            }}
                            className="btn-secondary py-1.5 text-[10px] font-semibold text-rose-400 hover:text-rose-300 text-center rounded-lg"
                          >
                            Delete
                          </button>
                          <button
                            onClick={(e) => {
                              e.stopPropagation();
                              handleCloneServerPrompt(server);
                            }}
                            className="btn-secondary py-1.5 text-[10px] font-semibold text-cyan-400 hover:text-cyan-300 text-center rounded-lg col-span-2"
                            title="Clone this server instance config, ports and saves"
                          >
                            Clone Instance
                          </button>
                        </div>
                      )}
                    </>
                  )}
                </div>
              </div>
            );
          })}
        </div>
      )}



      {/* RCON Console Overlay Modal */}
      {activeConsoleServerId !== null && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 backdrop-blur-sm p-4">
          <div className="glass-card w-full max-w-2xl flex flex-col h-[450px] border border-dark-700 bg-dark-950 animate-scale-in">
            {/* Modal Header */}
            <div className="flex items-center justify-between p-4 border-b border-dark-800">
              <div>
                <h3 className="text-sm font-bold text-dark-100">Live RCON Console</h3>
                <p className="text-[10px] text-dark-500 mt-0.5">Sends live game messages and execution commands directly to running server node.</p>
              </div>
              <button
                onClick={closeConsole}
                className="text-dark-400 hover:text-dark-100 transition-colors font-bold text-xs"
              >
                ✕ Close
              </button>
            </div>

            {/* Command terminal */}
            <div className="flex-1 overflow-y-auto p-4 bg-black/40 font-mono text-[11px] space-y-1.5 scrollbar-thin">
              {consoleLogs.map((log, idx) => (
                <div key={idx} className={log.startsWith('>') ? 'text-primary-400' : log.startsWith('Error') || log.startsWith('❌') ? 'text-error-400' : 'text-dark-300'}>
                  {log}
                </div>
              ))}
              <div ref={consoleEndRef} />
            </div>

            {/* Input actions */}
            <div className="p-3 border-t border-dark-850 flex gap-2">
              <input
                type="text"
                value={consoleCommand}
                onChange={(e) => setConsoleCommand(e.target.value)}
                onKeyDown={(e) => e.key === 'Enter' && handleSendConsoleCommand()}
                placeholder="Type command (e.g. Save, Broadcast message, ShowPlayers)..."
                className="input-field text-xs flex-1 bg-dark-900 border-dark-800"
                disabled={consoleLoading}
              />
              <button
                onClick={handleSendBroadcast}
                disabled={consoleLoading || !consoleCommand.trim()}
                className="btn-ghost text-xs px-3 border border-dark-700/50 hover:bg-dark-800"
              >
                Broadcast
              </button>
              <button
                onClick={handleSendConsoleCommand}
                disabled={consoleLoading || !consoleCommand.trim()}
                className="btn-primary text-xs px-4"
              >
                Send
              </button>
            </div>
          </div>
        </div>
      )}

      {/* Players List Modal */}
      {activePlayersServerId !== null && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 backdrop-blur-sm p-4">
          <div className="glass-card w-full max-w-lg flex flex-col h-[380px] border border-dark-700 bg-dark-950 animate-scale-in">
            {/* Header */}
            <div className="flex items-center justify-between p-4 border-b border-dark-800">
              <div>
                <h3 className="text-sm font-bold text-dark-100">Connected Players</h3>
                <p className="text-[10px] text-dark-500 mt-0.5">View and moderate users currently connected to the server instance.</p>
              </div>
              <button
                onClick={() => setActivePlayersServerId(null)}
                className="text-dark-400 hover:text-dark-100 transition-colors font-bold text-xs"
              >
                ✕ Close
              </button>
            </div>

            {/* List */}
            <div className="flex-1 overflow-y-auto p-4 space-y-2">
              {playersLoading ? (
                <div className="flex flex-col items-center justify-center py-12 gap-2 text-xs text-dark-400">
                  <div className="w-5 h-5 border-2 border-primary-500 border-t-transparent rounded-full animate-spin"></div>
                  <span>Fetching active player data...</span>
                </div>
              ) : playersList.length === 0 ? (
                <div className="text-center py-16 text-dark-500 text-xs font-semibold">
                  No players are currently connected.
                </div>
              ) : (
                <div className="space-y-1.5">
                  {playersList.map((player) => (
                    <div key={player.steamId} className="flex items-center justify-between p-2.5 bg-dark-900/40 rounded border border-dark-800/40 text-xs">
                      <div>
                        <span className="font-bold text-dark-100">{player.name}</span>
                        <span className="text-[9px] text-dark-500 font-mono block mt-0.5">ID: {player.steamId}</span>
                      </div>

                      <div className="flex gap-2">
                        <button
                          onClick={() => handleKickPlayer(player)}
                          className="bg-warning-500/10 border border-warning-500/20 text-warning-400 hover:bg-warning-500/20 text-[10px] px-2.5 py-1 rounded transition-all font-semibold"
                        >
                          Kick
                        </button>
                        <button
                          onClick={() => handleBanPlayer(player)}
                          className="bg-error-500/10 border border-error-500/20 text-error-400 hover:bg-error-500/20 text-[10px] px-2.5 py-1 rounded transition-all font-semibold"
                        >
                          Ban
                        </button>
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </div>
          </div>
        </div>
      )}

      {/* ── Floating Action Button (FAB) — Deploy Server ─────────────── */}
      <button
        onClick={() => setCurrentView('create-server')}
        className="fixed bottom-8 right-8 z-40 group"
        aria-label="Deploy new server"
        title="Deploy New Server"
      >
        {/* Outer glow ring */}
        <div className="absolute inset-0 rounded-full bg-primary-500/20 animate-ping opacity-30 scale-110" />
        {/* Button body */}
        <div className="relative w-14 h-14 rounded-full bg-gradient-to-br from-primary-500 to-cyan-500 flex items-center justify-center shadow-lg shadow-primary-500/30 transition-all duration-300 group-hover:scale-110 group-hover:shadow-xl group-hover:shadow-primary-500/50 active:scale-95">
          <svg viewBox="0 0 20 20" fill="currentColor" className="w-6 h-6 text-dark-950 transition-transform duration-300 group-hover:rotate-90">
            <path fillRule="evenodd" d="M10 3a1 1 0 011 1v5h5a1 1 0 110 2h-5v5a1 1 0 11-2 0v-5H4a1 1 0 110-2h5V4a1 1 0 011-1z" clipRule="evenodd" />
          </svg>
        </div>
      </button>

      {/* Outdated Mods Warning Modal */}
      {showModWarningModal && warningServerId && (
        <div className="fixed inset-0 z-[9999] flex items-center justify-center p-4">
          {/* Backdrop */}
          <div 
            className="absolute inset-0 bg-dark-950/85 backdrop-blur-md" 
            onClick={() => setShowModWarningModal(false)} 
          />
          
          {/* Content Card */}
          <div className="relative glass-card border border-error-500/30 bg-dark-900/80 p-8 rounded-2xl shadow-2xl max-w-md w-full space-y-6 text-center animate-scale-in">
            {/* Warning Icon */}
            <div className="w-16 h-16 rounded-full bg-error-500/10 border border-error-500/20 text-error-400 mx-auto flex items-center justify-center">
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.5" className="w-8 h-8">
                <path strokeLinecap="round" strokeLinejoin="round" d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" />
              </svg>
            </div>
            
            {/* Title */}
            <div className="space-y-2">
              <h2 className="text-md font-black uppercase text-error-400 tracking-wider">
                Outdated Mods Detected!
              </h2>
              <p className="text-xs text-dark-400 leading-relaxed">
                The following mods were updated prior to the last server game update. Running them on a multiplayer server can cause connection crashes or disconnects.
              </p>
            </div>

            {/* List of outdated mods */}
            <div className="max-h-40 overflow-y-auto space-y-1.5 p-2 bg-dark-950/40 border border-dark-800 rounded-xl text-left custom-scrollbar">
              {outdatedModsList.map((m) => (
                <div key={m.name} className="flex items-center justify-between text-[10px] text-dark-300">
                  <span className="font-semibold truncate">{m.name}</span>
                  <span className="text-[8px] font-bold px-1.5 py-0.5 rounded bg-error-500/10 text-error-400 border border-error-500/20 flex-shrink-0 uppercase">
                    Outdated
                  </span>
                </div>
              ))}
            </div>

            {/* Action buttons */}
            <div className="flex flex-col gap-2">
              <button
                onClick={async () => {
                  setShowModWarningModal(false);
                  try {
                    for (const m of outdatedModsList) {
                      await tauriCommands.toggleMod(warningServerId, m.name, m.isLogicMod, false, m.isWorkshopMod);
                    }
                    showNotification('success', 'Outdated mods disabled.');
                    if (pendingStartAction) {
                      await pendingStartAction();
                    }
                  } catch (err) {
                    showNotification('error', `Failed to disable mods: ${err}`);
                  }
                }}
                className="w-full bg-gradient-to-r from-primary-600 to-primary-500 hover:from-primary-500 hover:to-primary-400 text-white rounded-xl py-3 text-xs font-black uppercase tracking-wider shadow-lg active:scale-[0.98] transition-all"
              >
                Disable Mods & Continue
              </button>
              <button
                onClick={async () => {
                  setShowModWarningModal(false);
                  if (pendingStartAction) {
                    await pendingStartAction();
                  }
                }}
                className="w-full bg-dark-800 hover:bg-dark-750 text-dark-200 border border-dark-700/60 rounded-xl py-2.5 text-xs font-bold transition-all"
              >
                Start Anyway (At Your Own Risk)
              </button>
              <button
                onClick={() => setShowModWarningModal(false)}
                className="w-full text-xs text-dark-500 hover:text-dark-300 font-bold uppercase tracking-wider transition-colors pt-1"
              >
                Cancel
              </button>
            </div>
          </div>
        </div>
      )}

      {/* Custom Delete Confirmation Modal */}
      {isDeleteModalOpen && serverToDelete && (
        <div className="fixed inset-0 z-50 flex items-center justify-center p-4">
          {/* Backdrop */}
          <div 
            className="absolute inset-0 bg-dark-950/80 backdrop-blur-sm transition-opacity" 
            onClick={() => setIsDeleteModalOpen(false)} 
          />
          
          {/* Modal Content */}
          <div className="relative glass-card max-w-sm w-full border border-error-500/20 bg-dark-900/60 p-6 shadow-2xl rounded-xl space-y-6 animate-scale-in">
            {/* Warning Icon & Title */}
            <div className="flex items-center gap-3 text-error-400">
              <div className="flex-shrink-0 flex items-center justify-center w-10 h-10 rounded-full bg-error-500/10 border border-error-500/20">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" className="w-5 h-5 text-error-500">
                  <path strokeLinecap="round" strokeLinejoin="round" d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" />
                </svg>
              </div>
              <h2 className="text-sm font-bold text-dark-100 uppercase tracking-wider">
                {serverToDelete.isRemote ? 'Remove Connection' : 'Confirm Server Deletion'}
              </h2>
            </div>
            
            {/* Body text */}
            <p className="text-xs text-dark-300 leading-relaxed">
              {serverToDelete.isRemote ? (
                <>Are you sure you want to remove the connection to <strong className="text-dark-100 font-bold">"{serverToDelete.name}"</strong>? This will only remove this profile from the application. The remote server will not be affected.</>
              ) : (
                <>Are you sure you want to delete server <strong className="text-dark-100 font-bold">"{serverToDelete.name}"</strong>? This will remove all configuration settings. This action cannot be undone.</>
              )}
            </p>

            {/* Options */}
            {!serverToDelete.isRemote && (
              <div className="space-y-3 pt-1">
                <label className="flex items-start gap-2.5 cursor-pointer group">
                  <input
                    type="checkbox"
                    checked={backupFirst}
                    onChange={(e) => setBackupFirst(e.target.checked)}
                    className="w-4 h-4 mt-0.5 rounded border-dark-600 bg-dark-800 text-primary-500 focus:ring-primary-500/20"
                  />
                  <span className="text-xs text-dark-300 group-hover:text-dark-200 transition-colors selection:bg-transparent">
                    Create a backup before deleting configuration
                  </span>
                </label>

                <label className="flex items-start gap-2.5 cursor-pointer group">
                  <input
                    type="checkbox"
                    checked={deleteFiles}
                    onChange={(e) => setDeleteFiles(e.target.checked)}
                    className="w-4 h-4 mt-0.5 rounded border-error-500/30 bg-dark-800 text-error-500 focus:ring-error-500/20"
                  />
                  <span className="text-xs text-dark-300 group-hover:text-error-400/90 transition-colors selection:bg-transparent">
                    Delete server installation directory & files from disk (Cannot be undone)
                  </span>
                </label>
              </div>
            )}

            {/* Action buttons */}
            <div className="flex items-center justify-end gap-2.5 pt-2">
              <button
                onClick={() => setIsDeleteModalOpen(false)}
                className="btn-ghost px-4 py-2 text-xs font-semibold rounded-lg text-dark-400 hover:text-dark-200 transition-colors"
              >
                Cancel
              </button>
              <button
                onClick={handleConfirmDelete}
                className="bg-error-500/10 border border-error-500/20 hover:bg-error-500/20 text-error-400 hover:text-error-300 font-bold px-4 py-2 rounded-lg text-xs uppercase tracking-wider transition-all duration-200 hover:scale-[1.02] active:scale-[0.98]"
              >
                {serverToDelete.isRemote ? 'Remove' : 'Delete Server'}
              </button>
            </div>
          </div>
        </div>
      )}

      {/* Custom Clone Confirmation Modal */}
      {cloningServer && (
        <div className="fixed inset-0 z-50 flex items-center justify-center p-4">
          {/* Backdrop */}
          <div 
            className="absolute inset-0 bg-dark-950/80 backdrop-blur-sm transition-opacity" 
            onClick={() => setCloningServer(null)} 
          />
          
          {/* Modal Content */}
          <div className="relative glass-card max-w-md w-full border border-cyan-500/20 bg-dark-900/60 p-6 shadow-2xl rounded-xl space-y-6 animate-scale-in">
            {/* Title */}
            <div className="flex items-center gap-3 text-cyan-400">
              <div className="flex-shrink-0 flex items-center justify-center w-10 h-10 rounded-full bg-cyan-500/10 border border-cyan-500/20">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" className="w-5 h-5 text-cyan-400">
                  <path strokeLinecap="round" strokeLinejoin="round" d="M8 7v8a2 2 0 002 2h6M8 7V5a2 2 0 012-2h4.586a1 1 0 01.707.293l4.414 4.414a1 1 0 01.293.707V15a2 2 0 01-2 2h-2M8 7H6a2 2 0 00-2 2v10a2 2 0 002 2h8a2 2 0 002-2v-2" />
                </svg>
              </div>
              <h2 className="text-sm font-bold text-dark-100 uppercase tracking-wider">
                Clone Server Instance
              </h2>
            </div>
            
            {/* Body */}
            <div className="space-y-4 pt-1">
              <div>
                <label className="text-[10px] text-dark-400 font-bold uppercase tracking-wider block mb-1.5">New Server Name</label>
                <input
                  type="text"
                  value={cloneName}
                  onChange={(e) => setCloneName(e.target.value)}
                  className="input-field text-xs bg-dark-950 border-dark-800"
                  placeholder="e.g. My Cloned Server"
                  disabled={isCloning}
                />
              </div>

              <div>
                <label className="text-[10px] text-dark-400 font-bold uppercase tracking-wider block mb-1.5">Destination Directory</label>
                <div className="flex gap-2">
                  <input
                    type="text"
                    value={cloneInstallPath}
                    onChange={(e) => setCloneInstallPath(e.target.value)}
                    className="input-field text-xs bg-dark-950 border-dark-800 flex-1"
                    placeholder="C:\PalworldServers\MyClone"
                    disabled={isCloning}
                  />
                  <button
                    onClick={handleBrowseClonePath}
                    disabled={isCloning}
                    className="btn-ghost text-xs px-3 border border-dark-700/50 hover:bg-dark-800 font-semibold flex items-center justify-center gap-1.5"
                  >
                    Browse
                  </button>
                </div>
                <p className="text-[9px] text-dark-500 mt-1">
                  We will copy the save files and configs from the original server directory to this destination.
                </p>
              </div>
            </div>

            {/* Action buttons */}
            <div className="flex items-center justify-end gap-2.5 pt-2">
              <button
                onClick={() => setCloningServer(null)}
                className="btn-ghost px-4 py-2 text-xs font-semibold rounded-lg text-dark-400 hover:text-dark-200 transition-colors"
                disabled={isCloning}
              >
                Cancel
              </button>
              <button
                onClick={handleExecuteClone}
                disabled={isCloning}
                className="bg-cyan-500/10 border border-cyan-500/20 hover:bg-cyan-500/20 text-cyan-400 hover:text-cyan-300 font-bold px-4 py-2 rounded-lg text-xs uppercase tracking-wider transition-all duration-200 hover:scale-[1.02] active:scale-[0.98] flex items-center gap-2"
              >
                {isCloning ? (
                  <>
                    <div className="w-3.5 h-3.5 border-2 border-cyan-400 border-t-transparent rounded-full animate-spin"></div>
                    Cloning...
                  </>
                ) : (
                  'Clone Instance'
                )}
              </button>
            </div>
          </div>
        </div>
      )}
      {/* Custom Stop Server Confirmation Modal */}
      {serverToStop && (
        <div className="fixed inset-0 z-50 flex items-center justify-center p-4">
          <div className="absolute inset-0 bg-dark-950/80 backdrop-blur-sm" onClick={() => setServerToStop(null)} />
          <div className="relative glass-card max-w-sm w-full border border-error-500/20 bg-dark-900/60 p-6 shadow-2xl rounded-xl space-y-5 animate-scale-in">
            <div className="flex items-center gap-3 text-error-400">
              <div className="flex-shrink-0 flex items-center justify-center w-10 h-10 rounded-full bg-error-500/10 border border-error-500/20">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.5" className="w-5 h-5">
                  <path strokeLinecap="round" strokeLinejoin="round" d="M5.636 5.636a9 9 0 1 0 12.728 0M12 3v9" />
                </svg>
              </div>
              <h2 className="text-sm font-bold text-dark-100 uppercase tracking-wider">Stop Server</h2>
            </div>
            <p className="text-xs text-dark-300 leading-relaxed">
              Are you sure you want to stop the server <strong>{serverToStop.name}</strong>? Any active players will be disconnected.
            </p>
            <div className="flex items-center justify-end gap-2.5 pt-2">
              <button
                onClick={() => setServerToStop(null)}
                className="btn-ghost px-4 py-2 text-xs font-semibold rounded-lg text-dark-400 hover:text-dark-200"
              >
                No, Keep Running
              </button>
              <button
                onClick={() => {
                  const targetId = serverToStop.id;
                  setServerToStop(null);
                  executeStopServer(targetId);
                }}
                className="bg-error-500/10 border border-error-500/20 hover:bg-error-500/20 text-error-400 hover:text-error-300 font-bold px-4 py-2 rounded-lg text-xs uppercase tracking-wider transition-all duration-200"
              >
                Yes, Stop Server
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
};
