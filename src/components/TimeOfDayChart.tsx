import React from 'react';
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
import { Moon, Sparkles, Sun, Sunrise, Sunset } from 'lucide-react';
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

export const TimeOfDayChart: React.FC<Props> = ({ data, compact = false }) => {
  if (!data) {
    return (
      <div className="glass-card p-6 text-center text-[#8b95b0] text-sm">
        Ładowanie analizy pór dnia...
      </div>
    );
  }

  const hourlyData = data.hourly.map((h) => ({
    ...h,
    minutes: Math.round(h.totalSeconds / 60),
    avgMinutes: Math.round(h.avgSecondsPerDay / 60),
  }));

  const weekdayData = data.weekdays.map((w) => ({
    ...w,
    minutes: Math.round(w.totalSeconds / 60),
  }));

  return (
    <div className="flex flex-col gap-4">
      {/* Insights strip */}
      <div className="glass-card p-4 flex flex-wrap items-center justify-between gap-3">
        <div className="flex items-center gap-2.5">
          <div className="w-8 h-8 rounded-xl accent-pill flex items-center justify-center">
            <Sparkles className="w-4 h-4" />
          </div>
          <div>
            <div className="text-[13px] font-bold text-white">Rytm i pory dnia</div>
            <div className="text-[12px] text-[#8b95b0]">
              {data.totalSeconds > 0 ? (
                <>
                  Szczyt aktywności:{' '}
                  <span className="text-white font-semibold">
                    {data.peakHour !== null ? `${String(data.peakHour).padStart(2, '0')}:00` : '—'}
                  </span>
                  {' • '}Najrzadziej:{' '}
                  <span className="text-white font-semibold">
                    {data.quietestHour !== null
                      ? `${String(data.quietestHour).padStart(2, '0')}:00`
                      : '—'}
                  </span>
                  {data.mostActiveWeekday && (
                    <>
                      {' • '}Najaktywniejszy dzień:{' '}
                      <span className="text-white font-semibold">{data.mostActiveWeekday}</span>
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
            <div key={p.key} className="glass-card p-4 flex flex-col gap-2">
              <div className="flex items-center justify-between">
                <span className="text-[12px] font-semibold text-[#c8d1e8] flex items-center gap-1.5">
                  <Icon className="w-3.5 h-3.5 text-[#8b95b0]" />
                  {p.label}
                </span>
                <span className="text-[11px] text-[#64748b]">{p.rangeLabel}</span>
              </div>
              <div className="flex items-baseline justify-between">
                <span className="text-[18px] font-bold text-white">{formatDuration(p.seconds)}</span>
                <span className="text-[12px] font-semibold" style={{ color: 'var(--c1)' }}>
                  {p.percentage.toFixed(0)}%
                </span>
              </div>
              <div className="h-1.5 w-full rounded-full bg-white/[0.06] overflow-hidden">
                <div
                  className="h-full rounded-full accent-bg transition-all duration-500"
                  style={{ width: `${Math.min(100, p.percentage)}%` }}
                />
              </div>
            </div>
          );
        })}
      </div>

      {/* Hourly + Weekday Charts */}
      <div className={`grid gap-4 ${compact ? 'grid-cols-1' : 'grid-cols-1 lg:grid-cols-3'}`}>
        <div className={`glass-card p-5 ${compact ? '' : 'lg:col-span-2'}`}>
          <div className="mb-3">
            <h4 className="text-[14px] font-bold text-white">Aktywność według godziny doby (00:00–23:00)</h4>
            <p className="text-[11.5px] text-[#8b95b0]">
              Łączny czas w minutach przypadający na każdą godzinę doby
            </p>
          </div>
          <div className="h-[220px]">
            <ResponsiveContainer width="100%" height="100%">
              <BarChart data={hourlyData} margin={{ top: 6, right: 6, left: -18, bottom: 0 }}>
                <CartesianGrid strokeDasharray="3 3" stroke="rgba(255,255,255,0.06)" vertical={false} />
                <XAxis
                  dataKey="label"
                  tick={{ fill: '#8b95b0', fontSize: 10 }}
                  interval={2}
                  axisLine={false}
                  tickLine={false}
                />
                <YAxis
                  tick={{ fill: '#8b95b0', fontSize: 10 }}
                  axisLine={false}
                  tickLine={false}
                  unit="m"
                />
                <Tooltip
                  cursor={{ fill: 'rgba(255,255,255,0.05)' }}
                  contentStyle={{
                    background: 'rgba(15, 20, 32, 0.96)',
                    border: '1px solid rgba(255,255,255,0.18)',
                    borderRadius: 12,
                    fontSize: 12,
                    color: '#eef2ff',
                    boxShadow: '0 10px 28px rgba(0,0,0,0.55)',
                  }}
                  labelStyle={{ color: '#9aa4bf', fontWeight: 600, marginBottom: 4 }}
                  itemStyle={{ color: '#eef2ff', fontWeight: 600 }}
                  formatter={(_val: unknown, _name: unknown, props: { payload?: { totalSeconds: number; avgSecondsPerDay: number } }) => {
                    const p = props.payload;
                    if (!p) return ['', ''];
                    return [
                      `${formatDuration(p.totalSeconds)} (śr. ${formatDuration(p.avgSecondsPerDay)}/dzień)`,
                      'Czas',
                    ];
                  }}
                />
                <Bar dataKey="minutes" radius={[5, 5, 0, 0]}>
                  {hourlyData.map((entry) => (
                    <Cell
                      key={entry.hour}
                      fill={entry.hour === data.peakHour ? 'var(--c1)' : 'color-mix(in srgb, var(--c1) 58%, var(--c2) 42%)'}
                      fillOpacity={entry.hour === data.peakHour ? 1 : 0.72}
                    />
                  ))}
                </Bar>
              </BarChart>
            </ResponsiveContainer>
          </div>
        </div>

        {!compact && (
          <div className="glass-card p-5">
            <div className="mb-3">
              <h4 className="text-[14px] font-bold text-white">Dni tygodnia</h4>
              <p className="text-[11.5px] text-[#8b95b0]">Kiedy korzystasz z komputera najczęściej</p>
            </div>
            <div className="h-[220px]">
              <ResponsiveContainer width="100%" height="100%">
                <BarChart data={weekdayData} margin={{ top: 6, right: 6, left: -18, bottom: 0 }}>
                  <CartesianGrid strokeDasharray="3 3" stroke="rgba(255,255,255,0.06)" vertical={false} />
                  <XAxis
                    dataKey="label"
                    tick={{ fill: '#8b95b0', fontSize: 11 }}
                    axisLine={false}
                    tickLine={false}
                  />
                  <YAxis
                    tick={{ fill: '#8b95b0', fontSize: 10 }}
                    axisLine={false}
                    tickLine={false}
                    unit="m"
                  />
                  <Tooltip
                    cursor={{ fill: 'rgba(255,255,255,0.05)' }}
                    contentStyle={{
                      background: 'rgba(15, 20, 32, 0.96)',
                      border: '1px solid rgba(255,255,255,0.18)',
                      borderRadius: 12,
                      fontSize: 12,
                      color: '#eef2ff',
                      boxShadow: '0 10px 28px rgba(0,0,0,0.55)',
                    }}
                    labelStyle={{ color: '#9aa4bf', fontWeight: 600, marginBottom: 4 }}
                    itemStyle={{ color: '#eef2ff', fontWeight: 600 }}
                    formatter={(_val: unknown, _name: unknown, props: { payload?: { totalSeconds: number } }) => [
                      formatDuration(props.payload?.totalSeconds ?? 0),
                      'Łącznie',
                    ]}
                  />
                  <Bar dataKey="minutes" fill="var(--c2)" radius={[6, 6, 0, 0]} />
                </BarChart>
              </ResponsiveContainer>
            </div>
          </div>
        )}
      </div>
    </div>
  );
};
