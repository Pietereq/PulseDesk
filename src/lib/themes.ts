import type { ThemeId } from '../types';

export interface ThemeMeta {
  id: ThemeId;
  name: string;
  subtitle: string;
  isLight: boolean;
  preview: {
    bg: string;
    sidebar: string;
    card: string;
    border: string;
    text: string;
    accent: string;
  };
  defaultAccentC1: string;
  defaultAccentC2: string;
}

export const THEMES: ThemeMeta[] = [
  {
    id: 'obsidian',
    name: 'Obsidian Pro',
    subtitle: 'Matowy minimalizm w stylu Linear / Raycast',
    isLight: false,
    preview: {
      bg: '#0b0c10',
      sidebar: '#0e1015',
      card: '#13161d',
      border: '#222632',
      text: '#f1f3f8',
      accent: '#3b82f6',
    },
    defaultAccentC1: '#3B82F6',
    defaultAccentC2: '#60A5FA',
  },
  {
    id: 'oled',
    name: 'OLED Carbon',
    subtitle: 'Czysta czerń #000000 i ostre krawędzie 1px',
    isLight: false,
    preview: {
      bg: '#000000',
      sidebar: '#050507',
      card: '#0b0b0e',
      border: '#1f1f26',
      text: '#fafafa',
      accent: '#e4e4e7',
    },
    defaultAccentC1: '#E4E4E7',
    defaultAccentC2: '#A1A1AA',
  },
  {
    id: 'graphite',
    name: 'Graphite Studio',
    subtitle: 'Ciepły grafit o niskim zmęczeniu wzroku',
    isLight: false,
    preview: {
      bg: '#16171b',
      sidebar: '#1b1d22',
      card: '#202329',
      border: '#2f333d',
      text: '#f3f4f6',
      accent: '#10b981',
    },
    defaultAccentC1: '#10B981',
    defaultAccentC2: '#34D399',
  },
  {
    id: 'nord',
    name: 'Nordic Slate',
    subtitle: 'Spokojna, chłodna paleta skandynawska',
    isLight: false,
    preview: {
      bg: '#1c212b',
      sidebar: '#202632',
      card: '#262d3b',
      border: '#353f52',
      text: '#eceff4',
      accent: '#88c0d0',
    },
    defaultAccentC1: '#88C0D0',
    defaultAccentC2: '#81A1C1',
  },
  {
    id: 'paper',
    name: 'Daylight Paper',
    subtitle: 'Czysty jasny motyw biurowy (Things / Notion)',
    isLight: true,
    preview: {
      bg: '#f5f6f8',
      sidebar: '#ffffff',
      card: '#ffffff',
      border: '#e2e6ee',
      text: '#111827',
      accent: '#2563eb',
    },
    defaultAccentC1: '#2563EB',
    defaultAccentC2: '#3B82F6',
  },
  {
    id: 'island',
    name: 'Dynamic Island',
    subtitle: 'Stonowana aura zsynchronizowana z Windhawk',
    isLight: false,
    preview: {
      bg: '#090b10',
      sidebar: '#0c1018',
      card: '#111622',
      border: '#20283a',
      text: '#eef2ff',
      accent: '#4c8bf5',
    },
    defaultAccentC1: '#4C8BF5',
    defaultAccentC2: '#7E57FF',
  },
];

export const ACCENT_PRESETS: { name: string; c1: string; c2: string }[] = [
  { name: 'Cobalt', c1: '#3B82F6', c2: '#60A5FA' },
  { name: 'Emerald', c1: '#10B981', c2: '#34D399' },
  { name: 'Nord Frost', c1: '#88C0D0', c2: '#81A1C1' },
  { name: 'Amber', c1: '#F59E0B', c2: '#FBBF24' },
  { name: 'Crimson', c1: '#F43F5E', c2: '#FB7185' },
  { name: 'Graphite', c1: '#94A3B8', c2: '#CBD5E1' },
];

export function applyThemeAttributes(theme: string, density = 'comfortable') {
  const valid = THEMES.some((t) => t.id === theme) ? theme : 'obsidian';
  const isLight = THEMES.find((t) => t.id === valid)?.isLight ?? false;
  document.documentElement.setAttribute('data-theme', valid);
  document.documentElement.setAttribute('data-density', density === 'compact' ? 'compact' : 'comfortable');
  document.documentElement.classList.toggle('dark', !isLight);
}
