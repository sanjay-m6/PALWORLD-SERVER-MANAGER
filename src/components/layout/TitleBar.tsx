import { getCurrentWindow } from '@tauri-apps/api/window';
import React, { useState } from 'react';
import { useAppStore } from '../../stores/useAppStore';

const appWindow = getCurrentWindow();

export const TitleBar: React.FC = () => {
  const { appVersion } = useAppStore();
  const [isMaximized, setIsMaximized] = useState(false);

  React.useEffect(() => {
    let unlistenMaximized: (() => void) | undefined;
    let unlistenUnmaximized: (() => void) | undefined;

    appWindow.isMaximized().then(setIsMaximized);

    const setupListeners = async () => {
      try {
        unlistenMaximized = await appWindow.listen('tauri://maximized', () => {
          setIsMaximized(true);
        });
        unlistenUnmaximized = await appWindow.listen('tauri://unmaximized', () => {
          setIsMaximized(false);
        });
      } catch (err) {
        console.error("Failed to listen for window state changes:", err);
      }
    };

    setupListeners();

    return () => {
      if (unlistenMaximized) unlistenMaximized();
      if (unlistenUnmaximized) unlistenUnmaximized();
    };
  }, []);

  const handleMinimize = () => appWindow.minimize();
  const handleMaximize = async () => {
    try {
      await appWindow.toggleMaximize();
    } catch (err) {
      console.error("Failed to toggle maximize status:", err);
    }
  };
  const handleClose = () => appWindow.close();

  return (
    <div
      data-tauri-drag-region
      className="relative z-30 flex items-center justify-between h-9 bg-slate-950/90 border-b border-white/[0.06] backdrop-blur-md px-3 select-none"
    >
      {/* Left: App Logo + Title */}
      <div data-tauri-no-drag className="flex items-center gap-2.5">
        <div className="flex items-center justify-center w-5 h-5 rounded-md bg-cyan-500/10 border border-cyan-500/20 shadow-sm shadow-cyan-500/20">
          <img src={new URL('../../Asset/pal.png', import.meta.url).href} alt="Logo" className="w-3.5 h-3.5 object-contain" />
        </div>
        <div className="flex items-center gap-2">
          <span className="text-[11px] font-bold text-slate-200 tracking-wider uppercase">
            Palworld Server Manager
          </span>
          <span className="px-1.5 py-0.5 rounded-full text-[9px] font-mono font-bold bg-cyan-500/10 text-cyan-400 border border-cyan-500/20">
            v{appVersion || '1.11.0'}
          </span>
        </div>
      </div>

      {/* Right: Window Controls */}
      <div data-tauri-no-drag className="flex items-center gap-1">
        <button
          id="titlebar-minimize"
          onClick={handleMinimize}
          className="flex items-center justify-center w-7 h-7 rounded-lg text-slate-400 hover:text-slate-100 hover:bg-slate-800/80 transition-all duration-150 active:scale-95"
          aria-label="Minimize"
        >
          <svg width="10" height="1" viewBox="0 0 10 1" fill="currentColor">
            <rect width="10" height="1" />
          </svg>
        </button>
        <button
          id="titlebar-maximize"
          onClick={handleMaximize}
          className="flex items-center justify-center w-7 h-7 rounded-lg text-slate-400 hover:text-slate-100 hover:bg-slate-800/80 transition-all duration-150 active:scale-95"
          aria-label="Maximize"
        >
          {isMaximized ? (
            <svg width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" strokeWidth="1">
              <rect x="2" y="0" width="8" height="8" />
              <rect x="0" y="2" width="8" height="8" />
            </svg>
          ) : (
            <svg width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" strokeWidth="1">
              <rect x="0" y="0" width="10" height="10" />
            </svg>
          )}
        </button>
        <button
          id="titlebar-close"
          onClick={handleClose}
          className="flex items-center justify-center w-7 h-7 rounded-lg text-slate-400 hover:text-white hover:bg-rose-500/90 transition-all duration-150 active:scale-95"
          aria-label="Close"
        >
          <svg width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" strokeWidth="1.5">
            <path d="M1 1l8 8M9 1l-8 8" />
          </svg>
        </button>
      </div>
    </div>
  );
};
