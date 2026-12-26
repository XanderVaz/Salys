// Mengambil skrip yang didaftarkan sebagai teks (bukan berkas) dari ekstensinya, lalu menjalankannya.
(() => {
  if (globalThis.__salysKode) return;
  Object.defineProperty(globalThis, '__salysKode', { value: true });
  const at = (when, f) => {
    if (when === 'document_start' || document.readyState === 'complete') return f();
    if (when === 'document_end') return document.readyState === 'loading' ? document.addEventListener('DOMContentLoaded', f, { once: true }) : f();
    addEventListener('load', f, { once: true });
  };
  const p = chrome.runtime.connect({ name: 'salys-skrip' });
  p.onMessage.addListener(m => {
    if (!m?.salysSkrip) return;
    p.disconnect();
    for (const s of m.salysSkrip) at(s.runAt, () => s.code.forEach(c => __salysSkrip.run(s.main, c)));
  });
})();
