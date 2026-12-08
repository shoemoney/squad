// Paste into the browser console while Squad's web page runs a combine or Blow it up.
// Every 250 ms it checks that no effect overlay (banner, title card, any fixed or sticky positioned
// element that is not the header) overlaps a text node, and prints a summary after `seconds` (default 90).
(function overlayCheck(seconds = 90) {
  const hits = new Map();
  let samples = 0;
  const textRects = () => {
    const out = [];
    const walker = document.createTreeWalker(document.getElementById('shell'), NodeFilter.SHOW_TEXT);
    for (let n = walker.nextNode(); n; n = walker.nextNode()) {
      if (!n.nodeValue.trim()) continue;
      const el = n.parentElement;
      if (!el || el.closest('[hidden], .sr-only, .fx-zone, .toasts')) continue;
      const cs = getComputedStyle(el);
      if (cs.visibility === 'hidden' || cs.display === 'none') continue;
      const range = document.createRange();
      range.selectNodeContents(n);
      for (const r of range.getClientRects()) if (r.width > 1 && r.height > 1) out.push({ r, el, text: n.nodeValue.trim().slice(0, 30) });
    }
    return out;
  };
  const overlays = () => [...document.querySelectorAll('body *')].filter((el) => {
    if (el.closest('.bar, .toasts, dialog') || el.tagName === 'CANVAS' || el.hidden) return false;
    const cs = getComputedStyle(el);
    return (cs.position === 'fixed' || cs.position === 'absolute') && cs.display !== 'none' && cs.visibility !== 'hidden' && el.getBoundingClientRect().width > 0
      && !el.closest('.combo, .skip') && !el.classList.contains('sr-only');
  });
  const hit = (a, b) => a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top;
  const timer = setInterval(() => {
    samples += 1;
    const texts = textRects();
    for (const o of overlays()) {
      const r = o.getBoundingClientRect();
      for (const t of texts) if (!o.contains(t.el) && hit(r, t.r)) hits.set(`${o.className || o.tagName} over "${t.text}"`, (hits.get(`${o.className || o.tagName} over "${t.text}"`) || 0) + 1);
    }
  }, 250);
  setTimeout(() => {
    clearInterval(timer);
    console.log(`overlay check: ${samples} samples, ${hits.size} overlaps`, [...hits]);
    window.__overlayCheck = { samples, overlaps: [...hits] };
  }, seconds * 1000);
  return 'overlay check running';
})();
