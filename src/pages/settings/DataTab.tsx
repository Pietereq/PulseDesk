import React, { useEffect, useState } from 'react';
import { ArrowUpCircle, CheckCircle2, Database, Download, ExternalLink, Loader2, RefreshCw, RotateCcw } from 'lucide-react';
import { api } from '../../lib/api';
import type { BackupFileInfo } from '../../types';
import type { TabProps } from './shared';

function fmtBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export const DataTab: React.FC<TabProps> = ({
  form,
  setForm,
  autoSave,
  showToast,
  startDate,
  endDate,
  updateInfo,
  installingUpdate,
  updateProgress,
  onUpdateFound,
  onInstallUpdate,
  onDataRestored,
}) => {
  const [backups, setBackups] = useState<BackupFileInfo[]>([]);
  const [confirmRestorePath, setConfirmRestorePath] = useState<string | null>(null);
  const [restoring, setRestoring] = useState(false);
  const [dbPath, setDbPath] = useState('');
  const [appVersion, setAppVersion] = useState('');
  const [checkingUpdates, setCheckingUpdates] = useState(false);
  const [updateCheckMsg, setUpdateCheckMsg] = useState<string | null>(null);

  const load = async () => {
    const [path, version, files] = await Promise.all([
      api.getDatabasePath(),
      api.getAppVersion(),
      api.listBackups(),
    ]);
    setDbPath(path);
    setAppVersion(version);
    setBackups(files);
  };

  useEffect(() => {
    load();
  }, []);

  const handleCheckUpdates = async () => {
    setCheckingUpdates(true);
    setUpdateCheckMsg(null);
    try {
      const info = await api.checkForUpdates();
      onUpdateFound(info);
      if (info.updateAvailable) {
        setUpdateCheckMsg(`Znaleziono nową wersję: v${info.latestVersion}!`);
      } else {
        setUpdateCheckMsg(`Masz najnowszą wersję (v${info.currentVersion}).`);
      }
    } catch (e) {
      setUpdateCheckMsg(`Błąd sprawdzania: ${String(e)}`);
    } finally {
      setCheckingUpdates(false);
    }
  };

  const handleRestore = async (path: string) => {
    setRestoring(true);
    try {
      const safety = await api.restoreBackup(path);
      setConfirmRestorePath(null);
      await load();
      await onDataRestored();
      showToast(`Przywrócono bazę danych! Kopia bezpieczeństwa zapisana w: ${safety}`);
    } catch (e) {
      showToast(`Błąd przywracania: ${String(e)}`);
    } finally {
      setRestoring(false);
    }
  };
  return (
    <div className="flex flex-col gap-4">
      <section className="pd-card p-5 flex flex-col gap-4">
        <div className="flex items-center justify-between flex-wrap gap-3">
          <div className="flex items-center gap-2.5">
            <ArrowUpCircle className="w-5 h-5" style={{ color: 'var(--c1)' }} />
            <div>
              <h3 className="text-[15px] font-semibold text-[var(--text)]">
                Aktualizacje z GitHub Releases
              </h3>
              <p className="text-xs text-[var(--text-muted)]">
                Zainstalowana wersja:{' '}
                <strong className="text-[var(--text)] font-mono">v{appVersion}</strong> •
                Repozytorium:{' '}
                <button
                  onClick={() => api.openExternalUrl('https://github.com/Pietereq/PulseDesk')}
                  className="hover:underline cursor-pointer inline-flex items-center gap-1"
                  style={{ color: 'var(--c1)' }}
                >
                  Pietereq/PulseDesk
                  <ExternalLink className="w-3 h-3" />
                </button>
              </p>
            </div>
          </div>

          <div className="flex items-center gap-2">
            <button
              onClick={handleCheckUpdates}
              disabled={checkingUpdates}
              className="pd-btn px-3.5 py-2 rounded-lg text-xs font-medium inline-flex items-center gap-2 cursor-pointer disabled:opacity-60"
            >
              {checkingUpdates ? (
                <Loader2 className="w-3.5 h-3.5 animate-spin" />
              ) : (
                <RefreshCw className="w-3.5 h-3.5" />
              )}
              Sprawdź aktualizacje
            </button>

            {updateInfo?.updateAvailable && (
              <button
                onClick={() => onInstallUpdate(updateInfo)}
                disabled={installingUpdate}
                className="px-3.5 py-2 rounded-lg accent-bg text-white text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer disabled:opacity-60"
              >
                <Download className="w-3.5 h-3.5" />
                {installingUpdate
                  ? `Pobieranie ${updateProgress?.percent ?? 0}%`
                  : `Zainstaluj v${updateInfo.latestVersion}`}
              </button>
            )}
          </div>
        </div>

        <label className="inline-flex items-center gap-2.5 text-xs text-[var(--text-secondary)] cursor-pointer">
          <input
            type="checkbox"
            checked={form.autoCheckUpdates}
            onChange={(e) => autoSave({ autoCheckUpdates: e.target.checked })}
            className="accent-[var(--c1)] w-4 h-4"
          />
          Automatycznie powiadamiaj o nowej wersji na GitHubie po uruchomieniu aplikacji
        </label>

        {updateCheckMsg && (
          <div className="text-xs px-3 py-2 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border)] text-[var(--text-secondary)] flex items-center gap-2">
            <CheckCircle2 className="w-4 h-4 text-emerald-500 shrink-0" />
            <span>{updateCheckMsg}</span>
          </div>
        )}
      </section>

      <section className="pd-card p-5 flex flex-col gap-4">
        <div className="flex items-center justify-between flex-wrap gap-2">
          <div className="flex items-center gap-2.5">
            <Database className="w-5 h-5 text-cyan-500" />
            <div>
              <h3 className="text-[15px] font-semibold text-[var(--text)]">
                Lokalna baza SQLite, automatyczny backup i przywracanie
              </h3>
              <p className="text-xs text-[var(--text-muted)] font-mono break-all mt-0.5">
                {dbPath}
              </p>
            </div>
          </div>
        </div>

        <div className="flex flex-wrap items-center gap-4 text-xs">
          <label className="inline-flex items-center gap-2 text-[var(--text)] font-medium cursor-pointer">
            <input
              type="checkbox"
              checked={form.autoBackupEnabled}
              onChange={(e) =>
                autoSave(
                  { autoBackupEnabled: e.target.checked },
                  e.target.checked ? 'Włączono dzienny auto-backup.' : 'Wyłączono auto-backup.'
                )
              }
              className="accent-[var(--c1)] w-4 h-4"
            />
            Automatyczna codzienna kopia bazy
          </label>

          <div className="flex items-center gap-1.5">
            <span className="text-[var(--text-muted)]">Zachowuj ostatnich kopii:</span>
            <input
              type="number"
              min={1}
              max={90}
              value={form.autoBackupKeep}
              onChange={(e) =>
                setForm({ ...form, autoBackupKeep: Math.max(1, Number(e.target.value) || 7) })
              }
              onBlur={() => autoSave({ autoBackupKeep: form.autoBackupKeep })}
              className="pd-input w-16 px-2 py-1 rounded text-center tabular-nums"
            />
          </div>
        </div>

        <div className="flex flex-wrap gap-2.5">
          <button
            onClick={async () => {
              const out = await api.exportCsv(startDate, endDate);
              showToast(`Wyeksportowano CSV: ${out}`);
            }}
            className="pd-btn px-3.5 py-2 rounded-lg text-xs font-medium inline-flex items-center gap-2 cursor-pointer"
          >
            <Download className="w-3.5 h-3.5" />
            Eksportuj wybrany zakres do CSV
          </button>

          <button
            onClick={async () => {
              const out = await api.backupSqlite();
              await load();
              showToast(`Kopia bazy zapisana: ${out}`);
            }}
            className="px-3.5 py-2 rounded-lg accent-pill text-xs font-semibold inline-flex items-center gap-2 cursor-pointer"
          >
            <Database className="w-3.5 h-3.5" />
            Utwórz kopię zapasową teraz (.db)
          </button>
        </div>

        {/* Backup list with 1-click safe restore */}
        <div className="pt-2 border-t border-[var(--border-subtle)] flex flex-col gap-2">
          <div className="flex items-center justify-between text-xs">
            <span className="font-semibold text-[var(--text)]">
              Zapisane kopie zapasowe ({backups.length})
            </span>
            <span className="text-[11px] text-[var(--text-muted)]">
              Przed przywróceniem PulseDesk automatycznie zapisuje kopię bezpieczeństwa obecnej bazy
            </span>
          </div>

          {backups.length === 0 ? (
            <div className="text-xs text-[var(--text-muted)] py-2">
              Brak zapisanych kopii w folderze AutoBackups. Kliknij „Utwórz kopię zapasową teraz”.
            </div>
          ) : (
            <div className="max-h-52 overflow-y-auto divide-y divide-[var(--border-subtle)] pr-1">
              {backups.map((b) => {
                const confirming = confirmRestorePath === b.path;
                return (
                  <div
                    key={b.path}
                    className="py-2 flex flex-wrap items-center justify-between gap-2 text-xs tabular-nums"
                  >
                    <div className="min-w-0">
                      <div className="font-mono text-[var(--text)] truncate">{b.filename}</div>
                      <div className="text-[11px] text-[var(--text-muted)]">
                        {new Date(b.modifiedTs * 1000).toLocaleString('pl-PL')} •{' '}
                        {fmtBytes(b.sizeBytes)}
                      </div>
                    </div>
                    <div className="flex items-center gap-1.5 shrink-0">
                      {confirming ? (
                        <>
                          <button
                            onClick={() => handleRestore(b.path)}
                            disabled={restoring}
                            className="px-2.5 py-1 rounded-md bg-rose-600 hover:bg-rose-500 text-white text-[11px] font-semibold cursor-pointer disabled:opacity-50"
                          >
                            {restoring ? 'Przywracanie...' : 'Potwierdź przywrócenie'}
                          </button>
                          <button
                            onClick={() => setConfirmRestorePath(null)}
                            className="pd-btn px-2 py-1 rounded-md text-[11px] cursor-pointer"
                          >
                            Anuluj
                          </button>
                        </>
                      ) : (
                        <button
                          onClick={() => setConfirmRestorePath(b.path)}
                          className="pd-btn px-2.5 py-1 rounded-md text-[11px] font-medium inline-flex items-center gap-1 cursor-pointer"
                        >
                          <RotateCcw className="w-3 h-3" />
                          Przywróć
                        </button>
                      )}
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </div>
      </section>
    </div>
  );
};
