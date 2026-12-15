//! Byte-exact XML writer matching `sabre/xml` + `libxml2` formatting.

/// Minimal XML writer producing the exact byte format of `sabre/xml` (`XMLWriter` with 1-space indent).
pub(crate) struct XmlWriter {
    buf: String,
    depth: usize,
}

impl XmlWriter {
    /// Creates a new XML writer starting with `<?xml version="1.0"?>\n`.
    pub(crate) fn new() -> Self {
        let mut buf = String::with_capacity(4096);
        buf.push_str("<?xml version=\"1.0\"?>\n");
        Self { buf, depth: 0 }
    }

    /// Consumes the writer and returns the serialized XML string.
    pub(crate) fn into_string(self) -> String {
        self.buf
    }

    fn write_indent(&mut self) {
        for _ in 0..self.depth {
            self.buf.push(' ');
        }
    }

    /// Opens an element with optional attributes and children, indented by 1 space per level.
    pub(crate) fn open_element(&mut self, tag: &str, attrs: &[(&str, &str)]) {
        self.write_indent();
        self.buf.push('<');
        self.buf.push_str(tag);
        for (k, v) in attrs {
            self.buf.push(' ');
            self.buf.push_str(k);
            self.buf.push_str("=\"");
            escape_attr(&mut self.buf, v);
            self.buf.push('"');
        }
        self.buf.push_str(">\n");
        self.depth += 1;
    }

    /// Closes a previously opened element.
    pub(crate) fn close_element(&mut self, tag: &str) {
        self.depth = self.depth.saturating_sub(1);
        self.write_indent();
        self.buf.push_str("</");
        self.buf.push_str(tag);
        self.buf.push_str(">\n");
    }

    /// Writes a self-closing empty element (`<tag .../>`, matching Sabre `value => null`).
    pub(crate) fn empty_element(&mut self, tag: &str, attrs: &[(&str, &str)]) {
        self.write_indent();
        self.buf.push('<');
        self.buf.push_str(tag);
        for (k, v) in attrs {
            self.buf.push(' ');
            self.buf.push_str(k);
            self.buf.push_str("=\"");
            escape_attr(&mut self.buf, v);
            self.buf.push('"');
        }
        self.buf.push_str("/>\n");
    }

    /// Writes a leaf text element (`<tag ...>escaped</tag>`, matching Sabre `value => "..."`,
    /// including `<tag></tag>` when `value == ""`).
    pub(crate) fn text_element(&mut self, tag: &str, attrs: &[(&str, &str)], value: &str) {
        self.write_indent();
        self.buf.push('<');
        self.buf.push_str(tag);
        for (k, v) in attrs {
            self.buf.push(' ');
            self.buf.push_str(k);
            self.buf.push_str("=\"");
            escape_attr(&mut self.buf, v);
            self.buf.push('"');
        }
        self.buf.push('>');
        escape_text(&mut self.buf, value);
        self.buf.push_str("</");
        self.buf.push_str(tag);
        self.buf.push_str(">\n");
    }

    /// Writes either a text element (`Some(v)`) or a self-closing element (`None`).
    pub(crate) fn optional_text_element(&mut self, tag: &str, attrs: &[(&str, &str)], value: Option<&str>) {
        match value {
            Some(v) => self.text_element(tag, attrs, v),
            None => self.empty_element(tag, attrs),
        }
    }
}

/// Escapes XML text content to match libxml2 `XMLWriter::text`:
/// `&`, `<`, `>`, `"`, and `\r` are escaped; `'`, `\n`, and `\t` remain literal.
fn escape_text(out: &mut String, text: &str) {
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\r' => out.push_str("&#13;"),
            _ => out.push(ch),
        }
    }
}

/// Escapes XML attribute values to match libxml2 `XMLWriter::writeAttribute`:
/// `&`, `<`, `>`, `"`, `\r`, `\n`, and `\t` are escaped; `'` remains literal.
fn escape_attr(out: &mut String, text: &str) {
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\r' => out.push_str("&#13;"),
            '\n' => out.push_str("&#10;"),
            '\t' => out.push_str("&#9;"),
            _ => out.push(ch),
        }
    }
}
