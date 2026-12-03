import React from 'react';
import {
  Bar,
  BarChart,
  CartesianGrid,
  Cell,
  Pie,
  PieChart,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from 'recharts';
import {
  ArrowDownRight,
  ArrowUpRight,
  CheckCircle2,
  Clock,
  Flame,
  KanbanSquare,
  Layers,
  Trophy,
} from 'lucide-react';
import type { DashboardOverview, KanbanColumn } from '../types';
import { formatDateShort, formatDuration, sourceBadgeMeta } from '../lib/format';
import { AppAvatar } from '../components/AppAvatar';

interface Props {
  overview: DashboardOverview | null;
  kanbanColumns: KanbanColumn[];
  onSelectApp: (appId: number) => void;
  onJumpToKanban: () => void;
  onJumpToApps: () => void;
}

export const OverviewPage: React.FC<Props> = ({
  overview,
  kanbanColumns,
  onSelectApp,
  onJumpToKanban,
  onJumpToApps,
}) => {
  if (!overview) {
    return (
      <div className="pd-card p-10 text-center text-[var(--text-muted)]">
        Ładowanie podsumowania...
      </div>
    );
  }

  const dailyChartData = overview.dailySeries.map((d) => ({
    date: formatDateShort(d.date),
    rawDate: d.date,
    Gry: Math.round(d.gamingSeconds / 60),
    Produktywność: Math.round(d.productivitySeconds / 60),
    Aplikacje: Math.round(d.appsSeconds / 60),
    Rozrywka: Math.round(d.entertainmentSeconds / 60),
    Inne: Math.round(d.otherSeconds / 60),
    totalSeconds: d.totalSeconds,
  }));

  const activeTasks = kanbanColumns
    .filter((_, idx) => idx < kanbanColumns.length - 1)
    .flatMap((col) => col.cards.map((c) => ({ ...c, colTitle: col.title, colColor: col.color })))
    .slice(0, 6);

  const tooltipStyle: React.CSSProperties = {
    background: 'var(--tooltip-bg)',
    border: '1px solid var(--tooltip-border)',
    borderRadius: 10,
    fontSize: 12,
    color: 'var(--text)',
    boxShadow: '0 8px 24px rgba(0,0,0,0.22)',
  };

  return (
    <div className="flex flex-col gap-4">
      {/* KPI Row */}
      <div className="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-3.5 tabular-nums">
        <div className="pd-card p-4 flex flex-col justify-between gap-2">
          <div className="flex items-center justify-between text-[var(--text-muted)] text-xs font-medium">
            <span>Łączny czas w okresie</span>
            <Clock className="w-4 h-4" style={{ color: 'var(--c1)' }} />
          </div>
          <div className="text-2xl font-bold text-[var(--text)] tracking-tight">
            {formatDuration(overview.totalSeconds)}
          </div>
          <div className="flex items-center gap-1.5 text-xs">
            {overview.deltaPercent !== null ? (
              <span
                className={`inline-flex items-center gap-0.5 font-semibold ${
                  overview.deltaPercent >= 0 ? 'text-emerald-500' : 'text-rose-500'
                }`}
              >
                {overview.deltaPercent >= 0 ? (
                  <ArrowUpRight className="w-3.5 h-3.5" />
                ) : (
                  <ArrowDownRight className="w-3.5 h-3.5" />
                )}
                {Math.abs(overview.deltaPercent).toFixed(0)}%
              </span>
            ) : (
              <span className="text-[var(--text-muted)]">—</span>
            )}
            <span className="text-[var(--text-muted)]">
              vs poprz. ({formatDuration(overview.previousPeriodSeconds)})
            </span>
          </div>
        </div>

        <div className="pd-card p-4 flex flex-col justify-between gap-2">
          <div className="flex items-center justify-between text-[var(--text-muted)] text-xs font-medium">
            <span>Średnia dzienna</span>
            <Flame className="w-4 h-4 text-amber-500" />
          </div>
          <div className="text-2xl font-bold text-[var(--text)] tracking-tight">
            {formatDuration(overview.dailyAverageSeconds)}
          </div>
          <div className="text-xs text-[var(--text-muted)]">
            Aktywnych dni:{' '}
            <span className="text-[var(--text-secondary)] font-semibold">{overview.activeDays}</span>
          </div>
        </div>

        <div className="pd-card p-4 flex flex-col justify-between gap-2">
          <div className="flex items-center justify-between text-[var(--text-muted)] text-xs font-medium">
            <span>Główna kategoria</span>
            <Layers
              className="w-4 h-4"
              style={{ color: overview.topCategoryColor ?? 'var(--c1)' }}
            />
          </div>
          <div className="text-lg font-bold text-[var(--text)] truncate">
            {overview.topCategoryName ?? 'Brak danych'}
          </div>
          <div className="text-xs text-[var(--text-muted)]">
            Czas:{' '}
            <span className="text-[var(--text-secondary)] font-semibold">
              {formatDuration(overview.topCategorySeconds)}
            </span>
          </div>
        </div>

        <div className="pd-card p-4 flex flex-col justify-between gap-2">
          <div className="flex items-center justify-between text-[var(--text-muted)] text-xs font-medium">
            <span>Najdłuższa sesja</span>
            <Trophy className="w-4 h-4 text-emerald-500" />
          </div>
          <div className="text-2xl font-bold text-[var(--text)] tracking-tight">
            {formatDuration(overview.longestSessionSeconds)}
          </div>
          <div className="text-xs text-[var(--text-muted)]">Bez przerwy AFK</div>
        </div>
      </div>

      {/* Main Charts Row */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-4">
        <div className="pd-card p-5 lg:col-span-2 flex flex-col gap-3">
          <div className="flex items-center justify-between flex-wrap gap-2">
            <div>
              <h3 className="text-[14.5px] font-semibold text-[var(--text)]">
                Aktywność dzień po dniu
              </h3>
              <p className="text-xs text-[var(--text-muted)]">
                Podział na Gry, Produktywność, Aplikacje i Rozrywkę
              </p>
            </div>
            <div className="flex items-center gap-3 text-[11px] text-[var(--text-secondary)]">
              <span className="flex items-center gap-1">
                <i className="w-2.5 h-2.5 rounded-sm bg-[#3b82f6] inline-block" /> Gry
              </span>
              <span className="flex items-center gap-1">
                <i className="w-2.5 h-2.5 rounded-sm bg-[#10b981] inline-block" /> Produktywność
              </span>
              <span className="flex items-center gap-1">
                <i className="w-2.5 h-2.5 rounded-sm bg-[#06b6d4] inline-block" /> Aplikacje
              </span>
              <span className="flex items-center gap-1">
                <i className="w-2.5 h-2.5 rounded-sm bg-[#f59e0b] inline-block" /> Rozrywka
              </span>
            </div>
          </div>

          <div className="h-[255px]">
            <ResponsiveContainer width="100%" height="100%">
              <BarChart data={dailyChartData} margin={{ top: 8, right: 6, left: -16, bottom: 0 }}>
                <CartesianGrid strokeDasharray="3 3" stroke="var(--chart-grid)" vertical={false} />
                <XAxis
                  dataKey="date"
                  tick={{ fill: 'var(--text-muted)', fontSize: 11 }}
                  axisLine={false}
                  tickLine={false}
                />
                <YAxis
                  tick={{ fill: 'var(--text-muted)', fontSize: 11 }}
                  axisLine={false}
                  tickLine={false}
                  unit="m"
                />
                <Tooltip
                  cursor={{ fill: 'var(--surface-hover)' }}
                  contentStyle={tooltipStyle}
                  labelStyle={{ color: 'var(--text-muted)', fontWeight: 600, marginBottom: 4 }}
                  itemStyle={{ color: 'var(--text)', fontWeight: 600 }}
                  formatter={(value: unknown, name: unknown) => [
                    formatDuration(Number(value) * 60),
                    String(name),
                  ]}
                />
                <Bar dataKey="Gry" stackId="a" fill="#3b82f6" />
                <Bar dataKey="Produktywność" stackId="a" fill="#10b981" />
                <Bar dataKey="Aplikacje" stackId="a" fill="#06b6d4" />
                <Bar dataKey="Rozrywka" stackId="a" fill="#f59e0b" />
                <Bar dataKey="Inne" stackId="a" fill="#64748b" radius={[4, 4, 0, 0]} />
              </BarChart>
            </ResponsiveContainer>
          </div>
        </div>

        <div className="pd-card p-5 flex flex-col gap-3">
          <div>
            <h3 className="text-[14.5px] font-semibold text-[var(--text)]">Podział na kategorie</h3>
            <p className="text-xs text-[var(--text-muted)]">Gry, praca, aplikacje, rozrywka</p>
          </div>

          {overview.byCategory.length === 0 ? (
            <div className="flex-1 flex items-center justify-center text-sm text-[var(--text-muted)]">
              Brak danych w wybranym zakresie
            </div>
          ) : (
            <>
              <div className="h-[170px]">
                <ResponsiveContainer width="100%" height="100%">
                  <PieChart>
                    <Pie
                      data={overview.byCategory}
                      dataKey="seconds"
                      nameKey="name"
                      cx="50%"
                      cy="50%"
                      innerRadius={52}
                      outerRadius={75}
                      paddingAngle={2}
                      stroke="none"
                    >
                      {overview.byCategory.map((c) => (
                        <Cell key={c.categoryId} fill={c.color} />
                      ))}
                    </Pie>
                    <Tooltip
                      contentStyle={tooltipStyle}
                      labelStyle={{ color: 'var(--text-muted)', fontWeight: 600 }}
                      itemStyle={{ color: 'var(--text)', fontWeight: 600 }}
                      formatter={(val: unknown) => formatDuration(Number(val))}
                    />
                  </PieChart>
                </ResponsiveContainer>
              </div>

              <div className="flex flex-col gap-2 max-h-[150px] overflow-y-auto pr-1 tabular-nums">
                {overview.byCategory.map((c) => (
                  <div key={c.categoryId} className="flex items-center justify-between text-xs">
                    <div className="flex items-center gap-2 min-w-0">
                      <span
                        className="w-2.5 h-2.5 rounded-full shrink-0"
                        style={{ background: c.color }}
                      />
                      <span className="text-[var(--text-secondary)] truncate">{c.name}</span>
                    </div>
                    <div className="flex items-center gap-2 shrink-0 ml-2">
                      <span className="font-semibold text-[var(--text)]">
                        {formatDuration(c.seconds)}
                      </span>
                      <span className="text-[var(--text-muted)] w-9 text-right">
                        {c.percentage.toFixed(0)}%
                      </span>
                    </div>
                  </div>
                ))}
              </div>
            </>
          )}
        </div>
      </div>

      {/* Bottom Row: Top Apps + Kanban Snapshot */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-4">
        <div className="pd-card p-5 lg:col-span-2 flex flex-col gap-3">
          <div className="flex items-center justify-between">
            <div>
              <h3 className="text-[14.5px] font-semibold text-[var(--text)]">
                Top gry i aplikacje
              </h3>
              <p className="text-xs text-[var(--text-muted)]">
                Czas w wybranym okresie oraz łączny czas od początku
              </p>
            </div>
            <button
              onClick={onJumpToApps}
              className="pd-btn text-xs font-medium px-3 py-1.5 rounded-lg cursor-pointer"
            >
              Zobacz wszystkie →
            </button>
          </div>

          {overview.topApps.length === 0 ? (
            <div className="py-10 text-center text-sm text-[var(--text-muted)]">
              Tracker właśnie zbiera dane — za chwilę pojawią się tu Twoje aplikacje i gry.
            </div>
          ) : (
            <div className="flex flex-col gap-1.5">
              {overview.topApps.slice(0, 7).map((app) => {
                const maxSec = overview.topApps[0]?.rangeSeconds || 1;
                const pct = Math.min(100, (app.rangeSeconds / maxSec) * 100);
                const badge = sourceBadgeMeta(app.source);
                return (
                  <button
                    key={app.appId}
                    onClick={() => onSelectApp(app.appId)}
                    className="w-full text-left p-2.5 rounded-lg hover:bg-[var(--surface-hover)] transition flex items-center gap-3 cursor-pointer"
                  >
                    <AppAvatar
                      name={app.displayName}
                      iconFile={app.iconFile}
                      coverFile={app.coverFile}
                      color={app.categoryColor}
                      size="md"
                    />
                    <div className="flex-1 min-w-0">
                      <div className="flex items-center justify-between gap-2">
                        <div className="flex items-center gap-2 min-w-0">
                          <span className="text-[13px] font-semibold text-[var(--text)] truncate">
                            {app.displayName}
                          </span>
                          <span
                            className="text-[10px] font-semibold px-1.5 py-0.5 rounded shrink-0"
                            style={{ background: badge.bg, color: badge.text }}
                          >
                            {badge.label}
                          </span>
                        </div>
                        <div className="text-right shrink-0 tabular-nums">
                          <span className="text-[13px] font-semibold text-[var(--text)]">
                            {formatDuration(app.rangeSeconds)}
                          </span>
                          <span className="text-[11px] text-[var(--text-muted)] ml-2">
                            (łącznie: {formatDuration(app.allTimeSeconds)})
                          </span>
                        </div>
                      </div>
                      <div className="h-1.5 w-full rounded-full bg-[var(--bar-track)] mt-1.5 overflow-hidden">
                        <div
                          className="h-full rounded-full transition-all"
                          style={{ width: `${pct}%`, background: app.categoryColor }}
                        />
                      </div>
                    </div>
                  </button>
                );
              })}
            </div>
          )}
        </div>

        <div className="pd-card p-5 flex flex-col gap-3">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-2">
              <KanbanSquare className="w-4 h-4" style={{ color: 'var(--c1)' }} />
              <h3 className="text-[14.5px] font-semibold text-[var(--text)]">Aktywne zadania</h3>
            </div>
            <button
              onClick={onJumpToKanban}
              className="text-xs font-medium text-[var(--text-muted)] hover:text-[var(--text)] cursor-pointer"
            >
              Tablica →
            </button>
          </div>

          {activeTasks.length === 0 ? (
            <div className="flex-1 flex flex-col items-center justify-center text-center py-8 gap-2">
              <CheckCircle2 className="w-7 h-7 text-emerald-500/70" />
              <div className="text-sm text-[var(--text-muted)]">Brak otwartych zadań</div>
              <button
                onClick={onJumpToKanban}
                className="text-xs px-3 py-1.5 rounded-lg accent-pill cursor-pointer mt-1 font-medium"
              >
                + Dodaj zadanie
              </button>
            </div>
          ) : (
            <div className="flex flex-col gap-2">
              {activeTasks.map((t) => {
                const doneSubs = t.subtasks.filter((s) => s.done).length;
                return (
                  <button
                    key={t.id}
                    onClick={onJumpToKanban}
                    className="text-left p-3 rounded-lg bg-[var(--surface-subtle)] hover:bg-[var(--surface-hover)] border border-[var(--border-subtle)] transition cursor-pointer"
                  >
                    <div className="flex items-center justify-between gap-2">
                      <span className="text-[13px] font-medium text-[var(--text)] truncate">
                        {t.title}
                      </span>
                      <span
                        className="text-[10px] px-1.5 py-0.5 rounded font-semibold shrink-0"
                        style={{ background: `${t.colColor}22`, color: t.colColor }}
                      >
                        {t.colTitle}
                      </span>
                    </div>
                    {t.subtasks.length > 0 && (
                      <div className="text-[11px] text-[var(--text-muted)] mt-1 tabular-nums">
                        Podzadania: {doneSubs}/{t.subtasks.length}
                      </div>
                    )}
                  </button>
                );
              })}
            </div>
          )}
        </div>
      </div>
    </div>
  );
};
