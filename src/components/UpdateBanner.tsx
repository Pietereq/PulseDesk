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
      className="pd-card p-3 px-4 flex flex-col gap-2"
      style={{ borderColor: 'var(--accent-border)', background: 'var(--accent-soft)' }}
    >
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-3 min-w-0 flex-1">
          <div className="w-8 h-8 rounded-lg accent-bg flex items-center justify-center shrink-0">
            <ArrowUpCircle className="w-4 h-4 text-white" />
          </div>
          <div className="min-w-0">
            <div className="flex items-center gap-2 flex-wrap">
              <span className="text-[13px] font-semibold text-[var(--text)]">
                Dostępna aktualizacja PulseDesk v{updateInfo.latestVersion}
              </span>
              <span className="text-[10.5px] font-mono px-1.5 py-0.5 rounded bg-[var(--surface)] border border-[var(--border)] text-[var(--text-secondary)]">
                v{updateInfo.currentVersion}
              </span>
              {sizeMb && (
                <span className="text-[10.5px] text-[var(--text-muted)] font-mono">{sizeMb}</span>
              )}
            </div>
            <div className="text-[11.5px] text-[var(--text-secondary)] truncate mt-0.5">
              {error ? (
                <span className="text-rose-500">{error}</span>
              ) : installing ? (
                progress?.stage === 'launching' ? (
                  'Uruchamiam instalator aktualizacji...'
                ) : (
                  `Pobieranie instalatora... ${progress?.percent ?? 0}%`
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
              className="px-3 py-1.5 rounded-lg accent-bg text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer disabled:opacity-60"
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
            className="pd-btn px-2.5 py-1.5 rounded-lg text-xs font-medium inline-flex items-center gap-1.5 cursor-pointer"
          >
            <ExternalLink className="w-3.5 h-3.5" />
            GitHub
          </button>

          {!installing && (
            <button
              onClick={onDismiss}
              title="Ukryj na tę sesję"
              className="pd-btn p-1.5 rounded-lg cursor-pointer"
            >
              <X className="w-3.5 h-3.5" />
            </button>
          )}
        </div>
      </div>

      {installing && (
        <div className="h-1.5 w-full rounded-full bg-[var(--bar-track)] overflow-hidden">
          <div
            className="h-full rounded-full accent-bg transition-all duration-200"
            style={{ width: `${Math.max(4, progress?.percent ?? 5)}%` }}
          />
        </div>
      )}
    </div>
  );
};
