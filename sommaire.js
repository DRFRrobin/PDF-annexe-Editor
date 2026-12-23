/* Annexio — pages de sommaire des annexes (n° d'annexe · intitulé · folio de début), en rouge.
 * Module sans interface, à charger après stamps.js : utilisé par app.js et par tests/sommaire.test.js.
 * Même mise en page que rust/src/sommaire.rs : A4 portrait, cotes en points, origine en haut à gauche. */
(function (root) {
  'use strict';
  const L = () => root.PDFLib, St = () => root.Stamps;
  const PAGE = { w: 595.28, h: 841.89, margin: 50, footer: 24 };
  const HEAD = ['Annexe', 'Intitulé', 'Folio'];

  /** Lignes réellement écrites : un numéro seul (proposé d'office) ne suffit pas, il faut un intitulé ou un folio. */
  const filled = rows => (rows || []).filter(r => [r.title, r.folio].some(v => String(v == null ? '' : v).trim()));

  /** Coupe un texte en lignes de largeur `max` ; un mot plus large que la colonne est coupé au caractère. */
  function wrap(font, text, size, max) {
    const out = [], w = s => St().width(font, s, size);
    let cur = '';
    for (let word of String(text == null ? '' : text).split(/\s+/).filter(Boolean)) {
      if (cur && w(cur + ' ' + word) <= max) { cur += ' ' + word; continue; }
      if (cur) out.push(cur);
      while (w(word) > max && [...word].length > 1) {
        const ch = [...word]; let n = 1;
        while (n < ch.length && w(ch.slice(0, n + 1).join('')) <= max) n++;
        out.push(ch.slice(0, n).join('')); word = ch.slice(n).join('');
      }
      cur = word;
    }
    if (cur) out.push(cur);
    return out;
  }

  /** Mise en page : une entrée par page, { texts: [{ s, x, y (ligne de base), size, bold }], lines: [[x1, y1, x2, y2]] }.
   *  Tableau trop long : pages suivantes automatiques, avec titre « (suite) », en-tête répété et pagination. */
  function layout(fonts, som) {
    const rows = filled(som.rows);
    if (!rows.length) return [];
    const s = som.size, pad = s * 0.5, lh = s * 1.3, M = PAGE.margin, bottom = PAGE.h - M - PAGE.footer;
    const inner = PAGE.w - 2 * M, W = (t, bold, size) => St().width(bold ? fonts.bold : fonts.reg, t, size);
    const colW = (i, key, cap) => Math.min(cap, Math.max(W(HEAD[i], true, s), ...rows.map(r => W(String(r[key] || '').trim(), false, s))) + 2 * pad + 1);
    const wA = colW(0, 'num', 130), wF = colW(2, 'folio', 110), wT = inner - wA - wF;
    const X = [M, M + wA, M + wA + wT, M + inner];
    const pages = [];
    let pg, y, top;
    const newPage = () => {
      pg = { texts: [], lines: [] }; pages.push(pg); y = M;
      const ts = s * 1.6, title = String(som.title || '').trim();
      if (title) {
        for (const l of wrap(fonts.bold, title + (pages.length > 1 ? ' (suite)' : ''), ts, inner).slice(0, 3)) {
          pg.texts.push({ s: l, x: M + (inner - W(l, true, ts)) / 2, y: y + ts, size: ts, bold: true }); y += ts * 1.3;
        }
        y += s * 1.5;
      }
      top = y; pg.lines.push([M, y, M + inner, y]);
      row(HEAD.map(h => [h]), true);
    };
    const closePage = () => { for (const x of X) pg.lines.push([x, top, x, y]); };
    const height = n => n * lh + pad;
    const row = (cells, bold) => {
      const n = Math.max(1, ...cells.map(c => c.length));
      cells.forEach((c, i) => c.forEach((t, k) => {
        const cw = X[i + 1] - X[i], x = i === 1 && !bold ? X[i] + pad : X[i] + (cw - W(t, bold, s)) / 2;
        pg.texts.push({ s: t, x, y: y + pad / 2 + k * lh + s, size: s, bold });
      }));
      y += height(n); pg.lines.push([M, y, M + inner, y]);
    };
    newPage();
    const first = y; // sous l'en-tête
    for (const r of rows) {
      let cells = [['num', wA], ['title', wT], ['folio', wF]].map(([k, w]) => wrap(fonts.reg, r[k], s, w - 2 * pad));
      while (cells.some(c => c.length)) {
        const n = Math.max(...cells.map(c => c.length));
        if (y + height(n) > bottom && y > first + 0.01) { closePage(); newPage(); }
        const fit = Math.max(1, Math.floor((bottom - y - pad) / lh)); // ligne plus haute qu'une page : suite page suivante
        row(cells.map(c => c.slice(0, fit)), false);
        cells = cells.map(c => c.slice(fit));
      }
    }
    closePage();
    if (pages.length > 1) pages.forEach((p, i) => {
      const t = (i + 1) + '/' + pages.length;
      p.texts.push({ s: t, x: (PAGE.w - W(t, false, 9)) / 2, y: PAGE.h - M, size: 9, bold: false });
    });
    return pages;
  }

  /** Index (0-based) où insérer les pages : début, fin ou après la page `after` (1-based). */
  function insertIndex(som, n) {
    if (som.pos === 'end') return n;
    if (som.pos === 'after') return Math.min(Math.max(parseInt(som.after) || 1, 1), n);
    return 0;
  }

  /** Insère les pages de sommaire dans le document pdf-lib ; renvoie leur nombre. */
  function insert(doc, fonts, som) {
    const { rgb, degrees } = L(), color = rgb(0.85, 0, 0), pages = layout(fonts, som), at = insertIndex(som, doc.getPageCount());
    pages.forEach((p, i) => {
      const page = doc.insertPage(at + i, [PAGE.w, PAGE.h]);
      page.setRotation(degrees(0)); page.setCropBox(0, 0, PAGE.w, PAGE.h); // n'hérite pas des réglages du document
      for (const [x1, y1, x2, y2] of p.lines) page.drawLine({ start: { x: x1, y: PAGE.h - y1 }, end: { x: x2, y: PAGE.h - y2 }, thickness: 0.8, color });
      for (const t of p.texts) { const font = t.bold ? fonts.bold : fonts.reg; page.drawText(St().safe(font, t.s), { x: t.x, y: PAGE.h - t.y, size: t.size, font, color }); }
    });
    return pages.length;
  }

  /** Ligne suivante proposée : numéro de la dernière annexe + 1 si c'est un nombre. */
  function nextRow(rows) {
    const last = rows.length ? String(rows[rows.length - 1].num).trim() : '0';
    return { num: /^\d+$/.test(last) ? String(+last + 1) : '', title: '', folio: '' };
  }

  /** Complète les lignes avec les annexes trouvées [{ num, folio }] : les intitulés déjà écrits sont gardés. */
  function merge(rows, found) {
    const out = filled(rows).map(r => ({ ...r }));
    for (const f of found) {
      const r = out.find(x => String(x.num).trim() === f.num);
      if (!r) out.push({ num: f.num, title: '', folio: f.folio }); else if (f.folio) r.folio = f.folio;
    }
    return out;
  }

  root.Sommaire = { PAGE, filled, wrap, layout, insertIndex, insert, nextRow, merge };
})(typeof window !== 'undefined' ? window : globalThis);
