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
import {
  ArrowDownRight,
  ArrowUpRight,
  Brain,
  CheckCircle2,
  Clock,
  Flame,
  KanbanSquare,
  Plus,
  Sparkles,
  Target,
  Trophy,
} from 'lucide-react';
import { api } from '../lib/api';
import type { DashboardOverview, GoalItem, KanbanColumn } from '../types';
import { formatDateShort, formatDuration, sourceBadgeMeta } from '../lib/format';
import { AppAvatar } from '../components/AppAvatar';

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
        Ładowanie podsumowania...
      </div>
    );
  }

  const enabledGoals = goals.filter((g) => g.enabled);

  const handleQuickAddGoal = async () => {
    const label = gLabel.trim() || (gKind === 'min_daily' ? 'Nowy cel dzienny' : 'Nowy limit dzienny');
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
            <span>Focus Score (Skupienie)</span>
            <Brain
              className="w-4 h-4"
              style={{
                color:
                  overview.focusScore >= 65
                    ? '#10b981'
                    : overview.focusScore >= 35
                      ? '#f59e0b'
                      : 'var(--c1)',
              }}
            />
          </div>
          <div className="flex items-baseline gap-2">
            <span className="text-2xl font-bold text-[var(--text)] tracking-tight">
              {overview.focusScore}
              <span className="text-sm font-medium text-[var(--text-muted)]">/100</span>
            </span>
            {overview.productivityDeltaPercent !== null && (
              <span
                className={`text-xs font-semibold inline-flex items-center ${
                  overview.productivityDeltaPercent >= 0 ? 'text-emerald-500' : 'text-rose-500'
                }`}
              >
                {overview.productivityDeltaPercent >= 0 ? '+' : ''}
                {overview.productivityDeltaPercent.toFixed(0)}% prod.
              </span>
            )}
          </div>
          <div className="text-xs text-[var(--text-muted)] flex items-center justify-between gap-2">
            <span>Praca: {formatDuration(overview.productivitySeconds)}</span>
            <span className="font-semibold text-[var(--text-secondary)]">
              {overview.deepWorkBlocks} deep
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
            <span>Najdłuższa sesja</span>
            <Trophy className="w-4 h-4 text-emerald-500" />
          </div>
          <div className="text-2xl font-bold text-[var(--text)] tracking-tight">
            {formatDuration(overview.longestSessionSeconds)}
          </div>
          <div className="text-xs text-[var(--text-muted)] truncate">
            Top: <span className="text-[var(--text-secondary)] font-semibold">{overview.topCategoryName ?? 'Brak danych'}</span>
          </div>
        </div>
      </div>

      {/* Smart Insights Strip */}
      {overview.insights && overview.insights.length > 0 && (
        <div className="pd-card px-4 py-3 flex flex-wrap items-center gap-x-6 gap-y-2 text-xs">
          <span className="inline-flex items-center gap-1.5 font-semibold text-[var(--text)] shrink-0">
            <Sparkles className="w-3.5 h-3.5" style={{ color: 'var(--c1)' }} />
            Wnioski z okresu:
          </span>
          <div className="flex flex-wrap items-center gap-x-5 gap-y-1 text-[var(--text-secondary)]">
            {overview.insights.map((ins, i) => (
              <span key={i} className="inline-flex items-center gap-1.5">
                <span className="w-1.5 h-1.5 rounded-full bg-[var(--c1)] opacity-75" />
                {ins}
              </span>
            ))}
          </div>
        </div>
      )}

      {/* Daily Goals & Limits Row */}
      <div className="pd-card p-4 flex flex-col gap-3">
        <div className="flex items-center justify-between flex-wrap gap-2">
          <div className="flex items-center gap-2">
            <Target className="w-4 h-4" style={{ color: 'var(--c1)' }} />
            <h3 className="text-[14px] font-semibold text-[var(--text)]">
              Dzienne cele, limity i passy (Streaks)
            </h3>
          </div>
          <div className="flex items-center gap-2">
            <button
              onClick={() => setAddingGoal((v) => !v)}
              className="pd-btn px-2.5 py-1 rounded-lg text-xs font-medium inline-flex items-center gap-1 cursor-pointer"
            >
              <Plus className="w-3.5 h-3.5" />
              Dodaj cel / limit
            </button>
            <button
              onClick={onJumpToSettings}
              className="text-xs text-[var(--text-muted)] hover:text-[var(--text)] cursor-pointer"
            >
              Zarządzaj →
            </button>
          </div>
        </div>

        {addingGoal && (
          <div className="p-3 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border)] flex flex-wrap items-center gap-2 text-xs">
            <input
              value={gLabel}
              onChange={(e) => setGLabel(e.target.value)}
              placeholder="Nazwa (np. Min. 2h kodowania)"
              className="pd-input px-2.5 py-1.5 rounded-lg flex-1 min-w-[160px]"
            />
            <select
              value={gTargetKey}
              onChange={(e) => setGTargetKey(e.target.value)}
              className="pd-input px-2.5 py-1.5 rounded-lg"
            >
              <option value="productivity">Produktywność</option>
              <option value="gaming">Gry</option>
              <option value="entertainment">Rozrywka</option>
              <option value="apps">Aplikacje</option>
            </select>
            <select
              value={gKind}
              onChange={(e) => setGKind(e.target.value as 'min_daily' | 'max_daily')}
              className="pd-input px-2.5 py-1.5 rounded-lg"
            >
              <option value="min_daily">Minimum dziennie</option>
              <option value="max_daily">Limit (maksimum)</option>
            </select>
            <div className="flex items-center gap-1">
              <input
                type="number"
                min={5}
                max={720}
                value={gMins}
                onChange={(e) => setGMins(Number(e.target.value) || 30)}
                className="pd-input w-20 px-2.5 py-1.5 rounded-lg tabular-nums"
              />
              <span className="text-[var(--text-muted)]">min</span>
            </div>
            <button
              onClick={handleQuickAddGoal}
              className="px-3 py-1.5 rounded-lg accent-bg text-white font-semibold cursor-pointer"
            >
              Zapisz
            </button>
          </div>
        )}

        {enabledGoals.length === 0 ? (
          <div className="text-xs text-[var(--text-muted)] py-1">
            Brak aktywnych celów dziennych. Dodaj pierwszy cel (np. min. 2h pracy lub limit 2h rozrywki).
          </div>
        ) : (
          <div className="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-3 tabular-nums">
            {enabledGoals.map((g) => {
              const targetSec = g.minutesPerDay * 60;
              const pct = Math.min(100, g.progressPercent);
              const barColor =
                g.status === 'exceeded'
                  ? '#ef4444'
                  : g.status === 'warning'
                    ? '#f59e0b'
                    : g.status === 'achieved'
                      ? '#10b981'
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
              return (
                <div
                  key={g.id}
                  className="p-3 rounded-lg bg-[var(--surface-subtle)] border border-[var(--border-subtle)] flex flex-col gap-2"
                >
                  <div className="flex items-center justify-between gap-2">
                    <span className="text-[12.5px] font-semibold text-[var(--text)] truncate">
                      {g.label}
                    </span>
                    <span
                      className="text-[10px] font-semibold px-1.5 py-0.5 rounded shrink-0"
                      style={{ background: `${barColor}22`, color: barColor }}
                    >
                      {statusLabel}
                    </span>
                  </div>
                  <div className="flex items-center justify-between text-[11.5px]">
                    <span className="text-[var(--text-secondary)]">
                      <strong className="text-[var(--text)]">{formatDuration(g.todaySeconds)}</strong> /{' '}
                      {formatDuration(targetSec)}
                    </span>
                    {g.streakDays > 0 && (
                      <span className="inline-flex items-center gap-1 text-amber-500 font-semibold text-[11px]">
                        <Flame className="w-3 h-3" />
                        {g.streakDays} {g.streakDays === 1 ? 'dzień' : 'dni'}
                      </span>
                    )}
                  </div>
                  <div className="h-1.5 w-full rounded-full bg-[var(--bar-track)] overflow-hidden">
                    <div
                      className="h-full rounded-full transition-all"
                      style={{ width: `${pct}%`, background: barColor }}
                    />
                  </div>
                </div>
              );
            })}
          </div>
        )}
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
                <Bar dataKey="Gry" stackId="a" fill="#3b82f6" isAnimationActive={false} />
                <Bar dataKey="Produktywność" stackId="a" fill="#10b981" isAnimationActive={false} />
                <Bar dataKey="Aplikacje" stackId="a" fill="#06b6d4" isAnimationActive={false} />
                <Bar dataKey="Rozrywka" stackId="a" fill="#f59e0b" isAnimationActive={false} />
                <Bar dataKey="Inne" stackId="a" fill="#64748b" radius={[4, 4, 0, 0]} isAnimationActive={false} />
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
                      isAnimationActive={false}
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
});
