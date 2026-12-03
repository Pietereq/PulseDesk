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
      {/* Quick Presets */}
      <div className="flex items-center gap-1 p-1 rounded-xl bg-white/[0.04] border border-white/[0.08]">
        {presets.map((p) => {
          const active = startDate === p.start && endDate === p.end;
          return (
            <button
              key={p.label}
              onClick={() => onChange(p.start, p.end)}
              className={`px-2.5 py-1.5 rounded-lg text-[12px] font-semibold transition cursor-pointer ${
                active
                  ? 'accent-pill'
                  : 'text-[#9aa4bf] hover:text-white hover:bg-white/[0.06] border border-transparent'
              }`}
            >
              {p.label}
            </button>
          );
        })}
      </div>

      {/* Custom Calendar Od -> Do */}
      <div className="flex items-center gap-2 px-3 py-1.5 rounded-xl bg-white/[0.04] border border-white/[0.08] text-[12px]">
        <CalendarDays className="w-3.5 h-3.5 text-[#8b95b0] shrink-0" />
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
          className="bg-transparent text-[#eef2ff] font-medium outline-none cursor-pointer"
        />
        <span className="text-[#64748b]">→</span>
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
          className="bg-transparent text-[#eef2ff] font-medium outline-none cursor-pointer"
        />
      </div>
    </div>
  );
};
