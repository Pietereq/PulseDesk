import React, { useEffect, useRef, useState } from 'react';
import {
  ArrowUpCircle,
  Bell,
  CheckCheck,
  Download,
  Sparkles,
} from 'lucide-react';
import type { AppNotification, UpdateInfo, WrappedPeriodKind } from '../types';

interface Props {
  notifications: AppNotification[];
  updateInfo: UpdateInfo | null;
  installingUpdate: boolean;
  onOpenWrapped: (kind: WrappedPeriodKind, offset: number, notificationId?: string) => void;
  onInstallUpdate: (info: UpdateInfo) => void;
  onMarkAllRead: () => Promise<void>;
}

export const NotificationCenter: React.FC<Props> = ({
  notifications,
  updateInfo,
  installingUpdate,
  onOpenWrapped,
  onInstallUpdate,
  onMarkAllRead,
}) => {
  const [open, setOpen] = useState(false);
  const containerRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    if (!open) return;
    const onDocClick = (e: MouseEvent) => {
      if (containerRef.current && !containerRef.current.contains(e.target as Node)) {
        setOpen(false);
      }
    };
    const onEsc = (e: KeyboardEvent) => {
      if (e.key === 'Escape') setOpen(false);
    };
    document.addEventListener('mousedown', onDocClick);
    window.addEventListener('keydown', onEsc);
    return () => {
      document.removeEventListener('mousedown', onDocClick);
      window.removeEventListener('keydown', onEsc);
    };
  }, [open]);

  const hasUpdate = Boolean(updateInfo?.updateAvailable);
  const unreadWrappedCount = notifications.filter((n) => !n.read).length;
  const totalUnread = unreadWrappedCount + (hasUpdate ? 1 : 0);

  return (
    <div ref={containerRef} className="relative">
      <button
        onClick={() => setOpen((o) => !o)}
        title={
          totalUnread > 0
            ? `Powiadomienia (${totalUnread} nowych)`
            : 'Centrum powiadomień i raportów Wrapped'
        }
        className={`pd-btn relative p-2 rounded-lg transition cursor-pointer inline-flex items-center justify-center ${
          open ? 'border-[var(--c1)] bg-[var(--surface-active)]' : ''
        }`}
      >
        <Bell className="w-4 h-4 text-[var(--text-secondary)]" />
        {totalUnread > 0 && (
          <span
            className="absolute -top-1 -right-1 min-w-[17px] h-[17px] px-1 rounded-full text-[10px] font-bold text-white flex items-center justify-center tabular-nums shadow"
            style={{ background: 'var(--c1)' }}
          >
            {totalUnread > 9 ? '9+' : totalUnread}
          </span>
        )}
      </button>

      {open && (
        <div
          className="absolute right-0 mt-2 w-[360px] max-w-[92vw] pd-card shadow-2xl border border-[var(--border-strong)] z-50 overflow-hidden flex flex-col"
          style={{ background: 'var(--modal-bg)' }}
        >
          <div className="px-4 py-3 border-b border-[var(--border-subtle)] flex items-center justify-between gap-2">
            <div className="flex items-center gap-2">
              <Bell className="w-4 h-4" style={{ color: 'var(--c1)' }} />
              <span className="text-[13px] font-semibold text-[var(--text)]">
                Powiadomienia i Raporty
              </span>
            </div>
            {unreadWrappedCount > 0 && (
              <button
                onClick={onMarkAllRead}
                className="text-[11px] text-[var(--text-muted)] hover:text-[var(--text)] inline-flex items-center gap-1 cursor-pointer"
                title="Oznacz wszystkie jako przeczytane"
              >
                <CheckCheck className="w-3.5 h-3.5" />
                Oznacz przeczytane
              </button>
            )}
          </div>

          <div className="max-h-[360px] overflow-y-auto divide-y divide-[var(--border-subtle)]">
            {/* GitHub Update item if available */}
            {hasUpdate && updateInfo && (
              <div className="p-3.5 bg-[var(--accent-soft)] flex items-start gap-3">
                <div
                  className="w-8 h-8 rounded-lg flex items-center justify-center shrink-0 text-white"
                  style={{ background: 'var(--c1)' }}
                >
                  <ArrowUpCircle className="w-4 h-4" />
                </div>
                <div className="min-w-0 flex-1">
                  <div className="text-[12.5px] font-semibold text-[var(--text)]">
                    Dostępna aktualizacja PulseDesk v{updateInfo.latestVersion}
                  </div>
                  <div className="text-[11px] text-[var(--text-muted)] mt-0.5 line-clamp-2">
                    Masz obecnie v{updateInfo.currentVersion}. Kliknij, aby pobrać i zainstalować nowszą wersję.
                  </div>
                  <button
                    onClick={() => {
                      setOpen(false);
                      onInstallUpdate(updateInfo);
                    }}
                    disabled={installingUpdate}
                    className="mt-2 px-2.5 py-1 rounded-md accent-bg text-white text-[11px] font-semibold inline-flex items-center gap-1 cursor-pointer disabled:opacity-50"
                  >
                    <Download className="w-3 h-3" />
                    {installingUpdate ? 'Pobieranie...' : `Zainstaluj v${updateInfo.latestVersion}`}
                  </button>
                </div>
              </div>
            )}

            {/* Wrapped report notifications */}
            {notifications.map((n) => (
              <button
                key={n.id}
                onClick={() => {
                  setOpen(false);
                  onOpenWrapped(
                    (n.periodKind as WrappedPeriodKind) ?? 'weekly',
                    n.periodOffset ?? 0,
                    n.id
                  );
                }}
                className="w-full p-3.5 text-left hover:bg-[var(--surface-hover)] transition flex items-start gap-3 cursor-pointer"
              >
                <div
                  className="w-8 h-8 rounded-lg flex items-center justify-center shrink-0 border"
                  style={{
                    background: n.read ? 'var(--surface-subtle)' : 'var(--accent-soft)',
                    borderColor: n.read ? 'var(--border)' : 'var(--c1)',
                    color: n.read ? 'var(--text-muted)' : 'var(--c1)',
                  }}
                >
                  <Sparkles className="w-4 h-4" />
                </div>
                <div className="min-w-0 flex-1">
                  <div className="flex items-center justify-between gap-2">
                    <span className="text-[12.5px] font-semibold text-[var(--text)] truncate">
                      {n.title}
                    </span>
                    {!n.read && (
                      <span
                        className="w-2 h-2 rounded-full shrink-0"
                        style={{ background: 'var(--c1)' }}
                      />
                    )}
                  </div>
                  <div className="text-[11px] text-[var(--text-muted)] mt-0.5 leading-snug">
                    {n.message}
                  </div>
                </div>
              </button>
            ))}

            {!hasUpdate && notifications.length === 0 && (
              <div className="px-4 py-7 text-center text-xs text-[var(--text-muted)]">
                Brak nowych powiadomień. Pod koniec tygodnia, miesiąca i roku pojawi się tutaj Twój raport PulseDesk Wrapped.
              </div>
            )}
          </div>

          {/* Quick Wrapped Launcher Footer */}
          <div className="px-3.5 py-2.5 border-t border-[var(--border-subtle)] bg-[var(--surface-subtle)] flex items-center justify-between gap-1.5">
            <span className="text-[11px] text-[var(--text-muted)] font-medium">
              Otwórz Wrapped:
            </span>
            <div className="flex items-center gap-1">
              {(
                [
                  ['weekly', 'Tydzień'],
                  ['monthly', 'Miesiąc'],
                  ['yearly', 'Rok'],
                ] as [WrappedPeriodKind, string][]
              ).map(([kind, label]) => (
                <button
                  key={kind}
                  onClick={() => {
                    setOpen(false);
                    onOpenWrapped(kind, 0);
                  }}
                  className="pd-btn px-2 py-1 rounded-md text-[11px] font-medium cursor-pointer"
                >
                  {label}
                </button>
              ))}
            </div>
          </div>
        </div>
      )}
    </div>
  );
};
