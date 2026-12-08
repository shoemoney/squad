// Small stroke icons, drawn for Squad (24x24 grid, no fill). Built with createElementNS, never innerHTML.
// Font Awesome Pro is licensed for the owner's sites but must not be committed to this repo, so these are
// original; swapping the set later means changing this one file.
const NS = 'http://www.w3.org/2000/svg';
const P = {
  idea: 'M9 18h6M10 21h4M12 3a6 6 0 0 0-3.5 10.9c.6.5 1 1.2 1 2V16h5v-.1c0-.8.4-1.5 1-2A6 6 0 0 0 12 3z',
  feature: 'M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM16.5 13v7M13 16.5h7',
  review: 'M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13zM15.5 15.5 21 21',
  design: 'M4 20l4-1 11-11-3-3L5 16zM14 7l3 3',
  debate: 'M4 5h11v8H9l-3 3v-3H4zM18 9h2v8h-2v3l-3-3h-5',
  custom: 'M4 7h9M17 7h3M4 17h3M11 17h9M15 4v6M9 14v6',
  saved: 'M3 6a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z',
  back: 'M10 6l-6 6 6 6M4 12h16',
  check: 'M5 12.5l4.5 4.5L19 7',
  x: 'M6 6l12 12M18 6L6 18',
  copy: 'M9 9h10v11H9zM5 15V4h10',
  alert: 'M12 4l9 16H3zM12 10v4M12 17v.5',
  coin: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM14.5 9c-.5-1-1.5-1.4-2.5-1.4-1.4 0-2.5.8-2.5 2s1 1.6 2.5 2 2.5.8 2.5 2-1.100 2-2.500 2c-1.100 0-2-.5-2.500-1.500M12 6v1.600M12 16.400V18',
  bolt: 'M13 3 5 13h6l-1 8 8-10h-6z',
  pause: 'M8 5v14M16 5v14',
  play: 'M7 5l12 7-12 7z',
  file: 'M6 3h8l4 4v14H6zM14 3v4h4M9 12h6M9 16h6',
  boom: 'M12 2l2 6 6-2-3 5 5 3-6 1 1 6-5-4-5 4 1-6-6-1 5-3-3-5 6 2z',
  star: 'M12 3l2.600 5.600 6 .8-4.400 4.200 1.100 6L12 16.600 6.700 19.600l1.100-6L3.400 9.400l6-.8z',
  book: 'M4 5a2 2 0 0 1 2-2h13v16H6a2 2 0 0 0-2 2zM4 19a2 2 0 0 1 2-2h13',
  build: 'M14.500 6.500a4 4 0 0 0 4.800 4.800L20 12l-8 8-3-3 8-8zM9 9L4 4M4 4h3M4 4v3',
  folder: 'M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z',
  target: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM12 12v.01',
  camera: 'M4 8h4l1.500-2h5L16 8h4v11H4zM12 10.500a3 3 0 1 0 0 6 3 3 0 0 0 0-6z',
  eye: 'M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12zM12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z',
  scale: 'M12 4v16M6 20h12M5 7h14M5 7l-2.500 6a3 3 0 0 0 5 0zM19 7l-2.500 6a3 3 0 0 0 5 0z',
  trophy: 'M8 4h8v6a4 4 0 0 1-8 0zM8 6H4v1a4 4 0 0 0 4 4M16 6h4v1a4 4 0 0 1-4 4M12 14v4M8 20h8',
  keys: 'M3 7h18v10H3zM7 11h.01M11 11h.01M15 11h.01M8 14h8',
  wait: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2',
  skip: 'M5 5l8 7-8 7zM15 5v14',
  retry: 'M4 12a8 8 0 0 1 14-5.300M20 4v4h-4M20 12a8 8 0 0 1-14 5.300M4 20v-4h4',
  save: 'M5 3h11l3 3v15H5zM8 3v5h7V3M8 21v-7h8v7',
  list: 'M8 6h12M8 12h12M8 18h12M4 6h.01M4 12h.01M4 18h.01',
  palette: 'M12 3a9 9 0 1 0 0 18c1.500 0 2-1 1.500-2-.5-1.200.2-2.500 1.700-2.500H17a4 4 0 0 0 4-4C21 6.500 17 3 12 3zM7.500 11h.01M10 7.500h.01M14.500 7.500h.01',
  external: 'M14 4h6v6M20 4l-9 9M18 14v6H4V6h6',
};

/** An icon element; decorative unless `label` is given. */
export function icon(name, label) {
  const svg = document.createElementNS(NS, 'svg');
  svg.setAttribute('viewBox', '0 0 24 24');
  svg.setAttribute('class', 'icon');
  svg.setAttribute('fill', 'none');
  svg.setAttribute('stroke', 'currentColor');
  svg.setAttribute('stroke-width', '1.8');
  svg.setAttribute('stroke-linecap', 'round');
  svg.setAttribute('stroke-linejoin', 'round');
  if (label) {
    svg.setAttribute('role', 'img');
    svg.setAttribute('aria-label', label);
  } else {
    svg.setAttribute('aria-hidden', 'true');
  }
  const path = document.createElementNS(NS, 'path');
  path.setAttribute('d', P[name] || P.file);
  svg.appendChild(path);
  return svg;
}

/** Squad's brand mark: the crew (one in front, two behind). Decorative; the surrounding link carries the name. */
export function brandMark() {
  const el = (name, attrs, ...kids) => {
    const n = document.createElementNS(NS, name);
    for (const [k, v] of Object.entries(attrs)) n.setAttribute(k, v);
    for (const kid of kids) n.appendChild(kid);
    return n;
  };
  const front = () => [
    el('circle', { cx: '12', cy: '8.6', r: '4' }),
    el('path', { d: 'M4.4 22v-2a5.7 5.7 0 0 1 5.7-5.7h3.8a5.7 5.7 0 0 1 5.7 5.7v2z' }),
  ];
  const cut = el('g', { fill: '#000', stroke: '#000', 'stroke-width': '2.6', 'stroke-linejoin': 'round' }, ...front());
  const mask = el('mask', { id: 'squad-mark-cut', maskUnits: 'userSpaceOnUse', x: '0', y: '0', width: '24', height: '24' },
    el('rect', { width: '24', height: '24', fill: '#fff' }), cut);
  const behind = el('g', { mask: 'url(#squad-mark-cut)' },
    el('circle', { cx: '4.6', cy: '8.4', r: '3' }),
    el('circle', { cx: '19.4', cy: '8.4', r: '3' }),
    el('path', { d: 'M.6 22v-4.6a4.2 4.2 0 0 1 4.2-4.2h.4a4.2 4.2 0 0 1 4.2 4.2V22z' }),
    el('path', { d: 'M14.6 22v-4.6a4.2 4.2 0 0 1 4.2-4.2h.4a4.2 4.2 0 0 1 4.2 4.2V22z' }));
  return el('svg', { viewBox: '-2.5 -1.5 29 29', class: 'brand-mark', fill: 'currentColor', 'aria-hidden': 'true', focusable: 'false' },
    el('defs', {}, mask), el('g', { fill: 'currentColor' }, behind, ...front()));
}
