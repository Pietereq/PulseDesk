import React, { useMemo, useState } from 'react';
import { RefreshCw, Search } from 'lucide-react';
import type { AppStatsRow, Category } from '../types';
import { formatDuration, sourceBadgeMeta } from '../lib/format';
import { AppAvatar } from '../components/AppAvatar';

interface Props {
  apps: AppStatsRow[];
  categories: Category[];
  discoveredGamesCount: number;
  onRescanGames: () => void;
  onSelectApp: (appId: number) => void;
  onChangeCategory: (appId: number, categoryId: number) => void;
}

const GROUP_TABS = [
  { id: 'all', label: 'Wszystkie' },
  { id: 'gaming', label: 'Gry' },
  { id: 'productivity', label: 'Produktywność' },
  { id: 'apps', label: 'Aplikacje' },
  { id: 'entertainment', label: 'Rozrywka' },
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
}) => {
  const [group, setGroup] = useState('all');
  const [source, setSource] = useState('all');
  const [query, setQuery] = useState('');
  const [sortBy, setSortBy] = useState<'range' | 'allTime' | 'sessions'>('range');

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return apps
      .filter((a) => (group === 'all' ? true : a.groupType === group))
      .filter((a) => (source === 'all' ? true : a.source === source))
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
        return b.rangeSeconds - a.rangeSeconds || b.allTimeSeconds - a.allTimeSeconds;
      });
  }, [apps, group, source, query, sortBy]);

  return (
    <div className="flex flex-col gap-4">
      {/* Controls */}
      <div className="glass-card p-4 flex flex-col gap-3">
        <div className="flex flex-wrap items-center justify-between gap-3">
          {/* Group Tabs */}
          <div className="flex flex-wrap items-center gap-1 p-1 rounded-xl bg-white/[0.04] border border-white/[0.07]">
            {GROUP_TABS.map((t) => (
              <button
                key={t.id}
                onClick={() => setGroup(t.id)}
                className={`px-3 py-1.5 rounded-lg text-xs font-semibold cursor-pointer transition ${
                  group === t.id
                    ? 'accent-pill'
                    : 'text-[#9aa4bf] hover:text-white hover:bg-white/[0.05] border border-transparent'
                }`}
              >
                {t.label}
              </button>
            ))}
          </div>

          <button
            onClick={onRescanGames}
            className="flex items-center gap-1.5 px-3 py-1.5 rounded-xl bg-white/[0.05] hover:bg-white/[0.1] border border-white/10 text-xs font-semibold text-[#cbd5e1] cursor-pointer"
          >
            <RefreshCw className="w-3.5 h-3.5" />
            Skanuj gry ({discoveredGamesCount} wykrytych)
          </button>
        </div>

        <div className="flex flex-wrap items-center justify-between gap-3">
          {/* Source filter chips */}
          <div className="flex flex-wrap items-center gap-1.5">
            {SOURCE_CHIPS.map((s) => (
              <button
                key={s.id}
                onClick={() => setSource(s.id)}
                className={`px-2.5 py-1 rounded-lg text-[11px] font-semibold cursor-pointer border transition ${
                  source === s.id
                    ? 'bg-white/[0.12] border-white/25 text-white'
                    : 'bg-white/[0.03] border-white/[0.06] text-[#8b95b0] hover:text-white'
                }`}
              >
                {s.label}
              </button>
            ))}
          </div>

          <div className="flex items-center gap-2">
            <div className="flex items-center gap-2 px-3 py-1.5 rounded-xl bg-white/[0.05] border border-white/10">
              <Search className="w-3.5 h-3.5 text-[#8b95b0]" />
              <input
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder="Szukaj gry lub aplikacji..."
                className="bg-transparent text-xs text-white placeholder-[#64748b] outline-none w-44"
              />
            </div>

            <select
              value={sortBy}
              onChange={(e) => setSortBy(e.target.value as 'range' | 'allTime' | 'sessions')}
              className="px-3 py-1.5 rounded-xl bg-white/[0.05] border border-white/10 text-xs text-white outline-none cursor-pointer"
            >
              <option value="range">Sortuj: w zakresie</option>
              <option value="allTime">Sortuj: łącznie (All-Time)</option>
              <option value="sessions">Sortuj: liczba sesji</option>
            </select>
          </div>
        </div>
      </div>

      {/* App/Game List */}
      {filtered.length === 0 ? (
        <div className="glass-card p-12 text-center text-sm text-[#8b95b0]">
          Brak pasujących aplikacji lub gier. Uruchom grę lub aplikację, a tracker zapisze ją automatycznie.
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-3.5">
          {filtered.map((app) => {
            const badge = sourceBadgeMeta(app.source);
            return (
              <div
                key={app.appId}
                className="glass-card-hover p-4 flex flex-col justify-between gap-3.5"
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
                      <h4 className="text-[14.5px] font-bold text-white truncate">
                        {app.displayName}
                      </h4>
                      <span
                        className="text-[10px] font-semibold px-1.5 py-0.5 rounded-md shrink-0"
                        style={{ background: badge.bg, color: badge.text }}
                      >
                        {badge.label}
                      </span>
                    </div>
                    <div className="text-[11px] text-[#64748b] font-mono truncate mt-0.5">
                      {app.exeName}
                    </div>
                  </div>
                </div>

                {/* Time Stats */}
                <div
                  className="grid grid-cols-3 gap-2 pt-2.5 border-t border-white/[0.06] cursor-pointer"
                  onClick={() => onSelectApp(app.appId)}
                >
                  <div>
                    <div className="text-[10px] text-[#8b95b0]">W zakresie</div>
                    <div className="text-[13.5px] font-bold text-white">
                      {formatDuration(app.rangeSeconds)}
                    </div>
                  </div>
                  <div>
                    <div className="text-[10px] text-[#8b95b0]">Łącznie (All)</div>
                    <div className="text-[13.5px] font-bold" style={{ color: 'var(--c1)' }}>
                      {formatDuration(app.allTimeSeconds)}
                    </div>
                  </div>
                  <div>
                    <div className="text-[10px] text-[#8b95b0]">Sesje / Śr.</div>
                    <div className="text-[12.5px] font-semibold text-[#cbd5e1]">
                      {app.sessionCount} • {formatDuration(app.avgSessionSeconds, true)}
                    </div>
                  </div>
                </div>

                {/* Inline category selector */}
                <div className="flex items-center justify-between gap-2">
                  <select
                    value={app.categoryId}
                    onChange={(e) => onChangeCategory(app.appId, Number(e.target.value))}
                    className="flex-1 px-2.5 py-1.5 rounded-lg bg-white/[0.04] border border-white/10 text-[11.5px] text-[#cbd5e1] outline-none cursor-pointer"
                    style={{ borderLeft: `3px solid ${app.categoryColor}` }}
                  >
                    {categories.map((c) => (
                      <option key={c.id} value={c.id}>
                        {c.name}
                      </option>
                    ))}
                  </select>
                  <button
                    onClick={() => onSelectApp(app.appId)}
                    className="px-2.5 py-1.5 rounded-lg bg-white/[0.05] hover:bg-white/[0.11] text-[11.5px] font-semibold text-white cursor-pointer"
                  >
                    Szczegóły
                  </button>
                </div>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
};
