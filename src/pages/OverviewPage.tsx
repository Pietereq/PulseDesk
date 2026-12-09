import React, { useMemo, useState } from 'react';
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
import { CheckCircle2, Plus } from 'lucide-react';
import { api } from '../lib/api';
import type { DashboardOverview, GoalItem, KanbanColumn } from '../types';
import { formatDateShort, formatDuration, sourceBadgeMeta } from '../lib/format';
import { AppAvatar } from '../components/AppAvatar';

const plural = (n: number, one: string, few: string, many: string) => {
  if (n === 1) return one;
  const m10 = n % 10;
  const m100 = n % 100;
  return m10 >= 2 && m10 <= 4 && (m100 < 12 || m100 > 14) ? few : many;
};

const Delta: React.FC<{ value: number | null }> = ({ value }) =>
  value === null ? null : (
    <span style={{ color: value >= 0 ? 'var(--pos)' : 'var(--neg)' }}>
      {value >= 0 ? '+' : '−'}
      {Math.abs(value).toFixed(0)}%
    </span>
  );

interface Props {
  overview: DashboardOverview | null;
  goals: GoalItem[];
  kanbanColumns: KanbanColumn[];
  onSelectApp: (appId: number) => void;
  onJumpToKanban: () => void;
  onJumpToApps: () => void;
  onJumpToSettings: () => void;
  onGoalsChanged: () => Promise<void>;
}

export const OverviewPage: React.FC<Props> = React.memo(({
  overview,
  goals,
  kanbanColumns,
  onSelectApp,
  onJumpToKanban,
  onJumpToApps,
  onJumpToSettings,
  onGoalsChanged,
}) => {
  const [addingGoal, setAddingGoal] = useState(false);
  const [gLabel, setGLabel] = useState('');
  const [gTargetKey, setGTargetKey] = useState('productivity');
  const [gKind, setGKind] = useState<'min_daily' | 'max_daily'>('min_daily');
  const [gMins, setGMins] = useState(120);

  const dailyChartData = useMemo(
    () =>
      overview
        ? overview.dailySeries.map((d) => ({
            date: formatDateShort(d.date),
            rawDate: d.date,
            Gry: Math.round(d.gamingSeconds / 60),
            Produktywność: Math.round(d.productivitySeconds / 60),
            Aplikacje: Math.round(d.appsSeconds / 60),
            Rozrywka: Math.round(d.entertainmentSeconds / 60),
            Inne: Math.round(d.otherSeconds / 60),
            totalSeconds: d.totalSeconds,
          }))
        : [],
    [overview]
  );

  if (!overview) {
    return (
      <div className="pd-card p-10 text-center text-[var(--text-muted)]">
        Ładowanie podsumowania…
      </div>
    );
  }

  const enabledGoals = goals.filter((g) => g.enabled);

  const handleQuickAddGoal = async () => {
    const label = gLabel.trim() || (gKind === 'min_daily' ? 'Nowy cel' : 'Nowy limit');
    await api.upsertGoal({
      targetType: 'group',
      targetKey: gTargetKey,
      label,
      goalKind: gKind,
      minutesPerDay: gMins,
      enabled: true,
      notifyOnReach: gKind === 'max_daily',
    });
    setGLabel('');
    setAddingGoal(false);
    await onGoalsChanged();
  };

  const activeTasks = kanbanColumns
    .filter((_, idx) => idx < kanbanColumns.length - 1)
    .flatMap((col) => col.cards.map((c) => ({ ...c, colTitle: col.title, colColor: col.color })))
    .slice(0, 6);

  const tooltipStyle: React.CSSProperties = {
    background: 'var(--tooltip-bg)',
    border: '1px solid var(--tooltip-border)',
    borderRadius: 8,
    fontSize: 12,
    color: 'var(--text)',
    boxShadow: '0 8px 24px rgba(0,0,0,0.22)',
  };

  const kpiLabel = 'text-[12px] text-[var(--text-muted)]';
  const kpiValue = 'font-mono text-[24px] font-normal leading-tight text-[var(--text)]';
  const kpiSub = 'text-[12px] text-[var(--text-muted)] truncate';
  const cardTitle = 'text-[14px] font-medium text-[var(--text)]';
  const cardSub = 'text-[12px] text-[var(--text-muted)] mt-0.5';
  const quietLink = 'text-[12px] text-[var(--text-muted)] hover:text-[var(--text)] transition-colors cursor-pointer';

  const series = [
    { key: 'Produktywność', color: 'var(--c1)' },
    { key: 'Gry', color: 'var(--chart-n1)' },
    { key: 'Aplikacje', color: 'var(--chart-n2)' },
    { key: 'Rozrywka', color: 'var(--chart-n3)' },
    { key: 'Inne', color: 'var(--chart-n4)' },
  ];

  return (
    <div className="flex flex-col gap-3 tabular-nums">
      {/* KPI row */}
      <div className="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-3">
        <div className="pd-card px-5 py-4 flex flex-col gap-2">
          <span className={kpiLabel}>Łączny czas</span>
          <span className={kpiValue}>{formatDuration(overview.totalSeconds)}</span>
          <span className={kpiSub}>
            {overview.deltaPercent !== null ? (
              <>
                <Delta value={overview.deltaPercent} /> vs poprzedni okres
              </>
            ) : (
              <>Poprzedni okres: {formatDuration(overview.previousPeriodSeconds)}</>
            )}
          </span>
        </div>

        <div className="pd-card px-5 py-4 flex flex-col gap-2">
          <span className={kpiLabel}>Skupienie</span>
          <span className={kpiValue}>
            {overview.focusScore}
            <span className="text-[13px] text-[var(--text-muted)]">/100</span>
          </span>
          <span className={kpiSub}>
            {overview.deepWorkBlocks}{' '}
            {plural(overview.deepWorkBlocks, 'blok', 'bloki', 'bloków')} głębokiej pracy
            {overview.productivityDeltaPercent !== null && (
              <>
                {' · praca '}
                <Delta value={overview.productivityDeltaPercent} />
              </>
            )}
          </span>
        </div>

        <div className="pd-card px-5 py-4 flex flex-col gap-2">
          <span className={kpiLabel}>Średnio dziennie</span>
          <span className={kpiValue}>{formatDuration(overview.dailyAverageSeconds)}</span>
          <span className={kpiSub}>
            {overview.activeDays} {plural(overview.activeDays, 'aktywny dzień', 'aktywne dni', 'aktywnych dni')}
          </span>
        </div>

        <div className="pd-card px-5 py-4 flex flex-col gap-2">
          <span className={kpiLabel}>Najdłuższa sesja</span>
          <span className={kpiValue}>{formatDuration(overview.longestSessionSeconds)}</span>
          <span className={kpiSub}>Najwięcej czasu: {overview.topCategoryName ?? 'brak danych'}</span>
        </div>
      </div>

      {/* Insights */}
      {overview.insights && overview.insights.length > 0 && (
        <div className="flex flex-wrap items-baseline gap-x-6 gap-y-1 px-1 py-1 text-[12px] text-[var(--text-secondary)]">
          <span className="text-[var(--text-muted)] shrink-0">Wnioski</span>
          {overview.insights.map((ins, i) => (
            <span key={i}>{ins.replace(/[.!]+$/, '')}</span>
          ))}
        </div>
      )}

      {/* Goals */}
      <div className="pd-card p-5 flex flex-col gap-4">
        <div className="flex items-center justify-between flex-wrap gap-2">
          <h3 className={cardTitle}>Cele na dziś</h3>
          <div className="flex items-center gap-4">
            <button
              onClick={() => setAddingGoal((v) => !v)}
              className={`${quietLink} inline-flex items-center gap-1`}
            >
              <Plus className="w-3.5 h-3.5" strokeWidth={1.5} />
              Dodaj cel
            </button>
            <button onClick={onJumpToSettings} className={quietLink}>
              Zarządzaj
            </button>
          </div>
        </div>

        {addingGoal && (
          <div className="p-3 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border-subtle)] flex flex-wrap items-center gap-2 text-[12px]">
            <input
              value={gLabel}
              onChange={(e) => setGLabel(e.target.value)}
              placeholder="Min. 2 h kodowania"
              className="pd-input h-8 px-2.5 rounded-lg flex-1 min-w-[160px]"
            />
            <select
              value={gTargetKey}
              onChange={(e) => setGTargetKey(e.target.value)}
              className="pd-input h-8 px-2.5 rounded-lg"
            >
              <option value="productivity">Produktywność</option>
              <option value="gaming">Gry</option>
              <option value="entertainment">Rozrywka</option>
              <option value="apps">Aplikacje</option>
            </select>
            <select
              value={gKind}
              onChange={(e) => setGKind(e.target.value as 'min_daily' | 'max_daily')}
              className="pd-input h-8 px-2.5 rounded-lg"
            >
              <option value="min_daily">Minimum dziennie</option>
              <option value="max_daily">Limit dzienny</option>
            </select>
            <div className="flex items-center gap-1">
              <input
                type="number"
                min={5}
                max={720}
                value={gMins}
                onChange={(e) => setGMins(Number(e.target.value) || 30)}
                className="pd-input h-8 w-20 px-2.5 rounded-lg font-mono"
              />
              <span className="text-[var(--text-muted)]">min</span>
            </div>
            <button
              onClick={handleQuickAddGoal}
              className="h-8 px-3 rounded-lg accent-bg font-medium cursor-pointer"
            >
              Zapisz
            </button>
          </div>
        )}

        {enabledGoals.length === 0 ? (
          <div className="text-[13px] text-[var(--text-muted)]">
            Nie masz jeszcze celów. Dodaj na przykład minimum 2 h pracy albo limit 2 h rozrywki.
          </div>
        ) : (
          <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-x-6 gap-y-5">
            {enabledGoals.map((g) => {
              const targetSec = g.minutesPerDay * 60;
              const pct = Math.min(100, g.progressPercent);
              const tone =
                g.status === 'exceeded'
                  ? 'var(--neg)'
                  : g.status === 'warning'
                    ? 'var(--warn)'
                    : g.goalKind === 'max_daily'
                      ? 'var(--chart-n1)'
                      : 'var(--c1)';
              const statusLabel =
                g.status === 'exceeded'
                  ? 'Przekroczony'
                  : g.status === 'warning'
                    ? 'Blisko limitu'
                    : g.status === 'achieved'
                      ? 'Zaliczone'
                      : g.goalKind === 'max_daily'
                        ? 'W limicie'
                        : 'W trakcie';
              const statusColor =
                g.status === 'exceeded' ? 'var(--neg)' : g.status === 'warning' ? 'var(--warn)' : 'var(--text-muted)';
              return (
                <div key={g.id} className="flex flex-col gap-2 min-w-0">
                  <div className="flex items-center justify-between gap-2">
                    <span className="text-[13px] text-[var(--text)] truncate">{g.label}</span>
                    <span className="text-[12px] shrink-0" style={{ color: statusColor }}>
                      {statusLabel}
                    </span>
                  </div>
                  <div className="flex items-center justify-between text-[12px] font-mono">
                    <span className="text-[var(--text-secondary)]">
                      {formatDuration(g.todaySeconds)}
                      <span className="text-[var(--text-muted)]"> / {formatDuration(targetSec)}</span>
                    </span>
                    {g.streakDays > 0 && (
                      <span className="text-[var(--text-muted)]">
                        {g.streakDays} {plural(g.streakDays, 'dzień', 'dni', 'dni')} z rzędu
                      </span>
                    )}
                  </div>
                  <div className="h-1 w-full rounded-full bg-[var(--bar-track)] overflow-hidden">
                    <div className="h-full rounded-full" style={{ width: `${pct}%`, background: tone }} />
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </div>

      {/* Main charts */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-3">
        <div className="pd-card p-5 lg:col-span-2 flex flex-col gap-4">
          <div className="flex items-start justify-between flex-wrap gap-3">
            <div>
              <h3 className={cardTitle}>Aktywność dzień po dniu</h3>
              <p className={cardSub}>Praca na tle reszty czasu</p>
            </div>
            <div className="flex items-center gap-4 text-[12px] text-[var(--text-secondary)]">
              {series.slice(0, 4).map((s) => (
                <span key={s.key} className="flex items-center gap-1.5">
                  <i className="w-2 h-2 rounded-[2px] inline-block" style={{ background: s.color }} />
                  {s.key}
                </span>
              ))}
            </div>
          </div>

          <div className="flex-1 min-h-[256px]">
            <ResponsiveContainer width="100%" height="100%">
              <BarChart data={dailyChartData} margin={{ top: 8, right: 4, left: -16, bottom: 0 }}>
                <CartesianGrid stroke="var(--chart-grid)" vertical={false} />
                <XAxis
                  dataKey="date"
                  tick={{ fill: 'var(--text-muted)', fontSize: 11 }}
                  axisLine={false}
                  tickLine={false}
                />
                <YAxis
                  tick={{ fill: 'var(--text-muted)', fontSize: 11, fontFamily: 'var(--font-mono)' }}
                  axisLine={false}
                  tickLine={false}
                  unit="m"
                />
                <Tooltip
                  cursor={{ fill: 'var(--surface-hover)' }}
                  contentStyle={tooltipStyle}
                  labelStyle={{ color: 'var(--text-muted)', marginBottom: 4 }}
                  itemStyle={{ color: 'var(--text)' }}
                  formatter={(value: unknown, name: unknown) => [
                    formatDuration(Number(value) * 60),
                    String(name),
                  ]}
                />
                {series.map((s, i) => (
                  <Bar
                    key={s.key}
                    dataKey={s.key}
                    stackId="a"
                    fill={s.color}
                    maxBarSize={36}
                    radius={i === series.length - 1 ? [4, 4, 0, 0] : undefined}
                    isAnimationActive={false}
                  />
                ))}
              </BarChart>
            </ResponsiveContainer>
          </div>
        </div>

        <div className="pd-card p-5 flex flex-col gap-4">
          <div>
            <h3 className={cardTitle}>Kategorie</h3>
            <p className={cardSub}>Udział w okresie</p>
          </div>

          {overview.byCategory.length === 0 ? (
            <div className="flex-1 flex items-center justify-center text-[13px] text-[var(--text-muted)]">
              Brak danych w wybranym okresie
            </div>
          ) : (
            <>
              <div className="h-[168px]">
                <ResponsiveContainer width="100%" height="100%">
                  <PieChart>
                    <Pie
                      data={overview.byCategory}
                      dataKey="seconds"
                      nameKey="name"
                      cx="50%"
                      cy="50%"
                      innerRadius={56}
                      outerRadius={76}
                      paddingAngle={0}
                      stroke="var(--surface)"
                      strokeWidth={2}
                      isAnimationActive={false}
                    >
                      {overview.byCategory.map((c) => (
                        <Cell key={c.categoryId} fill={c.color} />
                      ))}
                    </Pie>
                    <Tooltip
                      contentStyle={tooltipStyle}
                      labelStyle={{ color: 'var(--text-muted)' }}
                      itemStyle={{ color: 'var(--text)' }}
                      formatter={(val: unknown) => formatDuration(Number(val))}
                    />
                  </PieChart>
                </ResponsiveContainer>
              </div>

              <div className="flex flex-col gap-2">
                {overview.byCategory.map((c) => (
                  <div key={c.categoryId} className="flex items-center justify-between text-[13px]">
                    <div className="flex items-center gap-2 min-w-0">
                      <span className="w-2 h-2 rounded-full shrink-0" style={{ background: c.color }} />
                      <span className="text-[var(--text-secondary)] truncate">{c.name}</span>
                    </div>
                    <div className="flex items-center shrink-0 ml-2 font-mono">
                      <span className="text-[var(--text)]">{formatDuration(c.seconds)}</span>
                      <span className="text-[var(--text-muted)] w-10 text-right">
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

      {/* Top apps and tasks */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-3">
        <div className="pd-card p-5 lg:col-span-2 flex flex-col gap-3">
          <div className="flex items-center justify-between">
            <div>
              <h3 className={cardTitle}>Najczęściej używane</h3>
              <p className={cardSub}>Czas w okresie i łącznie od początku</p>
            </div>
            <button onClick={onJumpToApps} className={quietLink}>
              Wszystkie aplikacje
            </button>
          </div>

          {overview.topApps.length === 0 ? (
            <div className="py-10 text-center text-[13px] text-[var(--text-muted)]">
              Tracker zbiera dane. Twoje aplikacje i gry pojawią się tu za chwilę.
            </div>
          ) : (
            <div className="flex flex-col">
              {overview.topApps.slice(0, 7).map((app, i) => {
                const maxSec = overview.topApps[0]?.rangeSeconds || 1;
                const pct = Math.min(100, (app.rangeSeconds / maxSec) * 100);
                const badge = sourceBadgeMeta(app.source);
                return (
                  <button
                    key={app.appId}
                    onClick={() => onSelectApp(app.appId)}
                    className={`w-full text-left px-2 -mx-2 h-12 rounded-lg hover:bg-[var(--surface-hover)] transition-colors flex items-center gap-3 cursor-pointer ${
                      i > 0 ? 'border-t border-[var(--border-subtle)]' : ''
                    }`}
                  >
                    <AppAvatar
                      name={app.displayName}
                      iconFile={app.iconFile}
                      coverFile={app.coverFile}
                      color={app.categoryColor}
                      size="md"
                    />
                    <div className="w-[34%] min-w-0">
                      <div className="text-[13px] text-[var(--text)] truncate">{app.displayName}</div>
                      <div className="text-[12px] text-[var(--text-muted)] truncate">{badge.label}</div>
                    </div>
                    <div className="flex-1 h-1 rounded-full bg-[var(--bar-track)] overflow-hidden">
                      <div className="h-full rounded-full" style={{ width: `${pct}%`, background: 'var(--chart-n1)' }} />
                    </div>
                    <div className="w-[120px] text-right shrink-0 font-mono">
                      <div className="text-[13px] text-[var(--text)]">{formatDuration(app.rangeSeconds)}</div>
                      <div className="text-[11px] text-[var(--text-muted)]">
                        łącznie {formatDuration(app.allTimeSeconds)}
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
            <h3 className={cardTitle}>Otwarte zadania</h3>
            <button onClick={onJumpToKanban} className={quietLink}>
              Tablica
            </button>
          </div>

          {activeTasks.length === 0 ? (
            <div className="flex-1 flex flex-col items-center justify-center text-center py-8 gap-2">
              <CheckCircle2 className="w-6 h-6 text-[var(--text-muted)]" strokeWidth={1.5} />
              <div className="text-[13px] text-[var(--text-muted)]">Brak otwartych zadań</div>
              <button
                onClick={onJumpToKanban}
                className="pd-btn h-8 px-3 rounded-lg text-[12px] cursor-pointer mt-1"
              >
                Dodaj zadanie
              </button>
            </div>
          ) : (
            <div className="flex flex-col">
              {activeTasks.map((t, i) => {
                const doneSubs = t.subtasks.filter((s) => s.done).length;
                return (
                  <button
                    key={t.id}
                    onClick={onJumpToKanban}
                    className={`text-left px-2 -mx-2 py-2.5 rounded-lg hover:bg-[var(--surface-hover)] transition-colors cursor-pointer ${
                      i > 0 ? 'border-t border-[var(--border-subtle)]' : ''
                    }`}
                  >
                    <div className="text-[13px] text-[var(--text)] truncate">{t.title}</div>
                    <div className="flex items-center justify-between text-[12px] text-[var(--text-muted)] mt-0.5">
                      <span className="truncate">{t.colTitle}</span>
                      {t.subtasks.length > 0 && (
                        <span className="font-mono shrink-0 ml-2">
                          {doneSubs}/{t.subtasks.length} podzadań
                        </span>
                      )}
                    </div>
                  </button>
                );
              })}
            </div>
          )}
        </div>
      </div>
    </div>
  );
});
