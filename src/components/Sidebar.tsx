import React, { useEffect, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import {
  BarChart3,
  CalendarRange,
  Check,
  ChevronUp,
  Clock,
  Gamepad2,
  KanbanSquare,
  LayoutDashboard,
  Link2,
  Palette,
  Pause,
  Play,
  Search,
  Settings,
} from 'lucide-react';
import type { LiveStatus, NavTab, ThemeId } from '../types';
import { formatDuration } from '../lib/format';
import { THEMES } from '../lib/themes';

interface Props {
  activeTab: NavTab;
  onSelectTab: (tab: NavTab) => void;
  liveStatus: LiveStatus | null;
  currentTheme: ThemeId;
  onSelectTheme: (theme: ThemeId) => void;
  onTogglePause: () => void;
  onOpenCommandPalette: () => void;
  onOpenWrapped: () => void;
  unreadNotifications: number;
}

const NAV_ITEMS: {
  id: NavTab;
  label: string;
  icon: React.ComponentType<{ className?: string; style?: React.CSSProperties; strokeWidth?: number }>;
}[] = [
  { id: 'overview', label: 'Przegląd', icon: LayoutDashboard },
  { id: 'timeline', label: 'Oś czasu', icon: Clock },
  { id: 'analytics', label: 'Statystyki', icon: BarChart3 },
  { id: 'apps', label: 'Gry i aplikacje', icon: Gamepad2 },
  { id: 'kanban', label: 'Tablica zadań', icon: KanbanSquare },
  { id: 'settings', label: 'Ustawienia', icon: Settings },
];

export const Sidebar: React.FC<Props> = React.memo(({
  activeTab,
  onSelectTab,
  liveStatus: initialLiveStatus,
  currentTheme,
  onSelectTheme,
  onTogglePause,
  onOpenCommandPalette,
  onOpenWrapped,
  unreadNotifications,
}) => {
  const [themeMenuOpen, setThemeMenuOpen] = useState(false);
  const [liveStatus, setLiveStatus] = useState<LiveStatus | null>(initialLiveStatus);

  useEffect(() => {
    if (initialLiveStatus) setLiveStatus(initialLiveStatus);
  }, [initialLiveStatus]);

  // Isolate 2-second live tracker updates inside Sidebar so App & Recharts never re-render
  useEffect(() => {
    let disposed = false;
    let unlisten: (() => void) | null = null;
    listen<LiveStatus>('tracker:live-status', (ev) => {
      if (!disposed) setLiveStatus(ev.payload);
    }).then((u) => {
      if (disposed) u();
      else unlisten = u;
    });
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, []);

  const isPaused = liveStatus?.trackingPaused ?? false;
  const isAfk = liveStatus?.isAfk ?? false;
  const activeThemeMeta = THEMES.find((t) => t.id === currentTheme) ?? THEMES[0];

  const statusLabel = isPaused ? 'Wstrzymano' : isAfk ? 'Bezczynność' : 'Teraz';
  const statusColor = isPaused ? 'var(--warn)' : isAfk ? 'var(--text-muted)' : 'var(--pos)';
  const iconCls = 'w-4 h-4 shrink-0';

  return (
    <aside className="pd-sidebar w-[240px] shrink-0 h-full flex flex-col justify-between px-3 py-4 z-20 relative">
      <div>
        {/* Brand */}
        <div className="flex items-baseline justify-between px-2.5 pt-1 pb-4">
          <div className="flex items-center gap-2">
            <span className="w-2 h-2 rounded-full shrink-0" style={{ background: 'var(--c1)' }} />
            <span className="text-[15px] font-medium text-[var(--text)]">PulseDesk</span>
          </div>
          <span className="text-[11px] font-mono text-[var(--text-muted)]">lokalnie</span>
        </div>

        {/* Command palette */}
        <button
          onClick={onOpenCommandPalette}
          className="w-full h-8 mb-4 px-2.5 rounded-lg bg-[var(--surface-subtle)] hover:bg-[var(--surface-hover)] border border-[var(--border-subtle)] flex items-center justify-between text-[13px] text-[var(--text-muted)] hover:text-[var(--text)] transition-colors cursor-pointer"
        >
          <span className="flex items-center gap-2">
            <Search className="w-3.5 h-3.5" strokeWidth={1.5} />
            Szukaj
          </span>
          <kbd className="text-[11px] font-mono px-1.5 rounded border border-[var(--border-subtle)]">
            Ctrl K
          </kbd>
        </button>

        {/* Navigation */}
        <nav className="flex flex-col gap-0.5">
          {NAV_ITEMS.map((item) => {
            const Icon = item.icon;
            const active = activeTab === item.id;
            return (
              <button
                key={item.id}
                onClick={() => onSelectTab(item.id)}
                className={`w-full h-8 flex items-center gap-2.5 px-2.5 rounded-lg text-[13px] transition-colors cursor-pointer text-left ${
                  active
                    ? 'bg-[var(--surface-active)] text-[var(--text)] font-medium shadow-[inset_0_0_0_1px_var(--border-subtle)]'
                    : 'text-[var(--text-secondary)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)]'
                }`}
              >
                <Icon
                  className={iconCls}
                  strokeWidth={1.5}
                  style={{ color: active ? 'var(--text)' : 'var(--text-muted)' }}
                />
                <span className="truncate">{item.label}</span>
              </button>
            );
          })}
        </nav>

        <div className="px-2.5 pt-6 pb-2 text-[12px] text-[var(--text-muted)]">Podsumowania</div>
        <button
          onClick={onOpenWrapped}
          className="w-full h-8 flex items-center justify-between gap-2 px-2.5 rounded-lg text-[13px] transition-colors cursor-pointer text-left text-[var(--text-secondary)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)]"
        >
          <span className="flex items-center gap-2.5 min-w-0">
            <CalendarRange className={iconCls} strokeWidth={1.5} style={{ color: 'var(--text-muted)' }} />
            <span className="truncate">Wrapped</span>
          </span>
          {unreadNotifications > 0 && (
            <span className="flex items-center gap-1.5 shrink-0 text-[11px] font-mono text-[var(--text-secondary)]">
              <span className="w-1.5 h-1.5 rounded-full" style={{ background: 'var(--c1)' }} />
              {unreadNotifications}
            </span>
          )}
        </button>
      </div>

      {/* Live tracker and theme switcher */}
      <div className="flex flex-col gap-2 relative">
        <div className="pd-card p-3 flex flex-col">
          <div className="flex items-center justify-between">
            <span className="flex items-center gap-2 text-[12px] text-[var(--text-secondary)]">
              <span className="w-1.5 h-1.5 rounded-full" style={{ background: statusColor }} />
              {statusLabel}
            </span>
            <button
              onClick={onTogglePause}
              title={isPaused ? 'Wznów śledzenie' : 'Wstrzymaj śledzenie'}
              aria-label={isPaused ? 'Wznów śledzenie' : 'Wstrzymaj śledzenie'}
              className="w-6 h-6 rounded-md flex items-center justify-center text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)] transition-colors cursor-pointer"
            >
              {isPaused ? <Play className="w-3.5 h-3.5" strokeWidth={1.5} /> : <Pause className="w-3.5 h-3.5" strokeWidth={1.5} />}
            </button>
          </div>

          <div className="mt-2 min-w-0">
            <div className="text-[13px] font-medium truncate text-[var(--text)]">
              {liveStatus?.currentAppName ?? 'Oczekiwanie…'}
            </div>
            <div className="flex items-baseline justify-between gap-2 mt-0.5">
              <span className="text-[12px] text-[var(--text-muted)] truncate">
                {liveStatus?.currentCategoryName ?? '—'}
              </span>
              <span className="font-mono tabular-nums text-[20px] leading-none text-[var(--text)] shrink-0">
                {formatDuration(liveStatus?.currentSessionSeconds ?? 0)}
              </span>
            </div>
          </div>

          <div className="mt-3 pt-2 border-t border-[var(--border-subtle)] flex items-center justify-between text-[12px]">
            <span className="text-[var(--text-muted)]">Dzisiaj</span>
            <span className="font-mono tabular-nums text-[var(--text-secondary)]">
              {formatDuration(liveStatus?.todayTotalSeconds ?? 0)}
            </span>
          </div>
        </div>

        <button
          onClick={() => setThemeMenuOpen((o) => !o)}
          className="h-8 px-2.5 rounded-lg flex items-center justify-between text-[12px] text-[var(--text-secondary)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)] transition-colors cursor-pointer"
          title="Zmień motyw"
        >
          <span className="flex items-center gap-2.5 min-w-0">
            <Palette className={iconCls} strokeWidth={1.5} style={{ color: 'var(--text-muted)' }} />
            <span className="truncate">{activeThemeMeta.name}</span>
          </span>
          <ChevronUp
            className={`w-3.5 h-3.5 text-[var(--text-muted)] transition-transform ${themeMenuOpen ? '' : 'rotate-180'}`}
            strokeWidth={1.5}
          />
        </button>

        {themeMenuOpen && (
          <div
            className="absolute bottom-10 left-0 right-0 pd-card p-1 z-50 shadow-xl flex flex-col gap-0.5"
            style={{ background: 'var(--modal-bg)' }}
          >
            <div className="px-2 pt-1 pb-1.5 text-[12px] text-[var(--text-muted)]">Motyw</div>
            {THEMES.map((t) => {
              const selected = t.id === currentTheme;
              return (
                <button
                  key={t.id}
                  onClick={() => {
                    onSelectTheme(t.id);
                    setThemeMenuOpen(false);
                  }}
                  className={`w-full h-8 px-2 rounded-md text-left text-[12px] flex items-center justify-between cursor-pointer transition-colors ${
                    selected
                      ? 'bg-[var(--surface-active)] text-[var(--text)]'
                      : 'text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--text)]'
                  }`}
                >
                  <span className="flex items-center gap-2">
                    <span
                      className="w-3.5 h-3.5 rounded-[4px] border flex items-center justify-center"
                      style={{ background: t.preview.bg, borderColor: t.preview.border }}
                    >
                      <span className="w-1.5 h-1.5 rounded-full" style={{ background: t.preview.accent }} />
                    </span>
                    {t.name}
                  </span>
                  {selected && <Check className="w-3.5 h-3.5 text-[var(--text-secondary)]" strokeWidth={1.5} />}
                </button>
              );
            })}
            {liveStatus?.windhawkConnected && (
              <div className="mt-1 pt-1.5 px-2 pb-1 border-t border-[var(--border-subtle)] text-[11px] text-[var(--text-muted)] flex items-center gap-1.5">
                <Link2 className="w-3 h-3 shrink-0" strokeWidth={1.5} />
                <span className="truncate">Windhawk połączony</span>
              </div>
            )}
          </div>
        )}
      </div>
    </aside>
  );
});
