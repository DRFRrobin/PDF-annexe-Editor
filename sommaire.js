/* Annexio — pages de sommaire des annexes (n° d'annexe · intitulé · folio de début), en rouge.
 * Deux formats : tableau, ou liste « Annexe 11 : Procédure A . . . . F 42 ».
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
   *  Sommaire trop long : pages suivantes automatiques, avec titre « (suite) » et pagination. */
  function layout(fonts, som) {
    const rows = filled(som.rows);
    if (!rows.length) return [];
    const pages = som.style === 'list' ? listPages(fonts, som, rows) : tablePages(fonts, som, rows);
    if (pages.length > 1) pages.forEach((p, i) => {
      const t = (i + 1) + '/' + pages.length;
      p.texts.push({ s: t, x: (PAGE.w - St().width(fonts.reg, t, 9)) / 2, y: PAGE.h - PAGE.margin, size: 9, bold: false });
    });
    return pages;
  }

  /** Ajoute une page avec son titre ; renvoie la hauteur où commence la suite. */
  function startPage(fonts, som, pages) {
    const pg = { texts: [], lines: [] }, inner = PAGE.w - 2 * PAGE.margin, ts = som.size * 1.6, title = String(som.title || '').trim();
    pages.push(pg);
    if (!title) return PAGE.margin;
    let y = PAGE.margin;
    for (const l of wrap(fonts.bold, title + (pages.length > 1 ? ' (suite)' : ''), ts, inner).slice(0, 3)) {
      pg.texts.push({ s: l, x: PAGE.margin + (inner - St().width(fonts.bold, l, ts)) / 2, y: y + ts, size: ts, bold: true }); y += ts * 1.3;
    }
    return y + som.size * 1.5;
  }

  /** Textes du format liste ; « Annexe » et « F » ne sont pas répétés s'ils sont déjà écrits. */
  function listTexts(r) {
    const [num, title, folio] = [r.num, r.title, r.folio].map(v => String(v == null ? '' : v).trim());
    return { head: !num ? '' : (/^annexe/i.test(num) ? num : 'Annexe ' + num) + (title ? ' : ' : ''), title, folio: !folio || /^f/i.test(folio) ? folio : 'F ' + folio };
  }

  /** Format liste : « Annexe 11 : Procédure A . . . . F 42 », folios alignés à droite de la page. */
  function listPages(fonts, som, rows) {
    const s = som.size, lh = s * 1.3, gap = s * 0.9, M = PAGE.margin, bottom = PAGE.h - M - PAGE.footer, inner = PAGE.w - 2 * M;
    const W = t => St().width(fonts.reg, t, s), items = rows.map(listTexts), DOT = '. ', dw = W(DOT);
    const wF = Math.min(inner / 3, Math.max(...items.map(r => W(r.folio))) + 0.5), xF = M + inner - wF, dotsEnd = xF - s * 0.6;
    const max = dotsEnd - M - 4 * dw, pages = [];
    let y = startPage(fonts, som, pages), fresh = true;
    for (const r of items) {
      // lignes de l'annexe : la suite d'un long intitulé est alignée sous son début
      const wH = W(r.head), hang = wH <= inner / 3;
      const left = hang ? wrap(fonts.reg, r.title, s, max - wH).map((t, k) => (k ? [[t, M + wH]] : [[r.head + t, M]])) : wrap(fonts.reg, r.head + r.title, s, max).map(t => [[t, M]]);
      if (!left.length) left.push(r.head ? [[r.head, M]] : []);
      wrap(fonts.reg, r.folio, s, wF).forEach((t, k) => {
        const at = left.length - 1 + (k ? 1 : 0), line = k ? (left.push([]), left[at]) : left[at];
        if (!k) {
          const end = line.length ? line[0][1] + W(line[0][0]) : M, n = Math.floor((dotsEnd - end - s * 0.4) / dw);
          if (n > 0) line.push([DOT.repeat(n).trimEnd(), dotsEnd - n * dw]); // même bord droit : points alignés d'une ligne à l'autre
        }
        line.push([t, xF]);
      });
      if (y + left.length * lh > bottom && !fresh) { y = startPage(fonts, som, pages); fresh = true; }
      for (const line of left) {
        if (y + lh > bottom) y = startPage(fonts, som, pages);
        for (const [t, x] of line) pages[pages.length - 1].texts.push({ s: t, x, y: y + s, size: s, bold: false });
        y += lh;
      }
      y += gap; fresh = false;
    }
    return pages;
  }

  /** Format tableau, en-tête répété sur chaque page. */
  function tablePages(fonts, som, rows) {
    const s = som.size, pad = s * 0.5, lh = s * 1.3, M = PAGE.margin, bottom = PAGE.h - M - PAGE.footer;
    const inner = PAGE.w - 2 * M, W = (t, bold, size) => St().width(bold ? fonts.bold : fonts.reg, t, size);
    const colW = (i, key, cap) => Math.min(cap, Math.max(W(HEAD[i], true, s), ...rows.map(r => W(String(r[key] || '').trim(), false, s))) + 2 * pad + 1);
    const wA = colW(0, 'num', 130), wF = colW(2, 'folio', 110), wT = inner - wA - wF;
    const X = [M, M + wA, M + wA + wT, M + inner];
    const pages = [];
    let pg, y, top;
    const newPage = () => {
      top = y = startPage(fonts, som, pages); pg = pages[pages.length - 1]; pg.lines.push([M, y, M + inner, y]);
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
