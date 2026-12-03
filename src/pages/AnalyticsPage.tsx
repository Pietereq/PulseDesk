import React, { useEffect, useState } from 'react';
import { Filter } from 'lucide-react';
import { api } from '../lib/api';
import type { AppStatsRow, Category, HeatmapDay, TimeOfDayAnalytics } from '../types';
import { formatDuration } from '../lib/format';
import { ActivityHeatmap } from '../components/ActivityHeatmap';
import { TimeOfDayChart } from '../components/TimeOfDayChart';

interface Props {
  startDate: string;
  endDate: string;
  categories: Category[];
  apps: AppStatsRow[];
  onJumpToDay: (date: string) => void;
}

export const AnalyticsPage: React.FC<Props> = ({
  startDate,
  endDate,
  categories,
  apps,
  onJumpToDay,
}) => {
  const [filterCategoryId, setFilterCategoryId] = useState<number | null>(null);
  const [filterAppId, setFilterAppId] = useState<number | null>(null);
  const [heatmap, setHeatmap] = useState<HeatmapDay[]>([]);
  const [timeOfDay, setTimeOfDay] = useState<TimeOfDayAnalytics | null>(null);

  useEffect(() => {
    api
      .getHeatmap({ categoryId: filterCategoryId, appId: filterAppId })
      .then(setHeatmap)
      .catch(console.error);
    api
      .getTimeOfDayAnalytics({
        startDate,
        endDate,
        categoryId: filterCategoryId,
        appId: filterAppId,
      })
      .then(setTimeOfDay)
      .catch(console.error);
  }, [startDate, endDate, filterCategoryId, filterAppId]);

  return (
    <div className="flex flex-col gap-5">
      {/* Filter Bar */}
      <div className="glass-card p-4 flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-2 text-sm font-semibold text-white">
          <Filter className="w-4 h-4" style={{ color: 'var(--c1)' }} />
          <span>Filtruj wzorce i heat-mapę</span>
          {timeOfDay && (
            <span className="text-xs font-normal text-[#8b95b0] ml-2">
              (Łącznie w zakresie: <strong className="text-white">{formatDuration(timeOfDay.totalSeconds)}</strong>)
            </span>
          )}
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <select
            value={filterCategoryId ?? ''}
            onChange={(e) => {
              const v = e.target.value ? Number(e.target.value) : null;
              setFilterCategoryId(v);
              if (v !== null) setFilterAppId(null);
            }}
            className="px-3 py-1.5 rounded-xl bg-white/[0.05] border border-white/10 text-xs text-white outline-none cursor-pointer"
          >
            <option value="">Wszystkie kategorie</option>
            {categories.map((c) => (
              <option key={c.id} value={c.id}>
                {c.name}
              </option>
            ))}
          </select>

          <select
            value={filterAppId ?? ''}
            onChange={(e) => {
              const v = e.target.value ? Number(e.target.value) : null;
              setFilterAppId(v);
              if (v !== null) setFilterCategoryId(null);
            }}
            className="px-3 py-1.5 rounded-xl bg-white/[0.05] border border-white/10 text-xs text-white outline-none cursor-pointer max-w-[220px]"
          >
            <option value="">Wszystkie gry i aplikacje</option>
            {apps.map((a) => (
              <option key={a.appId} value={a.appId}>
                {a.displayName} ({formatDuration(a.allTimeSeconds)})
              </option>
            ))}
          </select>

          {(filterCategoryId !== null || filterAppId !== null) && (
            <button
              onClick={() => {
                setFilterCategoryId(null);
                setFilterAppId(null);
              }}
              className="px-2.5 py-1.5 rounded-xl bg-white/[0.06] hover:bg-white/[0.12] text-xs text-[#cbd5e1] cursor-pointer"
            >
              Wyczyść
            </button>
          )}
        </div>
      </div>

      {/* Time of Day & Weekday Patterns */}
      <TimeOfDayChart data={timeOfDay} />

      {/* GitHub-style Annual Heatmap */}
      <ActivityHeatmap days={heatmap} onSelectDay={onJumpToDay} />
    </div>
  );
};
