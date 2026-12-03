import React from 'react';
import { CalendarDays } from 'lucide-react';
import { addDaysIso, startOfMonthIso, todayIso } from '../lib/format';

interface Props {
  startDate: string;
  endDate: string;
  onChange: (start: string, end: string) => void;
}

export const DateRangePicker: React.FC<Props> = ({ startDate, endDate, onChange }) => {
  const today = todayIso();

  const presets: { label: string; start: string; end: string }[] = [
    { label: 'Dzisiaj', start: today, end: today },
    { label: 'Wczoraj', start: addDaysIso(today, -1), end: addDaysIso(today, -1) },
    { label: '7 dni', start: addDaysIso(today, -6), end: today },
    { label: 'Ten miesiąc', start: startOfMonthIso(), end: today },
    { label: '30 dni', start: addDaysIso(today, -29), end: today },
    { label: 'Cały czas', start: '2020-01-01', end: today },
  ];

  return (
    <div className="flex flex-wrap items-center gap-2">
      <div className="flex items-center gap-0.5 p-1 rounded-lg bg-[var(--surface)] border border-[var(--border)]">
        {presets.map((p) => {
          const active = startDate === p.start && endDate === p.end;
          return (
            <button
              key={p.label}
              onClick={() => onChange(p.start, p.end)}
              className={`px-2.5 py-1 rounded-md text-[12px] font-medium transition cursor-pointer ${
                active
                  ? 'accent-pill font-semibold'
                  : 'text-[var(--text-muted)] hover:text-[var(--text)] hover:bg-[var(--surface-hover)] border border-transparent'
              }`}
            >
              {p.label}
            </button>
          );
        })}
      </div>

      <div className="flex items-center gap-2 px-2.5 py-1.5 rounded-lg bg-[var(--surface)] border border-[var(--border)] text-[12px]">
        <CalendarDays className="w-3.5 h-3.5 text-[var(--text-muted)] shrink-0" />
        <input
          type="date"
          value={startDate}
          max={today}
          onChange={(e) => {
            if (e.target.value) {
              const s = e.target.value;
              onChange(s, s > endDate ? s : endDate);
            }
          }}
          className="bg-transparent text-[var(--text)] font-medium tabular-nums outline-none cursor-pointer"
        />
        <span className="text-[var(--text-muted)]">→</span>
        <input
          type="date"
          value={endDate}
          max={today}
          onChange={(e) => {
            if (e.target.value) {
              const en = e.target.value;
              onChange(en < startDate ? en : startDate, en);
            }
          }}
          className="bg-transparent text-[var(--text)] font-medium tabular-nums outline-none cursor-pointer"
        />
      </div>
    </div>
  );
};
