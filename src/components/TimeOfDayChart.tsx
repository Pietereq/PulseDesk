import React, { useMemo } from 'react';
import {
  Bar,
  BarChart,
  CartesianGrid,
  Cell,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from 'recharts';
import { Clock, Moon, Sun, Sunrise, Sunset } from 'lucide-react';
import type { TimeOfDayAnalytics } from '../types';
import { formatDuration } from '../lib/format';

interface Props {
  data: TimeOfDayAnalytics | null;
  compact?: boolean;
}

const PERIOD_ICONS: Record<string, React.ComponentType<{ className?: string }>> = {
  morning: Sunrise,
  afternoon: Sun,
  evening: Sunset,
  night: Moon,
};

export const TimeOfDayChart: React.FC<Props> = React.memo(({ data, compact = false }) => {
  const hourlyData = useMemo(
    () =>
      data
        ? data.hourly.map((h) => ({
            ...h,
            minutes: Math.round(h.totalSeconds / 60),
            avgMinutes: Math.round(h.avgSecondsPerDay / 60),
          }))
        : [],
    [data]
  );

  const weekdayData = useMemo(
    () =>
      data
        ? data.weekdays.map((w) => ({
            ...w,
            minutes: Math.round(w.totalSeconds / 60),
          }))
        : [],
    [data]
  );

  if (!data) {
    return (
      <div className="pd-card p-6 text-center text-[var(--text-muted)] text-sm">
        Ładowanie analizy pór dnia...
      </div>
    );
  }

  const tooltipStyle: React.CSSProperties = {
    background: 'var(--tooltip-bg)',
    border: '1px solid var(--tooltip-border)',
    borderRadius: 10,
    fontSize: 12,
    color: 'var(--text)',
    boxShadow: '0 8px 24px rgba(0,0,0,0.25)',
  };

  return (
    <div className="flex flex-col gap-4">
      <div className="pd-card p-4 flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-3">
          <div className="w-8 h-8 rounded-lg accent-pill flex items-center justify-center">
            <Clock className="w-4 h-4" style={{ color: 'var(--c1)' }} />
          </div>
          <div>
            <div className="text-[13px] font-semibold text-[var(--text)]">Rytm i pory dnia</div>
            <div className="text-[12px] text-[var(--text-muted)] tabular-nums">
              {data.totalSeconds > 0 ? (
                <>
                  Szczyt aktywności:{' '}
                  <span className="text-[var(--text)] font-semibold">
                    {data.peakHour !== null ? `${String(data.peakHour).padStart(2, '0')}:00` : '—'}
                  </span>
                  {' • '}Najrzadziej:{' '}
                  <span className="text-[var(--text)] font-semibold">
                    {data.quietestHour !== null
                      ? `${String(data.quietestHour).padStart(2, '0')}:00`
                      : '—'}
                  </span>
                  {data.mostActiveWeekday && (
                    <>
                      {' • '}Najaktywniejszy dzień:{' '}
                      <span className="text-[var(--text)] font-semibold">
                        {data.mostActiveWeekday}
                      </span>
                    </>
                  )}
                </>
              ) : (
                'Brak zapisanych sesji w wybranym okresie.'
              )}
            </div>
          </div>
        </div>
      </div>

      {/* 4 Day Periods */}
      <div className={`grid gap-3 ${compact ? 'grid-cols-2' : 'grid-cols-2 lg:grid-cols-4'}`}>
        {data.periods.map((p) => {
          const Icon = PERIOD_ICONS[p.key] ?? Sun;
          return (
            <div key={p.key} className="pd-card p-4 flex flex-col gap-2">
              <div className="flex items-center justify-between">
                <span className="text-[12px] font-medium text-[var(--text-secondary)] flex items-center gap-1.5">
                  <Icon className="w-3.5 h-3.5 text-[var(--text-muted)]" />
                  {p.label}
                </span>
                <span className="text-[11px] text-[var(--text-muted)] tabular-nums">
                  {p.rangeLabel}
                </span>
              </div>
              <div className="flex items-baseline justify-between tabular-nums">
                <span className="text-[18px] font-bold text-[var(--text)]">
                  {formatDuration(p.seconds)}
                </span>
                <span className="text-[12px] font-semibold" style={{ color: 'var(--c1)' }}>
                  {p.percentage.toFixed(0)}%
                </span>
              </div>
              <div className="h-1.5 w-full rounded-full bg-[var(--bar-track)] overflow-hidden">
                <div
                  className="h-full rounded-full accent-bg transition-all duration-300"
                  style={{ width: `${Math.min(100, p.percentage)}%` }}
                />
              </div>
            </div>
          );
        })}
      </div>

      {/* Hourly + Weekday Charts */}
      <div className={`grid gap-4 ${compact ? 'grid-cols-1' : 'grid-cols-1 lg:grid-cols-3'}`}>
        <div className={`pd-card p-5 ${compact ? '' : 'lg:col-span-2'}`}>
          <div className="mb-3">
            <h4 className="text-[14px] font-semibold text-[var(--text)]">
              Aktywność według godziny doby (00:00–23:00)
            </h4>
            <p className="text-[11.5px] text-[var(--text-muted)]">
              Łączny czas w minutach przypadający na każdą godzinę doby
            </p>
          </div>
          <div className="h-[220px]">
            <ResponsiveContainer width="100%" height="100%">
              <BarChart data={hourlyData} margin={{ top: 6, right: 6, left: -18, bottom: 0 }}>
                <CartesianGrid strokeDasharray="3 3" stroke="var(--chart-grid)" vertical={false} />
                <XAxis
                  dataKey="label"
                  tick={{ fill: 'var(--text-muted)', fontSize: 10 }}
                  interval={2}
                  axisLine={false}
                  tickLine={false}
                />
                <YAxis
                  tick={{ fill: 'var(--text-muted)', fontSize: 10 }}
                  axisLine={false}
                  tickLine={false}
                  unit="m"
                />
                <Tooltip
                  cursor={{ fill: 'var(--surface-hover)' }}
                  contentStyle={tooltipStyle}
                  labelStyle={{ color: 'var(--text-muted)', fontWeight: 600, marginBottom: 4 }}
                  itemStyle={{ color: 'var(--text)', fontWeight: 600 }}
                  formatter={(
                    _val: unknown,
                    _name: unknown,
                    props: { payload?: { totalSeconds: number; avgSecondsPerDay: number } }
                  ) => {
                    const p = props.payload;
                    if (!p) return ['', ''];
                    return [
                      `${formatDuration(p.totalSeconds)} (śr. ${formatDuration(p.avgSecondsPerDay)}/dzień)`,
                      'Czas',
                    ];
                  }}
                />
                <Bar dataKey="minutes" radius={[4, 4, 0, 0]} isAnimationActive={false}>
                  {hourlyData.map((entry) => (
                    <Cell
                      key={entry.hour}
                      fill="var(--c1)"
                      fillOpacity={entry.hour === data.peakHour ? 1 : 0.58}
                    />
                  ))}
                </Bar>
              </BarChart>
            </ResponsiveContainer>
          </div>
        </div>

        {!compact && (
          <div className="pd-card p-5">
            <div className="mb-3">
              <h4 className="text-[14px] font-semibold text-[var(--text)]">Dni tygodnia</h4>
              <p className="text-[11.5px] text-[var(--text-muted)]">
                Kiedy korzystasz z komputera najczęściej
              </p>
            </div>
            <div className="h-[220px]">
              <ResponsiveContainer width="100%" height="100%">
                <BarChart data={weekdayData} margin={{ top: 6, right: 6, left: -18, bottom: 0 }}>
                  <CartesianGrid strokeDasharray="3 3" stroke="var(--chart-grid)" vertical={false} />
                  <XAxis
                    dataKey="label"
                    tick={{ fill: 'var(--text-muted)', fontSize: 11 }}
                    axisLine={false}
                    tickLine={false}
                  />
                  <YAxis
                    tick={{ fill: 'var(--text-muted)', fontSize: 10 }}
                    axisLine={false}
                    tickLine={false}
                    unit="m"
                  />
                  <Tooltip
                    cursor={{ fill: 'var(--surface-hover)' }}
                    contentStyle={tooltipStyle}
                    labelStyle={{ color: 'var(--text-muted)', fontWeight: 600, marginBottom: 4 }}
                    itemStyle={{ color: 'var(--text)', fontWeight: 600 }}
                    formatter={(
                      _val: unknown,
                      _name: unknown,
                      props: { payload?: { totalSeconds: number } }
                    ) => [formatDuration(props.payload?.totalSeconds ?? 0), 'Łącznie']}
                  />
                  <Bar
                    dataKey="minutes"
                    fill="var(--c1)"
                    fillOpacity={0.82}
                    radius={[4, 4, 0, 0]}
                    isAnimationActive={false}
                  />
                </BarChart>
              </ResponsiveContainer>
            </div>
          </div>
        )}
      </div>
    </div>
  );
});
