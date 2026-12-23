//! Pages de sommaire des annexes (n° d'annexe · intitulé · folio de début), en rouge, insérées dans le PDF.
//! Deux formats : tableau, ou liste « Annexe 11 : Procédure A . . . . F 42 ».
//! Même mise en page que `sommaire.js` (version web) : A4 portrait, cotes en points, origine en haut à gauche.

use crate::{add_font_to_page, pdf_string, reemaker::{reg_width, REG_FONT}, text_width, win_ansi, FONT_NAME};
use lopdf::{dictionary, Dictionary, Document, Object, ObjectId, Stream};

pub const PAGE_W: f32 = 595.28;
pub const PAGE_H: f32 = 841.89;
pub const MARGIN: f32 = 50.0;
const FOOTER: f32 = 24.0;
const HEAD: [&str; 3] = ["Annexe", "Intitulé", "Folio"];

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Row {
    pub num: String,
    pub title: String,
    pub folio: String,
}

impl Row {
    /// Un numéro seul (proposé d'office) ne suffit pas : il faut un intitulé ou un folio.
    pub fn filled(&self) -> bool {
        !self.title.trim().is_empty() || !self.folio.trim().is_empty()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pos {
    Start,
    /// Après la page indiquée (1-based).
    After(usize),
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Table,
    List,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Som {
    pub style: Style,
    pub title: String,
    pub size: f32,
    pub pos: Pos,
    pub rows: Vec<Row>,
}

impl Default for Som {
    fn default() -> Self {
        Som { style: Style::Table, title: "Sommaire des annexes".into(), size: 11.0, pos: Pos::Start, rows: vec![next_row(&[])] }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Text {
    pub s: String,
    pub x: f32,
    /// Ligne de base, depuis le haut de la page.
    pub y: f32,
    pub size: f32,
    pub bold: bool,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Page {
    pub texts: Vec<Text>,
    /// x1, y1, x2, y2
    pub lines: Vec<[f32; 4]>,
}

fn width(s: &str, bold: bool, size: f32) -> f32 {
    if bold { text_width(s, size) } else { reg_width(s, size) }
}

/// Coupe un texte en lignes de largeur `max` ; un mot plus large que la colonne est coupé au caractère.
pub fn wrap(text: &str, bold: bool, size: f32, max: f32) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for word in text.split_whitespace() {
        let joined = format!("{cur} {word}");
        if !cur.is_empty() && width(&joined, bold, size) <= max {
            cur = joined;
            continue;
        }
        if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
        for c in word.chars() {
            cur.push(c);
            if width(&cur, bold, size) > max && cur.chars().count() > 1 {
                cur.pop();
                out.push(std::mem::replace(&mut cur, c.to_string()));
            }
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Ajoute une page avec son titre ; renvoie la hauteur où commence la suite.
fn start_page(title: &str, size: f32, pages: &mut Vec<Page>) -> f32 {
    let mut pg = Page::default();
    let mut y = MARGIN;
    let title = title.trim();
    if !title.is_empty() {
        let (ts, inner) = (size * 1.6, PAGE_W - 2.0 * MARGIN);
        let title = if pages.is_empty() { title.to_string() } else { format!("{title} (suite)") };
        for l in wrap(&title, true, ts, inner).into_iter().take(3) {
            let x = MARGIN + (inner - width(&l, true, ts)) / 2.0;
            pg.texts.push(Text { s: l, x, y: y + ts, size: ts, bold: true });
            y += ts * 1.3;
        }
        y += size * 1.5;
    }
    pages.push(pg);
    y
}

/// Textes du format liste (début, intitulé, folio) ; « Annexe » et « F » ne sont pas répétés s'ils sont déjà écrits.
fn list_texts(r: &Row) -> (String, &str, String) {
    let (num, title, folio) = (r.num.trim(), r.title.trim(), r.folio.trim());
    let mut head = match num {
        "" => String::new(),
        n if n.to_lowercase().starts_with("annexe") => n.to_string(),
        n => format!("Annexe {n}"),
    };
    if !head.is_empty() && !title.is_empty() {
        head.push_str(" : ");
    }
    let folio = if folio.is_empty() || folio.starts_with(['f', 'F']) { folio.to_string() } else { format!("F {folio}") };
    (head, title, folio)
}

/// Format liste : « Annexe 11 : Procédure A . . . . F 42 », folios alignés à droite de la page.
fn list_pages(som: &Som, rows: &[&Row]) -> Vec<Page> {
    const DOT: &str = ". ";
    let s = som.size;
    let w = |t: &str| reg_width(t, s);
    let (lh, gap, bottom, inner) = (s * 1.3, s * 0.9, PAGE_H - MARGIN - FOOTER, PAGE_W - 2.0 * MARGIN);
    let items: Vec<_> = rows.iter().map(|r| list_texts(r)).collect();
    let wf = (items.iter().map(|(_, _, f)| w(f)).fold(0.0, f32::max) + 0.5).min(inner / 3.0);
    let xf = MARGIN + inner - wf;
    let (dw, dots_end) = (w(DOT), xf - s * 0.6);
    let max = dots_end - MARGIN - 4.0 * dw;
    let mut pages = Vec::new();
    let mut y = start_page(&som.title, s, &mut pages);
    let mut fresh = true; // rien sous le titre de la page courante
    for (head, title, folio) in &items {
        // lignes de l'annexe : la suite d'un long intitulé est alignée sous son début
        let wh = w(head);
        let mut lines: Vec<Vec<(String, f32)>> = if wh <= inner / 3.0 {
            let part = |(k, t): (usize, String)| vec![if k == 0 { (format!("{head}{t}"), MARGIN) } else { (t, MARGIN + wh) }];
            wrap(title, false, s, max - wh).into_iter().enumerate().map(part).collect()
        } else {
            wrap(&format!("{head}{title}"), false, s, max).into_iter().map(|t| vec![(t, MARGIN)]).collect()
        };
        if lines.is_empty() {
            lines.push(if head.is_empty() { vec![] } else { vec![(head.clone(), MARGIN)] });
        }
        for (k, t) in wrap(folio, false, s, wf).into_iter().enumerate() {
            if k > 0 {
                lines.push(vec![]);
            }
            let Some(line) = lines.last_mut() else { break };
            if k == 0 {
                let end = line.first().map_or(MARGIN, |(t, x)| x + w(t));
                let n = ((dots_end - end - s * 0.4) / dw).floor().max(0.0) as usize;
                if n > 0 {
                    line.push((DOT.repeat(n).trim_end().to_string(), dots_end - n as f32 * dw)); // même bord droit : points alignés d'une ligne à l'autre
                }
            }
            line.push((t, xf));
        }
        if y + lines.len() as f32 * lh > bottom && !fresh {
            y = start_page(&som.title, s, &mut pages);
        }
        for line in lines {
            if y + lh > bottom {
                y = start_page(&som.title, s, &mut pages);
            }
            if let Some(pg) = pages.last_mut() {
                pg.texts.extend(line.into_iter().map(|(t, x)| Text { s: t, x, y: y + s, size: s, bold: false }));
            }
            y += lh;
        }
        y += gap;
        fresh = false;
    }
    pages
}

/// Tableau en cours de dessin.
struct Table {
    title: String,
    size: f32,
    /// Bords des colonnes.
    x: [f32; 4],
    pages: Vec<Page>,
    y: f32,
    top: f32,
}

impl Table {
    fn row_height(&self, n: usize) -> f32 {
        n as f32 * self.size * 1.3 + self.size * 0.5
    }

    fn new_page(&mut self) {
        self.y = start_page(&self.title, self.size, &mut self.pages);
        self.top = self.y;
        if let Some(pg) = self.pages.last_mut() {
            pg.lines.push([self.x[0], self.y, self.x[3], self.y]);
        }
        self.row(&HEAD.map(|h| vec![h.to_string()]), true);
    }

    fn row(&mut self, cells: &[Vec<String>; 3], bold: bool) {
        let (s, x, y) = (self.size, self.x, self.y);
        let n = cells.iter().map(Vec::len).max().unwrap_or(0).max(1);
        self.y += self.row_height(n);
        let bottom = self.y;
        let Some(pg) = self.pages.last_mut() else { return };
        for (i, c) in cells.iter().enumerate() {
            for (k, t) in c.iter().enumerate() {
                let tx = if i == 1 && !bold { x[i] + s * 0.5 } else { x[i] + (x[i + 1] - x[i] - width(t, bold, s)) / 2.0 };
                pg.texts.push(Text { s: t.clone(), x: tx, y: y + s * 0.25 + k as f32 * s * 1.3 + s, size: s, bold });
            }
        }
        pg.lines.push([x[0], bottom, x[3], bottom]);
    }

    /// Traits verticaux, une fois la hauteur du tableau connue.
    fn close_page(&mut self) {
        let (x, top, y) = (self.x, self.top, self.y);
        if let Some(pg) = self.pages.last_mut() {
            pg.lines.extend(x.map(|x| [x, top, x, y]));
        }
    }
}

/// Mise en page. Sommaire trop long : pages suivantes automatiques, avec titre « (suite) » et pagination.
pub fn layout(som: &Som) -> Vec<Page> {
    let rows: Vec<&Row> = som.rows.iter().filter(|r| r.filled()).collect();
    if rows.is_empty() {
        return Vec::new();
    }
    let mut pages = match som.style {
        Style::Table => table_pages(som, &rows),
        Style::List => list_pages(som, &rows),
    };
    let count = pages.len();
    if count > 1 {
        for (i, p) in pages.iter_mut().enumerate() {
            let s = format!("{}/{count}", i + 1);
            p.texts.push(Text { x: (PAGE_W - reg_width(&s, 9.0)) / 2.0, y: PAGE_H - MARGIN, size: 9.0, bold: false, s });
        }
    }
    pages
}

/// Format tableau, en-tête répété sur chaque page.
fn table_pages(som: &Som, rows: &[&Row]) -> Vec<Page> {
    let s = som.size;
    let (pad, lh, bottom) = (s * 0.5, s * 1.3, PAGE_H - MARGIN - FOOTER);
    let col = |head: &str, get: fn(&Row) -> &str, cap: f32| {
        let w = rows.iter().map(|r| width(get(r).trim(), false, s)).fold(width(head, true, s), f32::max);
        (w + 2.0 * pad + 1.0).min(cap)
    };
    let wa = col(HEAD[0], |r| &r.num, 130.0);
    let wf = col(HEAD[2], |r| &r.folio, 110.0);
    let right = PAGE_W - MARGIN;
    let x = [MARGIN, MARGIN + wa, right - wf, right];
    let mut t = Table { title: som.title.clone(), size: s, x, pages: Vec::new(), y: 0.0, top: 0.0 };
    t.new_page();
    let mut fresh = true; // rien sous l'en-tête de la page courante
    for r in rows {
        let cell = |v: &str, i: usize| wrap(v, false, s, x[i + 1] - x[i] - 2.0 * pad);
        let mut cells = [cell(&r.num, 0), cell(&r.title, 1), cell(&r.folio, 2)];
        loop {
            let n = cells.iter().map(Vec::len).max().unwrap_or(0);
            if n == 0 {
                break;
            }
            if t.y + t.row_height(n) > bottom && !fresh {
                t.close_page();
                t.new_page();
            }
            let fit = (((bottom - t.y - pad) / lh).floor() as usize).max(1); // ligne plus haute qu'une page : suite page suivante
            let rest = cells.each_mut().map(|c| c.split_off(fit.min(c.len())));
            t.row(&cells, false);
            fresh = false;
            cells = rest;
        }
    }
    t.close_page();
    t.pages
}

fn content(p: &Page) -> Vec<u8> {
    let mut out = b"q\n0.85 0 0 RG 0.85 0 0 rg 0.8 w\n".to_vec();
    for [x1, y1, x2, y2] in &p.lines {
        out.extend(format!("{x1:.3} {:.3} m {x2:.3} {:.3} l S\n", PAGE_H - y1, PAGE_H - y2).into_bytes());
    }
    for t in &p.texts {
        let font = if t.bold { FONT_NAME } else { REG_FONT };
        out.extend(format!("BT /{font} {:.3} Tf {:.3} {:.3} Td ", t.size, t.x, PAGE_H - t.y).into_bytes());
        out.extend(pdf_string(&win_ansi(&t.s)));
        out.extend(b" Tj ET\n");
    }
    out.extend(b"Q\n");
    out
}

/// Index (0-based) où insérer les pages dans un document de `n` pages.
pub fn insert_index(pos: Pos, n: usize) -> usize {
    match pos {
        Pos::Start => 0,
        Pos::After(p) => p.clamp(1, n.max(1)).min(n),
        Pos::End => n,
    }
}

/// Insère les pages de sommaire dans le document ; renvoie leur nombre.
pub fn insert(doc: &mut Document, som: &Som, reg: ObjectId, bold: ObjectId) -> Result<usize, String> {
    let pages = layout(som);
    if pages.is_empty() {
        return Ok(0);
    }
    let ids: Vec<ObjectId> = doc.get_pages().into_values().collect();
    let at = insert_index(som.pos, ids.len());
    // page voisine : le sommaire est rangé à côté d'elle, dans le même nœud de l'arbre des pages
    let near = *ids.get(at.saturating_sub(1)).ok_or("PDF sans page.")?;
    let parent = doc.get_dictionary(near).and_then(|d| d.get(b"Parent")).and_then(Object::as_reference).map_err(|e| e.to_string())?;
    let mut new = Vec::new();
    for p in &pages {
        let c = doc.add_object(Stream::new(Dictionary::new(), content(p)));
        let full = || vec![0.into(), 0.into(), PAGE_W.into(), PAGE_H.into()];
        // cadres, rotation et ressources explicites : rien n'est hérité du document
        let id = doc.add_object(dictionary! {
            "Type" => "Page", "Parent" => parent, "Contents" => c, "Rotate" => 0,
            "MediaBox" => full(), "CropBox" => full(), "Resources" => Dictionary::new(),
        });
        add_font_to_page(doc, id, REG_FONT, reg)?;
        add_font_to_page(doc, id, FONT_NAME, bold)?;
        new.push(Object::Reference(id));
    }
    // « Kids » peut être une référence vers un tableau
    let kids_ref = doc.get_dictionary(parent).and_then(|d| d.get(b"Kids")).ok().and_then(|k| k.as_reference().ok());
    let kids = match kids_ref {
        Some(r) => doc.get_object_mut(r).and_then(Object::as_array_mut),
        None => doc.get_object_mut(parent).and_then(Object::as_dict_mut).and_then(|d| d.get_mut(b"Kids")).and_then(Object::as_array_mut),
    }
    .map_err(|e| e.to_string())?;
    let k = kids.iter().position(|o| o.as_reference().ok() == Some(near)).ok_or("Arbre des pages illisible.")? + usize::from(at > 0);
    kids.splice(k..k, new);
    // le nombre de pages change dans tous les nœuds au-dessus
    let mut node = Some(parent);
    for _ in 0..64 {
        let Some(id) = node else { break };
        let d = doc.get_object_mut(id).and_then(Object::as_dict_mut).map_err(|e| e.to_string())?;
        let count = d.get(b"Count").and_then(Object::as_i64).unwrap_or(0);
        d.set("Count", count + pages.len() as i64);
        node = d.get(b"Parent").and_then(Object::as_reference).ok();
    }
    Ok(pages.len())
}

/// PDF ne contenant que le sommaire (aperçu).
pub fn standalone(som: &Som) -> Option<Vec<u8>> {
    let mut doc = Document::with_version("1.5");
    let pages = doc.new_object_id();
    let blank = doc.add_object(dictionary! { "Type" => "Page", "Parent" => pages });
    doc.objects.insert(pages, Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => vec![blank.into()], "Count" => 1 }));
    let cat = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages });
    doc.trailer.set("Root", cat);
    let (reg, bold) = add_fonts(&mut doc);
    let n = insert(&mut doc, &Som { pos: Pos::Start, ..som.clone() }, reg, bold).ok().filter(|n| *n > 0)?;
    doc.delete_pages(&[n as u32 + 1]);
    let mut out = Vec::new();
    doc.save_to(&mut out).ok()?;
    Some(out)
}

/// Polices standard utilisées par les tampons et le sommaire : (normale, grasse).
pub(crate) fn add_fonts(doc: &mut Document) -> (ObjectId, ObjectId) {
    let mut font = |name: &str| doc.add_object(dictionary! { "Type" => "Font", "Subtype" => "Type1", "BaseFont" => name, "Encoding" => "WinAnsiEncoding" });
    (font("Helvetica"), font("Helvetica-Bold"))
}

/// Ligne suivante proposée : numéro de la dernière annexe + 1 si c'est un nombre.
pub fn next_row(rows: &[Row]) -> Row {
    let num = match rows.last() {
        Some(r) => r.num.trim().parse::<u32>().map(|n| n.saturating_add(1).to_string()).unwrap_or_default(),
        None => "1".into(),
    };
    Row { num, ..Row::default() }
}

/// Complète les lignes avec les annexes trouvées (n°, folio) : les intitulés déjà écrits sont gardés.
pub fn merge(rows: &[Row], found: &[(String, String)]) -> Vec<Row> {
    let mut out: Vec<Row> = rows.iter().filter(|r| r.filled()).cloned().collect();
    for (num, folio) in found {
        match out.iter_mut().find(|r| r.num.trim() == num) {
            Some(r) if !folio.is_empty() => r.folio = folio.clone(),
            Some(_) => {}
            None => out.push(Row { num: num.clone(), title: String::new(), folio: folio.clone() }),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(num: &str, title: &str, folio: &str) -> Row {
        Row { num: num.into(), title: title.into(), folio: folio.into() }
    }
    fn many() -> Som {
        let long = "Intitulé assez long pour passer sur plusieurs lignes dans la colonne du milieu, avec œuvre et cætera";
        let rows = (1..=80).map(|i| row(&i.to_string(), &format!("{} T{i}", if i % 3 == 1 { long } else { "Annexe technique" }), &(96 + i * 4).to_string())).collect();
        Som { rows, ..Som::default() }
    }
    /// Arbre des pages à deux niveaux, rotation et cadre hérités : [[p1, p2], [p3]].
    fn nested() -> Document {
        let mut doc = Document::with_version("1.5");
        let root = doc.new_object_id();
        let mut kids = vec![];
        for widths in [vec![401, 402], vec![403]] {
            let node = doc.new_object_id();
            let k: Vec<Object> = widths
                .iter()
                .map(|w| doc.add_object(dictionary! { "Type" => "Page", "Parent" => node, "MediaBox" => vec![0.into(), 0.into(), (*w).into(), 300.into()] }).into())
                .collect();
            let kids_ref = doc.add_object(Object::Array(k)); // Kids indirect
            doc.objects.insert(node, Object::Dictionary(dictionary! { "Type" => "Pages", "Parent" => root, "Kids" => kids_ref, "Count" => widths.len() as i64, "Rotate" => 90 }));
            kids.push(Object::Reference(node));
        }
        doc.objects.insert(root, Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => 3 }));
        let cat = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => root });
        doc.trailer.set("Root", cat);
        doc
    }

    #[test]
    fn lignes_vides_et_page_simple() {
        assert!(layout(&Som::default()).is_empty());
        let p = layout(&Som { rows: vec![row("1", "Plan de situation", "36"), row("2", "", "")], ..Som::default() });
        assert_eq!(p.len(), 1);
        let t: Vec<&str> = p[0].texts.iter().map(|t| t.s.as_str()).collect();
        assert_eq!(t, ["Sommaire des annexes", "Annexe", "Intitulé", "Folio", "1", "Plan de situation", "36"]);
    }

    #[test]
    fn plusieurs_pages_sans_rien_perdre() {
        let pages = layout(&many());
        assert_eq!(pages.len(), 4); // comme la version web
        let words: Vec<&str> = pages.iter().flat_map(|p| &p.texts).flat_map(|t| t.s.split(' ')).collect();
        assert!((1..=80).all(|i| words.contains(&format!("T{i}").as_str())));
        for (i, p) in pages.iter().enumerate() {
            assert!(p.texts.iter().any(|t| t.s == "Intitulé") && p.texts.iter().any(|t| t.s == format!("{}/4", i + 1)));
            for t in &p.texts {
                assert!(t.x >= MARGIN && t.x + width(&t.s, t.bold, t.size) <= PAGE_W - MARGIN + 0.01 && t.y <= PAGE_H - MARGIN, "{t:?}");
            }
            assert!(p.lines.iter().all(|l| l[3] <= PAGE_H - MARGIN - FOOTER + 0.01));
        }
        assert_eq!(wrap(&"X".repeat(300), false, 11.0, 200.0).concat(), "X".repeat(300));
        let huge = layout(&Som { size: 20.0, rows: vec![row("1", &"mot ".repeat(6000), "1")], ..Som::default() });
        assert_eq!(huge.iter().flat_map(|p| &p.texts).flat_map(|t| t.s.split(' ')).filter(|w| *w == "mot").count(), 6000);
    }

    #[test]
    fn format_liste() {
        let rows = vec![row("11", "Procédure A", "42"), row("annexe 12", "Procédure B", "F 53"), row("", "Sans numéro ni folio", "")];
        let p = layout(&Som { style: Style::List, rows, ..Som::default() });
        assert!(p.len() == 1 && p[0].lines.is_empty());
        let t: Vec<&str> = p[0].texts.iter().map(|t| if t.s.starts_with('.') { "..." } else { t.s.as_str() }).collect();
        assert_eq!(t, ["Sommaire des annexes", "Annexe 11 : Procédure A", "...", "F 42", "annexe 12 : Procédure B", "...", "F 53", "Sans numéro ni folio"]);

        let pages = layout(&Som { style: Style::List, ..many() });
        assert_eq!(pages.len(), 4); // comme la version web
        let words: Vec<&str> = pages.iter().flat_map(|p| &p.texts).flat_map(|t| t.s.split(' ')).collect();
        assert!((1..=80).all(|i| words.contains(&format!("T{i}").as_str())));
        for p in &pages {
            for (i, t) in p.texts.iter().enumerate() {
                let end = t.x + width(&t.s, t.bold, t.size);
                assert!(t.x >= MARGIN && end <= PAGE_W - MARGIN + 0.01 && t.y <= PAGE_H - MARGIN, "{t:?}");
                assert!(p.texts[i + 1..].iter().all(|u| u.y != t.y || u.x >= end), "chevauchement : {t:?}");
            }
        }
        let huge = layout(&Som { style: Style::List, size: 20.0, rows: vec![row("1", &"mot ".repeat(6000), "1")], ..Som::default() });
        assert_eq!(huge.iter().flat_map(|p| &p.texts).flat_map(|t| t.s.split(' ')).filter(|w| *w == "mot").count(), 6000);
    }

    #[test]
    fn insertion_dans_un_arbre_de_pages() {
        for (pos, at) in [(Pos::Start, 0), (Pos::After(1), 1), (Pos::After(2), 2), (Pos::After(99), 3), (Pos::End, 3)] {
            let mut doc = nested();
            let (reg, bold) = add_fonts(&mut doc);
            assert_eq!(insert(&mut doc, &Som { pos, ..many() }, reg, bold).unwrap(), 4);
            let mut out = Vec::new();
            doc.save_to(&mut out).unwrap();
            let doc = Document::load_mem(&out).unwrap();
            let widths: Vec<i64> = doc.get_pages().values().map(|id| crate::media_box(&doc, *id)[2] as i64).collect();
            let mut want = vec![401, 402, 403];
            want.splice(at..at, [595; 4]);
            assert_eq!(widths, want, "{pos:?}");
            let ids: Vec<ObjectId> = doc.get_pages().into_values().collect();
            assert_eq!(crate::rotation(&doc, ids[at]), 0);
            assert!(String::from_utf8_lossy(&doc.get_page_content(ids[at])).contains("(Sommaire des annexes) Tj"));
            let root = doc.catalog().unwrap().get(b"Pages").unwrap().as_reference().unwrap();
            assert_eq!(doc.get_dictionary(root).unwrap().get(b"Count").unwrap().as_i64().unwrap(), 7);
        }
    }

    #[test]
    fn apercu_ligne_suivante_et_remplissage() {
        assert!(standalone(&Som::default()).is_none());
        let doc = Document::load_mem(&standalone(&many()).unwrap()).unwrap();
        assert_eq!(doc.get_pages().len(), 4);
        assert_eq!(next_row(&[row("4", "", "")]).num, "5");
        assert_eq!(next_row(&[row("B", "", "")]).num, "");
        let found = [("1".to_string(), "36".to_string()), ("2".to_string(), "40".to_string())];
        assert_eq!(merge(&[row("1", "Plan", ""), row("3", "", "")], &found), [row("1", "Plan", "36"), row("2", "", "40")]);
    }
}
