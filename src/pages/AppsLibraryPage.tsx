import React, { useMemo, useState } from 'react';
import { EyeOff, Plus, RefreshCw, Search, X } from 'lucide-react';
import { api } from '../lib/api';
import type { AppStatsRow, Category, GameScanResult } from '../types';
import { formatDuration, sourceBadgeMeta } from '../lib/format';
import { AppAvatar } from '../components/AppAvatar';
import { UnassignedApps, isUnassigned } from '../components/UnassignedApps';

interface Props {
  apps: AppStatsRow[];
  categories: Category[];
  discoveredGamesCount: number;
  onRescanGames: () => Promise<GameScanResult>;
  onSelectApp: (appId: number) => void;
  onChangeCategory: (appId: number, categoryId: number) => void;
  onIgnoreApp: (appId: number, displayName: string) => Promise<void>;
  onDataChanged: () => Promise<void>;
}

const GROUP_TABS = [
  { id: 'all', label: 'Wszystkie' },
  { id: 'gaming', label: 'Gry' },
  { id: 'productivity', label: 'Produktywność' },
  { id: 'apps', label: 'Aplikacje' },
  { id: 'entertainment', label: 'Rozrywka' },
  { id: 'unassigned', label: 'Nieprzypisane' },
];

const SOURCE_CHIPS = [
  { id: 'all', label: 'Wszystkie źródła' },
  { id: 'steam', label: 'Steam' },
  { id: 'epic', label: 'Epic' },
  { id: 'riot', label: 'Riot' },
  { id: 'web', label: 'Przeglądarka (Web)' },
  { id: 'desktop', label: 'Desktop (.exe)' },
];

export const AppsLibraryPage: React.FC<Props> = ({
  apps,
  categories,
  discoveredGamesCount,
  onRescanGames,
  onSelectApp,
  onChangeCategory,
  onIgnoreApp,
  onDataChanged,
}) => {
  const [group, setGroup] = useState('all');
  const [source, setSource] = useState('all');
  const [query, setQuery] = useState('');
  const [sortBy, setSortBy] = useState<'range' | 'allTime' | 'sessions'>('range');
  const [hideUnused, setHideUnused] = useState(true);
  const [scanning, setScanning] = useState(false);
  const [scanMsg, setScanMsg] = useState<string | null>(null);

  // Add custom game/activity modal
  const [customOpen, setCustomOpen] = useState(false);
  const [customName, setCustomName] = useState('');
  const [customExe, setCustomExe] = useState('');
  const [customCatId, setCustomCatId] = useState<number>(categories[0]?.id ?? 1);
  const [customSource, setCustomSource] = useState('desktop');
  const [savingCustom, setSavingCustom] = useState(false);

  const handleGroupChange = (nextGroup: string) => {
    setGroup(nextGroup);
    // In "Gry" show all discovered installed games even with 0s; in "Wszystkie" hide 0s clutter by default
    setHideUnused(nextGroup !== 'gaming');
  };

  const handleScan = async () => {
    setScanning(true);
    setScanMsg(null);
    try {
      const res = await onRescanGames();
      setScanMsg(
        `Zeskanowano ${res.totalGames} gier (Steam: ${res.steamCount}, Epic: ${res.epicCount}, Riot: ${res.riotCount})` +
          (res.newlyAdded > 0 ? ` — dodano ${res.newlyAdded} nowych do biblioteki!` : ' — biblioteka aktualna.')
      );
      setTimeout(() => setScanMsg(null), 6000);
    } catch (e) {
      setScanMsg(`Błąd skanowania gier: ${String(e)}`);
    } finally {
      setScanning(false);
    }
  };

  const handleAddCustom = async () => {
    if (!customName.trim() || savingCustom) return;
    setSavingCustom(true);
    try {
      await api.addCustomApp({
        displayName: customName.trim(),
        exeName: customExe.trim(),
        categoryId: customCatId || categories[0]?.id || 1,
        source: customSource,
      });
      setCustomName('');
      setCustomExe('');
      setCustomOpen(false);
      setHideUnused(false);
      await onDataChanged();
    } finally {
      setSavingCustom(false);
    }
  };

  const unassignedCount = useMemo(() => apps.filter(isUnassigned).length, [apps]);

  const unusedCount = useMemo(
    () =>
      apps.filter(
        (a) =>
          (group === 'all' ? true : a.groupType === group) &&
          (source === 'all' ? true : a.source === source) &&
          a.allTimeSeconds === 0
      ).length,
    [apps, group, source]
  );

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return apps
      .filter((a) => (group === 'all' ? true : a.groupType === group))
      .filter((a) => (source === 'all' ? true : a.source === source))
      .filter((a) => (hideUnused ? a.allTimeSeconds > 0 : true))
      .filter(
        (a) =>
          !q ||
          a.displayName.toLowerCase().includes(q) ||
          a.exeName.toLowerCase().includes(q) ||
          a.categoryName.toLowerCase().includes(q)
      )
      .sort((a, b) => {
        if (sortBy === 'allTime') return b.allTimeSeconds - a.allTimeSeconds;
        if (sortBy === 'sessions') return b.sessionCount - a.sessionCount;
        return (
          b.rangeSeconds - a.rangeSeconds ||
          b.allTimeSeconds - a.allTimeSeconds ||
          a.displayName.localeCompare(b.displayName)
        );
      });
  }, [apps, group, source, query, sortBy, hideUnused]);

  return (
    <div className="flex flex-col gap-4">
      <div className="pd-card p-4 flex flex-col gap-3">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex flex-wrap items-center gap-0.5 p-1 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border)]">
            {GROUP_TABS.map((t) => (
              <button
                key={t.id}
                onClick={() => handleGroupChange(t.id)}
                className={`px-3 py-1 rounded-md text-xs font-medium cursor-pointer transition ${
                  group === t.id
                    ? 'accent-pill font-semibold'
                    : 'text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)] border border-transparent'
                }`}
              >
                {t.label}
                {t.id === 'unassigned' && unassignedCount > 0 && ` (${unassignedCount})`}
              </button>
            ))}
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <button
              onClick={() => {
                if (!customCatId && categories[0]) setCustomCatId(categories[0].id);
                setCustomOpen(true);
              }}
              className="px-3 py-1.5 rounded-lg accent-bg text-white text-xs font-semibold inline-flex items-center gap-1.5 cursor-pointer"
            >
              <Plus className="w-3.5 h-3.5" />
              Dodaj własną
            </button>
            <button
              onClick={handleScan}
              disabled={scanning}
              className="pd-btn flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-xs font-medium cursor-pointer disabled:opacity-60"
            >
              <RefreshCw className={`w-3.5 h-3.5 ${scanning ? 'animate-spin' : ''}`} />
              {scanning ? 'Skanowanie...' : `Skanuj gry (${discoveredGamesCount} wykrytych)`}
            </button>
          </div>
        </div>

        {scanMsg && (
          <div className="text-xs px-3 py-2 rounded-lg bg-[var(--accent-soft)] border border-[var(--accent-border)] text-[var(--text)] font-medium">
            {scanMsg}
          </div>
        )}

        <div
          className="flex flex-wrap items-center justify-between gap-3"
          style={group === 'unassigned' ? { display: 'none' } : undefined}
        >
          <div className="flex flex-wrap items-center gap-1.5">
            {SOURCE_CHIPS.map((s) => (
              <button
                key={s.id}
                onClick={() => setSource(s.id)}
                className={`px-2.5 py-1 rounded-md text-[11px] font-medium cursor-pointer border transition ${
                  source === s.id
                    ? 'bg-[var(--surface-active)] border-[var(--border-strong)] text-[var(--text)] font-semibold'
                    : 'bg-[var(--surface-subtle)] border-[var(--border-subtle)] text-[var(--text-muted)] hover:text-[var(--text)]'
                }`}
              >
                {s.label}
              </button>
            ))}
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <label className="inline-flex items-center gap-1.5 text-[11.5px] text-[var(--text-secondary)] cursor-pointer select-none px-2.5 py-1.5 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border-subtle)]">
              <input
                type="checkbox"
                checked={hideUnused}
                onChange={(e) => setHideUnused(e.target.checked)}
                className="accent-[var(--c1)]"
              />
              Ukryj nieużywane (0s){unusedCount > 0 ? ` (${unusedCount})` : ''}
            </label>

            <div className="pd-input flex items-center gap-2 px-3 py-1.5 rounded-lg">
              <Search className="w-3.5 h-3.5 text-[var(--text-muted)]" />
              <input
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder="Szukaj gry lub aplikacji..."
                className="bg-transparent text-xs text-[var(--text)] placeholder-[var(--text-muted)] outline-none w-40"
              />
            </div>

            <select
              value={sortBy}
              onChange={(e) => setSortBy(e.target.value as 'range' | 'allTime' | 'sessions')}
              className="pd-input px-3 py-1.5 rounded-lg text-xs cursor-pointer"
            >
              <option value="range">Sortuj: w zakresie</option>
              <option value="allTime">Sortuj: łącznie (All-Time)</option>
              <option value="sessions">Sortuj: liczba sesji</option>
            </select>
          </div>
        </div>
      </div>

      {group === 'unassigned' ? (
        <UnassignedApps
          apps={apps}
          categories={categories}
          onSelectApp={onSelectApp}
          onDataChanged={onDataChanged}
        />
      ) : filtered.length === 0 ? (
        <div className="pd-card p-12 text-center text-sm text-[var(--text-muted)]">
          Brak pasujących aplikacji lub gier w tym widoku.{' '}
          {hideUnused && unusedCount > 0
            ? 'Odznacz „Ukryj nieużywane (0s)”, aby zobaczyć również wykryte, jeszcze nieuruchomione gry.'
            : 'Kliknij „Skanuj gry” lub „Dodaj własną”.'}
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-3.5">
          {filtered.map((app) => {
            const badge = sourceBadgeMeta(app.source);
            return (
              <div
                key={app.appId}
                className="pd-card-hover p-4 flex flex-col justify-between gap-3.5"
              >
                <div
                  className="flex items-start gap-3 cursor-pointer"
                  onClick={() => onSelectApp(app.appId)}
                >
                  <AppAvatar
                    name={app.displayName}
                    iconFile={app.iconFile}
                    coverFile={app.coverFile}
                    color={app.categoryColor}
                    size="lg"
                    preferCover={app.groupType === 'gaming'}
                  />
                  <div className="min-w-0 flex-1">
                    <div className="flex items-center justify-between gap-2">
                      <h4 className="text-[14px] font-semibold text-[var(--text)] truncate">
                        {app.displayName}
                      </h4>
                      <span
                        className="text-[10px] font-semibold px-1.5 py-0.5 rounded shrink-0"
                        style={{ background: badge.bg, color: badge.text }}
                      >
                        {badge.label}
                      </span>
                    </div>
                    <div className="text-[11px] text-[var(--text-muted)] font-mono truncate mt-0.5">
                      {app.exeName}
                    </div>
                  </div>
                </div>

                <div
                  className="grid grid-cols-3 gap-2 pt-2.5 border-t border-[var(--border-subtle)] cursor-pointer tabular-nums"
                  onClick={() => onSelectApp(app.appId)}
                >
                  <div>
                    <div className="text-[10px] text-[var(--text-muted)]">W zakresie</div>
                    <div className="text-[13px] font-semibold text-[var(--text)]">
                      {formatDuration(app.rangeSeconds)}
                    </div>
                  </div>
                  <div>
                    <div className="text-[10px] text-[var(--text-muted)]">Łącznie (All)</div>
                    <div className="text-[13px] font-semibold" style={{ color: 'var(--c1)' }}>
                      {formatDuration(app.allTimeSeconds)}
                    </div>
                  </div>
                  <div>
                    <div className="text-[10px] text-[var(--text-muted)]">Sesje / Śr.</div>
                    <div className="text-[12px] font-medium text-[var(--text-secondary)]">
                      {app.sessionCount > 0
                        ? `${app.sessionCount} • ${formatDuration(app.avgSessionSeconds, true)}`
                        : 'Wykryta'}
                    </div>
                  </div>
                </div>

                <div className="flex items-center justify-between gap-1.5">
                  <select
                    value={app.categoryId}
                    onChange={(e) => onChangeCategory(app.appId, Number(e.target.value))}
                    className="pd-input flex-1 min-w-0 px-2.5 py-1.5 rounded-lg text-[11.5px] cursor-pointer"
                    style={{ borderLeft: `3px solid ${app.categoryColor}` }}
                  >
                    {categories.map((c) => (
                      <option key={c.id} value={c.id}>
                        {c.name}
                      </option>
                    ))}
                  </select>
                  <button
                    onClick={() => onIgnoreApp(app.appId, app.displayName)}
                    title="Wyłącz z liczenia i ukryj (np. Rainmeter / widgety)"
                    className="pd-btn p-1.5 rounded-lg hover:text-rose-500 cursor-pointer shrink-0"
                  >
                    <EyeOff className="w-3.5 h-3.5" />
                  </button>
                  <button
                    onClick={() => onSelectApp(app.appId)}
                    className="pd-btn px-2.5 py-1.5 rounded-lg text-[11.5px] font-medium cursor-pointer shrink-0"
                  >
                    Szczegóły
                  </button>
                </div>
              </div>
            );
          })}
        </div>
      )}

      {customOpen && (
        <div
          className="fixed inset-0 z-50 bg-black/65 backdrop-blur-sm flex items-center justify-center p-4"
          onClick={() => setCustomOpen(false)}
        >
          <div
            className="w-full max-w-md pd-card p-5 flex flex-col gap-4 shadow-2xl"
            style={{ background: 'var(--modal-bg)', borderColor: 'var(--border-strong)' }}
            onClick={(e) => e.stopPropagation()}
          >
            <div className="flex items-center justify-between">
              <h3 className="text-[15px] font-bold text-[var(--text)]">
                Dodaj własną grę / aktywność offline
              </h3>
              <button
                onClick={() => setCustomOpen(false)}
                className="pd-btn p-1.5 rounded-lg cursor-pointer"
              >
                <X className="w-4 h-4" />
              </button>
            </div>

            <div className="flex flex-col gap-3 text-xs">
              <div>
                <label className="text-[11px] text-[var(--text-muted)] block mb-1">
                  Nazwa wyświetlana
                </label>
                <input
                  value={customName}
                  onChange={(e) => setCustomName(e.target.value)}
                  placeholder="np. Wiedźmin 3 (GOG), Czytanie książki, Siłownia..."
                  className="pd-input w-full px-3 py-2 rounded-lg"
                  autoFocus
                />
              </div>

              <div>
                <label className="text-[11px] text-[var(--text-muted)] block mb-1">
                  Plik .exe (opcjonalnie — dla aktywności offline zostaw puste)
                </label>
                <input
                  value={customExe}
                  onChange={(e) => setCustomExe(e.target.value)}
                  placeholder="np. witcher3.exe"
                  className="pd-input w-full px-3 py-2 rounded-lg font-mono"
                />
              </div>

              <div className="grid grid-cols-2 gap-3">
                <div>
                  <label className="text-[11px] text-[var(--text-muted)] block mb-1">
                    Kategoria
                  </label>
                  <select
                    value={customCatId}
                    onChange={(e) => setCustomCatId(Number(e.target.value))}
                    className="pd-input w-full px-3 py-2 rounded-lg"
                  >
                    {categories.map((c) => (
                      <option key={c.id} value={c.id}>
                        {c.name}
                      </option>
                    ))}
                  </select>
                </div>
                <div>
                  <label className="text-[11px] text-[var(--text-muted)] block mb-1">Źródło</label>
                  <select
                    value={customSource}
                    onChange={(e) => setCustomSource(e.target.value)}
                    className="pd-input w-full px-3 py-2 rounded-lg"
                  >
                    <option value="desktop">Desktop / Offline</option>
                    <option value="steam">Steam</option>
                    <option value="epic">Epic</option>
                    <option value="riot">Riot</option>
                  </select>
                </div>
              </div>
            </div>

            <div className="flex items-center justify-end gap-2 pt-2 border-t border-[var(--border-subtle)]">
              <button
                onClick={() => setCustomOpen(false)}
                className="pd-btn px-3 py-1.5 rounded-lg text-xs cursor-pointer"
              >
                Anuluj
              </button>
              <button
                onClick={handleAddCustom}
                disabled={savingCustom || !customName.trim()}
                className="px-4 py-1.5 rounded-lg accent-bg text-white text-xs font-semibold cursor-pointer disabled:opacity-50"
              >
                {savingCustom ? 'Dodawanie...' : 'Dodaj do biblioteki'}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
};
