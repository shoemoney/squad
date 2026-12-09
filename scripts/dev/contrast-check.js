// Paste into the browser console on any Squad web screen. It defines window.squadContrast(), which measures every
// piece of visible text against the colours behind it (cards, tints, gradients, opacity) and returns
// {min, count, worst: [...]} so a screen can be checked in every theme. WCAG AA for text is 4.5.
//   squadContrast()                         -> the current theme
//   await squadContrast.allThemes(ms)      -> every theme in the picker, {theme: min}, restoring the theme after;
//                                              settles ms (default 150) per theme, then ends running colour fades
(function installContrastCheck() {
  const cv = document.createElement('canvas');
  cv.width = cv.height = 1;
  const cx = cv.getContext('2d', { willReadFrequently: true });
  const rgba = (css) => {
    cx.clearRect(0, 0, 1, 1);
    cx.fillStyle = '#000';
    cx.fillStyle = css;
    cx.fillRect(0, 0, 1, 1);
    const d = cx.getImageData(0, 0, 1, 1).data;
    return [d[0], d[1], d[2], d[3] / 255];
  };
  const over = (top, under) => {
    const a = top[3];
    return [0, 1, 2].map((i) => top[i] * a + under[i] * (1 - a)).concat([1]);
  };
  const lum = (c) => {
    const f = c.slice(0, 3).map((v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; });
    return 0.2126 * f[0] + 0.7152 * f[1] + 0.0722 * f[2];
  };
  const ratio = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
  const hex = (c) => '#' + c.slice(0, 3).map((v) => Math.round(v).toString(16).padStart(2, '0')).join('');

  /** Every colour the box could sit on, bottom to top; a gradient gives several candidates (the worst counts). */
  function grounds(el) {
    const page = rgba(getComputedStyle(document.documentElement).backgroundColor);
    let cands = [over(page, [255, 255, 255, 1])];
    const chain = [];
    for (let n = el; n && n.nodeType === 1; n = n.parentElement) chain.unshift(n);
    for (const n of chain) {
      const cs = getComputedStyle(n);
      const layers = [];
      const bg = rgba(cs.backgroundColor);
      if (bg[3] > 0) layers.push(bg);
      if (cs.backgroundImage && cs.backgroundImage !== 'none') {
        for (const m of cs.backgroundImage.match(/color\([^)]*\)|rgba?\([^)]*\)/g) || []) layers.push(rgba(m));
      }
      if (!layers.length) continue;
      if (bg[3] > 0 && layers.length === 1) cands = cands.map((c) => over(bg, c));
      else cands = layers.flatMap((l) => cands.map((c) => over(l, c)));
    }
    return cands;
  }
  const opacityOf = (el) => { let o = 1; for (let n = el; n && n.nodeType === 1; n = n.parentElement) o *= parseFloat(getComputedStyle(n).opacity); return o; };

  function squadContrast() {
    const out = [];
    const walker = document.createTreeWalker(document.getElementById('shell'), NodeFilter.SHOW_TEXT);
    for (let n = walker.nextNode(); n; n = walker.nextNode()) {
      if (!n.nodeValue.trim()) continue;
      const el = n.parentElement;
      if (!el || el.closest('[hidden], .sr-only, [disabled], [aria-disabled="true"], canvas')) continue;
      const cs = getComputedStyle(el);
      if (cs.visibility === 'hidden' || cs.display === 'none') continue;
      const r = document.createRange();
      r.selectNodeContents(n);
      const box = r.getBoundingClientRect();
      if (box.width < 2 || box.height < 2) continue;
      const op = opacityOf(el);
      if (op < 0.05) continue; // faded out (a finished banner or title card): nobody reads it
      for (const bg of grounds(el)) {
        let fg = rgba(cs.color);
        fg = over([fg[0], fg[1], fg[2], fg[3] * op], bg);
        out.push({ ratio: ratio(fg, bg), text: n.nodeValue.trim().slice(0, 32), fg: hex(fg), bg: hex(bg), el: `${el.tagName.toLowerCase()}.${String(el.className).slice(0, 40)}` });
      }
    }
    out.sort((a, b) => a.ratio - b.ratio);
    return { min: out.length ? +out[0].ratio.toFixed(2) : null, count: out.length, worst: out.slice(0, 8).map((o) => ({ ...o, ratio: +o.ratio.toFixed(2) })) };
  }
  squadContrast.allThemes = async (settle = 150) => {
    const sel = document.getElementById('theme');
    const keep = sel.value;
    const res = {};
    for (const o of [...sel.options]) {
      sel.value = o.value;
      sel.dispatchEvent(new Event('change'));
      await new Promise((r) => setTimeout(r, settle));
      // A tab the browser is not painting never finishes its colour fades: end them by hand so the colours are the final ones.
      for (const a of document.getAnimations()) { try { a.finish(); } catch { /* endless spinner: nothing to finish */ } }
      const c = squadContrast();
      res[o.value] = { min: c.min, worst: c.worst[0] };
    }
    sel.value = keep;
    sel.dispatchEvent(new Event('change'));
    return res;
  };
  window.squadContrast = squadContrast;
  return 'squadContrast() ready';
})();
