use wasm_bindgen::JsValue;

use rustex1_kit::js;

fn ls_get(key: &str) -> Option<String> {
    let storage = js::get(&js::global(), "localStorage");
    if js::is_missing(&storage) || storage.is_null() {
        return None;
    }
    js::call(&storage, "getItem", &[JsValue::from_str(key)]).as_string()
}

fn ls_set(key: &str, value: &str) {
    let storage = js::get(&js::global(), "localStorage");
    if js::is_missing(&storage) || storage.is_null() {
        return;
    }
    js::call(&storage, "setItem", &[JsValue::from_str(key), JsValue::from_str(value)]);
}

pub fn ls_bool(key: &str, default: bool) -> bool {
    match ls_get(key).as_deref() {
        Some("true") => true,
        Some("false") => false,
        _ => default,
    }
}

pub fn ls_set_bool(key: &str, value: bool) {
    ls_set(key, if value { "true" } else { "false" });
}

pub fn ls_bool_flag(key: &str) -> bool {
    ls_get(key).as_deref() == Some("1")
}

pub fn ls_set_flag(key: &str, value: bool) {
    ls_set(key, if value { "1" } else { "0" });
}

pub fn ls_object(key: &str) -> Option<JsValue> {
    let text = ls_get(key)?;
    let json = js::get(&js::global(), "JSON");
    let parsed = js::call(&json, "parse", &[JsValue::from_str(&text)]);
    if parsed.is_object() {
        Some(parsed)
    } else {
        None
    }
}

pub fn ls_set_object(key: &str, value: &JsValue) {
    let json = js::get(&js::global(), "JSON");
    let text = js::call(&json, "stringify", &[value.clone()]);
    ls_set(key, &text.as_string().unwrap_or_default());
}

pub fn ls_str_list(key: &str) -> Option<JsValue> {
    let text = ls_get(key)?;
    let json = js::get(&js::global(), "JSON");
    let parsed = js::call(&json, "parse", &[JsValue::from_str(&text)]);
    if js_sys::Array::is_array(&parsed) {
        Some(parsed)
    } else {
        None
    }
}

pub fn ls_set_str_list(key: &str, values: &JsValue) {
    let json = js::get(&js::global(), "JSON");
    let text = js::call(&json, "stringify", &[values.clone()]);
    ls_set(key, &text.as_string().unwrap_or_default());
}

pub fn esc_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

pub fn format_elapsed(ms: f64) -> String {
    let seconds = ms.max(0.0) / 1000.0;
    if seconds < 60.0 {
        return format!("{seconds:.3}s");
    }
    let total = seconds.round() as u64;
    if total < 3600 {
        return format!("{}m {}s", total / 60, total % 60);
    }
    let (hours, rest) = (total / 3600, total % 3600);
    format!("{hours}h {}m {}s", rest / 60, rest % 60)
}



// ============================ markdown ============================
//
// A CommonMark + GFM renderer for agent replies.
//
// Block level: ATX + setext headings, blockquotes (nested, lazy), lists
// (bullet/ordered, nested, loose/tight, start attr), fenced (``` and ~~~)
// and indented code, thematic breaks, HTML blocks, link reference
// definitions, GFM tables, paragraphs.
// Inline: code spans (multi-backtick), emphasis/strong (* _ ** __ ***),
// strikethrough (~~), links (inline + reference + shortcut), images,
// autolinks <url>/<email>, bare http(s):// URLs, backslash escapes,
// hard/soft breaks, and the app's {{stage:}}/{{icon:}} marks.
//
// Raw HTML is escaped rather than passed through: the output is injected
// via innerHTML, so markdown structure is honored but HTML injection is
// not. Entities are likewise left escaped.

use std::collections::HashMap;

type Refs = HashMap<String, (String, Option<String>)>;

pub fn markdown_to_html(src: &str) -> String {
    let src = src.replace("\r\n", "\n").replace('\r', "\n");
    let (body, refs) = extract_ref_defs(&src);
    let lines: Vec<&str> = body.split('\n').collect();
    let md = Md { refs };
    md.blocks(&lines)
}

pub fn stage_var(path: &str) -> String {
    let safe: String = path.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
    format!("--stage-{safe}")
}

// ---------- link reference definitions ----------

fn extract_ref_defs(src: &str) -> (String, Refs) {
    let mut refs: Refs = HashMap::new();
    let mut kept: Vec<&str> = Vec::new();
    for line in src.split('\n') {
        match parse_ref_def(line) {
            Some((label, dest, title)) => {
                refs.insert(label.to_ascii_lowercase(), (dest, title));
            }
            None => kept.push(line),
        }
    }
    (kept.join("\n"), refs)
}

fn parse_ref_def(line: &str) -> Option<(String, String, Option<String>)> {
    if leading_spaces(line) >= 4 {
        return None;
    }
    let t = line.trim_start();
    if !t.starts_with('[') {
        return None;
    }
    let close = t.find(']')?;
    let label = &t[1..close];
    if label.is_empty() || label.contains(['[', ']']) {
        return None;
    }
    let rest = t[close + 1..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let (dest, after) = if let Some(r) = rest.strip_prefix('<') {
        let end = r.find('>')?;
        let d = &r[..end];
        if d.contains(['<', '>']) {
            return None;
        }
        (d.to_string(), &r[end + 1..])
    } else {
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        if end == 0 {
            return None;
        }
        (rest[..end].to_string(), &rest[end..])
    };
    let after = after.trim_start();
    let (title, after_title) = match after.chars().next() {
        None => (None, after),
        Some(q) if q == '"' || q == '\'' || q == '(' => {
            let closing = if q == '(' { ')' } else { q };
            let inner = &after[q.len_utf8()..];
            let end = inner.find(closing)?;
            (Some(inner[..end].to_string()), &inner[end + closing.len_utf8()..])
        }
        _ => (None, after),
    };
    if !after_title.trim().is_empty() {
        return None;
    }
    Some((label.to_string(), dest, title))
}

// ---------- block helpers ----------

fn leading_spaces(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

fn is_thematic_break(s: &str) -> bool {
    let t = s.trim();
    if t.is_empty() {
        return false;
    }
    let c = t.chars().next().unwrap();
    if c != '-' && c != '*' && c != '_' {
        return false;
    }
    let mut count = 0;
    for ch in t.chars() {
        if ch == c {
            count += 1;
        } else if ch != ' ' {
            return false;
        }
    }
    count >= 3
}

/// (marker width incl. trailing spaces, is_ordered, start number)
fn list_marker(s: &str) -> Option<(usize, bool, u64)> {
    let b: Vec<char> = s.chars().collect();
    if b.is_empty() {
        return None;
    }
    if matches!(b[0], '-' | '*' | '+') {
        if b.len() == 1 {
            return Some((1, false, 1));
        }
        if b[1] == ' ' {
            let mut w = 1;
            while w < b.len() && b[w] == ' ' {
                w += 1;
            }
            return Some((w, false, 1));
        }
        return None;
    }
    if b[0].is_ascii_digit() {
        let mut d = 0;
        let mut num: u64 = 0;
        while d < b.len() && b[d].is_ascii_digit() {
            num = num.saturating_mul(10) + u64::from(b[d] as u8 - b'0');
            d += 1;
        }
        if d < b.len() && (b[d] == '.' || b[d] == ')') {
            if d + 1 == b.len() {
                return Some((d + 1, true, num));
            }
            if b[d + 1] == ' ' {
                let mut w = d + 1;
                while w < b.len() && b[w] == ' ' {
                    w += 1;
                }
                return Some((w, true, num));
            }
        }
    }
    None
}

fn can_interrupt_paragraph(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    if s.starts_with('#') {
        let h = s.chars().take_while(|&c| c == '#').count();
        if h <= 6 {
            let rest = &s[h..];
            if rest.is_empty() || rest.starts_with([' ', '\t']) {
                return true;
            }
        }
    }
    if s.starts_with("```") || s.starts_with("~~~") {
        return true;
    }
    if is_thematic_break(s) {
        return true;
    }
    let t = s.trim();
    if !t.is_empty() && t.chars().all(|c| c == '=') {
        return true;
    }
    if !t.is_empty() && t.chars().all(|c| c == '-') {
        return true;
    }
    if s.starts_with('>') {
        return true;
    }
    if let Some((_, is_ordered, num)) = list_marker(s) {
        if !is_ordered || num == 1 {
            return true;
        }
    }
    is_html_block_start(s)
}

fn is_html_block_start(s: &str) -> bool {
    let Some(rest) = s.strip_prefix('<') else { return false };
    let b: Vec<char> = rest.chars().collect();
    let mut i = 0;
    if i < b.len() && (b[i] == '/' || b[i] == '!' || b[i] == '?') {
        return true; // closing tag, comment, PI, declaration, CDATA
    }
    if i >= b.len() || !b[i].is_ascii_alphabetic() {
        return false;
    }
    while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == '-') {
        i += 1;
    }
    // a real tag name is followed by whitespace, '>', '/' or end — not ':' (as in <http://…>)
    i < b.len() && (b[i].is_whitespace() || b[i] == '>' || b[i] == '/')
}

fn is_closing_fence(line: &str, fc: char, flen: usize) -> bool {
    let li = leading_spaces(line);
    if li > 3 {
        return false;
    }
    let lc = &line[li..];
    let run = lc.chars().take_while(|&c| c == fc).count();
    run >= flen && lc[run..].trim().is_empty()
}

fn strip_single_p(html: &str) -> String {
    let h = html.trim();
    if let Some(inner) = h.strip_prefix("<p>").and_then(|s| s.strip_suffix("</p>")) {
        let blocks = ["<p>", "<ul>", "<ol>", "<pre>", "<blockquote>", "<hr>", "<table>", "<h1>", "<h2>", "<h3>", "<h4>", "<h5>", "<h6>"];
        if !blocks.iter().any(|b| inner.contains(b)) {
            return inner.to_string();
        }
    }
    html.to_string()
}

// ---------- GFM tables ----------

fn table_cells(line: &str) -> Option<Vec<String>> {
    let line = line.trim();
    if line.is_empty() {
        return None;
    }
    let mut cells = vec![String::new()];
    let mut chars = line.chars().peekable();
    let mut in_code = false;
    let mut separators = 0;
    while let Some(ch) = chars.next() {
        if ch == '\\' && chars.peek() == Some(&'|') {
            chars.next();
            cells.last_mut().unwrap().push('|');
        } else if ch == '`' {
            in_code = !in_code;
            cells.last_mut().unwrap().push(ch);
        } else if ch == '|' && !in_code {
            separators += 1;
            cells.push(String::new());
        } else {
            cells.last_mut().unwrap().push(ch);
        }
    }
    if separators == 0 {
        return None;
    }
    if line.starts_with('|') {
        cells.remove(0);
    }
    if line.ends_with('|') && cells.last().is_some_and(|s| s.trim().is_empty()) {
        cells.pop();
    }
    Some(cells.into_iter().map(|s| s.trim().to_string()).collect())
}

fn table_delimiter(line: &str) -> Option<Vec<&'static str>> {
    table_cells(line)?.iter().map(|cell| {
        let dashes = cell.trim_matches(':');
        if dashes.is_empty() || !dashes.chars().all(|c| c == '-') {
            return None;
        }
        Some(match (cell.starts_with(':'), cell.ends_with(':')) {
            (true, true) => "center",
            (false, true) => "right",
            (true, false) => "left",
            _ => "",
        })
    }).collect()
}

// ---------- the block parser ----------

struct Md {
    refs: Refs,
}

impl Md {
    fn blocks(&self, lines: &[&str]) -> String {
        let mut out = String::new();
        let mut i = 0;
        while i < lines.len() {
            let line = lines[i];
            let indent = leading_spaces(line);

            if line.trim().is_empty() {
                i += 1;
                continue;
            }

            // indented code
            if indent >= 4 {
                let mut code: Vec<String> = Vec::new();
                while i < lines.len() {
                    let l = lines[i];
                    if l.trim().is_empty() {
                        let mut j = i;
                        while j < lines.len() && lines[j].trim().is_empty() {
                            j += 1;
                        }
                        if j < lines.len() && leading_spaces(lines[j]) >= 4 {
                            for _ in i..j {
                                code.push(String::new());
                            }
                            i = j;
                            continue;
                        }
                        break;
                    }
                    if leading_spaces(l) >= 4 {
                        code.push(l[4..].to_string());
                        i += 1;
                    } else {
                        break;
                    }
                }
                out.push_str(&format!("<pre><code>{}</code></pre>", esc_html(&code.join("\n"))));
                continue;
            }

            let content = &line[indent..];

            // fenced code
            if content.starts_with("```") || content.starts_with("~~~") {
                let fc = content.chars().next().unwrap();
                let flen = content.chars().take_while(|&c| c == fc).count();
                let info = content[flen..].trim();
                let mut body: Vec<String> = Vec::new();
                i += 1;
                while i < lines.len() && !is_closing_fence(lines[i], fc, flen) {
                    body.push(lines[i].to_string());
                    i += 1;
                }
                if i < lines.len() {
                    i += 1;
                }
                let cls = if info.is_empty() {
                    String::new()
                } else {
                    format!(" class=\"language-{}\"", esc_html(info.split_whitespace().next().unwrap_or("")))
                };
                out.push_str(&format!("<pre><code{cls}>{}</code></pre>", esc_html(&body.join("\n"))));
                continue;
            }

            // ATX heading
            if content.starts_with('#') {
                let h = content.chars().take_while(|&c| c == '#').count();
                if h <= 6 {
                    let rest = &content[h..];
                    if rest.is_empty() || rest.starts_with([' ', '\t']) {
                        let text = rest.trim().trim_end_matches('#').trim_end();
                        out.push_str(&format!("<h{h}>{}</h{h}>", self.inline(text)));
                        i += 1;
                        continue;
                    }
                }
            }

            // thematic break
            if is_thematic_break(content) {
                out.push_str("<hr>");
                i += 1;
                continue;
            }

            // blockquote
            if content.starts_with('>') {
                let (html, next) = self.blockquote(lines, i);
                out.push_str(&html);
                i = next;
                continue;
            }

            // list
            if list_marker(content).is_some() {
                let (html, next) = self.list(lines, i);
                out.push_str(&html);
                i = next;
                continue;
            }

            // HTML block (escaped for safety)
            if is_html_block_start(content) {
                let mut body: Vec<String> = Vec::new();
                while i < lines.len() && !lines[i].trim().is_empty() {
                    body.push(lines[i].to_string());
                    i += 1;
                }
                out.push_str(&esc_html(&body.join("\n")));
                continue;
            }

            // GFM table
            if i + 1 < lines.len() {
                if let (Some(header), Some(align)) = (table_cells(content), table_delimiter(lines[i + 1])) {
                    if header.len() == align.len() {
                        let mut tbl = String::new();
                        tbl.push_str("<div class=\"md-table-wrap\"><table><thead><tr>");
                        for (cell, a) in header.iter().zip(&align) {
                            self.table_cell(&mut tbl, "th", cell, a);
                        }
                        tbl.push_str("</tr></thead><tbody>");
                        i += 2;
                        while i < lines.len() {
                            let Some(cells) = table_cells(lines[i]) else { break };
                            tbl.push_str("<tr>");
                            for (col, a) in align.iter().enumerate() {
                                self.table_cell(&mut tbl, "td", cells.get(col).map_or("", String::as_str), a);
                            }
                            tbl.push_str("</tr>");
                            i += 1;
                        }
                        tbl.push_str("</tbody></table></div>");
                        out.push_str(&tbl);
                        continue;
                    }
                }
            }

            // paragraph (with setext-heading check)
            let mut para: Vec<String> = Vec::new();
            while i < lines.len() {
                let l = lines[i];
                if l.trim().is_empty() {
                    break;
                }
                let li = leading_spaces(l);
                if li >= 4 {
                    break;
                }
                let lc = &l[li..];
                if can_interrupt_paragraph(lc) {
                    break;
                }
                para.push(lc.trim().to_string());
                i += 1;
            }
            if i < lines.len() && !para.is_empty() {
                let ul = lines[i].trim();
                if leading_spaces(lines[i]) <= 3 && !ul.is_empty() {
                    if ul.chars().all(|c| c == '=') {
                        out.push_str(&format!("<h1>{}</h1>", self.inline(&para.join("\n"))));
                        i += 1;
                        continue;
                    }
                    if ul.chars().all(|c| c == '-') {
                        out.push_str(&format!("<h2>{}</h2>", self.inline(&para.join("\n"))));
                        i += 1;
                        continue;
                    }
                }
            }
            out.push_str(&format!("<p>{}</p>", self.inline(&para.join("\n"))));
        }
        out
    }

    fn table_cell(&self, out: &mut String, tag: &str, cell: &str, alignment: &str) {
        let class = if alignment.is_empty() {
            String::new()
        } else {
            format!(" class=\"md-align-{alignment}\"")
        };
        out.push_str(&format!("<{tag}{class}>{}</{tag}>", self.inline(cell)));
    }

    fn blockquote(&self, lines: &[&str], start: usize) -> (String, usize) {
        let mut inner: Vec<String> = Vec::new();
        let mut i = start;
        while i < lines.len() {
            let line = lines[i];
            let li = leading_spaces(line);
            if li <= 3 {
                let lc = &line[li..];
                if lc.starts_with('>') {
                    let rest = &lc[1..];
                    let rest = rest.strip_prefix(' ').unwrap_or(rest);
                    inner.push(rest.to_string());
                    i += 1;
                    continue;
                }
            }
            // lazy continuation
            if !line.trim().is_empty() && leading_spaces(line) < 4 && !can_interrupt_paragraph(&line[leading_spaces(line)..]) {
                inner.push(line.trim().to_string());
                i += 1;
                continue;
            }
            break;
        }
        let html = self.blocks(&inner.iter().map(|s| s.as_str()).collect::<Vec<_>>());
        (format!("<blockquote>{html}</blockquote>"), i)
    }

    fn list(&self, lines: &[&str], start: usize) -> (String, usize) {
        let base_indent = leading_spaces(lines[start]);
        let (_, is_ordered, start_num) = match list_marker(&lines[start][base_indent..]) {
            Some(x) => x,
            None => return (String::new(), start),
        };
        let tag = if is_ordered { "ol" } else { "ul" };

        let mut items: Vec<String> = Vec::new();
        let mut loose = false;
        let mut i = start;
        let mut pending_blank = false;

        while i < lines.len() {
            let line = lines[i];
            if line.trim().is_empty() {
                let mut j = i;
                while j < lines.len() && lines[j].trim().is_empty() {
                    j += 1;
                }
                if j < lines.len() {
                    let ji = leading_spaces(lines[j]);
                    if ji >= base_indent && list_marker(&lines[j][ji..]).is_some() {
                        pending_blank = true;
                        i = j;
                        continue;
                    }
                }
                break;
            }
            let li = leading_spaces(line);
            if li < base_indent {
                break;
            }
            if li == base_indent {
                if list_marker(&line[li..]).is_none() {
                    break;
                }
                if pending_blank {
                    loose = true;
                    pending_blank = false;
                }
                let (mw, _, _) = list_marker(&line[li..]).unwrap();
                let ci = li + mw;
                let mut item_lines: Vec<String> = vec![line[li + mw..].to_string()];
                i += 1;
                let mut item_blank = false;
                while i < lines.len() {
                    let l = lines[i];
                    if l.trim().is_empty() {
                        item_blank = true;
                        i += 1;
                        continue;
                    }
                    let lli = leading_spaces(l);
                    if lli >= ci {
                        if item_blank {
                            item_lines.push(String::new());
                            item_blank = false;
                            loose = true;
                        }
                        item_lines.push(l[ci..].to_string());
                        i += 1;
                    } else {
                        if item_blank {
                            pending_blank = true;
                        }
                        break;
                    }
                }
                if item_blank {
                    pending_blank = true;
                }
                let html = self.blocks(&item_lines.iter().map(|s| s.as_str()).collect::<Vec<_>>());
                items.push(html);
                continue;
            }
            break;
        }

        let mut out = String::new();
        if is_ordered && start_num != 1 {
            out.push_str(&format!("<ol start=\"{start_num}\">"));
        } else {
            out.push_str(&format!("<{tag}>"));
        }
        for html in &items {
            if loose {
                out.push_str(&format!("<li>{html}</li>"));
            } else {
                out.push_str(&format!("<li>{}</li>", strip_single_p(html)));
            }
        }
        out.push_str(&format!("</{tag}>"));
        (out, i)
    }

    // ---------- inline ----------

    fn inline(&self, text: &str) -> String {
        render(&process(text, &self.refs))
    }
}

// ---------- inline parser ----------

#[derive(Clone)]
enum Node {
    Text(String),
    Code(String),
    Html(String),
    Raw(String),
    Emphasis { tag: &'static str, children: Vec<Node> },
    Link { href: String, title: Option<String>, children: Vec<Node>, is_image: bool },
    Break,
    Delim { ch: char, len: usize, can_open: bool, can_close: bool },
}

fn process(text: &str, refs: &Refs) -> Vec<Node> {
    let nodes = tokenize(text, refs);
    let matches = match_emphasis(&nodes);
    build_tree(&nodes, &matches, 0, nodes.len())
}

fn tokenize(text: &str, refs: &Refs) -> Vec<Node> {
    let b: Vec<char> = text.chars().collect();
    let mut nodes: Vec<Node> = Vec::new();
    let mut buf = String::new();
    let mut i = 0;
    macro_rules! flush {
        () => {
            if !buf.is_empty() {
                nodes.push(Node::Text(std::mem::take(&mut buf)));
            }
        };
    }
    while i < b.len() {
        match b[i] {
            '\\' => {
                if i + 1 < b.len() && b[i + 1].is_ascii_punctuation() {
                    buf.push(b[i + 1]);
                    i += 2;
                } else if i + 1 < b.len() && b[i + 1] == '\n' {
                    flush!();
                    nodes.push(Node::Break);
                    i += 2;
                } else {
                    buf.push('\\');
                    i += 1;
                }
            }
            '`' => {
                let run = count_run(&b, i, '`');
                match find_run(&b, i + run, '`', run) {
                    Some(close) => {
                        flush!();
                        let mut content: String = b[i + run..close].iter().collect();
                        if content.len() >= 2 && content.starts_with(' ') && content.ends_with(' ') && content.trim().len() > 0 {
                            content = content[1..content.len() - 1].to_string();
                        }
                        content = content.replace('\n', " ");
                        nodes.push(Node::Code(content));
                        i = close + run;
                    }
                    None => {
                        buf.push_str(&"`".repeat(run));
                        i += run;
                    }
                }
            }
            '<' => {
                if let Some((html, next)) = parse_autolink(&b, i) {
                    flush!();
                    nodes.push(Node::Raw(html));
                    i = next;
                } else if let Some(next) = parse_html_tag(&b, i) {
                    flush!();
                    nodes.push(Node::Html(b[i..next].iter().collect()));
                    i = next;
                } else {
                    buf.push('<');
                    i += 1;
                }
            }
            '{' => {
                if i + 1 < b.len() && b[i + 1] == '{' {
                    if let Some((html, next)) = parse_mark(&b, i) {
                        flush!();
                        nodes.push(Node::Raw(html));
                        i = next;
                        continue;
                    }
                    buf.push_str("{{");
                    i += 2;
                } else {
                    buf.push('{');
                    i += 1;
                }
            }
            '!' => {
                if i + 1 < b.len() && b[i + 1] == '[' {
                    if let Some((node, next)) = parse_link_image(&b, i + 1, true, refs) {
                        flush!();
                        nodes.push(node);
                        i = next;
                        continue;
                    }
                }
                buf.push('!');
                i += 1;
            }
            '[' => {
                if let Some((node, next)) = parse_link_image(&b, i, false, refs) {
                    flush!();
                    nodes.push(node);
                    i = next;
                    continue;
                }
                buf.push('[');
                i += 1;
            }
            '*' | '_' => {
                let ch = b[i];
                let run = count_run(&b, i, ch);
                flush!();
                nodes.push(Node::Delim {
                    ch,
                    len: run,
                    can_open: can_open_emph(&b, i, run, ch),
                    can_close: can_close_emph(&b, i, run, ch),
                });
                i += run;
            }
            '~' => {
                if i + 1 < b.len() && b[i + 1] == '~' {
                    let run = count_run(&b, i, '~');
                    flush!();
                    nodes.push(Node::Delim {
                        ch: '~',
                        len: run,
                        can_open: true,
                        can_close: true,
                    });
                    i += run;
                } else {
                    buf.push('~');
                    i += 1;
                }
            }
            'h' | 'H' => {
                if can_bare_url(&b, i) {
                    let (url, next) = scan_bare_url(&b, i);
                    flush!();
                    nodes.push(Node::Raw(format!(
                        "<a href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\">{}</a>",
                        esc_html(&url),
                        esc_html(&url)
                    )));
                    i = next;
                    continue;
                }
                buf.push(b[i]);
                i += 1;
            }
            '\n' => {
                let trimmed = buf.trim_end();
                buf = trimmed.to_string();
                flush!();
                nodes.push(Node::Break);
                i += 1;
            }
            _ => {
                buf.push(b[i]);
                i += 1;
            }
        }
    }
    flush!();
    nodes
}

fn count_run(b: &[char], i: usize, ch: char) -> usize {
    let mut n = 0;
    while i + n < b.len() && b[i + n] == ch {
        n += 1;
    }
    n
}

fn find_run(b: &[char], from: usize, ch: char, len: usize) -> Option<usize> {
    let mut i = from;
    while i < b.len() {
        if b[i] == ch && count_run(b, i, ch) >= len {
            return Some(i);
        }
        i += 1;
    }
    None
}

// ----- emphasis flanking -----

fn is_left_flanking(b: &[char], i: usize, run: usize) -> bool {
    let after = i + run;
    if after >= b.len() || b[after].is_whitespace() {
        return false;
    }
    let after_punct = b[after].is_ascii_punctuation();
    let before_ws = i == 0 || b[i - 1].is_whitespace();
    let before_punct = i > 0 && b[i - 1].is_ascii_punctuation();
    !after_punct || before_ws || before_punct
}

fn is_right_flanking(b: &[char], i: usize, run: usize) -> bool {
    if i == 0 || b[i - 1].is_whitespace() {
        return false;
    }
    let before_punct = b[i - 1].is_ascii_punctuation();
    let after = i + run;
    let after_ws = after >= b.len() || b[after].is_whitespace();
    let after_punct = after < b.len() && b[after].is_ascii_punctuation();
    !before_punct || after_ws || after_punct
}

fn can_open_emph(b: &[char], i: usize, run: usize, ch: char) -> bool {
    let lf = is_left_flanking(b, i, run);
    if ch == '*' {
        return lf;
    }
    // '_' : not right-flanking, or preceded by punctuation
    lf && (!is_right_flanking(b, i, run) || (i > 0 && b[i - 1].is_ascii_punctuation()))
}

fn can_close_emph(b: &[char], i: usize, run: usize, ch: char) -> bool {
    let rf = is_right_flanking(b, i, run);
    if ch == '*' {
        return rf;
    }
    rf && (!is_left_flanking(b, i, run) || (i + run < b.len() && b[i + run].is_ascii_punctuation()))
}

fn match_emphasis(nodes: &[Node]) -> HashMap<usize, usize> {
    let mut matches: HashMap<usize, usize> = HashMap::new();
    let mut stack: Vec<usize> = Vec::new();
    for (i, node) in nodes.iter().enumerate() {
        if let Node::Delim { ch, can_open, can_close, .. } = node {
            let mut closed = false;
            if *can_close {
                let mut found = None;
                for &oi in stack.iter().rev() {
                    if let Node::Delim { ch: och, .. } = &nodes[oi] {
                        if och == ch {
                            found = Some(oi);
                            break;
                        }
                    }
                }
                if let Some(oi) = found {
                    matches.insert(oi, i);
                    stack.retain(|&x| x != oi);
                    closed = true;
                }
            }
            if *can_open && !closed {
                stack.push(i);
            }
        }
    }
    matches
}

fn build_tree(nodes: &[Node], matches: &HashMap<usize, usize>, start: usize, end: usize) -> Vec<Node> {
    let mut result: Vec<Node> = Vec::new();
    let mut i = start;
    while i < end {
        if let Node::Delim { ch, len, .. } = &nodes[i] {
            let (ch, len) = (*ch, *len);
            if let Some(&closer) = matches.get(&i) {
                if closer < end {
                    let cl = match &nodes[closer] {
                        Node::Delim { len, .. } => *len,
                        _ => 0,
                    };
                    let used = if ch == '~' {
                        2.min(len).min(cl)
                    } else if len >= 3 && cl >= 3 {
                        3
                    } else if len >= 2 && cl >= 2 {
                        2
                    } else {
                        1
                    };
                    let tag = if ch == '~' {
                        "del"
                    } else if len >= 3 && cl >= 3 {
                        "emstrong"
                    } else if len >= 2 && cl >= 2 {
                        "strong"
                    } else {
                        "em"
                    };
                    if len > used {
                        result.push(Node::Text(ch.to_string().repeat(len - used)));
                    }
                    let content = build_tree(nodes, matches, i + 1, closer);
                    result.push(Node::Emphasis { tag, children: content });
                    if cl > used {
                        result.push(Node::Text(ch.to_string().repeat(cl - used)));
                    }
                    i = closer + 1;
                    continue;
                }
            }
        }
        result.push(nodes[i].clone());
        i += 1;
    }
    result
}

fn render(nodes: &[Node]) -> String {
    let mut out = String::new();
    for node in nodes {
        match node {
            Node::Text(t) => {
                for (idx, part) in t.split('\n').enumerate() {
                    if idx > 0 {
                        out.push_str("<br>");
                    }
                    out.push_str(&esc_html(part));
                }
            }
            Node::Code(c) => out.push_str(&format!("<code>{}</code>", esc_html(c))),
            Node::Html(h) => out.push_str(&esc_html(h)),
            Node::Raw(h) => out.push_str(h),
            Node::Emphasis { tag, children } => {
                let inner = render(children);
                if *tag == "emstrong" {
                    out.push_str(&format!("<em><strong>{inner}</strong></em>"));
                } else {
                    out.push_str(&format!("<{tag}>{inner}</{tag}>"));
                }
            }
            Node::Link { href, title, children, is_image } => {
                let inner = render(children);
                let t = title.as_ref().map(|t| format!(" title=\"{}\"", esc_html(t))).unwrap_or_default();
                if *is_image {
                    out.push_str(&format!("<img src=\"{}\" alt=\"{}\" loading=\"lazy\"{t}>", esc_html(href), esc_html(&inner)));
                } else {
                    out.push_str(&format!("<a href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\"{t}>{inner}</a>", esc_html(href)));
                }
            }
            Node::Break => out.push_str("<br>"),
            Node::Delim { ch, len, .. } => out.push_str(&esc_html(&ch.to_string().repeat(*len))),
        }
    }
    out
}

// ----- autolinks / html / marks -----

fn parse_autolink(b: &[char], i: usize) -> Option<(String, usize)> {
    if b[i] != '<' {
        return None;
    }
    let mut j = i + 1;
    while j < b.len() && b[j] != '>' && b[j] != '<' && !b[j].is_whitespace() {
        j += 1;
    }
    if j >= b.len() || b[j] != '>' {
        return None;
    }
    let inner: String = b[i + 1..j].iter().collect();
    let is_email = inner.contains('@') && !inner.contains(':') && !inner.contains('/');
    let has_scheme = has_uri_scheme(&inner);
    if !is_email && !has_scheme {
        return None;
    }
    let href = if is_email { format!("mailto:{inner}") } else { inner.clone() };
    Some((
        format!("<a href=\"{}\" target=\"_blank\" rel=\"noopener noreferrer\">{}</a>", esc_html(&href), esc_html(&inner)),
        j + 1,
    ))
}

fn has_uri_scheme(s: &str) -> bool {
    let Some((scheme, _)) = s.split_once(':') else { return false };
    scheme.len() >= 2
        && scheme.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
        && scheme.chars().all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '-' || c == '.')
}

fn parse_html_tag(b: &[char], i: usize) -> Option<usize> {
    if b[i] != '<' {
        return None;
    }
    let mut j = i + 1;
    if j < b.len() && (b[j] == '!' || b[j] == '?' || b[j] == '/') {
        j += 1;
    }
    if j >= b.len() || !b[j].is_ascii_alphabetic() {
        return None;
    }
    while j < b.len() && (b[j].is_ascii_alphanumeric() || b[j] == '-') {
        j += 1;
    }
    // attributes until '>'
    while j < b.len() && b[j] != '>' {
        j += 1;
    }
    if j < b.len() {
        Some(j + 1)
    } else {
        None
    }
}

fn parse_mark(b: &[char], i: usize) -> Option<(String, usize)> {
    if b[i] != '{' || b.get(i + 1) != Some(&'{') {
        return None;
    }
    let mut j = i + 2;
    let mut token = String::new();
    while j < b.len() && b[j] != '}' {
        token.push(b[j]);
        j += 1;
    }
    if j >= b.len() || b[j] != '}' || b.get(j + 1) != Some(&'}') {
        return None;
    }
    j += 2;
    let html = match token.split_once(':') {
        Some(("stage", path)) if !path.is_empty() => Some(format!(
            "<i class=\"ph ph-cube md-mark\" aria-hidden=\"true\" style=\"color: var({}, var(--mjs-accent))\"></i>",
            stage_var(path)
        )),
        Some(("icon", name)) if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') => {
            Some(format!("<i class=\"ph ph-{name} md-mark\" aria-hidden=\"true\"></i>"))
        }
        _ => None,
    };
    match html {
        Some(h) => Some((h, j)),
        None => None,
    }
}

// ----- links & images -----

fn find_matching_bracket(b: &[char], start: usize) -> Option<usize> {
    let mut depth = 0;
    let mut i = start;
    while i < b.len() {
        if b[i] == '\\' {
            i += 2;
            continue;
        }
        if b[i] == '[' {
            depth += 1;
        } else if b[i] == ']' {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

fn find_matching_paren(b: &[char], start: usize) -> Option<usize> {
    let mut depth = 0;
    let mut i = start;
    while i < b.len() {
        if b[i] == '\\' {
            i += 2;
            continue;
        }
        if b[i] == '(' {
            depth += 1;
        } else if b[i] == ')' {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

fn parse_link_dest(inner: &str) -> (String, Option<String>) {
    let inner = inner.trim();
    if let Some(r) = inner.strip_prefix('<') {
        if let Some(end) = r.find('>') {
            let dest = r[..end].to_string();
            let rest = r[end + 1..].trim();
            let title = parse_title(rest);
            return (dest, title);
        }
    }
    // bare dest, optional title after whitespace
    let mut chars = inner.char_indices();
    let mut dest = String::new();
    let mut rest_start = None;
    while let Some((idx, c)) = chars.next() {
        if c.is_whitespace() {
            rest_start = Some(idx);
            break;
        }
        dest.push(c);
    }
    let rest = match rest_start {
        Some(idx) => &inner[idx..],
        None => "",
    };
    (dest, parse_title(rest.trim()))
}

fn parse_title(s: &str) -> Option<String> {
    let q = s.chars().next()?;
    if q != '"' && q != '\'' && q != '(' {
        return None;
    }
    let closing = if q == '(' { ')' } else { q };
    let end = s[q.len_utf8()..].find(closing)? + q.len_utf8();
    Some(s[q.len_utf8()..end].to_string())
}

fn parse_link_image(b: &[char], start: usize, is_image: bool, refs: &Refs) -> Option<(Node, usize)> {
    if b[start] != '[' {
        return None;
    }
    let close = find_matching_bracket(b, start)?;
    let label: String = b[start + 1..close].iter().collect();
    let mut i = close + 1;

    // inline: [text](dest "title")
    if i < b.len() && b[i] == '(' {
        let end = find_matching_paren(b, i)?;
        let inner: String = b[i + 1..end].iter().collect();
        let (href, title) = parse_link_dest(&inner);
        let children = process(&label, refs);
        return Some((Node::Link { href, title, children, is_image }, end + 1));
    }

    // full reference: [text][label]
    if i < b.len() && b[i] == '[' {
        let close2 = find_matching_bracket(b, i)?;
        let reftext: String = b[i + 1..close2].iter().collect();
        let key = if reftext.trim().is_empty() { label.clone() } else { reftext };
        i = close2 + 1;
        if let Some((dest, title)) = refs.get(&key.to_ascii_lowercase()) {
            let children = process(&label, refs);
            return Some((Node::Link { href: dest.clone(), title: title.clone(), children, is_image }, i));
        }
        return None;
    }

    // shortcut: [label]
    if let Some((dest, title)) = refs.get(&label.to_ascii_lowercase()) {
        let children = process(&label, refs);
        return Some((Node::Link { href: dest.clone(), title: title.clone(), children, is_image }, i));
    }
    None
}

// ----- bare URLs (GFM autolink extension) -----

fn scheme_at(b: &[char], i: usize) -> usize {
    let take = (i + 8).min(b.len());
    let lower: String = b[i..take].iter().collect::<String>().to_ascii_lowercase();
    if lower.starts_with("https://") { 8 } else if lower.starts_with("http://") { 7 } else { 0 }
}

fn can_bare_url(b: &[char], i: usize) -> bool {
    let scheme_len = scheme_at(b, i);
    if scheme_len == 0 {
        return false;
    }
    let boundary = i == 0 || !(b[i - 1].is_alphanumeric() || matches!(b[i -1], '_' | '@'));
    boundary && i + scheme_len < b.len() && (b[i + scheme_len].is_ascii_alphanumeric() || b[i + scheme_len] == '[')
}

fn scan_bare_url(b: &[char], i: usize) -> (String, usize) {
    let scheme_len = scheme_at(b, i);
    let mut end = i + scheme_len;
    while end < b.len() {
        if b[end].is_whitespace() || matches!(b[end], '<' | '>' | '"' | '\'' | '`' | '*') {
            break;
        }
        if b[end] == '&' && ["&quot;", "&lt;", "&gt;"].iter().any(|e| b[end..].iter().collect::<String>().starts_with(e)) {
            break;
        }
        end += 1;
    }
    while end > i + scheme_len {
        let last = b[end - 1];
        let unbalanced = match last {
            ')' => b[i..end].iter().filter(|&&c| c == ')').count() > b[i..end].iter().filter(|&&c| c == '(').count(),
            ']' => b[i..end].iter().filter(|&&c| c == ']').count() > b[i..end].iter().filter(|&&c| c == '[').count(),
            '}' => b[i..end].iter().filter(|&&c| c == '}').count() > b[i..end].iter().filter(|&&c| c == '{').count(),
            _ => false,
        };
        if matches!(last, '.' | ',' | '!' | '?' | ';' | ':') || unbalanced {
            end -= 1;
        } else {
            break;
        }
    }
    (b[i..end].iter().collect(), end)
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SessionMetrics {
    pub tok_per_sec: f64,
    pub duration_ms: f64,
    pub input_tokens: f64,
    pub output_tokens: f64,
    pub bytes: f64,
}

pub fn metrics_html(m: &SessionMetrics) -> String {
    let mut chips = String::new();
    let chip = |icon: &str, text: String| {
        format!("<span class=\"metric-chip\"><i class=\"ph ph-{icon}\"></i><span>{text}</span></span>")
    };
    if m.tok_per_sec.is_finite() && m.tok_per_sec > 0.0 {
        chips.push_str(&chip("gauge", format!("{:.0} tok/s", m.tok_per_sec)));
    }
    let has_in = m.input_tokens.is_finite() && m.input_tokens > 0.0;
    let has_out = m.output_tokens.is_finite() && m.output_tokens > 0.0;
    if has_in {
        let unit = if has_out { "" } else { " tok" };
        chips.push_str(&chip(
            "arrow-up",
            format!("{}{unit}", fmt_count(m.input_tokens)),
        ));
    }
    if has_out {
        chips.push_str(&chip(
            "arrow-down",
            format!("{} tok", fmt_count(m.output_tokens)),
        ));
    }
    if m.bytes.is_finite() && m.bytes > 0.0 {
        chips.push_str(&chip("database", format!("{} bytes", fmt_count(m.bytes))));
    }
    if m.duration_ms.is_finite() && m.duration_ms > 0.0 {
        chips.push_str(&chip(
            "timer",
            format!("{} elapsed", format_elapsed(m.duration_ms)),
        ));
    }
    chips
}

pub fn fmt_count(n: f64) -> String {
    let n = n.max(0.0);
    if n < 10_000.0 {
        let i = n as u64;
        let s = i.to_string();
        let mut out = String::new();
        for (idx, ch) in s.chars().enumerate() {
            if idx > 0 && (s.len() - idx) % 3 == 0 {
                out.push(',');
            }
            out.push(ch);
        }
        out
    } else if n < 1_000_000.0 {
        format!("{:.1}k", n / 1000.0)
    } else {
        format!("{:.1}M", n / 1_000_000.0)
    }
}

pub fn str_array(values: &[&str]) -> JsValue {
    let a = js_sys::Array::new();
    for v in values {
        a.push(&JsValue::from_str(v));
    }
    a.into()
}

pub fn toggle_in_array(arr: &JsValue, value: &str) -> JsValue {
    let next = js_sys::Array::new();
    let mut removed = false;
    for row in js_sys::Array::from(arr).iter() {
        if let Some(cur) = row.as_string() {
            if cur == value {
                removed = true;
                continue;
            }
            next.push(&JsValue::from_str(&cur));
        }
    }
    if !removed {
        next.push(&JsValue::from_str(value));
    }
    next.into()
}

pub fn arr_has(arr: &JsValue, value: &str) -> bool {
    js_sys::Array::from(arr)
        .iter()
        .any(|row| row.as_string().is_some_and(|w| w == value))
}


const JS_KEYWORDS: &[&str] = &[
    "const", "let", "var", "function", "return", "if", "else", "for", "while", "do", "break",
    "continue", "new", "await", "async", "try", "catch", "finally", "throw", "typeof",
    "instanceof", "in", "of", "switch", "case", "default", "class", "extends", "import",
    "export", "from", "yield", "delete", "void", "this",
];

pub fn highlight_js(src: &str) -> String {
    let chars: Vec<char> = src.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let span = |out: &mut String, class: &str, text: &str| {
        out.push_str(&format!("<span class=\"js-{class}\">{}</span>", esc_html(text)));
    };
    while i < chars.len() {
        let c = chars[i];
        let start = i;
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            span(&mut out, "c", &chars[start..i].iter().collect::<String>());
        } else if c == '/' && chars.get(i + 1) == Some(&'*') {
            i += 2;
            while i < chars.len() && !(chars[i] == '*' && chars.get(i + 1) == Some(&'/')) {
                i += 1;
            }
            i = (i + 2).min(chars.len());
            span(&mut out, "c", &chars[start..i].iter().collect::<String>());
        } else if c == '"' || c == '\'' || c == '`' {
            i += 1;
            while i < chars.len() && chars[i] != c {
                if chars[i] == '\\' {
                    i += 1;
                }
                i += 1;
            }
            i = (i + 1).min(chars.len());
            span(&mut out, "s", &chars[start..i].iter().collect::<String>());
        } else if c.is_ascii_digit() {
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '.') {
                i += 1;
            }
            span(&mut out, "n", &chars[start..i].iter().collect::<String>());
        } else if c.is_alphabetic() || c == '_' || c == '$' {
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_' || chars[i] == '$') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            if JS_KEYWORDS.contains(&word.as_str()) {
                span(&mut out, "k", &word);
            } else if matches!(word.as_str(), "true" | "false" | "null" | "undefined") {
                span(&mut out, "n", &word);
            } else {
                out.push_str(&esc_html(&word));
            }
        } else {
            i += 1;
            out.push_str(&esc_html(&c.to_string()));
        }
    }
    out
}


pub fn highlight_json(src: &str) -> String {
    let parsed = match js_sys::JSON::parse(src.trim()) {
        Ok(v) => v,
        Err(_) => return esc_html(src),
    };
    let pretty = js_sys::JSON::stringify_with_replacer_and_space(
        &parsed,
        &wasm_bindgen::JsValue::NULL,
        &wasm_bindgen::JsValue::from_f64(2.0),
    )
    .ok()
    .and_then(|v| v.as_string())
    .unwrap_or_else(|| src.to_string());
    let chars: Vec<char> = pretty.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let start = i;
        if c == '"' {
            i += 1;
            while i < chars.len() && chars[i] != '"' {
                if chars[i] == '\\' {
                    i += 1;
                }
                i += 1;
            }
            i = (i + 1).min(chars.len());
            let text: String = chars[start..i].iter().collect();
            let mut j = i;
            while j < chars.len() && chars[j] == ' ' {
                j += 1;
            }
            let class = if chars.get(j) == Some(&':') { "key" } else { "s" };
            out.push_str(&format!("<span class=\"js-{class}\">{}</span>", esc_html(&text)));
        } else if c == '-' || c.is_ascii_digit() {
            while i < chars.len() && (chars[i] == '-' || chars[i] == '+' || chars[i] == '.' || chars[i] == 'e' || chars[i] == 'E' || chars[i].is_ascii_digit()) {
                i += 1;
            }
            let text: String = chars[start..i].iter().collect();
            out.push_str(&format!("<span class=\"js-n\">{}</span>", esc_html(&text)));
        } else if c.is_ascii_alphabetic() {
            while i < chars.len() && chars[i].is_ascii_alphabetic() {
                i += 1;
            }
            let text: String = chars[start..i].iter().collect();
            out.push_str(&format!("<span class=\"js-k\">{}</span>", esc_html(&text)));
        } else {
            i += 1;
            out.push_str(&esc_html(&c.to_string()));
        }
    }
    out
}

#[cfg(test)]
mod md_smoke {
    #[test]
    fn bold_lead() {
        let src = "**Bold lead**—the connection.\n\n- one\n- two";
        let h = super::markdown_to_html(src);
        assert!(!h.is_empty(), "empty html");
        println!("HTML: {h}");
    }
}
