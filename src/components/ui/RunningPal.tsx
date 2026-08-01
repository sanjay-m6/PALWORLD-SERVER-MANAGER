import React from 'react';

// Literal (non-interpolated) size classes so Tailwind's JIT scanner can find them at build time.
// Covers all current call sites (64/72/80/88/96) plus common neighbors for future use.
const SIZE_CLASSES: Record<number, string> = {
  32: 'w-[32px] h-[32px]',
  40: 'w-[40px] h-[40px]',
  48: 'w-[48px] h-[48px]',
  56: 'w-[56px] h-[56px]',
  64: 'w-[64px] h-[64px]',
  72: 'w-[72px] h-[72px]',
  80: 'w-[80px] h-[80px]',
  88: 'w-[88px] h-[88px]',
  96: 'w-[96px] h-[96px]',
  104: 'w-[104px] h-[104px]',
  112: 'w-[112px] h-[112px]',
  120: 'w-[120px] h-[120px]',
  128: 'w-[128px] h-[128px]',
};
const DEFAULT_SIZE_CLASS = SIZE_CLASSES[72];

function getSizeClass(size: number): string {
  const rounded = Math.max(32, Math.min(128, Math.round(size / 8) * 8));
  return SIZE_CLASSES[rounded] ?? DEFAULT_SIZE_CLASS;
}

interface RunningPalProps {
  size?: number;
  className?: string;
  label?: string;
  variant?: 'running' | 'sleeping' | 'stopping' | 'restarting';
}

export const RunningPal: React.FC<RunningPalProps> = ({ 
  size = 72, 
  className = '', 
  label,
  variant = 'running'
}) => {
  const isSleeping = variant === 'sleeping';
  const isStopping = variant === 'stopping';
  const isRestarting = variant === 'restarting';
  
  // Body animation class
  const bodyAnimClass = isSleeping 
    ? 'animate-pal-body-sleep' 
    : isStopping 
      ? 'animate-pal-body-stopping' 
      : isRestarting 
        ? 'animate-pal-body-restarting' 
        : 'animate-pal-body';

  // Feet animation classes
  const leftFootClass = isSleeping 
    ? 'origin-center' 
    : isStopping 
      ? 'animate-pal-left-foot-slow origin-center' 
      : isRestarting 
        ? 'animate-pal-left-foot-fast origin-center' 
        : 'animate-pal-left-foot origin-center';

  const rightFootClass = isSleeping 
    ? 'origin-center' 
    : isStopping 
      ? 'animate-pal-right-foot-slow origin-center' 
      : isRestarting 
        ? 'animate-pal-right-foot-fast origin-center' 
        : 'animate-pal-right-foot origin-center';
  
  return (
    <div className={`flex flex-col items-center justify-center select-none ${className}`}>
      <div
        className={`relative flex items-center justify-center ${getSizeClass(size)}`}
      >
        <svg 
          viewBox="0 0 100 100" 
          className="w-full h-full"
          xmlns="http://www.w3.org/2000/svg"
        >
          {/* Ambient Shadow underneath */}
          <ellipse 
            cx="50" 
            cy="88" 
            rx="24" 
            ry="4.5" 
            fill="rgba(0, 0, 0, 0.25)" 
            className={`${isSleeping ? 'animate-pal-shadow-sleep' : 'animate-pal-shadow'} origin-center`}
          />
          
          {/* Floating Zzz for sleeping variant */}
          {isSleeping && (
            <g className="fill-cyan-400 font-bold select-none font-sans">
              <text x="65" y="30" className="animate-pal-zzz-1 text-[10px]">Z</text>
              <text x="70" y="24" className="animate-pal-zzz-2 text-[14px]">z</text>
              <text x="75" y="16" className="animate-pal-zzz-3 text-[18px]">z</text>
            </g>
          )}

          {/* Main Body + Features Group (Bounces while running) */}
          <g className={`${bodyAnimClass} origin-bottom`}>
            {/* Left Horn */}
            <path 
              d="M 33 26 C 24 18, 17 28, 25 35 C 28 32, 31 30, 35 29 Z" 
              fill="#ECC94B" 
              stroke="#0f172a" 
              strokeWidth="2" 
              strokeLinejoin="round"
            />
            {/* Right Horn */}
            <path 
              d="M 67 26 C 76 18, 83 28, 75 35 C 72 32, 69 30, 65 29 Z" 
              fill="#ECC94B" 
              stroke="#0f172a" 
              strokeWidth="2" 
              strokeLinejoin="round"
            />
            
            {/* Left Ear */}
            <path 
              d="M 26 38 C 17 40, 15 48, 24 47 Z" 
              fill="#475569" 
              stroke="#0f172a" 
              strokeWidth="1.75" 
              strokeLinejoin="round"
            />
            {/* Right Ear */}
            <path 
              d="M 74 38 C 83 40, 85 48, 76 47 Z" 
              fill="#475569" 
              stroke="#0f172a" 
              strokeWidth="1.75" 
              strokeLinejoin="round"
            />

            {/* Fluffy Wool Body (Cloud-like Path) */}
            <path 
              d="M 50 25 
                 A 11 11 0 0 1 65 28 
                 A 11 11 0 0 1 74 38 
                 A 11 11 0 0 1 75 52 
                 A 11 11 0 0 1 65 67 
                 A 11 11 0 0 1 50 70 
                 A 11 11 0 0 1 35 67 
                 A 11 11 0 0 1 25 52 
                 A 11 11 0 0 1 26 38 
                 A 11 11 0 0 1 35 28 Z" 
              fill="#FFFFFF" 
              stroke="#0f172a" 
              strokeWidth="2.5" 
              strokeLinejoin="round"
            />

            {/* Dark Face Panel */}
            <rect 
              x="36" 
              y="38" 
              width="28" 
              height="24" 
              rx="12" 
              fill="#334155" 
              stroke="#0f172a" 
              strokeWidth="2" 
            />
            
            {/* Eyes */}
            {isSleeping ? (
              <>
                {/* Sleeping Closed Curved Eyes */}
                <path 
                  d="M 40 48 Q 43 51 46 48" 
                  stroke="#FFFFFF" 
                  strokeWidth="2" 
                  fill="none" 
                  strokeLinecap="round" 
                />
                <path 
                  d="M 54 48 Q 57 51 60 48" 
                  stroke="#FFFFFF" 
                  strokeWidth="2" 
                  fill="none" 
                  strokeLinecap="round" 
                />
              </>
            ) : isStopping ? (
              <>
                {/* Dizzy Cross Eyes (X) */}
                <path 
                  d="M 40 45 L 46 51 M 46 45 L 40 51" 
                  stroke="#FFFFFF" 
                  strokeWidth="2" 
                  strokeLinecap="round" 
                />
                <path 
                  d="M 54 45 L 60 51 M 60 45 L 54 51" 
                  stroke="#FFFFFF" 
                  strokeWidth="2" 
                  strokeLinecap="round" 
                />
              </>
            ) : (
              <>
                {/* Cute Oval Eyes */}
                <ellipse cx="43" cy="48" rx="2.5" ry="4" fill="#FFFFFF" />
                <ellipse cx="43.5" cy="48.5" rx="1" ry="1.75" fill="#000000" />
                
                <ellipse cx="57" cy="48" rx="2.5" ry="4" fill="#FFFFFF" />
                <ellipse cx="56.5" cy="48.5" rx="1" ry="1.75" fill="#000000" />
              </>
            )}
            
            {/* Blushing Cheeks */}
            <ellipse cx="40" cy="54" rx="2.5" ry="1.5" fill="#F43F5E" opacity="0.6" />
            <ellipse cx="60" cy="54" rx="2.5" ry="1.5" fill="#F43F5E" opacity="0.6" />
            
            {/* Mouth */}
            {isSleeping ? (
              <path 
                d="M 48 54 Q 50 55 52 54" 
                stroke="#FFFFFF" 
                strokeWidth="1.25" 
                fill="none" 
                strokeLinecap="round" 
              />
            ) : isStopping ? (
              <path 
                d="M 48 54 Q 50 51 52 54" 
                stroke="#FFFFFF" 
                strokeWidth="1.5" 
                fill="none" 
                strokeLinecap="round" 
              />
            ) : (
              <path 
                d="M 48 53 Q 50 56 52 53" 
                stroke="#FFFFFF" 
                strokeWidth="1.5" 
                fill="none" 
                strokeLinecap="round" 
              />
            )}
            
            {/* Cute Little Fluff on Forehead */}
            <path 
              d="M 44 32 A 5 5 0 0 1 56 32" 
              fill="none" 
              stroke="#0f172a" 
              strokeWidth="2" 
              strokeLinecap="round" 
            />

            {/* Stubby Left Arm */}
            <path 
              d="M 31 52 C 26 53, 24 57, 27 60 C 29 61, 32 58, 32 55" 
              fill="#334155" 
              stroke="#0f172a" 
              strokeWidth="1.75"
              className={isSleeping ? "origin-top-right" : "animate-pal-left-arm origin-top-right"}
            />
            {/* Stubby Right Arm */}
            <path 
              d="M 69 52 C 74 53, 76 57, 73 60 C 71 61, 68 58, 68 55" 
              fill="#334155" 
              stroke="#0f172a" 
              strokeWidth="1.75"
              className={isSleeping ? "origin-top-left" : "animate-pal-right-arm origin-top-left"}
            />
          </g>
          
          {/* Left Foot */}
          <ellipse 
            cx="38" 
            cy="77" 
            rx="5.5" 
            ry="4" 
            fill="#1E293B" 
            stroke="#0f172a" 
            strokeWidth="2" 
            className={leftFootClass}
          />
          {/* Right Foot */}
          <ellipse 
            cx="62" 
            cy="77" 
            rx="5.5" 
            ry="4" 
            fill="#1E293B" 
            stroke="#0f172a" 
            strokeWidth="2" 
            className={rightFootClass}
          />
        </svg>
      </div>
      {label && (
        <span className={`mt-4 text-[10px] font-black uppercase tracking-[0.25em] ${
          variant === 'sleeping' ? 'text-error-400/80 animate-pulse' :
          variant === 'stopping' ? 'text-red-400/85 animate-pulse' :
          variant === 'restarting' ? 'text-amber-400/85 animate-pulse' :
          'text-gradient-cyan animate-pulse'
        }`}>
          {label}
        </span>
      )}
    </div>
  );
};
