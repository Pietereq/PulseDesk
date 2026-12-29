import React, { useEffect, useState } from 'react';
import ReactDOM from 'react-dom/client';
import { listen } from '@tauri-apps/api/event';
import { Activity, Bell, Check, Clock, Droplets, Eye, Timer, VolumeX } from 'lucide-react';
import { api } from './lib/api';
import { applyThemeAttributes } from './lib/themes';
import type { AccentThemeEvent, AppSettings, WellnessPillPayload } from './types';
import './styles/theme.css';

const PILL_ICONS: Record<string, React.ComponentType<{ className?: string }>> = {
  droplets: Droplets,
  eye: Eye,
  activity: Activity,
  bell: Bell,
  clock: Clock,
  timer: Timer,
};

const WellnessPillApp: React.FC = () => {
  const [payload, setPayload] = useState<WellnessPillPayload | null>(null);

  useEffect(() => {
    const syncCurrent = () => {
      api.getCurrentPill().then((p) => {
        if (p) setPayload(p);
      });
    };
    syncCurrent();
    api.getSettings().then((st) => applyThemeAttributes(st.theme, st.density));
    api.getLiveStatus().then((st) => {
      document.documentElement.style.setProperty('--c1', st.accentC1);
      document.documentElement.style.setProperty('--c2', st.accentC2);
    });

    const onWake = () => syncCurrent();
    window.addEventListener('focus', onWake);
    document.addEventListener('visibilitychange', onWake);

    let disposed = false;
    const unsubs: (() => void)[] = [];
    const sub = <T,>(event: string, handler: (payload: T) => void) => {
      listen<T>(event, (ev) => {
        if (!disposed) handler(ev.payload);
      }).then((u) => {
        if (disposed) u();
        else unsubs.push(u);
      });
    };

    sub<WellnessPillPayload>('wellness:show', (payload) => {
      setPayload(payload);
    });

    sub<AccentThemeEvent>('theme:accent-updated', (payload) => {
      document.documentElement.style.setProperty('--c1', payload.c1);
      document.documentElement.style.setProperty('--c2', payload.c2);
    });

    sub<AppSettings>('settings:updated', (payload) => {
      applyThemeAttributes(payload.theme, payload.density);
    });

    return () => {
      disposed = true;
      window.removeEventListener('focus', onWake);
      document.removeEventListener('visibilitychange', onWake);
      unsubs.forEach((u) => u());
    };
  }, []);

  if (!payload) return null;

  const Icon = PILL_ICONS[payload.icon] ?? Bell;

  const act = (action: Parameters<typeof api.dismissWellnessPill>[0]) => {
    api.dismissWellnessPill(action, payload);
    setPayload(null);
  };

  return (
    <div className="w-screen h-screen flex items-center justify-center p-3 bg-transparent">
      <div
        className="animate-pill-drop w-full rounded-[22px] px-4 py-3 flex items-center gap-3.5 border"
        style={{
          background: 'var(--modal-bg)',
          borderColor: 'var(--border-strong)',
          color: 'var(--text)',
          boxShadow: '0 6px 18px rgba(0, 0, 0, 0.38)',
        }}
      >
        <div className="w-10 h-10 rounded-[14px] accent-bg flex items-center justify-center shrink-0">
          <Icon className="w-4 h-4 text-white" />
        </div>

        <div className="min-w-0 flex-1">
          <div className="text-[13px] font-semibold leading-tight truncate text-[var(--text)]">
            {payload.title}
          </div>
          <div className="text-[11.5px] text-[var(--text-muted)] leading-snug mt-0.5 line-clamp-2">
            {payload.message}
          </div>
        </div>

        <div className="flex items-center gap-1.5 shrink-0">
          {payload.kind === 'away' || payload.kind === 'focus' ? (
            <>
              <button
                onClick={() => act('open')}
                className="px-3 py-1.5 rounded-xl accent-bg text-white text-[12px] font-semibold cursor-pointer"
              >
                {payload.kind === 'away' ? 'Dopisz' : 'Otwórz'}
              </button>
              <button
                onClick={() => act(payload.kind === 'away' ? 'discard' : 'done')}
                className="pd-btn px-3 py-1.5 rounded-xl text-[12px] font-medium cursor-pointer"
              >
                {payload.kind === 'away' ? 'Odrzuć' : 'Zamknij'}
              </button>
            </>
          ) : (
            <>
              <button
                onClick={() => act('done')}
                title={payload.kind === 'goal' ? 'Zamknij' : 'Zrobione'}
                className="p-2 rounded-xl accent-bg text-white cursor-pointer"
              >
                <Check className="w-3.5 h-3.5" />
              </button>
              <button
                onClick={() => act('snooze')}
                title="Przypomnij za 10 min"
                className="pd-btn p-2 rounded-xl cursor-pointer"
              >
                <Clock className="w-3.5 h-3.5" />
              </button>
              <button
                onClick={() => act('mute_today')}
                title={payload.kind === 'goal' ? 'Wycisz ten cel na dziś' : 'Wycisz na dziś'}
                className="pd-btn p-2 rounded-xl hover:text-rose-500 cursor-pointer"
              >
                <VolumeX className="w-3.5 h-3.5" />
              </button>
            </>
          )}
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
