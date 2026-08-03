import React, { useEffect, useState } from 'react';
import { useAppStore } from '../../stores/useAppStore';
import { RunningPal } from './RunningPal';

export const ServerLifecycleOverlay: React.FC = () => {
  const { servers } = useAppStore();
  const [minimizedServerIds, setMinimizedServerIds] = useState<Record<number, boolean>>({});
  const [progressMap, setProgressMap] = useState<Record<number, number>>({});

  // Find servers currently in a lifecycle transition state
  const activeTransitionServers = servers.filter(
    (s) => s.status === 'starting' || s.status === 'stopping' || s.status === 'restarting' || s.status === 'updating'
  );

  // Animate progress smoothly for transitioning servers
  useEffect(() => {
    if (activeTransitionServers.length === 0) return;

    const interval = setInterval(() => {
      setProgressMap((prev) => {
        const next = { ...prev };
        activeTransitionServers.forEach((s) => {
          const current = next[s.id] || 15;
          if (s.status === 'starting') {
            next[s.id] = Math.min(95, current + Math.random() * 8 + 4);
          } else if (s.status === 'stopping') {
            next[s.id] = Math.min(95, current + Math.random() * 10 + 5);
          } else if (s.status === 'restarting') {
            next[s.id] = (current + 5) % 100;
          } else if (s.status === 'updating') {
            next[s.id] = Math.min(95, current + 2);
          }
        });
        return next;
      });
    }, 150);

    return () => clearInterval(interval);
  }, [activeTransitionServers]);

  if (activeTransitionServers.length === 0) return null;

  const handleMinimize = (serverId: number) => {
    setMinimizedServerIds((prev) => ({ ...prev, [serverId]: true }));
  };

  const handleRestore = (serverId: number) => {
    setMinimizedServerIds((prev) => ({ ...prev, [serverId]: false }));
  };

  // Render modal for the first non-minimized transition server
  const activeServer = activeTransitionServers.find((s) => !minimizedServerIds[s.id]);
  const minimizedServers = activeTransitionServers.filter((s) => minimizedServerIds[s.id]);

  return (
    <>
      {/* ── Minimized Floating Action Pills (Bottom Right) ──────────────────── */}
      {minimizedServers.length > 0 && (
        <div className="fixed bottom-5 right-5 z-50 flex flex-col gap-2 pointer-events-auto select-none">
          {minimizedServers.map((s) => {
            const isStarting = s.status === 'starting';
            const isStopping = s.status === 'stopping';
            const pct = Math.round(progressMap[s.id] || 50);

            return (
              <button
                key={s.id}
                onClick={() => handleRestore(s.id)}
                className={`flex items-center gap-3 px-4 py-2.5 rounded-2xl border backdrop-blur-xl shadow-2xl transition-all hover:scale-105 active:scale-95 animate-bounce-short ${
                  isStarting
                    ? 'bg-dark-900/90 border-primary-500/50 text-primary-300 shadow-primary-500/10'
                    : isStopping
                    ? 'bg-dark-900/90 border-warning-500/50 text-warning-300 shadow-warning-500/10'
                    : 'bg-dark-900/90 border-purple-500/50 text-purple-300'
                }`}
              >
                <div className="relative flex items-center justify-center w-7 h-7">
                  <span className="animate-spin text-sm">
                    {isStarting ? '⚡' : isStopping ? '🛑' : '🔄'}
                  </span>
                </div>
                <div className="text-left">
                  <div className="text-xs font-bold text-dark-100 flex items-center gap-1.5">
                    <span>{s.name}</span>
                    <span className="text-[10px] font-mono text-dark-400">({pct}%)</span>
                  </div>
                  <span className="text-[10px] text-dark-400 font-semibold uppercase tracking-wider block">
                    {s.status}... Click to view
                  </span>
                </div>
              </button>
            );
          })}
        </div>
      )}

      {/* ── Fullscreen / Floating Animation Modal Overlay ────────────────── */}
      {activeServer && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-dark-950/80 backdrop-blur-md p-4 animate-in fade-in duration-300 select-none">
          {/* Ambient Glow Orbs */}
          {activeServer.status === 'starting' && (
            <>
              <div className="absolute w-[500px] h-[500px] rounded-full bg-primary-500/10 blur-[120px] pointer-events-none animate-pulse" />
              <div className="absolute w-[300px] h-[300px] rounded-full bg-cyan-400/10 blur-[80px] pointer-events-none" />
            </>
          )}
          {(activeServer.status === 'stopping' || activeServer.status === 'crashed') && (
            <>
              <div className="absolute w-[500px] h-[500px] rounded-full bg-warning-500/10 blur-[120px] pointer-events-none animate-pulse" />
              <div className="absolute w-[300px] h-[300px] rounded-full bg-rose-500/10 blur-[80px] pointer-events-none" />
            </>
          )}
          {activeServer.status === 'restarting' && (
            <div className="absolute w-[500px] h-[500px] rounded-full bg-purple-500/10 blur-[120px] pointer-events-none animate-pulse" />
          )}

          {/* Modal Container */}
          <div
            className={`relative max-w-md w-full p-6 rounded-3xl border backdrop-blur-2xl shadow-2xl overflow-hidden transition-all duration-300 ${
              activeServer.status === 'starting'
                ? 'bg-dark-900/90 border-primary-500/40 shadow-primary-500/15'
                : activeServer.status === 'stopping'
                ? 'bg-dark-900/90 border-warning-500/40 shadow-warning-500/15'
                : 'bg-dark-900/90 border-purple-500/40 shadow-purple-500/15'
            }`}
          >
            {/* Header Badge & Minimize Button */}
            <div className="flex items-center justify-between mb-4">
              <div className="flex items-center gap-2">
                <span
                  className={`w-2.5 h-2.5 rounded-full animate-ping ${
                    activeServer.status === 'starting'
                      ? 'bg-primary-400'
                      : activeServer.status === 'stopping'
                      ? 'bg-warning-400'
                      : 'bg-purple-400'
                  }`}
                />
                <span
                  className={`text-[10px] font-bold uppercase tracking-widest px-2 py-0.5 rounded-md border font-mono ${
                    activeServer.status === 'starting'
                      ? 'bg-primary-500/15 text-primary-300 border-primary-500/30'
                      : activeServer.status === 'stopping'
                      ? 'bg-warning-500/15 text-warning-300 border-warning-500/30'
                      : 'bg-purple-500/15 text-purple-300 border-purple-500/30'
                  }`}
                >
                  {activeServer.status === 'starting'
                    ? '⚡ Launch Sequence Active'
                    : activeServer.status === 'stopping'
                    ? '🛑 Graceful Shutdown'
                    : '🔄 Server Restart Sequence'}
                </span>
              </div>

              <button
                onClick={() => handleMinimize(activeServer.id)}
                className="text-xs text-dark-400 hover:text-dark-200 px-2.5 py-1 rounded-lg border border-dark-800 hover:border-dark-700 bg-dark-950/60 transition-all font-semibold"
                title="Run in background"
              >
                Minimize ↘
              </button>
            </div>

            {/* Server Title */}
            <div className="text-center mb-6">
              <h2 className="text-xl font-black text-dark-100 tracking-wide">{activeServer.name}</h2>
              <p className="text-xs text-dark-400 mt-1 font-mono">
                ID #{activeServer.id} • Port UDP {activeServer.ports.gamePort}
              </p>
            </div>

            {/* Centerpiece Animation Track */}
            <div className="relative py-6 flex flex-col items-center justify-center my-2">
              {/* Pulsing Radar Ring Backdrop */}
              <div className="absolute w-36 h-36 rounded-full border border-dark-800 animate-ping opacity-20 pointer-events-none" />
              <div
                className={`absolute w-28 h-28 rounded-full border opacity-30 animate-pulse pointer-events-none ${
                  activeServer.status === 'starting'
                    ? 'border-primary-500/40'
                    : activeServer.status === 'stopping'
                    ? 'border-warning-500/40'
                    : 'border-purple-500/40'
                }`}
              />

              {/* Pal Animation */}
              <RunningPal
                size={88}
                variant={
                  activeServer.status === 'starting'
                    ? 'running'
                    : activeServer.status === 'stopping'
                    ? 'stopping'
                    : 'restarting'
                }
              />
            </div>

            {/* Progress Bar & Percentage */}
            {(() => {
              const pct = Math.round(progressMap[activeServer.id] || 35);
              return (
                <div className="space-y-2 mt-4">
                  <div className="flex justify-between items-center text-[11px] font-mono font-bold tracking-wider">
                    <span
                      className={
                        activeServer.status === 'starting'
                          ? 'text-primary-300'
                          : activeServer.status === 'stopping'
                          ? 'text-warning-300'
                          : 'text-purple-300'
                      }
                    >
                      {activeServer.status === 'starting'
                        ? 'LAUNCHING PALWORLD SERVER...'
                        : activeServer.status === 'stopping'
                        ? 'STOPPING SERVER PROCESS...'
                        : 'RESTARTING SERVER...'}
                    </span>
                    <span className="text-dark-200">{pct}%</span>
                  </div>

                  {/* Progress Bar Track */}
                  <div className="w-full h-2.5 bg-dark-950 rounded-full overflow-hidden border border-dark-800/80 p-0.5 shadow-inner">
                    <div
                      className={`h-full rounded-full transition-all duration-200 ${
                        activeServer.status === 'starting'
                          ? 'bg-gradient-to-r from-cyan-500 to-primary-400 shadow-[0_0_12px_rgba(0,217,255,0.8)]'
                          : activeServer.status === 'stopping'
                          ? 'bg-gradient-to-r from-amber-500 to-warning-400 shadow-[0_0_12px_rgba(255,179,0,0.8)]'
                          : 'bg-gradient-to-r from-purple-500 to-cyan-400 shadow-[0_0_12px_rgba(168,85,247,0.8)]'
                      }`}
                      style={{ width: `${pct}%` }}
                    />
                  </div>
                </div>
              );
            })()}

            {/* Step Sequence Checklist */}
            <div className="mt-5 p-3 rounded-2xl bg-dark-950/70 border border-dark-800/80 space-y-1.5 text-xs font-sans">
              {activeServer.status === 'starting' && (
                <>
                  <div className="flex items-center gap-2 text-primary-300 font-semibold">
                    <span>⚡</span>
                    <span>1. Initializing PalServer process environment</span>
                  </div>
                  <div className="flex items-center gap-2 text-dark-300">
                    <span>🌐</span>
                    <span>2. Binding UDP Ports ({activeServer.ports.gamePort}, {activeServer.ports.rconPort})</span>
                  </div>
                  <div className="flex items-center gap-2 text-dark-400">
                    <span>🎮</span>
                    <span>3. Mounting World Savedata & Pal Configs</span>
                  </div>
                  <div className="flex items-center gap-2 text-dark-500">
                    <span>🚀</span>
                    <span>4. Server listening for client connections</span>
                  </div>
                </>
              )}

              {activeServer.status === 'stopping' && (
                <>
                  <div className="flex items-center gap-2 text-warning-300 font-semibold">
                    <span>🛑</span>
                    <span>1. Sending RCON shutdown signal</span>
                  </div>
                  <div className="flex items-center gap-2 text-dark-300">
                    <span>💾</span>
                    <span>2. Flushing player data & autosaving world</span>
                  </div>
                  <div className="flex items-center gap-2 text-dark-400">
                    <span>🔌</span>
                    <span>3. Closing network sockets & process handles</span>
                  </div>
                  <div className="flex items-center gap-2 text-dark-500">
                    <span>✅</span>
                    <span>4. Freeing system RAM & CPU resources</span>
                  </div>
                </>
              )}

              {activeServer.status === 'restarting' && (
                <>
                  <div className="flex items-center gap-2 text-purple-300 font-semibold">
                    <span>🔄</span>
                    <span>1. Flushing player data & stopping server</span>
                  </div>
                  <div className="flex items-center gap-2 text-dark-300">
                    <span>🧹</span>
                    <span>2. Releasing port bindings & clearing cache</span>
                  </div>
                  <div className="flex items-center gap-2 text-dark-400">
                    <span>⚡</span>
                    <span>3. Re-launching PalServer dedicated process</span>
                  </div>
                </>
              )}
            </div>
          </div>
        </div>
      )}
    </>
  );
};
