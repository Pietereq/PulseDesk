import React from 'react';
import {
  Activity,
  BarChart3,
  Clock,
  Gamepad2,
  KanbanSquare,
  LayoutDashboard,
  Pause,
  Play,
  Settings,
  Sparkles,
} from 'lucide-react';
import type { LiveStatus, NavTab } from '../types';
import { formatDuration } from '../lib/format';

interface Props {
  activeTab: NavTab;
  onSelectTab: (tab: NavTab) => void;
  liveStatus: LiveStatus | null;
  onTogglePause: () => void;
}

const NAV_ITEMS: { id: NavTab; label: string; icon: React.ComponentType<{ className?: string }> }[] = [
  { id: 'overview', label: 'Przegląd', icon: LayoutDashboard },
  { id: 'timeline', label: 'Oś czasu', icon: Clock },
  { id: 'analytics', label: 'Statystyki i pory dnia', icon: BarChart3 },
  { id: 'apps', label: 'Gry i aplikacje', icon: Gamepad2 },
  { id: 'kanban', label: 'Tablica zadań', icon: KanbanSquare },
  { id: 'settings', label: 'Ustawienia', icon: Settings },
];

export const Sidebar: React.FC<Props> = ({
  activeTab,
  onSelectTab,
  liveStatus,
  onTogglePause,
}) => {
  const isPaused = liveStatus?.trackingPaused ?? false;
  const isAfk = liveStatus?.isAfk ?? false;

  return (
    <aside className="w-[248px] shrink-0 h-full flex flex-col justify-between p-4 border-r border-white/[0.07] bg-[#0b0e16]/80 backdrop-blur-xl z-10">
      <div>
        {/* Brand */}
        <div className="flex items-center gap-3 px-2 py-2 mb-5">
          <div className="w-10 h-10 rounded-xl accent-bg accent-glow flex items-center justify-center border border-white/25 shrink-0">
            <Activity className="w-5 h-5 text-white" />
          </div>
          <div className="min-w-0">
            <div className="font-bold text-[16px] tracking-tight leading-tight">PulseDesk</div>
            <div className="text-[11px] text-[#8b95b0] truncate">100% lokalny • SQLite</div>
          </div>
        </div>

        {/* Navigation */}
        <nav className="flex flex-col gap-1">
          {NAV_ITEMS.map((item) => {
            const Icon = item.icon;
            const active = activeTab === item.id;
            return (
              <button
                key={item.id}
                onClick={() => onSelectTab(item.id)}
                className={`w-full flex items-center gap-3 px-3.5 py-2.5 rounded-xl text-[13.5px] font-medium transition-all cursor-pointer text-left ${
                  active
                    ? 'accent-pill shadow-sm'
                    : 'text-[#9aa4bf] hover:text-white hover:bg-white/[0.05] border border-transparent'
                }`}
              >
                <Icon className="w-4 h-4 shrink-0" />
                <span className="truncate">{item.label}</span>
              </button>
            );
          })}
        </nav>
      </div>

      {/* Bottom Live Tracker Island Card */}
      <div className="flex flex-col gap-2.5">
        <div className="glass-card p-3.5 flex flex-col gap-2.5">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-2 text-[11.5px] font-semibold">
              <span
                className={`w-2 h-2 rounded-full ${
                  isPaused
                    ? 'bg-amber-400'
                    : isAfk
                      ? 'bg-slate-400'
                      : 'bg-emerald-400 shadow-[0_0_10px_#34d399]'
                }`}
              />
              <span className="text-[#c8d1e8]">
                {isPaused ? 'Wstrzymano' : isAfk ? 'Bezczynność (AFK)' : 'Śledzenie aktywne'}
              </span>
            </div>
            <button
              onClick={onTogglePause}
              title={isPaused ? 'Wznów śledzenie' : 'Wstrzymaj śledzenie'}
              className="p-1.5 rounded-lg bg-white/[0.06] hover:bg-white/[0.12] border border-white/10 text-[#cbd5e1] cursor-pointer transition"
            >
              {isPaused ? <Play className="w-3.5 h-3.5" /> : <Pause className="w-3.5 h-3.5" />}
            </button>
          </div>

          <div className="min-w-0">
            <div className="text-[13px] font-semibold truncate text-white">
              {liveStatus?.currentAppName ?? 'Oczekiwanie na okno...'}
            </div>
            <div className="text-[11px] text-[#8b95b0] flex items-center justify-between mt-0.5">
              <span className="truncate">{liveStatus?.currentCategoryName ?? '—'}</span>
              <span className="font-mono text-[#c8d1e8] shrink-0 ml-2">
                {formatDuration(liveStatus?.currentSessionSeconds ?? 0)}
              </span>
            </div>
          </div>

          <div className="pt-2 border-t border-white/[0.07] flex items-center justify-between text-[11.5px]">
            <span className="text-[#8b95b0]">Dzisiaj łącznie</span>
            <span className="font-bold text-white">
              {formatDuration(liveStatus?.todayTotalSeconds ?? 0)}
            </span>
          </div>
        </div>

        {/* Windhawk Dynamic Island Color Sync Pill */}
        <div className="px-3 py-2 rounded-xl bg-white/[0.03] border border-white/[0.06] flex items-center justify-between text-[11px] text-[#8b95b0]">
          <div className="flex items-center gap-1.5 min-w-0">
            <Sparkles className="w-3.5 h-3.5 shrink-0" style={{ color: 'var(--c1)' }} />
            <span className="truncate">
              {liveStatus?.windhawkConnected
                ? liveStatus.windhawkFromArt
                  ? 'Dynamic Island Live'
                  : 'Windhawk połączony'
                : 'Akcent ręczny'}
            </span>
          </div>
          <div className="flex items-center gap-1 shrink-0 ml-2">
            <span
              className="w-3 h-3 rounded-full border border-white/25"
              style={{ background: 'var(--c1)' }}
            />
            <span
              className="w-3 h-3 rounded-full border border-white/25"
              style={{ background: 'var(--c2)' }}
            />
          </div>
        </div>
      </div>
    </aside>
  );
};
