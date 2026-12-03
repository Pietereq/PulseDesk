import React, { useEffect, useState } from 'react';
import ReactDOM from 'react-dom/client';
import { listen } from '@tauri-apps/api/event';
import { Activity, Bell, Check, Clock, Droplets, Eye, VolumeX } from 'lucide-react';
import { api } from './lib/api';
import type { AccentThemeEvent, WellnessPillPayload } from './types';
import './styles/theme.css';

const PILL_ICONS: Record<string, React.ComponentType<{ className?: string }>> = {
  droplets: Droplets,
  eye: Eye,
  activity: Activity,
  bell: Bell,
};

const WellnessPillApp: React.FC = () => {
  const [payload, setPayload] = useState<WellnessPillPayload | null>(null);

  useEffect(() => {
    api.getCurrentPill().then((p) => p && setPayload(p));
    api.getLiveStatus().then((st) => {
      document.documentElement.style.setProperty('--c1', st.accentC1);
      document.documentElement.style.setProperty('--c2', st.accentC2);
    });

    const unsubs: (() => void)[] = [];
    listen<WellnessPillPayload>('wellness:show', (ev) => {
      setPayload(ev.payload);
    }).then((u) => unsubs.push(u));

    listen<AccentThemeEvent>('theme:accent-updated', (ev) => {
      document.documentElement.style.setProperty('--c1', ev.payload.c1);
      document.documentElement.style.setProperty('--c2', ev.payload.c2);
    }).then((u) => unsubs.push(u));

    return () => unsubs.forEach((u) => u());
  }, []);

  if (!payload) return null;

  const Icon = PILL_ICONS[payload.icon] ?? Bell;

  const act = (action: 'done' | 'snooze' | 'mute_today') => {
    api.dismissWellnessPill(action, payload.reminderId);
    setPayload(null);
  };

  return (
    <div className="w-screen h-screen flex items-center justify-center p-2 bg-transparent">
      <div
        className="animate-pill-drop w-full max-w-[424px] rounded-[24px] px-4 py-3 flex items-center gap-3.5 text-white shadow-2xl"
        style={{
          background: 'rgba(11, 14, 22, 0.94)',
          border: '1px solid color-mix(in srgb, var(--c1) 55%, rgba(255,255,255,0.18))',
          boxShadow:
            '0 14px 38px rgba(0,0,0,0.65), 0 0 24px color-mix(in srgb, var(--c1) 35%, transparent)',
        }}
      >
        <div className="w-10 h-10 rounded-2xl accent-bg flex items-center justify-center shrink-0 border border-white/25">
          <Icon className="w-5 h-5 text-white" />
        </div>

        <div className="min-w-0 flex-1">
          <div className="text-[13.5px] font-bold leading-tight truncate">{payload.title}</div>
          <div className="text-[11px] text-[#9aa4bf] line-clamp-2 leading-snug mt-0.5">
            {payload.message}
          </div>
        </div>

        <div className="flex items-center gap-1 shrink-0">
          <button
            onClick={() => act('done')}
            title="Zrobione"
            className="p-2 rounded-xl accent-bg text-white cursor-pointer hover:brightness-110 transition"
          >
            <Check className="w-3.5 h-3.5" />
          </button>
          <button
            onClick={() => act('snooze')}
            title="Przypomnij za 10 min"
            className="p-2 rounded-xl bg-white/[0.08] hover:bg-white/[0.16] text-[#cbd5e1] cursor-pointer transition"
          >
            <Clock className="w-3.5 h-3.5" />
          </button>
          <button
            onClick={() => act('mute_today')}
            title="Wycisz na dziś"
            className="p-2 rounded-xl bg-white/[0.06] hover:bg-rose-500/25 text-[#8b95b0] hover:text-rose-200 cursor-pointer transition"
          >
            <VolumeX className="w-3.5 h-3.5" />
          </button>
        </div>
      </div>
    </div>
  );
};

ReactDOM.createRoot(document.getElementById('pill-root')!).render(
  <React.StrictMode>
    <WellnessPillApp />
  </React.StrictMode>
);
