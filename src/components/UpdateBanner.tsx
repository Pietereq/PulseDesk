import React from 'react';
import { ArrowUpCircle, Download, ExternalLink, Loader2, X } from 'lucide-react';
import type { UpdateInfo, UpdateProgress } from '../types';

interface Props {
  updateInfo: UpdateInfo;
  progress: UpdateProgress | null;
  installing: boolean;
  error: string | null;
  onInstall: () => void;
  onOpenGitHub: () => void;
  onDismiss: () => void;
}

export const UpdateBanner: React.FC<Props> = ({
  updateInfo,
  progress,
  installing,
  error,
  onInstall,
  onOpenGitHub,
  onDismiss,
}) => {
  const sizeMb = updateInfo.installerSize
    ? `${(updateInfo.installerSize / (1024 * 1024)).toFixed(1)} MB`
    : null;

  const firstLine = updateInfo.releaseNotes
    .split('\n')
    .map((l) => l.replace(/^#+\s*/, '').replace(/^[-*]\s*/, '').trim())
    .find((l) => l.length > 0);

  return (
    <div
      className="glass-card p-3.5 px-4 flex flex-col gap-2.5 border"
      style={{
        borderColor: 'color-mix(in srgb, var(--c1) 55%, rgba(255,255,255,0.16))',
        background:
          'linear-gradient(135deg, color-mix(in srgb, var(--c1) 14%, rgba(16,20,30,0.92)), color-mix(in srgb, var(--c2) 10%, rgba(16,20,30,0.92)))',
      }}
    >
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-3 min-w-0 flex-1">
          <div className="w-9 h-9 rounded-xl accent-bg flex items-center justify-center shrink-0 border border-white/25">
            <ArrowUpCircle className="w-5 h-5 text-white" />
          </div>
          <div className="min-w-0">
            <div className="flex items-center gap-2 flex-wrap">
              <span className="text-[13.5px] font-bold text-white">
                Dostępna aktualizacja PulseDesk v{updateInfo.latestVersion}
              </span>
              <span className="text-[10.5px] font-mono px-2 py-0.5 rounded-full bg-white/10 text-[#cbd5e1]">
                obecna: v{updateInfo.currentVersion}
              </span>
              {sizeMb && (
                <span className="text-[10.5px] text-[#8b95b0] font-mono">{sizeMb}</span>
              )}
            </div>
            <div className="text-[11.5px] text-[#a5b0cb] truncate mt-0.5">
              {error ? (
                <span className="text-rose-300">{error}</span>
              ) : installing ? (
                progress?.stage === 'launching' ? (
                  'Uruchamiam instalator aktualizacji...'
                ) : (
                  `Pobieranie instalatora z GitHub Releases... ${progress?.percent ?? 0}%`
                )
              ) : (
                firstLine || 'Nowa wersja jest gotowa do pobrania z GitHub Releases.'
              )}
            </div>
          </div>
        </div>

        <div className="flex items-center gap-2 shrink-0">
          {updateInfo.installerUrl && (
            <button
              onClick={onInstall}
              disabled={installing}
              className="px-3.5 py-2 rounded-xl accent-bg text-white text-xs font-bold inline-flex items-center gap-1.5 cursor-pointer disabled:opacity-60 shadow-sm hover:brightness-110 transition"
            >
              {installing ? (
                <Loader2 className="w-3.5 h-3.5 animate-spin" />
              ) : (
                <Download className="w-3.5 h-3.5" />
              )}
              {installing ? `${progress?.percent ?? 0}%` : 'Pobierz i zainstaluj'}
            </button>
          )}

          <button
            onClick={onOpenGitHub}
            className="px-3 py-2 rounded-xl bg-white/[0.07] hover:bg-white/[0.14] border border-white/10 text-xs font-semibold text-white inline-flex items-center gap-1.5 cursor-pointer"
          >
            <ExternalLink className="w-3.5 h-3.5" />
            GitHub
          </button>

          {!installing && (
            <button
              onClick={onDismiss}
              title="Ukryj na tę sesję"
              className="p-1.5 rounded-lg bg-white/[0.05] hover:bg-white/[0.12] text-[#9aa4bf] hover:text-white cursor-pointer"
            >
              <X className="w-4 h-4" />
            </button>
          )}
        </div>
      </div>

      {installing && (
        <div className="h-1.5 w-full rounded-full bg-white/10 overflow-hidden">
          <div
            className="h-full rounded-full accent-bg transition-all duration-200"
            style={{ width: `${Math.max(4, progress?.percent ?? 5)}%` }}
          />
        </div>
      )}
    </div>
  );
};
