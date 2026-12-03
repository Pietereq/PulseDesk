import React, { useMemo, useState } from 'react';
import type { HeatmapDay } from '../types';
import { formatDateFull, formatDuration } from '../lib/format';

interface Props {
  days: HeatmapDay[];
  onSelectDay?: (date: string) => void;
  title?: string;
}

const MONTH_PL = ['Sty', 'Lut', 'Mar', 'Kwi', 'Maj', 'Cze', 'Lip', 'Sie', 'Wrz', 'Paź', 'Lis', 'Gru'];

export const ActivityHeatmap: React.FC<Props> = ({ days, onSelectDay, title }) => {
  const [hovered, setHovered] = useState<HeatmapDay | null>(null);

  const { weeks, monthMarkers } = useMemo(() => {
    if (days.length === 0)
      return {
        weeks: [] as (HeatmapDay | null)[][],
        monthMarkers: [] as { col: number; label: string }[],
      };

    const first = new Date(`${days[0].date}T00:00:00`);
    const jsDay = first.getDay();
    const monOffset = jsDay === 0 ? 6 : jsDay - 1;

    const cells: (HeatmapDay | null)[] = Array(monOffset).fill(null).concat(days);
    const cols: (HeatmapDay | null)[][] = [];
    for (let i = 0; i < cells.length; i += 7) {
      const slice = cells.slice(i, i + 7);
      while (slice.length < 7) slice.push(null);
      cols.push(slice);
    }

    const markers: { col: number; label: string }[] = [];
    let lastMonth = -1;
    cols.forEach((col, colIdx) => {
      const valid = col.find((c) => c !== null);
      if (valid) {
        const m = parseInt(valid.date.slice(5, 7), 10) - 1;
        if (m !== lastMonth) {
          markers.push({ col: colIdx, label: MONTH_PL[m] ?? '' });
          lastMonth = m;
        }
      }
    });

    return { weeks: cols, monthMarkers: markers };
  }, [days]);

  const cellStyle = (level: number): React.CSSProperties => {
    if (level === 0) return { background: 'var(--bar-track)' };
    if (level === 1) return { background: 'color-mix(in srgb, var(--c1) 26%, var(--surface))' };
    if (level === 2) return { background: 'color-mix(in srgb, var(--c1) 50%, var(--surface))' };
    if (level === 3) return { background: 'color-mix(in srgb, var(--c1) 75%, var(--surface))' };
    return { background: 'var(--c1)' };
  };

  return (
    <div className="pd-card p-5 flex flex-col gap-3">
      <div className="flex items-center justify-between flex-wrap gap-2">
        <div>
          <h3 className="text-[14.5px] font-semibold text-[var(--text)]">
            {title ?? 'Heat-mapa aktywności (ostatnie 12 miesięcy)'}
          </h3>
          <p className="text-[12px] text-[var(--text-muted)] mt-0.5 tabular-nums">
            {hovered
              ? `${formatDateFull(hovered.date)} — ${hovered.seconds > 0 ? formatDuration(hovered.seconds) : 'Brak aktywności'}`
              : 'Kliknij dowolny dzień, aby przejść do jego osi czasu'}
          </p>
        </div>

        <div className="flex items-center gap-1.5 text-[11px] text-[var(--text-muted)]">
          <span>Mniej</span>
          {[0, 1, 2, 3, 4].map((lv) => (
            <span key={lv} className="w-3 h-3 rounded-[3px] inline-block" style={cellStyle(lv)} />
          ))}
          <span>Więcej</span>
        </div>
      </div>

      <div className="overflow-x-auto pb-1">
        <div className="inline-flex flex-col gap-1 min-w-max">
          <div className="flex pl-7 text-[10px] text-[var(--text-muted)] relative h-4">
            {monthMarkers.map((m, idx) => (
              <span
                key={`${m.label}-${idx}`}
                className="absolute"
                style={{ left: `${28 + m.col * 15}px` }}
              >
                {m.label}
              </span>
            ))}
          </div>

          <div className="flex gap-1.5">
            <div className="flex flex-col justify-between text-[10px] text-[var(--text-muted)] pr-1 py-0.5 select-none">
              <span>Pn</span>
              <span>Śr</span>
              <span>Pt</span>
              <span>Nd</span>
            </div>

            <div className="flex gap-[3px]">
              {weeks.map((week, wi) => (
                <div key={wi} className="flex flex-col gap-[3px]">
                  {week.map((day, di) =>
                    day ? (
                      <button
                        key={day.date}
                        onMouseEnter={() => setHovered(day)}
                        onMouseLeave={() => setHovered(null)}
                        onClick={() => onSelectDay?.(day.date)}
                        className="w-[12px] h-[12px] rounded-[2.5px] transition-transform hover:scale-125 cursor-pointer"
                        style={cellStyle(day.level)}
                        title={`${day.date}: ${formatDuration(day.seconds)}`}
                      />
                    ) : (
                      <div key={`empty-${wi}-${di}`} className="w-[12px] h-[12px]" />
                    )
                  )}
                </div>
              ))}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
};
