import React, { useState } from 'react';
import { api } from '../lib/api';
import { formatDuration } from '../lib/format';
import type { AppStatsRow, Category } from '../types';
import { AppAvatar } from './AppAvatar';

interface Props {
  apps: AppStatsRow[];
  categories: Category[];
  onSelectApp: (appId: number) => void;
  onDataChanged: () => Promise<void>;
}

/** Aplikacje, których PulseDesk nie rozpoznał, od najczęściej używanych. */
export const isUnassigned = (a: AppStatsRow) =>
  a.groupType === 'other' && !a.categoryConfirmed && a.allTimeSeconds >= 60;

const QUICK_GROUPS = [
  { group: 'productivity', label: 'Produktywność' },
  { group: 'gaming', label: 'Gra' },
  { group: 'entertainment', label: 'Rozrywka' },
  { group: 'apps', label: 'Aplikacja' },
];

export const UnassignedApps: React.FC<Props> = ({ apps, categories, onSelectApp, onDataChanged }) => {
  const [busyId, setBusyId] = useState<number | null>(null);
  const list = apps.filter(isUnassigned).sort((a, b) => b.allTimeSeconds - a.allTimeSeconds);

  const assign = async (app: AppStatsRow, categoryId: number | undefined) => {
    if (!categoryId) return;
    setBusyId(app.appId);
    try {
      await api.setAppCategory(app.appId, categoryId);
      await onDataChanged();
    } finally {
      setBusyId(null);
    }
  };

  // „Gra” ma trafić do ogólnych gier, a nie do pierwszej kategorii typu Steam
  const target = (group: string) =>
    (categories.find((c) => c.slug === (group === 'gaming' ? 'games-other' : group)) ??
      categories.find((c) => c.groupType === group))?.id;

  if (list.length === 0) {
    return (
      <div className="pd-card p-12 text-center text-sm text-[var(--text-muted)]">
        Wszystkie używane aplikacje mają kategorię.
      </div>
    );
  }

  return (
    <div className="pd-card p-4 flex flex-col gap-2">
      <p className="text-xs text-[var(--text-muted)]">
        Wybierz kategorię raz, a zmieni się też cała dotychczasowa historia tej aplikacji.
      </p>
      <ul className="divide-y divide-[var(--border-subtle)]">
        {list.map((app) => (
          <li key={app.appId} className="py-2.5 flex flex-wrap items-center gap-3 text-xs">
            <button
              onClick={() => onSelectApp(app.appId)}
              className="flex items-center gap-3 min-w-0 flex-1 basis-56 text-left cursor-pointer"
            >
              <AppAvatar
                name={app.displayName}
                iconFile={app.iconFile}
                coverFile={app.coverFile}
                color={app.categoryColor}
                size="sm"
              />
              <span className="min-w-0">
                <span className="block font-semibold text-[var(--text)] truncate">{app.displayName}</span>
                <span className="block text-[11px] text-[var(--text-muted)] font-mono truncate">
                  {app.exeName}
                </span>
              </span>
            </button>
            <span className="w-20 text-right font-mono tabular-nums text-[var(--text)]">
              {formatDuration(app.allTimeSeconds)}
            </span>
            <span className="flex flex-wrap items-center gap-1.5">
              {QUICK_GROUPS.map((q) => (
                <button
                  key={q.group}
                  disabled={busyId === app.appId}
                  onClick={() => assign(app, target(q.group))}
                  className="pd-btn px-2.5 py-1.5 rounded-lg font-medium cursor-pointer disabled:opacity-50"
                >
                  {q.label}
                </button>
              ))}
              <button
                disabled={busyId === app.appId}
                onClick={() => assign(app, app.categoryId)}
                className="px-2.5 py-1.5 rounded-lg text-[var(--text-muted)] hover:text-[var(--text)] cursor-pointer disabled:opacity-50"
              >
                Zostaw w Inne
              </button>
            </span>
          </li>
        ))}
      </ul>
    </div>
  );
};
