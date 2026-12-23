// Tests du module sommaire.js : node tests/sommaire.test.js  (écrit aussi un PDF d'essai si OUT est défini)
'use strict';
const assert = require('assert');
globalThis.PDFLib = require('../vendor/pdf-lib.min.js');
require('../stamps.js');
require('../sommaire.js');
const So = globalThis.Sommaire, St = globalThis.Stamps;
const { PDFDocument, StandardFonts, degrees } = PDFLib;

(async () => {
  const doc = await PDFDocument.create();
  const fonts = { reg: await doc.embedFont(StandardFonts.Helvetica), bold: await doc.embedFont(StandardFonts.HelveticaBold) };
  const som = (rows, o) => ({ title: 'Sommaire des annexes', size: 11, pos: 'start', after: 1, rows, ...o });
  const texts = p => p.texts.map(t => t.s);

  // lignes vides ignorées, aucune ligne = aucune page
  assert.deepStrictEqual(So.layout(fonts, som([{ num: '1', title: ' ', folio: '' }])), []);
  const one = So.layout(fonts, som([{ num: '1', title: 'Plan de situation', folio: '36' }, { num: '', title: '', folio: '' }]));
  assert.strictEqual(one.length, 1);
  assert.deepStrictEqual(texts(one[0]), ['Sommaire des annexes', 'Annexe', 'Intitulé', 'Folio', '1', 'Plan de situation', '36']);

  // beaucoup d'annexes : plusieurs pages, rien de perdu, en-tête répété, tout dans la page
  const long = 'Intitulé assez long pour passer sur plusieurs lignes dans la colonne du milieu, avec œuvre et cætera ';
  const many = Array.from({ length: 80 }, (_, i) => ({ num: String(i + 1), title: (i % 3 ? 'Annexe technique ' : long) + 'T' + (i + 1), folio: String(100 + i * 4) }));
  const pages = So.layout(fonts, som(many));
  assert.ok(pages.length > 1);
  const all = pages.flatMap(texts).join(' ');
  for (let i = 0; i < 80; i++) assert.ok(new RegExp('T' + (i + 1) + '\\b').test(all), 'annexe ' + (i + 1));
  pages.forEach((p, i) => {
    assert.ok(texts(p).includes('Intitulé') && texts(p).includes((i + 1) + '/' + pages.length));
    if (i) assert.ok(texts(p).includes('Sommaire des annexes (suite)'));
    for (const t of p.texts) assert.ok(t.x >= So.PAGE.margin && t.x + St.width(t.bold ? fonts.bold : fonts.reg, t.s, t.size) <= So.PAGE.w - So.PAGE.margin + 0.01 && t.y <= So.PAGE.h - So.PAGE.margin, t.s);
    for (const l of p.lines) assert.ok(l[3] <= So.PAGE.h - So.PAGE.margin - So.PAGE.footer + 0.01);
  });
  // mot plus large que la colonne, intitulé plus haut qu'une page
  assert.strictEqual(So.wrap(fonts.reg, 'X'.repeat(300), 11, 200).join(''), 'X'.repeat(300));
  const huge = So.layout(fonts, som([{ num: '1', title: 'mot '.repeat(6000), folio: '1' }], { size: 20 }));
  assert.strictEqual(huge.flatMap(texts).join(' ').match(/\bmot\b/g).length, 6000);

  // format liste : « Annexe 11 : Procédure A . . . . F 42 »
  const ab = So.layout(fonts, som([{ num: '11', title: 'Procédure A', folio: '42' }, { num: 'annexe 12', title: 'Procédure B', folio: 'F 53' }, { num: '', title: 'Sans numéro ni folio', folio: '' }], { style: 'list' }));
  assert.strictEqual(ab.length, 1); assert.deepStrictEqual(ab[0].lines, []);
  assert.deepStrictEqual(texts(ab[0]).map(t => t.replace(/^[. ]+$/, '...')), ['Sommaire des annexes', 'Annexe 11 : Procédure A', '...', 'F 42', 'annexe 12 : Procédure B', '...', 'F 53', 'Sans numéro ni folio']);
  const list = So.layout(fonts, som(many, { style: 'list' })), lt = list.flatMap(texts).join(' ');
  assert.ok(list.length > 1);
  for (let i = 0; i < 80; i++) assert.ok(new RegExp('T' + (i + 1) + '\\b').test(lt) && lt.includes('F ' + (100 + i * 4)), 'annexe ' + (i + 1));
  for (const p of list) {
    const byLine = {};
    for (const t of p.texts) {
      const end = t.x + St.width(t.bold ? fonts.bold : fonts.reg, t.s, t.size);
      assert.ok(t.x >= So.PAGE.margin && end <= So.PAGE.w - So.PAGE.margin + 0.01 && t.y <= So.PAGE.h - So.PAGE.margin, t.s);
      assert.ok(t.x >= (byLine[t.y] || 0), 'chevauchement : ' + t.s); byLine[t.y] = end;
    }
  }
  assert.strictEqual(So.layout(fonts, som([{ num: '1', title: 'mot '.repeat(6000), folio: '1' }], { size: 20, style: 'list' })).flatMap(texts).join(' ').match(/\bmot\b/g).length, 6000);

  // sommaire seul, dans un document vide
  const alone = await PDFDocument.create(), af = { reg: await alone.embedFont(StandardFonts.Helvetica), bold: await alone.embedFont(StandardFonts.HelveticaBold) };
  So.insert(alone, af, som(many, { pos: 'after', after: 3, style: 'list' }));
  assert.strictEqual((await PDFDocument.load(await alone.save())).getPageCount(), list.length);

  // place dans le document
  assert.deepStrictEqual([['start'], ['end'], ['after', 2], ['after', 99], ['after', '']].map(([pos, after]) => So.insertIndex({ pos, after }, 5)), [0, 5, 2, 5, 1]);

  // ligne suivante et remplissage automatique
  assert.strictEqual(So.nextRow([]).num, '1');
  assert.strictEqual(So.nextRow([{ num: '4' }]).num, '5');
  assert.strictEqual(So.nextRow([{ num: 'B' }]).num, '');
  assert.deepStrictEqual(So.merge([{ num: '1', title: 'Plan', folio: '' }, { num: '', title: '', folio: '' }], [{ num: '1', folio: '36' }, { num: '2', folio: '40' }]),
    [{ num: '1', title: 'Plan', folio: '36' }, { num: '2', title: '', folio: '40' }]);

  // insertion dans un PDF : pages d'origine intactes et dans l'ordre
  for (let i = 0; i < 3; i++) doc.addPage([400 + i, 300]).setRotation(degrees(90));
  assert.strictEqual(So.insert(doc, fonts, som(many, { pos: 'after', after: 1 })), pages.length);
  const back = await PDFDocument.load(await doc.save()), k = pages.length;
  assert.strictEqual(back.getPageCount(), 3 + k);
  assert.deepStrictEqual([0, k + 1, k + 2].map(i => back.getPage(i).getWidth()), [400, 401, 402]);
  assert.strictEqual(Math.round(back.getPage(1).getWidth()), 595);
  assert.strictEqual(back.getPage(1).getRotation().angle, 0);
  if (process.env.OUT) require('fs').writeFileSync(process.env.OUT, await doc.save());
  console.log('sommaire.test.js : OK (tableau ' + k + ' pages, liste ' + list.length + ' pages)');
})().catch(e => { console.error(e); process.exit(1); });
