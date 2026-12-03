import React, { useEffect, useState } from 'react';
import { ChevronLeft, ChevronRight } from 'lucide-react';
import { api } from '../lib/api';
import type { Category, SessionItem } from '../types';
import { addDaysIso, formatDateFull, todayIso } from '../lib/format';
import { DayTimeline } from '../components/DayTimeline';

interface Props {
  date: string;
  onChangeDate: (date: string) => void;
  categories: Category[];
  onSelectApp: (appId: number) => void;
  onDataChanged: () => void;
}

export const TimelinePage: React.FC<Props> = ({
  date,
  onChangeDate,
  categories,
  onSelectApp,
  onDataChanged,
}) => {
  const [sessions, setSessions] = useState<SessionItem[]>([]);
  const today = todayIso();

  const load = async () => {
    const res = await api.getDayTimeline(date);
    setSessions(res);
  };

  useEffect(() => {
    load();
  }, [date]);

  const handleChangeCategory = async (appId: number, categoryId: number) => {
    await api.setAppCategory(appId, categoryId);
    await load();
    onDataChanged();
  };

  return (
    <div className="flex flex-col gap-4">
      <div className="glass-card p-4 flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-base font-bold text-white capitalize">{formatDateFull(date)}</h2>
          <p className="text-xs text-[#8b95b0]">Przegląd wszystkich sesji godzina po godzinie</p>
        </div>

        <div className="flex items-center gap-2">
          <button
            onClick={() => onChangeDate(addDaysIso(date, -1))}
            className="p-2 rounded-xl bg-white/[0.05] hover:bg-white/[0.1] border border-white/10 cursor-pointer"
          >
            <ChevronLeft className="w-4 h-4" />
          </button>

          <input
            type="date"
            value={date}
            max={today}
            onChange={(e) => e.target.value && onChangeDate(e.target.value)}
            className="px-3 py-1.5 rounded-xl bg-white/[0.05] border border-white/10 text-xs text-white font-semibold outline-none cursor-pointer"
          />

          <button
            onClick={() => date < today && onChangeDate(addDaysIso(date, 1))}
            disabled={date >= today}
            className="p-2 rounded-xl bg-white/[0.05] hover:bg-white/[0.1] border border-white/10 disabled:opacity-40 cursor-pointer"
          >
            <ChevronRight className="w-4 h-4" />
          </button>

          {date !== today && (
            <button
              onClick={() => onChangeDate(today)}
              className="px-3 py-1.5 rounded-xl accent-pill text-xs font-semibold cursor-pointer"
            >
              Dzisiaj
            </button>
          )}
        </div>
      </div>

      <DayTimeline
        date={date}
        sessions={sessions}
        categories={categories}
        onChangeAppCategory={handleChangeCategory}
        onSelectApp={onSelectApp}
      />
    </div>
  );
};
