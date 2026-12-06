import React, { useEffect, useMemo, useRef, useState } from 'react';
import {
  Activity,
  BarChart3,
  Clock,
  Gamepad2,
  KanbanSquare,
  LayoutDashboard,
  Palette,
  Pause,
  Play,
  RefreshCw,
  Search,
  Settings,
  Sparkles,
  X,
} from 'lucide-react';
import type { AppStatsRow, NavTab, ThemeId } from '../types';
import { THEMES } from '../lib/themes';
import { formatDuration } from '../lib/format';

interface CommandItem {
  id: string;
  section: string;
  label: string;
  subtitle?: string;
  shortcut?: string;
  icon: React.ReactNode;
  run: () => void;
}

interface Props {
  open: boolean;
  onClose: () => void;
  apps: AppStatsRow[];
  isPaused: boolean;
  onSelectTab: (tab: NavTab) => void;
  onSelectApp: (appId: number) => void;
  onSelectTheme: (theme: ThemeId) => void;
  onTogglePause: () => void;
  onRescanGames: () => void;
  onScanPreexisting: () => void;
  onCheckUpdates: () => void;
  onOpenWrapped: (kind: 'weekly' | 'monthly' | 'yearly') => void;
}

export const CommandPalette: React.FC<Props> = ({
  open,
  onClose,
  apps,
  isPaused,
  onSelectTab,
  onSelectApp,
  onSelectTheme,
  onTogglePause,
  onRescanGames,
  onScanPreexisting,
  onCheckUpdates,
  onOpenWrapped,
}) => {
  const [query, setQuery] = useState('');
  const [selectedIdx, setSelectedIdx] = useState(0);
  const inputRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    if (open) {
      setQuery('');
      setSelectedIdx(0);
      setTimeout(() => inputRef.current?.focus(), 20);
    }
  }, [open]);

  const items = useMemo<CommandItem[]>(() => {
    const navs: CommandItem[] = [
      {
        id: 'nav-overview',
        section: 'Nawigacja',
        label: 'Przegląd aktywności',
        shortcut: 'Ctrl+1',
        icon: <LayoutDashboard className="w-4 h-4" />,
        run: () => onSelectTab('overview'),
      },
      {
        id: 'nav-timeline',
        section: 'Nawigacja',
        label: 'Oś czasu dnia',
        shortcut: 'Ctrl+2',
        icon: <Clock className="w-4 h-4" />,
        run: () => onSelectTab('timeline'),
      },
      {
        id: 'nav-analytics',
        section: 'Nawigacja',
        label: 'Statystyki, Heat-mapa i Pory Dnia',
        shortcut: 'Ctrl+3',
        icon: <BarChart3 className="w-4 h-4" />,
        run: () => onSelectTab('analytics'),
      },
      {
        id: 'nav-apps',
        section: 'Nawigacja',
        label: 'Biblioteka Gier i Aplikacji',
        shortcut: 'Ctrl+4',
        icon: <Gamepad2 className="w-4 h-4" />,
        run: () => onSelectTab('apps'),
      },
      {
        id: 'nav-kanban',
        section: 'Nawigacja',
        label: 'Tablica Zadań (Kanban)',
        shortcut: 'Ctrl+5',
        icon: <KanbanSquare className="w-4 h-4" />,
        run: () => onSelectTab('kanban'),
      },
      {
        id: 'nav-settings',
        section: 'Nawigacja',
        label: 'Ustawienia i Wygląd',
        shortcut: 'Ctrl+6',
        icon: <Settings className="w-4 h-4" />,
        run: () => onSelectTab('settings'),
      },
    ];

    const actions: CommandItem[] = [
      {
        id: 'act-pause',
        section: 'Szybkie akcje',
        label: isPaused ? 'Wznów śledzenie czasu' : 'Wstrzymaj śledzenie czasu',
        subtitle: isPaused ? 'Tracker jest obecnie wstrzymany' : 'Zatrzymaj zliczanie w tle',
        icon: isPaused ? <Play className="w-4 h-4 text-emerald-400" /> : <Pause className="w-4 h-4 text-amber-400" />,
        run: onTogglePause,
      },
      {
        id: 'act-games',
        section: 'Szybkie akcje',
        label: 'Skanuj zainstalowane gry (Steam / Epic / Riot)',
        icon: <Gamepad2 className="w-4 h-4" />,
        run: onRescanGames,
      },
      {
        id: 'act-preexisting',
        section: 'Szybkie akcje',
        label: 'Dolicz obecnie uruchomione aplikacje (sprzed startu)',
        icon: <Activity className="w-4 h-4" />,
        run: onScanPreexisting,
      },
      {
        id: 'act-updates',
        section: 'Szybkie akcje',
        label: 'Sprawdź aktualizacje na GitHub',
        icon: <RefreshCw className="w-4 h-4" />,
        run: onCheckUpdates,
      },
      {
        id: 'act-wrapped-week',
        section: 'Raporty Wrapped',
        label: 'Otwórz Raport Tygodniowy (PulseDesk Wrapped)',
        subtitle: 'Slajdy podsumowujące tydzień',
        icon: <Sparkles className="w-4 h-4" style={{ color: 'var(--c1)' }} />,
        run: () => onOpenWrapped('weekly'),
      },
      {
        id: 'act-wrapped-month',
        section: 'Raporty Wrapped',
        label: 'Otwórz Raport Miesięczny (PulseDesk Wrapped)',
        subtitle: 'Slajdy podsumowujące miesiąc',
        icon: <Sparkles className="w-4 h-4" style={{ color: 'var(--c1)' }} />,
        run: () => onOpenWrapped('monthly'),
      },
      {
        id: 'act-wrapped-year',
        section: 'Raporty Wrapped',
        label: 'Otwórz Raport Roczny (PulseDesk Wrapped)',
        subtitle: 'Podsumowanie całego roku',
        icon: <Sparkles className="w-4 h-4" style={{ color: 'var(--c1)' }} />,
        run: () => onOpenWrapped('yearly'),
      },
    ];

    const themes: CommandItem[] = THEMES.map((t) => ({
      id: `theme-${t.id}`,
      section: 'Motywy',
      label: `Motyw: ${t.name}`,
      subtitle: t.subtitle,
      icon: <Palette className="w-4 h-4" style={{ color: t.preview.accent }} />,
      run: () => onSelectTheme(t.id),
    }));

    const appItems: CommandItem[] = apps.slice(0, 40).map((a) => ({
      id: `app-${a.appId}`,
      section: 'Aplikacje i Gry',
      label: a.displayName,
      subtitle: `${a.categoryName} • ${a.exeName} • ${formatDuration(a.allTimeSeconds)}`,
      icon: (
        <span
          className="w-2.5 h-2.5 rounded-full inline-block"
          style={{ background: a.categoryColor }}
        />
      ),
      run: () => onSelectApp(a.appId),
    }));

    return [...navs, ...actions, ...appItems, ...themes];
  }, [apps, isPaused, onSelectTab, onSelectApp, onSelectTheme, onTogglePause, onRescanGames, onScanPreexisting, onCheckUpdates, onOpenWrapped]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return items.slice(0, 14);
    return items
      .filter(
        (it) =>
          it.label.toLowerCase().includes(q) ||
          (it.subtitle?.toLowerCase().includes(q) ?? false) ||
          it.section.toLowerCase().includes(q)
      )
      .slice(0, 18);
  }, [items, query]);

  useEffect(() => {
    setSelectedIdx(0);
  }, [query]);

  if (!open) return null;

  const execute = (item: CommandItem | undefined) => {
    if (!item) return;
    onClose();
    item.run();
  };

  return (
    <div
      className="fixed inset-0 z-[70] bg-black/65 backdrop-blur-sm flex items-start justify-center pt-[12vh] px-4"
      onClick={onClose}
    >
      <div
        className="w-full max-w-xl pd-card overflow-hidden shadow-2xl border border-[var(--border-strong)]"
        style={{ background: 'var(--modal-bg)' }}
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center gap-3 px-4 py-3 border-b border-[var(--border-subtle)]">
          <Search className="w-4 h-4 text-[var(--text-muted)] shrink-0" />
          <input
            ref={inputRef}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === 'Escape') {
                e.preventDefault();
                onClose();
              } else if (e.key === 'ArrowDown') {
                e.preventDefault();
                setSelectedIdx((i) => Math.min(filtered.length - 1, i + 1));
              } else if (e.key === 'ArrowUp') {
                e.preventDefault();
                setSelectedIdx((i) => Math.max(0, i - 1));
              } else if (e.key === 'Enter') {
                e.preventDefault();
                execute(filtered[selectedIdx]);
              }
            }}
            placeholder="Wpisz komendę, aplikację, zakładkę lub motyw..."
            className="flex-1 bg-transparent border-0 outline-none text-[14px] text-[var(--text)] placeholder:text-[var(--text-muted)]"
          />
          <button
            onClick={onClose}
            className="p-1 rounded-md text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)] cursor-pointer"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="max-h-[55vh] overflow-y-auto py-1.5">
          {filtered.length === 0 ? (
            <div className="px-4 py-8 text-center text-[13px] text-[var(--text-muted)]">
              Brak pasujących wyników dla „{query}”.
            </div>
          ) : (
            filtered.map((item, idx) => {
              const prevSection = idx > 0 ? filtered[idx - 1].section : null;
              const active = idx === selectedIdx;
              return (
                <React.Fragment key={item.id}>
                  {item.section !== prevSection && (
                    <div className="px-4 pt-2 pb-1 text-[10px] font-semibold uppercase tracking-wider text-[var(--text-muted)]">
                      {item.section}
                    </div>
                  )}
                  <button
                    onMouseEnter={() => setSelectedIdx(idx)}
                    onClick={() => execute(item)}
                    className={`w-full px-4 py-2 flex items-center justify-between gap-3 text-left transition cursor-pointer ${
                      active
                        ? 'bg-[var(--surface-active)] text-[var(--text)]'
                        : 'text-[var(--text-secondary)] hover:bg-[var(--surface-hover)]'
                    }`}
                  >
                    <div className="flex items-center gap-3 min-w-0">
                      <span className="w-6 h-6 rounded-md bg-[var(--surface-2)] flex items-center justify-center shrink-0 text-[var(--text-secondary)]">
                        {item.icon}
                      </span>
                      <div className="min-w-0">
                        <div className="text-[13px] font-medium truncate text-[var(--text)]">
                          {item.label}
                        </div>
                        {item.subtitle && (
                          <div className="text-[11px] text-[var(--text-muted)] truncate">
                            {item.subtitle}
                          </div>
                        )}
                      </div>
                    </div>
                    {item.shortcut && (
                      <kbd className="text-[10.5px] font-mono px-1.5 py-0.5 rounded bg-[var(--surface-2)] border border-[var(--border-subtle)] text-[var(--text-muted)] shrink-0">
                        {item.shortcut}
                      </kbd>
                    )}
                  </button>
                </React.Fragment>
              );
            })
          )}
        </div>

        <div className="px-4 py-2 border-t border-[var(--border-subtle)] flex items-center justify-between text-[11px] text-[var(--text-muted)] bg-[var(--surface-2)]">
          <span className="flex items-center gap-1.5">
            <Sparkles className="w-3 h-3" style={{ color: 'var(--c1)' }} />
            Paleta komend PulseDesk
          </span>
          <span>↑↓ Nawigacja • Enter Uruchom • Esc Zamknij</span>
        </div>
      </div>
    </div>
  );
};
