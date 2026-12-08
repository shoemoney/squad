// Paste into the browser console while Squad's web page runs a combine or Blow it up.
// Every 250 ms it checks that no effect overlay (banner, title card, any fixed or sticky positioned
// element that is not the header) overlaps a text node. It also reads the spark canvases (the page-wide one and the
// battle arena's) and counts pixels that are not transparent over any text, so sparks must never cross words.
// `activeSamples` says how many samples saw sparks at all: a pass with none proves nothing. Prints a summary after
// `seconds` (default 90, or window.__overlaySeconds) and leaves it in window.__overlayCheck; window.__overlayFinish() ends it early.
(function overlayCheck(seconds = window.__overlaySeconds || 90) {
  const hits = new Map();
  const canvasHits = new Map();
  let samples = 0;
  let activeSamples = 0;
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
    if (el.closest('.bar, .toasts, dialog, .squadbar') || el.tagName === 'CANVAS' || el.hidden) return false; // .squadbar: the 4px live-work stripe at the very top edge (aria-hidden, no pointer events), like a browser progress bar
    const cs = getComputedStyle(el);
    return (cs.position === 'fixed' || cs.position === 'absolute') && cs.display !== 'none' && cs.visibility !== 'hidden' && el.getBoundingClientRect().width > 0
      && !el.closest('.combo, .skip') && !el.classList.contains('sr-only');
  });
  const lit = (d) => { let n = 0; for (let i = 3; i < d.length; i += 4) if (d[i] > 8) n += 1; return n; };
  /** Non-transparent canvas pixels under each text rectangle. Arena text on cards is skipped: the cards cover that canvas. */
  const canvasOverText = (texts) => {
    for (const cv of document.querySelectorAll('canvas.fx-layer, canvas.arena-fx')) {
      const cr = cv.getBoundingClientRect();
      const ctx = cv.getContext('2d');
      if (!cr.width || !ctx) continue;
      const sx = cv.width / cr.width; const sy = cv.height / cr.height;
      if (lit(ctx.getImageData(0, 0, cv.width, cv.height).data) > 0) activeSamples += 1;
      for (const t of texts) {
        if (cv.classList.contains('arena-fx') && t.el.closest('.lane, .target')) continue;
        const l = Math.max(t.r.left, cr.left); const tp = Math.max(t.r.top, cr.top);
        const rt = Math.min(t.r.right, cr.right); const bt = Math.min(t.r.bottom, cr.bottom);
        if (rt <= l || bt <= tp) continue; // this text is outside the canvas
        const x = Math.floor((l - cr.left) * sx); const y = Math.floor((tp - cr.top) * sy);
        const w = Math.min(cv.width - x, Math.ceil((rt - l) * sx)); const h = Math.min(cv.height - y, Math.ceil((bt - tp) * sy));
        if (w <= 0 || h <= 0) continue;
        const n = lit(ctx.getImageData(x, y, w, h).data);
        if (n > 0) { const k = `${cv.className} over "${t.text}"`; canvasHits.set(k, (canvasHits.get(k) || 0) + n); }
      }
    }
  };
  const hit = (a, b) => a.left < b.right && a.right > b.left && a.top < b.bottom && a.bottom > b.top;
  const timer = setInterval(() => {
    samples += 1;
    const texts = textRects();
    canvasOverText(texts);
    for (const o of overlays()) {
      const r = o.getBoundingClientRect();
      for (const t of texts) if (!o.contains(t.el) && hit(r, t.r)) hits.set(`${o.className || o.tagName} over "${t.text}"`, (hits.get(`${o.className || o.tagName} over "${t.text}"`) || 0) + 1);
    }
  }, 250);
  let finished = false;
  const finish = () => {
    if (finished) return window.__overlayCheck;
    finished = true;
    clearInterval(timer);
    console.log(`overlay check: ${samples} samples, ${hits.size} overlaps, ${canvasHits.size} canvas overlaps, sparks seen in ${activeSamples} samples`, [...hits], [...canvasHits]);
    window.__overlayCheck = { samples, activeSamples, overlaps: [...hits], canvasOverlaps: [...canvasHits] };
    return window.__overlayCheck;
  };
  setTimeout(finish, seconds * 1000);
  window.__overlayFinish = finish; // the end-to-end suite stops the check as soon as the run is over
  return 'overlay check running';
})();
