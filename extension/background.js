// Wysyła domenę i tytuł widocznej karty do PulseDesk na tym komputerze.
const api = globalThis.browser ?? globalThis.chrome;
const ENDPOINT = 'http://127.0.0.1:47653/tab';

async function report() {
  try {
    const [tab] = await api.tabs.query({ active: true, lastFocusedWindow: true });
    if (!tab?.url || !tab.title || tab.incognito) return;
    const url = new URL(tab.url);
    if (url.protocol !== 'http:' && url.protocol !== 'https:') return;
    await fetch(ENDPOINT, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ host: url.hostname, title: tab.title }),
    });
  } catch {
    // PulseDesk nie działa albo odbiór jest wyłączony
  }
}

api.tabs.onActivated.addListener(report);
api.tabs.onUpdated.addListener((_id, change, tab) => {
  if (tab.active && (change.title || change.url || change.status === 'complete')) report();
});
api.windows.onFocusChanged.addListener(report);
// Gdy PulseDesk wystartuje później niż przeglądarka
api.alarms.create('report', { periodInMinutes: 0.5 });
api.alarms.onAlarm.addListener(report);
