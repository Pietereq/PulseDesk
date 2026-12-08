import React, { useEffect, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import {
  Activity,
  BarChart3,
  Check,
  Clock,
  Gamepad2,
  KanbanSquare,
  LayoutDashboard,
  Palette,
  Pause,
  Play,
  Search,
  Settings,
  Sparkles,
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
  icon: React.ComponentType<{ className?: string; style?: React.CSSProperties }>;
}[] = [
  { id: 'overview', label: 'Przegląd', icon: LayoutDashboard },
  { id: 'timeline', label: 'Oś czasu', icon: Clock },
  { id: 'analytics', label: 'Statystyki i pory dnia', icon: BarChart3 },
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

  return (
    <aside className="pd-sidebar w-[244px] shrink-0 h-full flex flex-col justify-between p-3.5 z-20 relative">
      <div>
        {/* Brand */}
        <div className="flex items-center gap-2.5 px-2 py-2 mb-2.5">
          <div className="w-8 h-8 rounded-lg accent-bg flex items-center justify-center shrink-0">
            <Activity className="w-4 h-4 text-white" />
          </div>
          <div className="min-w-0">
            <div className="font-semibold text-[15px] tracking-tight leading-tight text-[var(--text)]">
              PulseDesk
            </div>
            <div className="text-[11px] text-[var(--text-muted)] truncate">
              Lokalny • SQLite
            </div>
          </div>
        </div>

        {/* Command Palette Trigger */}
        <button
          onClick={onOpenCommandPalette}
          className="w-full mb-3 px-2.5 py-1.5 rounded-lg bg-[var(--surface-2)] hover:bg-[var(--surface-hover)] border border-[var(--border-subtle)] flex items-center justify-between text-[12px] text-[var(--text-muted)] hover:text-[var(--text)] transition cursor-pointer"
        >
          <span className="flex items-center gap-2">
            <Search className="w-3.5 h-3.5" />
            Szukaj...
          </span>
          <kbd className="text-[10px] font-mono px-1.5 py-0.5 rounded bg-[var(--surface)] border border-[var(--border-subtle)]">
            Ctrl+K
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
                className={`w-full flex items-center gap-2.5 px-3 py-2 rounded-lg text-[13px] font-medium transition-colors cursor-pointer text-left ${
                  active
                    ? 'bg-[var(--surface-active)] text-[var(--text)] border border-[var(--border)]'
                    : 'text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)] border border-transparent'
                }`}
              >
                <Icon
                  className="w-4 h-4 shrink-0"
                  style={active ? { color: 'var(--c1)' } : undefined}
                />
                <span className="truncate">{item.label}</span>
              </button>
            );
          })}

          {/* PulseDesk Wrapped quick launcher */}
          <button
            onClick={onOpenWrapped}
            className="mt-2 w-full flex items-center justify-between gap-2 px-3 py-2 rounded-lg text-[13px] font-medium transition-colors cursor-pointer text-left text-[var(--text-secondary)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)] border border-[var(--border-subtle)] bg-[var(--surface-subtle)]"
          >
            <span className="flex items-center gap-2.5 min-w-0">
              <Sparkles className="w-4 h-4 shrink-0" style={{ color: 'var(--c1)' }} />
              <span className="truncate">Podsumowania Wrapped</span>
            </span>
            {unreadNotifications > 0 && (
              <span
                className="min-w-[18px] h-[18px] px-1 rounded-full text-[10px] font-bold text-white flex items-center justify-center tabular-nums shrink-0"
                style={{ background: 'var(--c1)' }}
              >
                {unreadNotifications}
              </span>
            )}
          </button>
        </nav>
      </div>

      {/* Bottom Live Tracker & Quick Theme Switcher */}
      <div className="flex flex-col gap-2 relative">
        <div className="pd-card p-3 flex flex-col gap-2">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-2 text-[11px] font-medium">
              <span
                className={`w-2 h-2 rounded-full ${
                  isPaused
                    ? 'bg-amber-500'
                    : isAfk
                      ? 'bg-[var(--text-muted)]'
                      : 'bg-emerald-500'
                }`}
              />
              <span className="text-[var(--text-secondary)]">
                {isPaused ? 'Wstrzymano' : isAfk ? 'AFK' : 'Śledzenie aktywne'}
              </span>
            </div>
            <button
              onClick={onTogglePause}
              title={isPaused ? 'Wznów śledzenie' : 'Wstrzymaj śledzenie'}
              className="pd-btn p-1 rounded-md cursor-pointer"
            >
              {isPaused ? <Play className="w-3 h-3" /> : <Pause className="w-3 h-3" />}
            </button>
          </div>

          <div className="min-w-0">
            <div className="text-[12.5px] font-semibold truncate text-[var(--text)]">
              {liveStatus?.currentAppName ?? 'Oczekiwanie...'}
            </div>
            <div className="text-[11px] text-[var(--text-muted)] flex items-center justify-between mt-0.5">
              <span className="truncate">{liveStatus?.currentCategoryName ?? '—'}</span>
              <span className="font-mono tabular-nums text-[var(--text-secondary)] shrink-0 ml-2">
                {formatDuration(liveStatus?.currentSessionSeconds ?? 0)}
              </span>
            </div>
          </div>

          <div className="pt-2 border-t border-[var(--border-subtle)] flex items-center justify-between text-[11px]">
            <span className="text-[var(--text-muted)]">Dzisiaj łącznie</span>
            <span className="font-semibold tabular-nums text-[var(--text)]">
              {formatDuration(liveStatus?.todayTotalSeconds ?? 0)}
            </span>
          </div>
        </div>

        {/* 1-Click Quick Theme Switcher */}
        <button
          onClick={() => setThemeMenuOpen((o) => !o)}
          className="pd-btn px-3 py-2 rounded-lg flex items-center justify-between text-[11.5px] cursor-pointer"
          title="Zmień motyw aplikacji"
        >
          <span className="flex items-center gap-2 min-w-0">
            <Palette className="w-3.5 h-3.5 shrink-0" style={{ color: 'var(--c1)' }} />
            <span className="truncate font-medium text-[var(--text-secondary)]">
              {activeThemeMeta.name}
            </span>
          </span>
          <span className="flex items-center gap-1 shrink-0 ml-2">
            <span
              className="w-2.5 h-2.5 rounded-full border border-[var(--border-strong)]"
              style={{ background: activeThemeMeta.preview.bg }}
            />
            <span
              className="w-2.5 h-2.5 rounded-full border border-[var(--border-strong)]"
              style={{ background: 'var(--c1)' }}
            />
          </span>
        </button>

        {themeMenuOpen && (
          <div
            className="absolute bottom-11 left-0 right-0 pd-card p-1.5 z-50 shadow-xl flex flex-col gap-0.5"
            style={{ background: 'var(--modal-bg)' }}
          >
            <div className="px-2 py-1 text-[10px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
              Motyw interfejsu
            </div>
            {THEMES.map((t) => {
              const selected = t.id === currentTheme;
              return (
                <button
                  key={t.id}
                  onClick={() => {
                    onSelectTheme(t.id);
                    setThemeMenuOpen(false);
                  }}
                  className={`w-full px-2.5 py-1.5 rounded-md text-left text-[12px] flex items-center justify-between cursor-pointer transition ${
                    selected
                      ? 'bg-[var(--surface-active)] text-[var(--text)] font-semibold'
                      : 'text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--text)]'
                  }`}
                >
                  <span className="flex items-center gap-2">
                    <span
                      className="w-3.5 h-3.5 rounded-sm border flex items-center justify-center"
                      style={{
                        background: t.preview.bg,
                        borderColor: t.preview.border,
                      }}
                    >
                      <span
                        className="w-1.5 h-1.5 rounded-full"
                        style={{ background: t.preview.accent }}
                      />
                    </span>
                    {t.name}
                  </span>
                  {selected && <Check className="w-3.5 h-3.5" style={{ color: 'var(--c1)' }} />}
                </button>
              );
            })}
            {liveStatus?.windhawkConnected && (
              <div className="mt-1 pt-1.5 px-2 pb-1 border-t border-[var(--border-subtle)] text-[10px] text-[var(--text-muted)] flex items-center gap-1.5">
                <Sparkles className="w-3 h-3 shrink-0" style={{ color: 'var(--c1)' }} />
                <span className="truncate">Windhawk Live Sync aktywny</span>
              </div>
            )}
          </div>
        )}
      </div>
    </aside>
  );
});
